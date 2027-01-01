use phone_add::{self as add, Answer, Bytes};
use phone_store::{AddRunOutcome, AddRunStart, AddWrite, Error, LibraryStore, NoticedAdditions};

use super::AddingScope;

pub(crate) enum StoreOrder {
    Recover,
    Read,
    Write(add::Write),
    Begin {
        digest: [u8; 32],
        wall_ms: u64,
    },
    Finish {
        digest: [u8; 32],
        outcome: add::RunOutcome,
    },
    /// Everything that is known about the additions of other devices.
    Noticed,
    Remember {
        request: String,
        content: Option<Bytes>,
    },
    KeepReading {
        since: u64,
        marks: u64,
    },
}

/// That an addition shall be taken back, for the transaction that ends its pairing.
pub(crate) struct AdditionWish {
    pub account: String,
    pub request: String,
    pub content: Bytes,
}

pub(crate) enum StoreReport {
    Record(Result<Option<add::Record>, Error>, bool),
    Answer(Box<Answer>),
    Finished,
    Noticed(Result<add::Remembered, Error>),
}

impl StoreOrder {
    pub(crate) fn perform(
        self,
        store: Result<&LibraryStore, Error>,
        scope: &AddingScope,
    ) -> StoreReport {
        use add::{RunStart, Written};
        match self {
            Self::Recover | Self::Read => {
                let mut retired = false;
                let record = store.and_then(|store| {
                    let record =
                        store
                            .read_current_add(&scope.account)?
                            .map(|mut row| add::Record {
                                phase: row.phase,
                                revision: row.revision,
                                content: Bytes::new(std::mem::take(&mut *row.content)),
                            });
                    if matches!(self, Self::Recover) {
                        let keep = record.as_ref().and_then(add::kept_proof);
                        retired =
                            store.retire_unclaimed_add_proofs(&scope.account, keep.as_deref())?;
                    }
                    Ok(record)
                });
                StoreReport::Record(record, retired)
            }
            Self::Begin { digest, wall_ms } => {
                let result = store.and_then(|store| {
                    store.begin_account_add_run(&scope.account, &digest, millis(wall_ms))
                });
                StoreReport::Answer(Box::new(Answer::RunStarted(match result {
                    Ok(AddRunStart::Started) => RunStart::Started,
                    Ok(AddRunStart::AlreadyTried) => RunStart::AlreadyTried,
                    Ok(AddRunStart::Limited { retry_after_ms }) => {
                        RunStart::Limited(u64::try_from(retry_after_ms).unwrap_or_default())
                    }
                    Err(_) => RunStart::Failed,
                })))
            }
            Self::Finish { digest, outcome } => {
                let _ = store.and_then(|store| {
                    store.finish_account_add_run(
                        &scope.account,
                        &digest,
                        match outcome {
                            add::RunOutcome::Good => AddRunOutcome::Good,
                            add::RunOutcome::WithoutResult => AddRunOutcome::WithoutResult,
                        },
                    )
                });
                StoreReport::Finished
            }
            Self::Noticed => StoreReport::Noticed(
                store
                    .and_then(|store| store.noticed_additions(&scope.account))
                    .map(remembered),
            ),
            Self::Remember { request, content } => {
                let content = content.as_ref().map(Bytes::expose);
                let kept =
                    store.and_then(|store| store.keep_addition(&scope.account, &request, content));
                StoreReport::Answer(Box::new(Answer::Remembered(kept.is_ok())))
            }
            Self::KeepReading { since, marks } => {
                // If it can't be kept, the next start reads the list once more, and nothing is lost.
                let _ = store.and_then(|store| {
                    let marks = i64::try_from(marks).unwrap_or(i64::MAX);
                    store.keep_additions_read(&scope.account, millis(since), marks)
                });
                StoreReport::Finished
            }
            Self::Write(write) => {
                let value = write
                    .value
                    .as_ref()
                    .map(|(phase, content)| (*phase as u32, content.expose()));
                let result = store.clone().and_then(|store| {
                    store.compare_current_add(&scope.account, write.expected, value)
                });
                StoreReport::Answer(Box::new(Answer::Written(match result {
                    Ok(AddWrite::Written(revision)) => Written::Row(revision),
                    Ok(AddWrite::Deleted) => Written::Deleted,
                    Ok(AddWrite::Conflict) => Written::Conflict,
                    Err(Error::Full | Error::Locked) => Written::Failed,
                    // If the outcome was unclear, a readable comparison can still establish
                    // what was written without discarding the live removal intent.
                    Err(_) => {
                        match store.and_then(|store| store.read_current_add(&scope.account)) {
                            Ok(None) if value.is_none() => Written::Deleted,
                            Ok(current)
                                if current.as_ref().map(|row| row.revision) == write.expected =>
                            {
                                Written::Failed
                            }
                            Ok(Some(current))
                                if value.is_some_and(|(phase, bytes)| {
                                    phase == current.phase && bytes == current.content.as_slice()
                                }) =>
                            {
                                Written::Row(current.revision)
                            }
                            _ => Written::Unknown,
                        }
                    }
                })))
            }
        }
    }
}

fn millis(at: u64) -> i64 {
    i64::try_from(at).unwrap_or(i64::MAX)
}

fn remembered(mut kept: NoticedAdditions) -> add::Remembered {
    let time = |at: Option<i64>| at.and_then(|at| u64::try_from(at).ok());
    let additions = std::mem::take(&mut kept.additions).into_iter();
    add::Remembered {
        additions: additions
            .map(|(request, mut bytes)| (request, Bytes::new(std::mem::take(&mut *bytes))))
            .collect(),
        joined_at: time(kept.joined_at),
        since: time(kept.since),
        marks: u64::try_from(kept.marks).unwrap_or_default(),
        answered: u64::try_from(kept.answered).unwrap_or_default(),
    }
}
