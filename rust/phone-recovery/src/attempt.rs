//! One request: what it asks, how far its file is, and what of it stands in the store.

use cortexkit_recovery_file::Answer;
use phone_approval::phone_signed::{Clock, PublicKey};
use phone_approval::{Millis, Now};

use crate::card::Asked;
use crate::events::{KeepId, SaveId, SendId, SignId, SigningHere, Signs};
use crate::file::LockedFile;
use crate::kept::{Content, Found, Kept, KeptFile};
use crate::limits::{AFTERWARDS, LASTS, UNSAVED};
use crate::page::{End, Facts, Line, Make, NoMake, Stage};
use crate::passkey::PasskeyId;
use crate::secrets::LockingValue;
use crate::wire::{self, Refusal};

pub(crate) struct Attempt {
    /// It's never used twice.
    pub number: u64,
    pub computer: String,
    /// The card's id.
    pub card: String,
    /// `None`: it can't be read, and only be declined.
    pub asked: Option<Asked>,
    /// When it first came here, on the steady clock.
    pub came: Millis,
    /// The time at the computer less the steady clock, as the phone's own time of day says it. It's read once, so that a jump
    /// of that clock moves nothing.
    guessed: Millis,
    /// The card is open, as far as its computer has said.
    pub is_pending: bool,
    /// Another device has answered the card.
    pub is_answered_elsewhere: bool,
    pub at: At,
    pub line: Option<Line>,
    pub end_reasons: Option<phone_causes::Reasons>,
    /// Every question for a new passkey so far. One can end long after it was closed.
    pub asked_for_new: Vec<PasskeyId>,
    /// The last passkey couldn't lock a file. Without another one, the page says so again.
    pub cannot_lock: bool,
    /// One of them has made a passkey, or may have.
    pub may_have_made: bool,
    pub no: Decline,
    /// It has ended while a sending may have arrived.
    pub was_in_doubt: bool,
    /// The writing that is under way, and until when its end is waited for.
    pub keeps: Option<(KeepId, Millis)>,
    /// What stands in the store may be older than what is true here, so it's written again at this moment.
    pub keeps_again: Option<Millis>,
    /// There may be a line in the store.
    pub is_in_store: bool,
}

/// How far it is. **From [`At::Out`] on there's a signature, and no way leads back.**
pub(crate) enum At {
    Asked,
    Passkey(PasskeyId, Step),
    CannotLock,
    Approval(Box<Approving>),
    Out(Box<Out>),
    File(Box<Unsaved>),
    Saved(String),
    Over(End),
}

/// Which question about a passkey is open.
pub(crate) enum Step {
    Look,
    New,
    /// The one that was just made is asked for its value.
    Once(Vec<u8>),
}

/// Android checks the person.
pub(crate) struct Approving {
    pub id: SignId,
    pub bytes: Vec<u8>,
    pub answer: Answer,
    pub value: LockingValue,
    /// With what the person began. With another one, what was made doesn't fit any more.
    pub key: PublicKey,
    pub until: Millis,
}

/// A signed request. **It never becomes another one:** all that is ever sent for it are the same bytes.
pub(crate) struct Out {
    pub params: String,
    /// The passkey that was used.
    pub credential: Vec<u8>,
    /// What it gave. `None` after a restart: then the passkey is asked once more when the file is there.
    pub value: Option<LockingValue>,
    /// Came back and isn't opened yet, for want of the value.
    pub file: Option<(LockedFile, String)>,
    /// Until when that file is kept.
    pub file_until: Millis,
    pub is_stored: bool,
    pub sent: Vec<SendId>,
    /// The one that is out, and until when its end is waited for.
    pub out: Option<(SendId, Millis)>,
    /// When it goes again. `None`: when the person says so, or with the next session.
    pub next: Option<Millis>,
    pub tries: usize,
    /// One of the sendings may have arrived, and nobody knows what became of it. No later refusal can unsay that.
    pub doubt: bool,
    /// The phone has registered because of this one, or is about to until this moment.
    pub registered: bool,
    pub registers: Option<Millis>,
    pub said: Option<Refusal>,
    pub said_reasons: Option<phone_causes::Reasons>,
    /// The person waits at the page for the file, so the passkey may be asked for.
    pub is_wanted: bool,
    pub opening: Option<PasskeyId>,
}

