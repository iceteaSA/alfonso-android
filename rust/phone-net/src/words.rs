//! What a [`Line`] of the driver is in the record that the person can read and share, in words that say what has happened without the
//! code.
//!
//! Most of what comes as a text in a [`Line`] is a sentence of this crate or the name of a state. The sentences are listed in
//! [`SENTENCES`], the names pass as a [code](Words::code), and everything else is left out: the words of the library may hold an address,
//! and a computer writes its codes itself.

use cortexkit_fed_client::LinkCheck;
use cortexkit_fed_client::control::ControlStatus;
use phone_core::AccountEnd;
use phone_core::phone_record::{Computer, Line as Words, Recorder};
use phone_join::{ConfirmResult, Looked, PairingResult};
use tracing::Level;

use crate::record::{
    AccountLine, ComputerNumber, DevicesLine, JoiningLine, Lacks, Line, LinkLine, ProxyLine,
    Receipt,
};

/// The reasons that this crate itself has a sentence for, see [`not_joined`](crate::meanings::not_joined) and the answers to cards.
const SENTENCES: [&str; 17] = [
    "no connection",
    "approved already",
    "a key is gone",
    "another account or device",
    "without sense",
    "the phone's own keys",
    "a task has ended",
    "the store",
    "no code",
    "no runtime",
    "the store can't be read",
    "confirmed",
    "it waits",
    "it doesn't wait any more",
    "nothing changed, it waits",
    "nothing changed, it doesn't wait any more",
    "account_key_mismatch",
];

/// The beginnings of the longer ones. What stands behind them is a word of the library.
const BEGINNINGS: [&str; 3] = [
    "nothing changed, nobody knows how it stands",
    "nobody knows how it stands",
    "not confirmed",
];

/// Writes a line of the driver into the record. The numbers of computers in it are those that [`Parts::numbered`](crate::Parts::numbered)
/// has said to the same recorder.
pub fn record(line: &Line, recorder: &Recorder) {
    recorder.write(words(line, |number| recorder.of_driver(number)));
}

/// The words, with the computers that `who` knows by their numbers.
fn words(line: &Line, who: impl Fn(ComputerNumber) -> Option<Computer>) -> Words {
    let about = |number: ComputerNumber, words: Words| match who(number) {
        Some(computer) => words.about(computer),
        None => words.and("(a computer without a number)"),
    };
    match line {
        Line::Begun => Words::new("the connections to the computers begin"),
        Line::Ended => Words::new("all connections have ended"),
        // The words of a panic can quote somebody.
        Line::Died(why) => reason(
            Words::new("the connections can't go on, and the app begins anew:"),
            why,
        ),
        Line::Proxy(proxy) => Words::new(match proxy {
            ProxyLine::None => "the network has no proxy",
            ProxyLine::There => {
                "the network has a proxy, and everything to the internet goes over it"
            }
            ProxyLine::CannotBeUsed => "the network names a proxy that can't be one",
        }),
        Line::NoVersion(what) => Words::new(
            "the computers aren't told the version of this app, because it's in no form for them:",
        )
        .and(what),
        Line::Account(line) => account(line),
        Line::Joining(line) => joining(line),
        Line::Devices(line) => devices(line),
        Line::Route(what, status) => {
            let words = match *what {
                "off" => "the account's service was told that alerts can't be sent here",
                _ => "the account's service was told where alerts can be sent",
            };
            answered(Words::new(words), *status)
        }
        Line::Catalog(status) => answered(Words::new("the public catalog was asked"), *status),
        Line::Posted(status) => answered(
            Words::new("something was sent for a call with Google's voices"),
            *status,
        ),
        Line::Link(number, line) => about(*number, link(line)),
        Line::WatchOpened(number, operation) => about(
            *number,
            Words::new("it says from now on by itself what is new:").and(operation),
        ),
        Line::WatchEnded {
            computer,
            operation,
            end,
            lasted,
        } => about(
            *computer,
            reason(
                Words::new("it says no longer by itself what is new:").and(operation),
                end,
            )
            .after(*lasted),
        ),
        Line::Called {
            computer,
            operation,
            end,
            took,
        } => about(
            *computer,
            reason(Words::new("it was asked").and(operation).then(":"), end).after(*took),
        ),
        Line::Library {
            level,
            place,
            values,
        } => {
            let words = Words::new(match *level {
                Level::ERROR => "the library for connections reports a failure",
                Level::WARN => "the library for connections warns",
                _ => "the library for connections says something",
            });
            let (file, line) = place.rsplit_once(':').unwrap_or((place, ""));
            let mut words = words.and("at").place(file, line.parse().unwrap_or(0));
            for (name, value) in values {
                words = words.then(",").and(name).code(value);
            }
            words
        }
    }
}

