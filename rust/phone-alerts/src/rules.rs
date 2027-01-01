//! What becomes of a message: something shows, something goes away, or nothing happens.
//!
//! [`decide`] has the rules in the order in which they count. Two thoughts are behind all of them. Everything outside the
//! seal can be written by a stranger, so it may choose between a few fixed texts and nothing else. And when in doubt,
//! something shows: a fixed text too many is a small harm, a question that never rings is a large one.

use phone_merge::{ApprovalKey, ComputerKey, Millis};
use phone_store::{AlertStore, Handled, NewTicket, OpenKey};
use serde_json::Value;

use crate::inside::{Kind, Thing, event, expiry, thing};
use crate::message::{Message, ServerNotice};
use crate::open::{Text, open, who_agrees};
use crate::target::{Target, Ticket};
use crate::words::{from_inside, from_outside, words_for};
use crate::{Action, Answer, Fixed, Group, NotOpened, Now, Show, Tells, Why};

/// The push service takes no confirmation that is good for longer. So one that couldn't be opened, and whose end nobody
/// knows, is over by then.
const LONGEST_CONFIRMATION: Millis = 5 * 60 * 1000;

/// Everything that a decision is made from.
pub(crate) struct Case<'a> {
    pub store: &'a AlertStore,
    pub message: &'a Message,
    pub key: Option<&'a OpenKey>,
    /// Whether a notification with the tag of this message is on the screen.
    pub is_there: bool,
    pub has_tag: &'a dyn Fn(&str) -> bool,
    /// The approval that the person has on the screen.
    pub in_front: Option<&'a ApprovalKey>,
    pub now: Now,
    pub language: phone_causes::Language,
}

pub(crate) fn decide(case: &Case<'_>) -> Answer {
    let mut tells = None;
    let mut answer = look(case, &mut tells);
    answer.tells = tells;
    if let Action::Show(show) = &mut answer.action {
        // A file that couldn't be opened a moment ago would cost the same time once more. See `ticket`.
        show.face = (show.fonso.as_ref())
            .filter(|_| case.store.is_open())
            .and_then(|fonso| case.store.face(fonso).ok()?);
    }
    answer
}

/// The fixed text for a message, when nothing is known but what stands outside, and the file can't be asked.
pub(crate) fn fixed(message: &Message) -> Show {
    let words = match message.server_notice {
        Some(notice) => of_the_service(notice),
        None => from_outside(message.kind.as_deref()),
    };
    fixed_show(message.tag(), words)
}

fn of_the_service(notice: ServerNotice) -> (Fixed, Group) {
    let text = match notice {
        ServerNotice::ComputerAdded => Fixed::ComputerAdded,
        ServerNotice::Other => Fixed::Security,
    };
    (text, Group::Approvals)
}

fn fixed_show(tag: &str, (text, group): (Fixed, Group)) -> Show {
    Show {
        tag: tag.into(),
        group,
        title: Fixed::App.into(),
        text: text.clone().into(),
        public_text: text.into(),
        fonso: None,
        face: None,
        ticket: None,
        target: None,
        timeout: None,
        quiet: false,
        not_opened: None,
    }
}

