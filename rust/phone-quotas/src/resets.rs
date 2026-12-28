//! The saved resets of an account: who offers one, what holding the button does, and what became of it.
//!
//! `phone-changes` keeps every use whose end isn't known, and is asked here for each button. So the page never offers what wouldn't be
//! sent, and never says "nothing was used" while an earlier try is in doubt.

use std::sync::Arc;

use phone_changes::{MayUse, OpenReset, ResetState, SavedReset};
use phone_merge::{ComputerKey, Millis};
use phone_wire::SavedResetReply;

use crate::events::HoldEnd;
use crate::join::{Account, CHATGPT};
use crate::limits::{BETWEEN_RESETS, CLOCKS_DIFFER, SAID};
use crate::quotas::Quotas;
use crate::rows::{
    AccountKey, Blocked, Button, ProviderRefusal, ResetKind, ResetOutcome, ResetRow, SavedResets,
};
use crate::view::{CauseOf, SayTrouble};

const CLAUDE: &str = "claude";

/// A hold that is on its way.
#[derive(Debug)]
pub(crate) struct Hold {
    pub account: AccountKey,
    pub kind: Option<ResetKind>,
    pub computer: ComputerKey,
    pub reset: SavedReset,
    /// The time of day of the hold.
    pub at: Millis,
}

/// What became of the last hold on a row.
#[derive(Debug)]
pub(crate) struct Told {
    pub account: AccountKey,
    pub kind: Option<ResetKind>,
    pub outcome: ResetOutcome,
    pub computer: ComputerKey,
    pub reasons: Option<phone_causes::Reasons>,
    pub message: Option<String>,
}

/// A computer has said that it names this account otherwise. Its row counts for no hold until the computer was read anew.
#[derive(Debug)]
pub(crate) struct OutOfDate {
    pub computer: ComputerKey,
    pub reset: SavedReset,
    /// Only a reading with a higher number was asked for after it.
    pub after: u64,
}

/// What holding a button does.
pub(crate) struct Offer {
    pub button: Button,
    pub computer: ComputerKey,
    pub reset: SavedReset,
}

impl Quotas {
    /// The saved resets on the page of an account. Without `offers`, no row has a button: nobody can say whose account it is by now.
    pub(crate) fn resets_of(
        &self,
        account: &Account,
        offers: bool,
        say: &SayTrouble<'_>,
    ) -> Option<SavedResets> {
        let entry = &account.entry;
        let saved = entry.saved.clone().unwrap_or_default();
        let told = || (self.told.iter()).filter(|told| told.account == account.key);
        let has_kinds = entry.provider.as_ref() == CLAUDE;
        let mut rows = Vec::new();
        if has_kinds {
            let mut kinds: Vec<_> = (saved.kinds.iter())
                .filter(|kind| kind.available > 0)
                .map(|kind| (kind.kind.clone(), kind.available, kind.expires_at))
                .collect();
            // A kind that isn't listed any more stays while there's something to say about it. One that is in doubt would otherwise hold
            // up all others, and nobody could ask what became of it.
            let more = (told().filter_map(|told| told.kind.clone()))
                .chain(self.unsettled(account).filter_map(kind_of))
                .chain(self.not_known(account).filter_map(kind_of));
            for kind in more {
                if kinds.iter().all(|(known, ..)| *known != kind) {
                    kinds.push((kind, 0, None));
                }
            }
            kinds.sort_by(|one, other| one.0.cmp(&other.0));
            rows.extend(kinds.into_iter().map(|(kind, available, expires_at)| {
                self.reset_row(account, Some(kind), available, expires_at, say)
            }));
        } else if saved.available > 0
            || told().next().is_some()
            || self.unsettled(account).next().is_some()
            || self.not_known(account).next().is_some()
        {
            let expires_at = saved.expiries.first().copied();
            rows.push(self.reset_row(account, None, saved.available, expires_at, say));
        }
        let by_itself = (self.lane(&account.from))
            .and_then(|lane| lane.reading.as_ref())
            .and_then(|reading| {
                let mut uses = reading.uses.iter();
                uses.find(|(provider, _)| **provider == *entry.provider)
            });
        if !offers {
            rows.iter_mut().for_each(|row| row.button = None);
        }
        (saved.available > 0 || !rows.is_empty()).then(|| SavedResets {
            available: saved.available,
            expiries: saved.expiries,
            rows,
            by_itself: by_itself
                .map(|(_, by_itself)| *by_itself)
                .unwrap_or_default(),
        })
    }