/// The end of a request over HTTP.
fn answered(words: Words, status: Option<u16>) -> Words {
    match status {
        Some(status) => words.then(". It has answered with").number(status),
        None => words.then(". There was no answer"),
    }
}

/// Adds a reason, whoever has written it.
fn reason(words: Words, why: &str) -> Words {
    if let Some(known) = SENTENCES.iter().find(|known| **known == why) {
        return words.and(known);
    }
    if let Some(known) = BEGINNINGS.iter().find(|known| why.starts_with(**known)) {
        return words.and(known);
    }
    // The account service's answer: its HTTP code, and then its own code.
    if let Some((status, code)) = why.split_once(' ')
        && status.len() == 3
        && let Ok(status) = status.parse::<u16>()
    {
        return reason(words.number(status), code);
    }
    words.code(why)
}

fn checked(found: LinkCheck) -> Words {
    Words::new(match found {
        LinkCheck::Kept => "the connection was checked and works",
        LinkCheck::Dialing => {
            "the connection was checked and doesn't work. A new one is being made"
        }
        LinkCheck::Ended => "the connection was checked and has ended for good",
    })
}

fn account(line: &AccountLine) -> Words {
    match line {
        AccountLine::Opened => Words::new("the account's service: a connection is made"),
        AccountLine::Closed => {
            Words::new("the account's service: the connection is closed, nobody needs it")
        }
        AccountLine::Is(status) => Words::new(match status {
            ControlStatus::NotEnrolled => {
                "the account's service: the phone doesn't belong to an account"
            }
            ControlStatus::WaitingForApproval => {
                "the account's service: the phone waits to be let in"
            }
            ControlStatus::Connected => "the account's service: connected",
            ControlStatus::Unreachable => "the account's service: it can't be reached",
            ControlStatus::ProxyFault(_) => {
                "the account's service: the network's proxy gives no connection to it"
            }
            ControlStatus::ProxyNotProvided => {
                "the account's service: it waits until the phone has a network and says whether that has a proxy"
            }
            ControlStatus::Refused => "the account's service: it refuses the connection",
            ControlStatus::AccountKeyMismatch => {
                "the account's service: it signs with another key than before"
            }
            _ => "the account's service: a state that this version doesn't know",
        }),
        AccountLine::Checked(found) => Words::new("the account's service:").and(match found {
            LinkCheck::Kept => "the connection was checked and works",
            LinkCheck::Dialing => "the connection was checked and is made anew",
            _ => "the connection was checked and has ended",
        }),
        AccountLine::StillIn(is_sure) => Words::new("the account's service:").and(match is_sure {
            true => "it still has this phone, whatever a computer says",
            false => "it was asked whether it still has this phone, and didn't say",
        }),
        AccountLine::List => Words::new("the account's service: a new list of devices"),
        AccountLine::Refused(why) => {
            Words::new("the account's service: it refuses to renew the sign-in:").code(why)
        }
        AccountLine::Over(end) => Words::new(match end {
            AccountEnd::DeviceRemoved => "the phone was removed from the account",
            AccountEnd::AccountDeleted => "the account is being deleted",
            AccountEnd::OtherKey => {
                "the account's service signs with another key than before, so nothing it says counts"
            }
        }),
        AccountLine::GivenUp => Words::new("the account's service: no more attempts in this run"),
        AccountLine::Notice(kind, receipt) => Words::new("the account's service: a notice about")
            .and(match *kind {
                "approval" => "a new device,",
                "removal" => "a removal,",
                _ => "something else,",
            })
            .and(match receipt {
                Receipt::Given => "taken in",
                Receipt::NoWord => "not taken in: nothing was decided in time",
                Receipt::Unreadable => "not taken in: this version can't read it",
                Receipt::NotKept => "not taken in: the phone couldn't write it down",
            }),
    }
}

fn devices(line: &DevicesLine) -> Words {
    match line {
        DevicesLine::Listed { cards, unreadable } => {
            let words = Words::new("requests of new devices that wait:").number(*cards);
            match unreadable {
                0 => words,
                count => words.then(", and that can't be read:").number(*count),
            }
        }
        DevicesLine::Done(what) => Words::new("new devices:").and(what).and("is done"),
        DevicesLine::Answered(what) => {
            reason(Words::new("new devices: the answer to a request:"), what)
        }
        DevicesLine::NotDone(what, why) => reason(
            Words::new("new devices:").and(what).and("wasn't done:"),
            why,
        ),
        DevicesLine::Dropped => Words::new("new devices: a call was given up, its page is closed"),
        DevicesLine::NoToken => {
            Words::new("new devices: the sign-in can't be read from the storage")
        }
    }
}