/// `tells` is for the core, whatever becomes of the message.
fn look(case: &Case<'_>, tells: &mut Option<Tells>) -> Answer {
    let Case {
        store,
        message,
        now,
        ..
    } = *case;

    // Another version of the message can mean anything.
    if message.version.as_deref() != Some("1") {
        return nothing(Why::OtherVersion);
    }

    // The push service itself has something about the account. It says only that. The page reads what it is.
    if let Some(notice) = message.server_notice {
        let (tell, target, kind) = match notice {
            ServerNotice::ComputerAdded => (Tells::Additions, Target::Additions, "additions"),
            ServerNotice::Other => (Tells::Account, Target::Account, "account"),
        };
        *tells = Some(tell);
        if case.is_there {
            return nothing(Why::IsThere(None));
        }
        let about = About {
            kind,
            computer: None,
            target,
        };
        return case.fixed(of_the_service(notice), &about, None);
    }

    // Only a paired computer's key opens it, and that key says which computer it was.
    let (text, senders) = match open(store, message.envelope(), case.key) {
        Ok(opened) => opened,
        Err(NotOpened::RemovedSender) => return nothing(Why::NotOpened(NotOpened::RemovedSender)),
        Err(why) => return case.refuse(None, why),
    };
    let kind = Kind::of(&text);
    let refuse = |why| case.refuse(kind, why);
    let computers = match who_agrees(&senders, &text) {
        Ok(computers) => computers,
        Err(why) => return refuse(why),
    };
    // From here on the inside decides. Somebody on the way could have changed what stands outside.
    let Some(kind) = kind else {
        return refuse(NotOpened::NoKind);
    };

    // A computer with newer software can send a kind that this version of the app doesn't know. It names its thing in a
    // way that nobody here can read, so it can't be compared with the message's id.
    if kind == Kind::Unknown {
        return case.unknown(&text, &computers);
    }

    // The text names one thing, and the message carries the id of the same one.
    let (thing, id) = match thing(kind, &text) {
        Ok(found) => found,
        Err(why) => return refuse(why),
    };
    if message.id.as_deref() != Some(&id) {
        return refuse(NotOpened::OtherId);
    }
    if kind == Kind::ReviewReply {
        *tells = Some(Tells::Review(id.clone()));
    }
    let event = match event(&text) {
        Ok(event) => event,
        Err(why) => return refuse(why),
    };
    let tag = case.approval_tag(
        &thing,
        &computers,
        &id,
        is_unscoped_approval(&thing, &text),
        kind,
    );

    // Google doesn't keep the order, and a message can come twice. A confirmation begins and ends by two clocks, so its
    // end can look older than its beginning. That's why its end counts whatever its time is.
    let is_confirmation = matches!(thing, Thing::Confirmation { .. });
    let is_withdrawal = kind == Kind::Withdrawal;
    if !is_withdrawal && let Thing::Room { room, post } = &thing {
        match store.room_read(room) {
            Ok(read) if read.is_some_and(|through| *post <= through) => {
                return nothing(Why::AlreadyRead);
            }
            Ok(_) => {}
            Err(error) => return refuse(NotOpened::File(error)),
        }
    }
    if !(is_confirmation && is_withdrawal) {
        match store.newest(&computers, &id) {
            Ok(newest) if newest.is_some_and(|newest| newest >= event) => {
                return nothing(Why::NotNewer);
            }
            Ok(_) => {}
            Err(error) => return refuse(NotOpened::File(error)),
        }
    }
    // The pairing can end, or the person can sign out, after the key was read above. What was known about the alerts of that computer has gone
    // with its keys then, so this one would look new: it would show once more, or show the words of a computer that the phone has just let go.
    match store.have_keys(&computers) {
        Ok(true) => {}
        Ok(false) => return look(case, tells),
        Err(error) => return refuse(NotOpened::File(error)),
    }
    let mut handled = Handled {
        computers: computers.clone(),
        item: id.clone(),
        event: (!(is_confirmation && is_withdrawal)).then_some(event),
        at: now.real,
        ..Handled::default()
    };

    if is_withdrawal {
        if is_confirmation {
            handled.confirmation_end = Some(now.steady);
        }
        // Its time counts, also when there's nothing to take away: the alert may still be on its way.
        let action = if !(case.has_tag)(&tag) {
            Action::Nothing(Why::NothingThere)
        } else if case.is_of_another(&tag, &thing, &computers) {
            Action::Nothing(Why::OfAnother)
        } else {
            handled.tag = Some(tag.clone());
            Action::Remove { tag }
        };
        return Answer {
            action,
            receipt: Some(handled).into(),
            tells: None,
        };
    }

    // The push service drops an expired confirmation. The phone's date may disagree with both of the sender's dates.
    let mut expires = None;
    let mut timeout = None;
    if is_confirmation {
        let Some(until) = expiry(&text) else {
            return refuse(NotOpened::NoTime);
        };
        let ended = match store.confirmation_ended(&computers[0], &id, now.steady) {
            Ok(ended) => ended,
            Err(error) => return refuse(NotOpened::File(error)),
        };
        if ended {
            return Answer {
                action: Action::Nothing(Why::Ended),
                receipt: Some(handled).into(),
                tells: None,
            };
        }
        expires = Some(until);
        timeout = Some(until.saturating_sub(event).clamp(1, LONGEST_CONFIRMATION));
    }

    // When two computers have the same key and the text doesn't say which it was, the bell has the things of both.
    let computer = match &computers[..] {
        [one] => Some(one),
        _ => None,
    };
    if let (Thing::Approval { card, .. }, Some(computer), Some(open)) =
        (&thing, computer, case.in_front)
        && open.computer == *computer
        && open.id.as_str() == card
    {
        // Its time counts as if it had been shown, so that the same message doesn't show when it comes once more.
        return Answer {
            action: Action::Nothing(Why::InFront),
            receipt: Some(handled).into(),
            tells: None,
        };
    }
    let about = About {
        kind: thing.name(),
        computer,
        target: computer.map_or(Target::Bell, |computer| {
            Target::of(&thing, &id, expires, computer, event)
        }),
    };
    let ticket = case.ticket(&tag, &about);
    handled.tag = Some(tag.clone());
    handled.ticket = ticket.map(|ticket| ticket.0);
    let (public_text, group) = from_inside(kind);
    let name = computer
        .filter(|_| kind == Kind::Notice && text.contains_key("words"))
        .and_then(|key| case.store.computer_name(key).ok().flatten());
    let on = computer.map(|key| (key.as_str(), name.as_deref().unwrap_or_default()));
    let words = words_for(kind, &text, case.language, on);
    Answer {
        action: Action::Show(Box::new(Show {
            tag,
            group,
            title: words.title,
            text: words.text,
            public_text: public_text.into(),
            fonso: words.fonso,
            face: None,
            ticket,
            target: Some(about.target),
            timeout,
            quiet: is_quiet(&text),
            not_opened: None,
        })),
        receipt: Some(handled).into(),
        tells: None,
    }
}

