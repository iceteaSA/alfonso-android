//! Plugins whose yes can count on all computers: what the computer prepares for them, the sheet, and the signature.
//!
//! It stands between "Save" and the first step. **Until the person has answered the sheet, no change goes out,** so closing it leaves
//! everything as it was. `phone_signed` reads what was prepared, and makes the bytes that are signed.

use std::{collections::BTreeMap, sync::Arc};

use phone_permissions::{
    ComputerName, FonsoId, HolderKey, NotSigned, QuestionId, Sheet, SheetPart, SheetState, SignEnd,
    SignedChange, SigningId,
    phone_signed::{
        CantSign, ChoiceGrant, Now, Place, PluginAccess, PublicKey, RecordsToSign, ToPublish,
        history_names_of_all, plugin_access, sign_confirmations,
    },
};
use phone_wire::services::PLEXUS;
use serde_json::{json, value::RawValue};

use crate::{
    events::{Came, Millis, Read},
    json::raw_of_answer,
    page::{NotSaved, PluginNote},
    reading::{AskId, reason_in, refusal_in},
};

const PREPARE: &str = "plugin_access.prepare";
/// The person waits for the sheet, and nothing is stored for this answer.
const PATIENCE: Millis = 10_000;
/// The computer is older than this. Then a plugin is turned on as before, for this computer.
pub(crate) const NOT_OFFERED: &str = "unknown_method";

/// What the sheet calls things. All of it comes from this phone, and nothing from the computer that prepares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetNames {
    /// The computer whose page it is.
    pub computer: Arc<ComputerName>,
    /// The Fonso, if its name is known.
    pub fonso: Option<Arc<str>>,
    /// Which machine that computer is, and this phone's names for the others.
    pub place: Place,
}

/// The question before plugins are turned on for all computers. It lies over the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignSheet {
    /// The same sheet as for "Confirm…" on the page of the permissions. It has one part for each plugin.
    pub sheet: Sheet,
    /// The person has signed something for these plugins already, and it didn't count any more: "This has changed meanwhile."
    pub has_changed: bool,
}

/// What came of one preparation.
enum Prepared {
    Reply(Box<RawValue>),
    OnlyHere,
    Not(PluginNote),
}

/// What one plugin turned out to be.
pub(crate) enum Turned {
    /// It goes as before, for this computer.
    OnlyHere,
    /// It stands on the sheet.
    OnTheSheet,
    /// It can't be turned on now.
    Not(PluginNote),
}

struct Signing {
    id: SigningId,
    key: PublicKey,
    records: RecordsToSign,
}

struct Question {
    shown: SignSheet,
    grants: Vec<(Arc<str>, ChoiceGrant)>,
    signing: Option<Signing>,
}

/// The plugins of one save that are to be turned on, until the person has answered the sheet.
pub(crate) struct Sharing {
    fonso: Arc<str>,
    waits: BTreeMap<AskId, Arc<str>>,
    /// In the order of the list.
    plugins: Vec<(Arc<str>, Option<Prepared>)>,
    has_changed: bool,
    question: Option<Question>,
}

/// Without what is to be signed.
impl std::fmt::Debug for Sharing {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "Sharing({} plugins)", self.plugins.len())
    }
}

/// Signed permissions, ready to go.
pub(crate) struct SignedAccess {
    pub publish: ToPublish,
    /// The plugins, in the order of the records.
    pub packages: Vec<Arc<str>>,
}

fn not_saved(code: Option<Arc<str>>, reason: Option<Arc<str>>) -> PluginNote {
    PluginNote::NotSaved(NotSaved {
        code,
        reason,
        token: None,
        turning_on: true,
        reasons: None,
    })
}

impl Prepared {
    fn of(came: &Came<'_>) -> Self {
        let refused = |code: Arc<str>, reason| match &*code {
            NOT_OFFERED => Self::OnlyHere,
            _ => Self::Not(not_saved(Some(code), reason)),
        };
        match came {
            Came::Answer(body) => match (refusal_in(body), raw_of_answer(body)) {
                (Some((code, reason)), _) => refused(code, reason),
                (None, Some(reply)) => Self::Reply(reply.to_owned()),
                (None, None) => Self::Not(PluginNote::CantConfirm),
            },
            Came::Refused { code, detail } => refused((*code).into(), detail.and_then(reason_in)),
            // It isn't turned on for this computer alone instead: the person would think that it counts on the others, too.
            Came::NoAnswer => Self::Not(not_saved(None, None)),
        }
    }
}

impl Sharing {
    /// Asks for all of them at once.
    pub fn new(
        fonso: &Arc<str>,
        plugins: Vec<(AskId, Arc<str>)>,
        has_changed: bool,
    ) -> (Self, Vec<Read>) {
        let read = |(id, package): &(AskId, Arc<str>)| Read {
            id: *id,
            service: PLEXUS,
            operation: PREPARE,
            params: json!({ "agent_id": **fonso, "package": **package }).to_string(),
            time: PATIENCE,
        };
        let reads = plugins.iter().map(read).collect();
        let sharing = Self {
            fonso: fonso.clone(),
            plugins: (plugins.iter())
                .map(|(_, package)| (package.clone(), None))
                .collect(),
            waits: plugins.into_iter().collect(),
            has_changed,
            question: None,
        };
        (sharing, reads)
    }

    /// Whether this was the answer to one of its questions.
    pub fn heard(&mut self, id: AskId, came: &Came<'_>) -> bool {
        let Some(package) = self.waits.remove(&id) else {
            return false;
        };
        let its = self.plugins.iter_mut().find(|(its, _)| *its == package);
        if let Some((_, prepared)) = its {
            *prepared = Some(Prepared::of(came));
        }
        true
    }