/// A file that this phone has opened.
pub(crate) struct Unsaved {
    pub file: LockedFile,
    pub name: String,
    pub credential: Vec<u8>,
    pub saving: Option<SaveId>,
    pub was_closed: bool,
    pub until: Millis,
}

/// How far a no is.
#[derive(Default)]
pub(crate) struct Decline {
    pub sent: Vec<SendId>,
    pub out: Option<(SendId, Millis)>,
    /// One may have arrived.
    pub doubt: bool,
}

impl Attempt {
    pub fn new(number: u64, computer: &str, card: &str, asked: Option<Asked>, now: Now) -> Self {
        // The statement was made before it came here. So an earlier time than its own is wrong for certain.
        let issued = asked.as_ref().map_or(now.real, |asked| asked.issued);
        Self {
            number,
            computer: computer.to_owned(),
            card: card.to_owned(),
            asked,
            came: now.steady,
            guessed: now.real.max(issued).saturating_sub(now.steady),
            is_pending: true,
            is_answered_elsewhere: false,
            at: At::Asked,
            line: None,
            end_reasons: None,
            asked_for_new: Vec::new(),
            cannot_lock: false,
            may_have_made: false,
            no: Decline::default(),
            was_in_doubt: false,
            keeps: None,
            keeps_again: None,
            is_in_store: false,
        }
    }

    /// Takes a line over from before the start.
    pub fn restored(number: u64, found: &Found, now: Now, lasting: Millis) -> Self {
        let mut its = Self::new(number, &found.computer, "", None, now);
        its.is_in_store = true;
        // Whoever reads the card again finds it by its request, and learns whether it's still open.
        its.is_pending = false;
        its.at = At::Over(End::WasApproved);
        let mut asked = Asked {
            request: found.request.clone(),
            key: String::new(),
            issued: now.real.saturating_sub(LASTS),
            expires: now.real,
            statement: None,
        };
        let Some(content) = found.content.as_deref().and_then(Content::read) else {
            its.asked = Some(asked);
            return its;
        };
        // The clock may have been set back meanwhile. Then what was written says better how late it is.
        its.guessed = now.real.max(content.written).saturating_sub(now.steady);
        its.card.clone_from(&content.card);
        asked.key.clone_from(&content.key);
        asked.issued = content.expires.saturating_sub(LASTS);
        asked.expires = content.expires;
        its.asked = Some(asked);
        let age = lasting.saturating_sub(content.aged).max(0);
        let file_until = (now.steady.saturating_add(UNSAVED)).saturating_sub(age);
        let kept_file = content.file.as_ref();
        let file = kept_file.and_then(|kept| kept.file().map(|(file, id)| (kept, file, id)));
        let request = (content.params).and_then(|params| {
            let credential = wire::credential_in(&params)?;
            Some((params, credential))
        });
        if let Some((kept, file, credential)) = file {
            let name = kept.name.clone();
            its.at = match kept.was_opened {
                true => At::File(Box::new(Unsaved {
                    file,
                    name,
                    credential,
                    saving: None,
                    was_closed: false,
                    until: file_until,
                })),
                false => {
                    let mut out = Out::new(String::new(), credential, now.steady);
                    out.file = Some((file, name));
                    out.file_until = file_until;
                    out.next = None;
                    out.is_stored = true;
                    At::Out(Box::new(out))
                }
            };
        } else if let Some((params, credential)) = request {
            let mut out = Out::new(params, credential, now.steady);
            out.is_stored = true;
            // Whether it had left before the app ended is anybody's guess.
            out.doubt = true;
            its.at = At::Out(Box::new(out));
        }
        its
    }