/// What a new ticket is about.
struct About<'a> {
    kind: &'a str,
    computer: Option<&'a ComputerKey>,
    target: Target,
}

/// The kind of a ticket for a fixed text. It belongs to nobody, so whoever really has the thing may take it away.
const NOT_OPENED: &str = "not opened";

impl Case<'_> {
    /// What becomes of a message that can't be used. `kind` is there when the text could be read.
    fn refuse(&self, kind: Option<Kind>, why: NotOpened) -> Answer {
        let is_withdrawal = match kind {
            None | Some(Kind::Unknown) => self.message.is_silent(),
            Some(kind) => kind == Kind::Withdrawal,
        };
        if is_withdrawal {
            return nothing(Why::NotOpened(why));
        }
        // What is there may be the real text of the same thing. A broken message mustn't hide it.
        if self.is_there {
            return nothing(Why::IsThere(Some(why)));
        }
        let words = match kind {
            // Nobody sends an alert as a withdrawal, so the outside is wrong here.
            Some(kind) if self.message.is_silent() => from_inside(kind),
            _ => from_outside(self.message.kind.as_deref()),
        };
        let about = About {
            kind: NOT_OPENED,
            computer: None,
            target: Target::Bell,
        };
        self.fixed(words, &about, Some(why))
    }

    /// Shows a text that is always the same.
    fn fixed(
        &self,
        (text, group): (Fixed, Group),
        about: &About<'_>,
        not_opened: Option<NotOpened>,
    ) -> Answer {
        let tag = self.message.tag();
        let ticket = self.ticket(tag, about);
        let handled = ticket.map(|ticket| Handled {
            tag: Some(tag.into()),
            ticket: Some(ticket.0),
            at: self.now.real,
            ..Handled::default()
        });
        Answer {
            action: Action::Show(Box::new(Show {
                ticket,
                target: Some(about.target.clone()),
                timeout: (text == Fixed::Confirmation).then_some(LONGEST_CONFIRMATION),
                not_opened,
                ..fixed_show(tag, (text, group))
            })),
            receipt: handled.into(),
            tells: None,
        }
    }

    /// Something that a later version of the app will know.
    fn unknown(&self, text: &Text, computers: &[ComputerKey]) -> Answer {
        let kind = Kind::Unknown;
        if self.message.is_silent() {
            return nothing(Why::UnknownKind);
        }
        let event = match event(text) {
            Ok(event) => event,
            Err(why) => return self.refuse(Some(kind), why),
        };
        // The id stands outside the seal. So its time gets a name of its own, or it could silence a question with the same
        // id. No id has a control character.
        let item = format!("\u{1}{}", self.message.tag());
        match self.store.newest(computers, &item) {
            Ok(newest) if newest.is_some_and(|newest| newest >= event) => {
                return nothing(Why::NotNewer);
            }
            Ok(_) => {}
            Err(error) => return self.refuse(Some(kind), NotOpened::File(error)),
        }
        // As for the kinds that are known: the pairing can have ended since the key was read.
        match self.store.have_keys(computers) {
            Ok(true) => {}
            Ok(false) => return self.refuse(Some(kind), NotOpened::UnknownSender),
            Err(error) => return self.refuse(Some(kind), NotOpened::File(error)),
        }
        // For the same reason it never takes the place of something that is there.
        if self.is_there {
            return nothing(Why::UnknownKind);
        }
        let (public_text, _) = from_inside(kind);
        let words = words_for(kind, text, self.language, None);
        let (_, group) = from_outside(self.message.kind.as_deref());
        let tag = self.message.tag().to_owned();
        Answer {
            receipt: Some(Handled {
                computers: computers.into(),
                item,
                event: Some(event),
                tag: Some(tag.clone()),
                at: self.now.real,
                ..Handled::default()
            })
            .into(),
            tells: None,
            action: Action::Show(Box::new(Show {
                tag,
                group,
                title: words.title,
                text: words.text,
                public_text: public_text.into(),
                fonso: None,
                face: None,
                ticket: None,
                target: None,
                timeout: None,
                quiet: is_quiet(text),
                not_opened: None,
            })),
        }
    }

    fn approval_tag(
        &self,
        thing: &Thing,
        computers: &[ComputerKey],
        id: &str,
        unscoped: bool,
        kind: Kind,
    ) -> String {
        if unscoped && let [computer] = computers {
            let key = computer.as_str();
            let other = format!("\u{3}{}:{key}:{id}", key.len());
            if (self.has_tag)(&other)
                || (kind != Kind::Withdrawal
                    && self.is_there
                    && self.is_of_another(id, thing, computers))
            {
                return other;
            }
        }
        id.into()
    }

    /// Whether the notification that is there belongs to something else with the same id: another kind of thing, or the
    /// thing of another computer. Two computers can have the same number for two approvals.
    fn is_of_another(&self, tag: &str, thing: &Thing, computers: &[ComputerKey]) -> bool {
        // When nobody knows, the computer that names exactly this id is believed.
        let Ok(Some(shown)) = self.store.shown(tag) else {
            return false;
        };
        if shown.kind == NOT_OPENED {
            return false;
        }
        let is_elsewhere = shown.computer.is_some_and(|it| !computers.contains(&it));
        shown.kind != thing.name() || (is_elsewhere && !thing.moves())
    }

    /// Keeps the target of a tap. When that isn't possible, the notification shows without one, and a tap opens the app.
    fn ticket(&self, tag: &str, about: &About<'_>) -> Option<Ticket> {
        // A file that couldn't be opened a moment ago would cost the same time once more, and Android gives only a few
        // seconds. The notice of the service is the only one that comes here without having tried.
        if !self.store.is_open() && self.message.server_notice.is_none() {
            return None;
        }
        let new = NewTicket {
            tag,
            computer: about.computer,
            kind: about.kind,
            target: &about.target.to_text(),
            at: self.now.real,
            arrived: self.now.steady,
        };
        self.store.new_ticket(&new).ok().map(Ticket)
    }
}

fn is_unscoped_approval(thing: &Thing, text: &Text) -> bool {
    matches!(thing, Thing::Approval { .. }) && !text.contains_key("notificationId")
}

/// Its computer says that the phone has just rung for the same thing. Anything but a plain "yes" means that it rings.
fn is_quiet(text: &Text) -> bool {
    text.get("quiet") == Some(&Value::Bool(true))
}

fn nothing(why: Why) -> Answer {
    Answer {
        action: Action::Nothing(why),
        receipt: None.into(),
        tells: None,
    }
}
