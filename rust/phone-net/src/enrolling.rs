//! Joining the account with this phone: the calls of the library's `EnrollmentClient`, one after the other. Leaving it takes its turn
//! here, too, so that it never runs beside a joining.
//!
//! **What must never happen:** two requests for one phone, a request that waits and is forgotten, a "no" that was only a missing
//! connection. The library keeps what waits in the store. This task looks there first, whatever is ordered.
//!
//! **What it never does:** take the phone off the account because the person had stopped waiting and somebody has approved it all the
//! same. That was somebody's yes, and a removal can't be taken back. It's told, and the person decides.

use std::sync::Arc;

use cortexkit_fed_client::enrollment::{
    EnrollmentClient, EnrollmentError, EnrollmentOutcome, EnrollmentStore as _, PendingEnrollment,
    StartEnrollment, TerminalReason, UnprovenReason,
};
use cortexkit_fed_client::{CredentialStore as _, StoreError};
use fed_core::rdv::COMPUTER_ADDED_CAPABILITY;
use fed_core::rdv::approval_wire::EnrollmentView;
use phone_core::Report;
use phone_join::{Account, Event, JoinFailure, JoinId, Millis, Pending, Refusal, Secret};
use phone_store::{Error, LibraryStore};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::computer::{Shared, lock};
use crate::leaving;
use crate::meanings::{is_over, is_unreadable, not_joined};
use crate::pairing::time_of_day;
use crate::record::{JoiningLine, Line};

/// What this task has to do.
pub(crate) enum EnrollOrder {
    Join {
        join: JoinId,
        account_id: String,
        token: Secret,
        context: Option<Secret>,
    },
    AskAgain(JoinId, u32),
    Withdraw(JoinId),
    PrepareLeave(u64),
    ForgetLeave(u64),
    ConfirmLeave(u64),
}

pub(crate) struct Enrolling {
    shared: Arc<Shared>,
    /// There is one as soon as the phone has keys of its own. Only one may work with a store.
    client: Option<EnrollmentClient>,
    /// An installation that was interrupted has been finished, and nobody has heard of it yet.
    has_installed: bool,
    /// What was saved of a joining had to be given up, for this reason, and nobody has heard of it yet.
    given_up: Option<JoinFailure>,
}