fn joining(line: &JoiningLine) -> Words {
    match line {
        JoiningLine::Asked(path, status) => answered(
            Words::new("signing in: the account service was asked at").and(path),
            *status,
        ),
        JoiningLine::Done(what) => Words::new("joining the account:").and(what).and("is done"),
        JoiningLine::NotDone(what, why) => reason(
            Words::new("joining the account:")
                .and(what)
                .and("wasn't done:"),
            why,
        ),
        JoiningLine::KeyList(which, number) => {
            let words = Words::new("joining the account: its key is checked against the")
                .and(which)
                .and("list of CortexKit's keys,");
            match number {
                Some(number) => words.and("number").number(*number),
                None => words.and("which couldn't be read or fetched"),
            }
        }
        JoiningLine::ThrownAway(what) => {
            Words::new("joining the account: thrown away, because it can't be used any more:")
                .and(what)
        }
        JoiningLine::PairingBegun => Words::new("pairing with a code: it begins"),
        JoiningLine::Pairing(step) => Words::new("pairing with a code:").and(step),
        JoiningLine::PairingEnded(end) => Words::new("pairing with a code:").and(match end {
            None => "given up",
            Some(PairingResult::Paired) => "paired",
            Some(PairingResult::Proved) => "it was paired already and has renewed it",
            Some(PairingResult::NotConfirmed) => "the person hasn't said yes",
            Some(PairingResult::NotInAccount) => "the code is from a computer of another account",
            Some(PairingResult::NotReady) => "the list of the account's devices isn't here yet",
            Some(PairingResult::Declined) => "the computer has declined",
            Some(PairingResult::Expired) => "the time is over",
            Some(PairingResult::NoAnswer) => "something has answered, and no pairing came of it",
            Some(PairingResult::ComputerOffline) => {
                "the computer can't be reached and isn't connected to the account"
            }
            Some(PairingResult::NoNetworkPath {
                account_reached: true,
                ..
            }) => "there was no way to the computer, although the account was reached",
            Some(PairingResult::NoNetworkPath { .. }) => {
                "there was no way to the computer, nor to the account"
            }
            Some(PairingResult::NotAPairingCode) => "it wasn't a code for pairing",
            Some(PairingResult::NewerVersion) => "the code is from a newer version",
            Some(PairingResult::Failed) => "it has failed",
        }),
        JoiningLine::ComparingBegun => Words::new("pairing by comparing codes: it begins"),
        JoiningLine::Comparing(step) => Words::new("pairing by comparing codes:").and(step),
        JoiningLine::ComparingEnded(end) => {
            Words::new("pairing by comparing codes:").and(match end {
                None => "given up",
                Some(ConfirmResult::Paired) => "paired",
                Some(ConfirmResult::Declined) => "somebody has declined",
                Some(ConfirmResult::Expired) => "the time is over",
                Some(ConfirmResult::PhonesNotAccepted) => "the computer takes no phones",
                Some(ConfirmResult::Refused) => "the computer has said no",
                Some(ConfirmResult::NotSaved) => "the phone couldn't write it down",
                Some(ConfirmResult::NoConnection) => "the connection has ended",
                Some(ConfirmResult::Failed(_)) => "it has failed",
                Some(ConfirmResult::Cancelled) => "cancelled",
                Some(ConfirmResult::NoAnswer) => {
                    "there's no answer, and the computer may have added the phone"
                }
            })
        }
        JoiningLine::LookedAgain(looked) => {
            Words::new("a computer was asked about a pairing that didn't finish:").and(match looked
            {
                Looked::Paired => "it has added the phone",
                Looked::NotAdded => "it hasn't added the phone",
                Looked::NotKnown => "nobody could be asked",
                Looked::NothingLeft => "the phone has nothing left to ask with",
            })
        }
        JoiningLine::Offer(what) => {
            Words::new("an offer to pair with several computers:").and(what)
        }
    }
}