    fn reset_row(
        &self,
        account: &Account,
        kind: Option<ResetKind>,
        available: u32,
        expires_at: Option<Millis>,
        say: &SayTrouble<'_>,
    ) -> ResetRow {
        let told = self
            .told
            .iter()
            .find(|told| told.account == account.key && told.kind == kind);
        let outcome = self.outcome_of(account, kind.as_ref()).cloned();
        let trouble = told.and_then(|told| {
            let reasons = told.reasons.as_ref()?;
            let cause_of = if matches!(
                outcome,
                Some(ResetOutcome::NobodyKnows | ResetOutcome::NotConfirmed)
            ) {
                CauseOf::UnconfirmedReset
            } else {
                CauseOf::Reset
            };
            say(&told.computer, reasons, told.message.as_deref(), cause_of)
        });
        ResetRow {
            available,
            expires_at,
            button: (self.offer(account, kind.as_ref())).map(|offer| offer.button),
            outcome,
            trouble,
            kind,
        }
    }

    fn outcome_of(&self, account: &Account, kind: Option<&ResetKind>) -> Option<&ResetOutcome> {
        // What was said before the request was dropped, for example that the person can hold again, isn't true any more.
        if self
            .not_known(account)
            .any(|open| kind_of(open).as_ref() == kind)
        {
            return Some(&ResetOutcome::NobodyKnows);
        }
        let is_it = |told: &&Told| told.account == account.key && told.kind.as_ref() == kind;
        self.told.iter().find(is_it).map(|told| &told.outcome)
    }

    /// What this account can be about, as a request.
    fn reset(account: &Account, kind: Option<&ResetKind>) -> Option<SavedReset> {
        let entry = &account.entry;
        Some(SavedReset {
            provider: entry.provider.to_string(),
            account: entry.account.as_ref()?.to_string(),
            person: entry.person.as_deref().map(Into::into),
            kind: kind.map(|kind| kind.word().into()),
        })
    }

    /// The uses that may be about this account.
    fn uses_of(&self, account: &Account) -> impl Iterator<Item = &OpenReset> {
        let mine = Self::reset(account, None);
        (self.resets.0.iter()).filter(move |open| {
            (mine.as_ref()).is_some_and(|it| it.may_be_of_one_account(&open.reset))
        })
    }

    /// Those that aren't settled: they are on their way, or in doubt.
    fn unsettled(&self, account: &Account) -> impl Iterator<Item = &OpenReset> {
        let is_open = |open: &&OpenReset| {
            matches!(open.state, ResetState::Running | ResetState::InDoubt { .. })
        };
        self.uses_of(account).filter(is_open)
    }

    /// Those of which the person still has to hear that nobody knows what became of them.
    pub(crate) fn not_known(&self, account: &Account) -> impl Iterator<Item = &OpenReset> {
        self.uses_of(account).filter(|open| is_untold(open.state))
    }

    /// The button of this kind. `None` if there is none.
    pub(crate) fn offer(&self, account: &Account, kind: Option<&ResetKind>) -> Option<Offer> {
        let entry = &account.entry;
        if matches!(kind, Some(ResetKind::Other(_))) {
            return None;
        }
        let reset = Self::reset(account, kind)?;
        let lane = self.lane(&account.from)?;
        let offer = |button| Offer {
            button,
            computer: account.from.clone(),
            reset: reset.clone(),
        };
        let held = self.holds.values().map(|hold| &hold.reset);
        let running = (self.unsettled(account))
            .filter(|open| open.state == ResetState::Running)
            .map(|open| &open.reset);
        let mut on_its_way = (held.chain(running))
            .filter(|other| other.may_be_of_one_account(&reset))
            .peekable();
        if on_its_way.peek().is_some() {
            return Some(offer(match on_its_way.any(|other| *other == reset) {
                true => Button::Working,
                false => Button::Blocked(Blocked::ByAnother),
            }));
        }
        let mut in_doubt = self.unsettled(account).peekable();
        if in_doubt.peek().is_some() {
            // The request goes again as it was, to the computer that knows it, whoever has the newer numbers by now.
            let now = self.now.real;
            let is_repeated =
                |state| matches!(state, ResetState::InDoubt { repeat_until } if now < repeat_until);
            let same =
                in_doubt.find(|open| open.reset.kind == reset.kind && is_repeated(open.state));
            let same = same.and_then(|open| Some((open, self.lane_of(open.computer?)?)));
            return Some(match same {
                Some((open, lane)) => Offer {
                    button: Button::HoldAgain {
                        computer: lane.computer.key.clone(),
                    },
                    computer: lane.computer.key.clone(),
                    reset: open.reset.clone(),
                },
                None => offer(Button::Blocked(Blocked::ByAnother)),
            });
        }
        let saved = entry.saved.as_ref()?;
        let available = match (entry.provider.as_ref(), kind) {
            (CHATGPT, None) => saved.available,
            (CLAUDE, Some(kind)) if saved.available > 0 => {
                let its = saved.kinds.iter().find(|its| its.kind == *kind);
                its.map_or(0, |its| its.available)
            }
            _ => 0,
        };
        let is_out_of_date = (self.out_of_date.iter())
            .any(|it| it.computer == account.from && is_the_same_row(&it.reset, &reset));
        let is_over = (self.outcome_of(account, kind)).is_some_and(|told| !told.allows_another());
        let is_offered = lane.computer.offers.is_some_and(|offers| offers.reset);
        let is_kept = lane.has_kept(&account.key);
        if available == 0 || is_out_of_date || is_over || !is_offered || is_kept {
            return None;
        }
        let number = lane.computer.number;
        let may = self
            .resets
            .may_use(number, &reset, entry.read_lasting, self.now);
        Some(offer(match may {
            MayUse::New | MayUse::Again => Button::Hold,
            MayUse::No(open) => Button::Blocked(match open.state.guarded_until(self.now) {
                Some(at) => Blocked::Until { at },
                None => Blocked::ByAnother,
            }),
        }))
    }