impl Enrolling {
    pub fn new(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            client: None,
            has_installed: false,
            given_up: None,
        }
    }

    /// Whether the phone belongs to an account since just now.
    pub fn has_installed(&mut self) -> bool {
        std::mem::take(&mut self.has_installed)
    }

    /// Finishes what a lost answer or an end of the app has interrupted, and says how the phone stands. It asks nobody but the
    /// store.
    pub async fn stands(&mut self) -> Account {
        // Without keys of its own the phone has never asked to join.
        if self.open(false).await.is_ok() {
            let pending = match self.saved().await {
                Ok(pending) => pending,
                // The storage has failed in something else. A request that waits is told all the same.
                Err(_) => self
                    .shared
                    .with_store(read_pending)
                    .await
                    .and_then(Result::ok)
                    .flatten(),
            };
            if let Some(waiting) = pending.and_then(|pending| waits(&pending.enrollment)) {
                return waiting;
            }
        }
        let read = self.shared.with_store(|store| {
            let (membership, _) = store.members().unwrap_or_default();
            let belongs = match store.account_pin() {
                // One that can't be opened any more is none: the person signs in again, and then all is well.
                Ok(pin) => pin.is_some(),
                Err(_) => membership.signed_in,
            };
            belongs.then_some(!membership.computers.is_empty())
        });
        match (read.await.flatten(), self.given_up.take()) {
            (Some(has_computers), _) => Account::Joined { has_computers },
            (None, Some(why)) => Account::GivenUp(why),
            (None, None) => Account::None,
        }
    }

    /// Works off the orders. When there will be no more, it finishes the call that is under way and begins no other.
    pub async fn run(mut self, mut orders: UnboundedReceiver<EnrollOrder>) {
        let mut reviews = leaving::Reviews::default();
        while let Some(order) = orders.recv().await {
            if orders.is_closed() {
                break;
            }
            // A phone that has left an account tells the computers of that one nothing any more. Whoever only looks at the page for
            // signing out hasn't left.
            let _alone = match order {
                EnrollOrder::PrepareLeave(_) | EnrollOrder::ForgetLeave(_) => None,
                _ => Some(self.shared.departures.stand_aside().await),
            };
            let (what, done) = match order {
                EnrollOrder::Join {
                    join,
                    account_id,
                    token,
                    context,
                } => ("join", self.join(join, account_id, token, context).await),
                EnrollOrder::AskAgain(join, errors) => ("ask", self.ask(join, errors).await),
                EnrollOrder::Withdraw(join) => ("withdraw", self.withdraw(join).await),
                EnrollOrder::PrepareLeave(review) => {
                    reviews.prepare(&self.shared, review).await;
                    continue;
                }
                EnrollOrder::ForgetLeave(review) => {
                    reviews.forget(review);
                    continue;
                }
                EnrollOrder::ConfirmLeave(review) => {
                    reviews.confirm(&self.shared, review).await;
                    continue;
                }
            };
            reviews.check_target(&self.shared).await;
            // At the beginning, the page of the sign-in says itself that the app is too old.
            match &done {
                Err((_, EnrollmentError::AppTooOld)) if what != "join" => {
                    self.shared.was_answered(true);
                }
                Ok(_) | Err((_, EnrollmentError::Refusal { .. })) => {
                    self.shared.was_answered(false)
                }
                Err(_) => {}
            }
            let (event, why) = match done {
                Ok(event) => (event, None),
                Err((join, error)) => {
                    let (failure, why) = not_joined(&error, time_of_day());
                    (Event::NotJoined(join, failure), Some(why))
                }
            };
            self.shared.note(Line::Joining(match why {
                None => JoiningLine::Done(what),
                Some(why) => JoiningLine::NotDone(what, why),
            }));
            if let Event::Joined(_) = event {
                self.shared.enrollment_changed.send_replace(());
                if self.shared.members_changed().await.is_err() {
                    let why = "the store can't be read".to_owned();
                    return self.shared.tasks.fail(why);
                }
            }
            self.shared.outlet.tell(Report::Joining(event));
        }
        drop(reviews);
        if let Some(client) = &self.client {
            client.shutdown().await;
        }
    }

    async fn join(
        &mut self,
        join: JoinId,
        account_id: String,
        token: Secret,
        context: Option<Secret>,
    ) -> Result<Event, (JoinId, EnrollmentError)> {
        let failed = |error| (join, error);
        self.open(true).await.map_err(failed)?;
        // Whatever an earlier call has brought about counts, also when nobody waits for that call any more.
        if let Some(event) = self.known(join).await.map_err(failed)? {
            return Ok(event);
        }
        // Whatever had to be given up belongs to an earlier sign-in. This one goes on.
        self.given_up = None;
        match self.account().await.map_err(failed)? {
            Some(its) if its == account_id => return Ok(Event::Joined(join)),
            // The paired computers belong to the other account. Only signing out leads from one account to another.
            Some(_) => return Err(failed(EnrollmentError::ActiveCredentialMismatch)),
            None => {}
        }
        let params = StartEnrollment {
            control_url: https(&self.shared.service.control_url),
            account_id,
            account_token: token.expose().to_owned(),
            device_name: lock(&self.shared.device_name).clone(),
            platform: "android".to_owned(),
            // The library announces the other notices by itself, and has no such question for this one.
            capabilities: vec![COMPUTER_ADDED_CAPABILITY.to_owned()],
            signin_context: context.map(|context| context.expose().to_owned()),
            dev_operator_secret: None,
        };
        let client = self.client().map_err(failed)?;
        let outcome = client.start(params).await.map_err(failed)?;
        Ok(told(join, outcome))
    }

    async fn ask(&mut self, join: JoinId, errors: u32) -> Result<Event, (JoinId, EnrollmentError)> {
        let failed = |error| (join, error);
        self.open(true).await.map_err(failed)?;
        match self.client().map_err(failed)?.poll(None, errors).await {
            Ok(Some(outcome)) => return Ok(told(join, outcome)),
            Ok(None) => {}
            Err(error @ EnrollmentError::SealingKeyLost) => {
                // Asking again would only end the same way.
                self.gives_up("a sign-in without its key")
                    .await
                    .map_err(failed)?;
                return Err(failed(error));
            }
            Err(error) => return Err(failed(error)),
        }
        // There is no request any more. It was approved, or it's gone.
        Ok(match self.account().await.map_err(failed)? {
            Some(_) => Event::Joined(join),
            None => Event::NotJoined(join, JoinFailure::Refused(Refusal::RequestNotFound)),
        })
    }

    async fn withdraw(&mut self, join: JoinId) -> Result<Event, (JoinId, EnrollmentError)> {
        let failed = |error| (join, error);
        self.open(true).await.map_err(failed)?;
        if self.known(join).await.map_err(failed)?.is_none() {
            let given_up = self.given_up.take();
            return Ok(match (self.account().await.map_err(failed)?, given_up) {
                (Some(_), _) => Event::Joined(join),
                // It's gone from this phone, as the person wanted. But nobody has told the account.
                (None, Some(_)) => {
                    Event::NotJoined(join, JoinFailure::Refused(Refusal::Unconfirmed))
                }
                // Nothing waits for this phone.
                (None, None) => Event::Withdrawn(join),
            });
        }
        let client = self.client().map_err(failed)?;
        match client.withdraw().await {
            Ok(())
            | Err(EnrollmentError::Terminal {
                reason: TerminalReason::AlreadyCancelled,
                ..
            }) => Ok(Event::Withdrawn(join)),
            Err(EnrollmentError::AlreadyActive) => self.finish(join).await,
            // The request is over, and the library has only refused to say so here: it still keeps it. Asking again throws it
            // away, or finds out that it was approved. Otherwise the next sign-in would begin with waiting for it.
            Err(error) if is_over(&error) => self.ask(join, 0).await,
            Err(error) => Err(failed(error)),
        }
    }

    /// Somebody has approved the phone before its request could be withdrawn, so the phone is in the account. Asking the service once more
    /// brings the token and the list of devices with which it can work there.
    ///
    /// When the phone can't use them, it stays in the account all the same. Withdrawal is too late; removal needs a separate
    /// decision to sign out.
    async fn finish(&mut self, join: JoinId) -> Result<Event, (JoinId, EnrollmentError)> {
        let (join, error) = match self.ask(join, 0).await {
            Err(failed) => failed,
            done => return done,
        };
        let (failure, why) = not_joined(&error, time_of_day());
        if !matches!(
            failure,
            JoinFailure::Broken | JoinFailure::Refused(Refusal::Refused)
        ) {
            return Err((join, error));
        }
        self.shared
            .note(Line::Joining(JoiningLine::NotDone("finish", why)));
        Ok(Event::NotJoined(join, JoinFailure::AlreadyIn))
    }

    /// Makes the client if there is none. New keys are made only when it's said, and are saved in the same step.
    async fn open(&mut self, may_make_keys: bool) -> Result<(), EnrollmentError> {
        if self.client.is_some() {
            return Ok(());
        }
        let read = move |store: &LibraryStore| {
            if may_make_keys {
                store.device_keys_or_new().map(Some)
            } else {
                store.device_keys()
            }
        };
        let keys = self.shared.with_store(read).await;
        let keys = keys.unwrap_or_else(|| Err(Error::System("the store has failed".into())));
        let keys =
            keys.map_err(|error| EnrollmentError::Store(StoreError::Backend(error.into())))?;
        let keys = Arc::new(keys.ok_or(EnrollmentError::ActiveCredentialMismatch)?);
        let store = self.shared.store.clone();
        let signing_keys = self
            .shared
            .signing_keys
            .for_enrollment(
                &store,
                &https(&self.shared.service.control_url),
                self.shared.record.clone(),
            )
            .ok_or(EnrollmentError::AccountKeyUnproven(
                UnprovenReason::NoActiveKey,
            ))?;
        let client = EnrollmentClient::new(
            store.clone(),
            store.clone(),
            keys.clone(),
            keys,
            Some(store),
        );
        let is_plain = self.shared.service.allow_insecure_enrollment;
        self.client = Some(
            client
                .with_insecure_http(is_plain)
                .with_signing_keys(signing_keys),
        );
        Ok(())
    }

    /// The client that [`open`](Self::open) has made.
    fn client(&self) -> Result<&EnrollmentClient, EnrollmentError> {
        (self.client.as_ref()).ok_or(EnrollmentError::ActiveCredentialMismatch)
    }

    /// The request that waits, as the answer to this call.
    async fn known(&mut self, join: JoinId) -> Result<Option<Event>, EnrollmentError> {
        let saved = self.saved().await?;
        let waiting = saved.and_then(|pending| waits(&pending.enrollment));
        Ok(match waiting {
            Some(Account::Waiting { code, since }) => Some(Event::Pending(
                join,
                Pending {
                    code,
                    since,
                    // The service has said nothing now that would have to be waited for.
                    retry_after_s: 0,
                    errors: 0,
                },
            )),
            _ => None,
        })
    }

    /// Finishes an interrupted installation, and returns the request that waits.
    ///
    /// What can never be finished is given up, by the library where it can do that itself. It would stumble over it at each sign-in,
    /// and nobody could ever sign in again. [`given_up`](Self::given_up) says so to whoever asks next. **That a key isn't open, or that
    /// the storage fails, is no such thing,** and then nothing goes.
    async fn saved(&mut self) -> Result<Option<PendingEnrollment>, EnrollmentError> {
        match self.client()?.recover_key_id().await {
            Ok(installed) => self.has_installed |= installed.is_some(),
            Err(EnrollmentError::SealingKeyLost) => {
                self.gives_up("a sign-in without its key").await?;
                self.given_up = Some(JoinFailure::SignInLost);
            }
            Err(error) if is_unreadable(&error) => {
                self.throw_away("an interrupted installation", |store| {
                    store.delete_transition()
                })
                .await?;
                self.given_up = Some(JoinFailure::SignInLost);
            }
            Err(error) => return Err(error),
        }
        match self.client()?.saved_pending().await {
            Err(EnrollmentError::Invalid(_)) => self.gives_up("a request").await?,
            // The record is encrypted, and it's damaged, so no key will ever open it. For the library that's a storage that has failed
            // just now, and it would fail in the same way each time.
            Err(error) if is_unreadable(&error) => {
                self.throw_away("a request", |store| store.delete_pending())
                    .await?;
            }
            saved => return saved,
        }
        self.given_up = Some(JoinFailure::Refused(Refusal::Unconfirmed));
        Ok(None)
    }

    /// Has the library give up what can never be finished. It asks nobody for that.
    async fn gives_up(&self, what: &'static str) -> Result<(), EnrollmentError> {
        self.shared
            .note(Line::Joining(JoiningLine::ThrownAway(what)));
        match self.client()?.withdraw().await {
            // That's how it says that it has done it.
            Ok(()) | Err(EnrollmentError::Terminal { .. }) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// Deletes a record that the library can't give up itself.
    async fn throw_away(
        &self,
        what: &'static str,
        delete: fn(&LibraryStore) -> Result<(), StoreError>,
    ) -> Result<(), EnrollmentError> {
        self.shared
            .note(Line::Joining(JoiningLine::ThrownAway(what)));
        let deleted = self.shared.with_store(delete).await;
        deleted.unwrap_or(Ok(())).map_err(EnrollmentError::Store)
    }

    /// The account that the phone belongs to.
    async fn account(&self) -> Result<Option<String>, EnrollmentError> {
        let read = self.shared.with_store(|store| store.account_pin()).await;
        let pin = read.unwrap_or(Ok(None)).map_err(EnrollmentError::Store)?;
        Ok(pin.map(|(account, _)| account))
    }
}

pub(crate) fn read_pending(
    store: &LibraryStore,
) -> Result<Option<PendingEnrollment>, EnrollmentError> {
    store
        .read_pending()
        .map_err(EnrollmentError::Store)?
        .map(|bytes| PendingEnrollment::decode(&bytes, true))
        .transpose()
}

/// The address of the service for a request, from the one for its open connection.
fn https(control_url: &str) -> String {
    let address = control_url
        .replacen("wss://", "https://", 1)
        .replacen("ws://", "http://", 1);
    // The library puts each path behind this one.
    let end = address.find("://").map_or(0, |at| at + 3);
    match address[end..].find('/') {
        Some(host) => address[..=end + host].to_owned(),
        None => address,
    }
}

fn told(join: JoinId, outcome: EnrollmentOutcome) -> Event {
    match outcome {
        EnrollmentOutcome::Active { .. } => Event::Joined(join),
        EnrollmentOutcome::Pending {
            enrollment,
            code,
            retry_after_s,
            poll_errors,
        } => Event::Pending(
            join,
            Pending {
                code,
                since: since(&enrollment),
                retry_after_s,
                errors: poll_errors,
            },
        ),
    }
}

fn waits(enrollment: &EnrollmentView) -> Option<Account> {
    Some(Account::Waiting {
        code: enrollment.validate().ok()?,
        since: since(enrollment),
    })
}

fn since(enrollment: &EnrollmentView) -> Millis {
    // The library has checked that it's a number.
    enrollment.created_at_ms.parse().unwrap_or(0)
}
