//! The one alert that this app makes itself: a message to a Fonso has stopped for good while nobody looked.

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_store::{ALERTS_KEPT, AlertStore, Error, Handled, NewTicket};

use crate::clean::{NAME, line, words};
use crate::target::{Target, Ticket};
use crate::{Action, Answer, Fixed, Group, Now, Receipt, Show};

/// The messages to one Fonso that have stopped for good.
#[derive(Clone, Copy)]
pub struct Unsent<'a> {
    /// The Fonso.
    pub fonso: &'a FonsoId,
    /// Its name.
    pub name: &'a str,
    /// The id of each message, and since when it has stopped, by the time of day. One that was sent again and has stopped again is
    /// news.
    pub messages: &'a [(String, Millis)],
}

/// No computer has this key, so forgetting one never touches what is remembered here.
fn this_phone() -> ComputerKey {
    ComputerKey::from("")
}

fn handled((message, stopped): &(String, Millis), now: Now) -> Handled {
    Handled {
        computers: vec![this_phone()],
        item: message.clone(),
        event: Some(*stopped),
        at: now.real,
        ..Handled::default()
    }
}

pub(crate) fn were_seen(
    store: &AlertStore,
    messages: &[(String, Millis)],
    now: Now,
) -> Result<(), Error> {
    for message in news(store, messages, now)? {
        store.remember(&handled(&message, now))?;
    }
    Ok(())
}

/// Those that nobody was told of. What has stopped longer ago than the file remembers would come again and again, so it's no news.
fn news(
    store: &AlertStore,
    messages: &[(String, Millis)],
    now: Now,
) -> Result<Vec<(String, Millis)>, Error> {
    let mut news = Vec::new();
    for (message, stopped) in messages {
        if now.real.saturating_sub(*stopped) < ALERTS_KEPT
            && (store.newest(&[this_phone()], message)?).is_none_or(|known| known < *stopped)
        {
            news.push((message.clone(), *stopped));
        }
    }
    Ok(news)
}

pub(crate) fn unsent(
    store: &AlertStore,
    unsent: &Unsent<'_>,
    now: Now,
) -> Result<Option<Answer>, Error> {
    let Unsent {
        fonso,
        name,
        messages,
    } = *unsent;
    let news = news(store, messages, now)?;
    let Some((first, rest)) = news.split_first() else {
        return Ok(None);
    };
    // No id of a message that comes through Google has a control character. So nobody can take this one's place.
    let tag = format!("\u{1}unsent {fonso}");
    let target = Target::Chat {
        fonso: fonso.clone(),
    };
    let new = NewTicket {
        tag: &tag,
        computer: None,
        kind: "unsent",
        target: &target.to_text(),
        at: now.real,
        arrived: now.steady,
    };
    // Without a ticket, a tap opens the app where it was.
    let ticket = store.new_ticket(&new).ok().map(Ticket);
    let first = Handled {
        tag: Some(tag.clone()),
        ticket: ticket.map(|ticket| ticket.0),
        ..handled(first, now)
    };
    let name = line(&words(name), NAME);
    Ok(Some(Answer {
        action: Action::Show(Box::new(Show {
            tag,
            group: Group::Notices,
            title: Fixed::App.into(),
            text: Fixed::UnsentTo { name }.into(),
            public_text: Fixed::Notice.into(),
            fonso: Some(fonso.clone()),
            face: store.face(fonso).unwrap_or(None),
            ticket,
            target: Some(target),
            timeout: None,
            quiet: true,
            not_opened: None,
        })),
        receipt: Receipt {
            handled: Some(first),
            more: rest.iter().map(|message| handled(message, now)).collect(),
        },
        tells: None,
    }))
}