    /// The line for the store, as it is now.
    pub fn to_keep(&self, signs: Option<&Signs>, now: Millis, lasting: Millis) -> Option<Kept> {
        let asked = self.asked.as_ref()?;
        let (params, file) = match &self.at {
            At::Out(out) => match &out.file {
                Some((file, name)) => {
                    let kept = KeptFile::new(file, name, &out.credential, false);
                    (None, Some(kept))
                }
                None => (Some(out.params.clone()), None),
            },
            At::File(its) => {
                let kept = KeptFile::new(&its.file, &its.name, &its.credential, true);
                (None, Some(kept))
            }
            _ => (None, None),
        };
        let content = Content {
            card: self.card.clone(),
            key: asked.key.clone(),
            expires: asked.expires,
            written: self.time_there(signs, now),
            aged: lasting,
            params,
            file,
        };
        Some(Kept {
            computer: self.computer.clone(),
            request: asked.request.clone(),
            content: content.write(),
        })
    }

    pub fn facts(&self) -> Option<Facts> {
        let asked = self.asked.as_ref().filter(|asked| asked.key.len() == 32)?;
        Some(Facts {
            key: asked.key.clone(),
            asked_at_ms: asked.issued,
        })
    }

    pub fn stage(&self) -> Stage {
        if self.no.out.is_some() {
            return Stage::Declining;
        }
        match &self.at {
            At::Asked => Stage::Asked,
            At::Passkey(..) => Stage::Passkey,
            At::CannotLock => Stage::CannotLock,
            At::Approval(_) => Stage::Approval,
            At::Out(out) if out.goes_on() || self.is_first_kept(out) => Stage::Sealing,
            At::Out(out) if out.file.is_some() => Stage::NeedsPasskey,
            At::Out(_) => Stage::Again,
            At::File(file) => match file.saving {
                Some(_) => Stage::Saving {
                    name: file.name.clone(),
                },
                None => Stage::Unsaved {
                    name: file.name.clone(),
                    was_closed: file.was_closed,
                },
            },
            At::Saved(name) => Stage::Saved { name: name.clone() },
            At::Over(end) => Stage::Over(end.clone()),
        }
    }

    fn is_first_kept(&self, out: &Out) -> bool {
        !out.is_stored && self.keeps.is_some()
    }

    /// A passkey was made for nothing, or may have been, as far as anybody knows.
    pub fn passkey_is_left(&self) -> bool {
        let has_no_file = match &self.at {
            At::Asked | At::CannotLock => true,
            At::Over(end) => *end != End::Left,
            _ => false,
        };
        self.may_have_made && has_no_file && !self.may_exist()
    }

    // The time

    /// The time at the computer less the steady clock, and whose word that is.
    fn clock(&self, signs: Option<&Signs>) -> (Millis, Clock) {
        match signs.and_then(|signs| signs.clock) {
            Some(clock) => (clock, Clock::Computer),
            None => (self.guessed, Clock::Phone),
        }
    }

    /// The time at the computer.
    pub fn time_there(&self, signs: Option<&Signs>, now: Millis) -> Millis {
        now.saturating_add(self.clock(signs).0)
    }

    /// When the request runs out, on the steady clock. It's never longer than it lasts, whatever a clock says.
    pub fn ends_at(&self, signs: Option<&Signs>) -> Millis {
        let longest = self.came.saturating_add(LASTS);
        let ends = self.asked.as_ref().map(|asked| {
            let (clock, _) = self.clock(signs);
            asked.expires.saturating_sub(clock)
        });
        ends.map_or(longest, |ends| ends.min(longest))
    }

    /// The same bytes don't go again after this moment.
    pub fn stops_at(&self, signs: Option<&Signs>) -> Millis {
        self.ends_at(signs).saturating_add(AFTERWARDS)
    }

    /// Nobody has to remember it after this moment: its request can't be answered any more, by no clock. It's counted on the
    /// steady clock alone, because a wrong time of day would otherwise forget that it's signed.
    pub fn is_forgotten_at(&self) -> Millis {
        self.came.saturating_add(LASTS + AFTERWARDS)
    }

    // What can be done

    /// Where it is when Android's page for a passkey has closed without one.
    pub fn without_a_passkey(&self) -> At {
        match self.cannot_lock {
            true => At::CannotLock,
            false => At::Asked,
        }
    }

    /// One of Android's pages is open for it.
    pub fn is_with_android(&self) -> bool {
        match &self.at {
            At::Passkey(..) | At::Approval(_) => true,
            At::Out(out) => out.opening.is_some(),
            At::File(file) => file.saving.is_some(),
            _ => false,
        }
    }