    /// Whether the computer names the account of this row otherwise by now.
    pub(crate) fn is_out_of_date(&self, account: &Account) -> bool {
        Self::reset(account, None).is_some_and(|mine| {
            (self.out_of_date.iter())
                .any(|it| it.computer == account.from && is_the_same_row(&it.reset, &mine))
        })
    }
}

fn is_the_same_row(one: &SavedReset, other: &SavedReset) -> bool {
    (&one.provider, &one.account, &one.person) == (&other.provider, &other.account, &other.person)
}

fn is_untold(state: ResetState) -> bool {
    matches!(
        state,
        ResetState::Guarded {
            is_untold: true,
            ..
        }
    )
}

pub(crate) fn kind_of(open: &OpenReset) -> Option<ResetKind> {
    open.reset.kind.as_deref().map(ResetKind::of)
}

impl ResetOutcome {
    /// What the end of a hold means. `is_in_doubt` says that this reset may have been used all the same, by this hold or by an earlier
    /// one.
    pub(crate) fn of(end: &HoldEnd, hold: &Hold, is_in_doubt: bool) -> Self {
        let reply = match end {
            HoldEnd::Answer(body) => SavedResetReply::read(body, hold.reset.person.as_deref()),
            HoldEnd::Refused { code, detail, .. } => {
                SavedResetReply::refused(code, detail.as_deref())
            }
            HoldEnd::NotSent if !is_in_doubt => return Self::NotReached,
            HoldEnd::NotStored { is_full } => return Self::NotStored { is_full: *is_full },
            HoldEnd::NotSent | HoldEnd::NotKnown => return Self::NotConfirmed,
        };
        match reply {
            // The answer says it, and not what the phone remembers: an answer to a repeat can also be the first use.
            SavedResetReply::Reset {
                redeemed_at: Some(redeemed_at),
            } if hold.at - redeemed_at > CLOCKS_DIFFER => Self::AnEarlierOne { redeemed_at },
            SavedResetReply::Reset { .. } => Self::Reset,
            SavedResetReply::NoCredit => Self::NoneLeft,
            SavedResetReply::NothingToReset => Self::NothingToReset,
            SavedResetReply::Other(_) => Self::NotUnderstood,
            SavedResetReply::RecentlyReset {
                last_reset_at,
                cooldown_until,
            } => Self::RecentlyReset {
                last_reset_at,
                cooldown_until,
                again_at: cooldown_until.or(last_reset_at.map(|at| at + BETWEEN_RESETS)),
            },
            SavedResetReply::ProviderRefused {
                said,
                result,
                reason,
            } => {
                let is_ineligible =
                    hold.reset.provider == CLAUDE && result.as_deref() == Some("ineligible");
                Self::ProviderRefused {
                    why: match reason.as_deref() {
                        Some("tier") if is_ineligible => ProviderRefusal::NotWithThisPlan,
                        _ if is_ineligible => ProviderRefusal::NotAllowed,
                        _ => ProviderRefusal::Plain,
                    },
                    said: said.map(|said| cut(&said)),
                    result: result.map(|code| cut(&code)),
                    reason: reason.map(|code| cut(&code)),
                }
            }
            SavedResetReply::ProviderUnavailable => Self::ProviderSilent,
            SavedResetReply::Refused(code) => match code.as_str() {
                "forbidden" => Self::Forbidden,
                "unknown_account" => Self::AccountGone,
                "person_required" => Self::PersonNeeded,
                "unsupported_provider" => Self::ProviderNotSupported,
                "invalid_request" => Self::RequestRefused,
                code => Self::Refused { code: cut(code) },
            },
            SavedResetReply::Unclear => Self::NotConfirmed,
        }
    }

    /// Whether the button is still there after it. It comes back when the page of the account is opened anew.
    fn allows_another(&self) -> bool {
        !matches!(
            self,
            Self::Reset
                | Self::NoneLeft
                | Self::Forbidden
                | Self::AccountGone
                | Self::PersonNeeded
                | Self::ProviderNotSupported
        )
    }
}

fn cut(text: &str) -> Arc<str> {
    crate::names::cut(text, SAID)
}