fn link(line: &LinkLine) -> Words {
    match line {
        LinkLine::Opened => Words::new("connecting"),
        LinkLine::Closed => Words::new("the connection is closed"),
        LinkLine::Is(state) => match &**state {
            "Connecting" => Words::new("it's being called"),
            "Connected" => Words::new("it has answered"),
            "Stopped" => Words::new("nobody calls it any more"),
            "Away(NotAnswering)" => {
                Words::new("it doesn't answer at any address and not over the relay")
            }
            "Away(ClosedWithoutAnswer)" => {
                Words::new("something is there that closes the connection without an answer")
            }
            "Away(NoNetwork)" => Words::new("it can't be called without a network"),
            "Away(Restarting)" => Words::new("it starts anew and will be back in a moment"),
            "Away(Failed)" => Words::new("the attempt to reach it has failed"),
            state => match state
                .strip_prefix("Ended(")
                .and_then(|why| why.strip_suffix(')'))
            {
                Some("NotPaired") => Words::new("it doesn't know this phone any more"),
                Some(why) => Words::new("the connection has ended for good:").code(why),
                None => Words::new("its connection is now:").code(state),
            },
        },
        LinkLine::Up => Words::new("there is a session"),
        LinkLine::Down(lasted) => Words::new("the session is over").after(*lasted),
        LinkLine::Offers => Words::new("it offers other operations than before"),
        LinkLine::Lacks(Lacks {
            services,
            operations,
        }) => {
            let mut words = Words::new("it doesn't offer everything that this app uses:");
            for service in services {
                words = words.and("all of").and(service).then(";");
            }
            for (operation, offered) in operations {
                words = words.and(operation).and(match offered {
                    None => "is missing;",
                    Some(_) => "is of another kind;",
                });
            }
            words
        }
        LinkLine::Checked(found) => checked(*found),
        LinkLine::Addresses(count) => {
            Words::new("addresses at which it's looked for:").number(*count)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use phone_core::phone_record::Moment;

    use super::*;

    /// What must not be in the record, wherever a text comes from outside.
    const PRIVATE: [&str; 9] = [
        "Ada Lovelace",
        "studio",
        "ada-macbook",
        "somebody@example.test",
        "192.0.2.7:9444",
        "fe80::1c2:3ff",
        "/srv/ada/plans.md",
        "503 ada",
        "4f1dd9a0c2b7e6554f1dd9a0c2b7e6554f1dd9a0c2b7e6554f1dd9a0c2b7e655",
    ];

    /// Every line there is, with this text in each place that takes one.
    fn lines(text: &str) -> Vec<Line> {
        let word = || text.to_owned();
        let mut lines = vec![
            Line::Begun,
            Line::Ended,
            Line::Died(word()),
            Line::Proxy(ProxyLine::There),
            Line::NoVersion("build"),
            Line::Route("on", Some(204)),
            Line::Route("off", None),
            Line::Catalog(Some(200)),
            Line::Posted(None),
            Line::WatchOpened(1, "rooms.watch_for_user"),
            Line::WatchEnded {
                computer: 1,
                operation: "rooms.watch_for_user",
                end: word(),
                lasted: 12_300,
            },
            Line::Called {
                computer: 2,
                operation: "fleet.status",
                end: word(),
                took: 40,
            },
        ];
        for level in [Level::ERROR, Level::WARN, Level::INFO] {
            lines.push(Line::Library {
                level,
                place: word(),
                values: vec![("reason", word()), ("retry_count", "3".to_owned())],
            });
        }
        let account = [
            AccountLine::Opened,
            AccountLine::Closed,
            AccountLine::Is(ControlStatus::Unreachable),
            AccountLine::Checked(LinkCheck::Kept),
            AccountLine::StillIn(true),
            AccountLine::StillIn(false),
            AccountLine::List,
            AccountLine::Refused(word()),
            AccountLine::Over(AccountEnd::DeviceRemoved),
            AccountLine::GivenUp,
            AccountLine::Notice("approval", Receipt::Given),
        ];
        lines.extend(account.map(Line::Account));
        let devices = [
            DevicesLine::Listed {
                cards: 2,
                unreadable: 1,
            },
            DevicesLine::Done("list"),
            DevicesLine::Answered(word()),
            DevicesLine::NotDone("list", word()),
            DevicesLine::Dropped,
            DevicesLine::NoToken,
        ];
        lines.extend(devices.map(Line::Devices));
        let joining = [
            JoiningLine::Asked("/v1/login/email/start", Some(200)),
            JoiningLine::Done("join"),
            JoiningLine::NotDone("join", word()),
            JoiningLine::KeyList("kept", Some(1)),
            JoiningLine::KeyList("newest", None),
            JoiningLine::ThrownAway("a request"),
            JoiningLine::PairingBegun,
            JoiningLine::Pairing("words"),
            JoiningLine::PairingEnded(Some(PairingResult::Paired)),
            JoiningLine::ComparingBegun,
            JoiningLine::Comparing("code"),
            JoiningLine::ComparingEnded(None),
            JoiningLine::LookedAgain(Looked::NotAdded),
            JoiningLine::Offer("over"),
        ];
        lines.extend(joining.map(Line::Joining));
        let links = [
            LinkLine::Opened,
            LinkLine::Closed,
            LinkLine::Is(word()),
            LinkLine::Is(format!("Ended({text})")),
            LinkLine::Up,
            LinkLine::Down(65_000),
            LinkLine::Offers,
            LinkLine::Lacks(Lacks {
                services: vec!["rooms"],
                operations: vec![("page.bundle", None)],
            }),
            LinkLine::Checked(LinkCheck::Dialing),
            LinkLine::Addresses(3),
        ];
        lines.extend(links.map(|line| Line::Link(1, line)));
        lines
    }

    /// The compiler says here that a new kind of line has to be in [`lines`], too.
    fn number(line: &Line) -> u32 {
        match line {
            Line::Begun => 0,
            Line::Ended => 1,
            Line::Died(_) => 2,
            Line::Account(_) => 3,
            Line::Joining(_) => 4,
            Line::Devices(_) => 5,
            Line::Route(..) => 6,
            Line::Catalog(_) => 7,
            Line::Posted(_) => 8,
            Line::Link(..) => 9,
            Line::WatchOpened(..) => 10,
            Line::WatchEnded { .. } => 11,
            Line::Called { .. } => 12,
            Line::Library { .. } => 13,
            Line::Proxy(_) => 14,
            Line::NoVersion(_) => 15,
        }
    }

    fn in_the_record(lines: &[Line], name: &str) -> String {
        let folder = std::env::temp_dir().join(format!("phone-net-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let now = Arc::new(Moment::default);
        let recorder = Recorder::new(folder.clone(), now, Arc::new(|_| 0));
        recorder.driver_calls(1, Computer::of("a key"));
        for line in lines {
            record(line, &recorder);
        }
        let text = recorder.shown().text;
        let _ = std::fs::remove_dir_all(&folder);
        text.to_string()
    }

    #[test]
    fn no_line_brings_a_name_an_address_or_a_key_into_the_record() {
        for private in PRIVATE {
            let lines = lines(private);
            let kinds: BTreeSet<_> = lines.iter().map(number).collect();
            assert_eq!(kinds.len(), 16);
            let text = in_the_record(&lines, "private");
            assert_eq!(text.lines().count(), lines.len() + 1, "{text}");
            assert!(!text.contains(private), "{private}: {text}");
            for part in private
                .split([' ', '-', '@', ':', '/', '.'])
                .filter(|part| part.len() > 2 && *part != "503")
            {
                assert!(!text.contains(part), "{part}: {text}");
            }
        }
    }

    #[test]
    fn a_line_is_understood_without_the_code() {
        let link = |number, state: &str| Line::Link(number, LinkLine::Is(state.to_owned()));
        let text = in_the_record(
            &[
                link(1, "Away(NotAnswering)"),
                link(1, "Ended(NotPaired)"),
                link(7, "Connecting"),
                Line::Called {
                    computer: 1,
                    operation: "fleet.status",
                    end: "Refused(NotNow)".to_owned(),
                    took: 1_250,
                },
                Line::Joining(JoiningLine::NotDone("join", "409 device_limit".to_owned())),
                Line::Joining(JoiningLine::NotDone("join", "no connection".to_owned())),
                Line::Library {
                    level: Level::WARN,
                    place: "link/dial.rs:120".to_owned(),
                    values: vec![
                        ("failure_count", "3".to_owned()),
                        ("reason", "\"timeout\"".to_owned()),
                    ],
                },
            ],
            "words",
        );
        let expected = [
            "computer 1: it doesn't answer at any address and not over the relay",
            "computer 1: it doesn't know this phone any more",
            "it's being called (a computer without a number)",
            "computer 1: it was asked fleet.status: refused: not now after 1.2 s",
            "joining the account: join wasn't done: 409 device_limit",
            "joining the account: join wasn't done: no connection",
            "the library for connections warns at link/dial.rs:120, failure_count 3, reason timeout",
        ];
        let words = text
            .lines()
            .skip(1)
            .map(|line| line.strip_prefix("00:00:00 run 1: "));
        assert_eq!(words.collect::<Vec<_>>(), expected.map(Some));
    }
}