    pub fn has_everything(&self) -> bool {
        self.waits.is_empty() && self.question.is_none()
    }

    /// Reads what was prepared, and makes the sheet if there's something to sign.
    pub fn turns(&mut self, id: u64, names: Option<&SheetNames>) -> Vec<(Arc<str>, Turned)> {
        let replies: Vec<(&str, &RawValue)> = (self.plugins.iter())
            .filter_map(|(package, prepared)| match prepared {
                Some(Prepared::Reply(reply)) => Some((&**package, &**reply)),
                _ => None,
            })
            .collect();
        let place = names.map(|names| names.place.clone()).unwrap_or_default();
        let mut read = plugin_access(&replies, &self.fonso, &place).into_iter();
        // Whoever has signed for all computers hasn't agreed to something that counts on this one alone, so it stays off then.
        let only_here = || match self.has_changed {
            true => Turned::Not(PluginNote::OnlyHereNow),
            false => Turned::OnlyHere,
        };
        let mut grants = Vec::new();
        let mut turned = Vec::new();
        for (package, prepared) in &self.plugins {
            let its = match prepared {
                Some(Prepared::OnlyHere) => only_here(),
                Some(Prepared::Not(note)) => Turned::Not(note.clone()),
                Some(Prepared::Reply(_)) => match (read.next(), names) {
                    (Some(Ok(PluginAccess::OnlyHere)), _) => only_here(),
                    (Some(Ok(PluginAccess::Shared(grant))), Some(_)) => {
                        grants.push((package.clone(), *grant));
                        Turned::OnTheSheet
                    }
                    _ => Turned::Not(PluginNote::CantConfirm),
                },
                None => Turned::Not(not_saved(None, None)),
            };
            turned.push((package.clone(), its));
        }
        if let Some(names) = names.filter(|_| !grants.is_empty()) {
            let sheet = Sheet {
                id: QuestionId(id),
                change: SignedChange::Confirm,
                computer: names.computer.clone(),
                holder: HolderKey::Fonso(FonsoId::from(&*self.fonso)),
                holder_name: names.fonso.clone(),
                needs_id: place.fonso(&self.fonso, names.fonso.as_deref()).needs_id,
                parts: grants
                    .iter()
                    .map(|(_, grant)| SheetPart::of(grant))
                    .collect(),
                belongs_together: false,
                waiting: None,
                left_out: Vec::new(),
                asks_again: false,
                counts_again: Vec::new(),
                not_known: Vec::new(),
                state: SheetState::Ready,
            };
            self.question = Some(Question {
                shown: SignSheet {
                    sheet,
                    has_changed: self.has_changed,
                },
                grants,
                signing: None,
            });
        }
        turned
    }

    pub fn sheet(&self) -> Option<&SignSheet> {
        self.question.as_ref().map(|question| &question.shown)
    }

    pub fn is_asked(&self, sheet: QuestionId) -> bool {
        self.sheet().is_some_and(|shown| shown.sheet.id == sheet)
    }

    /// The person has said yes to this sheet. Gives the bytes for Android, once.
    pub fn sign(
        &mut self,
        sheet: QuestionId,
        id: u64,
        key: &PublicKey,
        now: Now,
    ) -> Option<(SigningId, Vec<u8>)> {
        let question = self.question.as_mut()?;
        let shown = &mut question.shown.sheet;
        if shown.id != sheet || question.signing.is_some() {
            return None;
        }
        let grants: Vec<ChoiceGrant> = (question.grants.iter())
            .map(|(_, grant)| grant.clone())
            .collect();
        match sign_confirmations(&grants, key.fingerprint(), now) {
            Ok(records) => {
                let id = SigningId(id);
                let bytes = records.bytes().to_vec();
                shown.state = SheetState::Signing;
                question.signing = Some(Signing {
                    id,
                    key: key.clone(),
                    records,
                });
                Some((id, bytes))
            }
            Err(why) => {
                shown.state = SheetState::NotSigned(match why {
                    CantSign::Time(state) => NotSigned::Time(state),
                    _ => NotSigned::NotPossible,
                });
                None
            }
        }
    }

    /// Android's check has ended. The end of one that was taken back does nothing.
    pub fn signed(&mut self, id: SigningId, end: SignEnd<'_>) -> Option<SignedAccess> {
        let question = self.question.as_mut()?;
        let signing = question.signing.take_if(|signing| signing.id == id)?;
        let why = match end {
            SignEnd::Signature(signature) => {
                let is_signed = |package: &Arc<str>| {
                    question.grants.iter().any(|(signed, _)| signed == package)
                };
                let replies =
                    self.plugins
                        .iter()
                        .filter_map(|(package, prepared)| match prepared {
                            Some(Prepared::Reply(reply)) if is_signed(package) => Some(&**reply),
                            _ => None,
                        });
                let names = history_names_of_all(replies);
                match (signing.records).publish(signature, &signing.key, names.as_ref()) {
                    Ok(publish) => {
                        let packages = question.grants.iter().map(|(package, _)| package.clone());
                        return Some(SignedAccess {
                            publish,
                            packages: packages.collect(),
                        });
                    }
                    Err(_) => NotSigned::NotPossible,
                }
            }
            SignEnd::NotVerified => NotSigned::NotVerified,
            SignEnd::NotPossible => NotSigned::NotPossible,
        };
        question.shown.sheet.state = SheetState::NotSigned(why);
        None
    }

    /// Nobody looks at the check any more. The sheet stays, and the person can say yes once more.
    pub fn takes_the_check_back(&mut self) -> Option<SigningId> {
        let question = self.question.as_mut()?;
        let signing = question.signing.take()?;
        question.shown.sheet.state = SheetState::Ready;
        Some(signing.id)
    }
}