    /// The person has approved it. There's no second time.
    pub fn is_signed(&self) -> bool {
        self.is_in_store || matches!(self.at, At::Out(_) | At::File(_) | At::Saved(_))
    }

    /// Whether this statement is the one that is known already. One from before the app's start is only known by a few facts,
    /// and takes the rest over.
    pub fn is_asked_by(&mut self, new: &Asked) -> bool {
        let Some(old) = &mut self.asked else {
            return false;
        };
        let is_it = match (&old.statement, &new.statement) {
            (Some(old), Some(new)) => old.bytes == new.bytes,
            (None, _) => {
                let is_right = old.key == new.key && old.expires == new.expires;
                old.request == new.request && (old.key.is_empty() || is_right)
            }
            (Some(_), None) => false,
        };
        if is_it && old.statement.is_none() {
            *old = new.clone();
        }
        is_it
    }

    /// A file or a request would be lost with the page.
    pub fn has_something_to_lose(&self) -> bool {
        matches!(self.at, At::Out(_) | At::File(_))
    }

    /// Why a file can't be made here and now. What nobody can change stands first.
    pub fn no_make(
        &self,
        signs: Option<&Signs>,
        has_passkeys: bool,
        now: Millis,
    ) -> Option<NoMake> {
        if (self.asked.as_ref()).is_none_or(|asked| asked.statement.is_none()) {
            Some(NoMake::CannotBeRead)
        } else if now >= self.ends_at(signs) {
            Some(NoMake::Over(self.clock(signs).1))
        } else if self.no.doubt || self.no.out.is_some() {
            Some(NoMake::MayBeDeclined)
        } else if !has_passkeys {
            Some(NoMake::NoPasskeys)
        } else {
            match signs.map(|signs| &signs.here) {
                Some(SigningHere::Ready { .. }) => None,
                Some(SigningHere::Not(why)) => Some(NoMake::NotHere(why.clone())),
                None => Some(NoMake::NotHere(phone_approval::NotHere::Preparing)),
            }
        }
    }

    pub fn make(&self, signs: Option<&Signs>, has_passkeys: bool, now: Millis) -> Make {
        if !matches!(self.at, At::Asked | At::CannotLock) {
            return Make::Past;
        }
        (self.no_make(signs, has_passkeys, now)).map_or(Make::Works, Make::Not)
    }

    /// Whether a no can be said. Never after a request that may have arrived.
    pub fn declines(&self, signs: Option<&Signs>, now: Millis) -> bool {
        // Only the computer's clock can say for certain that it's too late.
        let is_too_late = now >= self.ends_at(signs) && self.clock(signs).1 == Clock::Computer;
        let is_its_turn = match &self.at {
            At::Asked | At::CannotLock => true,
            At::Over(End::Refused(_)) => !self.may_exist(),
            _ => false,
        };
        self.is_pending && is_its_turn && !is_too_late && self.no.out.is_none()
    }

    /// The vault may have made a file that isn't here.
    pub fn may_exist(&self) -> bool {
        match &self.at {
            At::Out(out) => out.doubt && out.file.is_none(),
            At::Over(end) => self.was_in_doubt || matches!(end, End::WasApproved | End::WrongFile),
            _ => false,
        }
    }
}

impl Out {
    pub fn new(params: String, credential: Vec<u8>, now: Millis) -> Self {
        Self {
            params,
            credential,
            value: None,
            file: None,
            file_until: now,
            is_stored: false,
            sent: Vec::new(),
            out: None,
            next: Some(now),
            tries: 0,
            doubt: false,
            registered: false,
            registers: None,
            said: None,
            said_reasons: None,
            is_wanted: false,
            opening: None,
        }
    }

    /// Something happens without the person.
    fn goes_on(&self) -> bool {
        self.is_stored && (self.out.is_some() || self.next.is_some())
            || self.registers.is_some()
            || self.opening.is_some()
    }

    /// Surely nothing of it has reached the vault, and nothing is on its way.
    pub fn has_never_left(&self) -> bool {
        !self.doubt && self.out.is_none() && self.said.is_none()
    }
}
