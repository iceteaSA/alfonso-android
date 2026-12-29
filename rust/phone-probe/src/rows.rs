//! The rows of a chat as JSON. **What somebody has written, and the names of files, are in it only when the script has asked for the
//! words;** without that, a row says how long its text is.

use std::borrow::Cow;

use phone_core::chat_outbox::{State, TakingBack, WaitsFor, Why};
use phone_core::phone_chat::{Change, Facts, File, Letter, Row, Says, Shows, Stands};
use phone_core::phone_documents::{Target, links};
use phone_core::phone_words::{Style, Written};
use serde_json::{Map, Value, json};

use crate::chat::message_of;
use crate::shown::code;

/// Something in a row that can be opened, or that a person could tap.
pub enum Named {
    /// A link in the words.
    Link(Target),
    /// Something that the Fonso has made and saved, with the name and the type that the row has for it.
    Artifact {
        id: String,
        name: Option<String>,
        mime: Option<String>,
    },
    /// A picture or file without a place where it could be read.
    Nothing,
}

/// All the words of a row, as a person reads them.
pub fn text(row: &Row) -> Option<Cow<'_, str>> {
    let letters = |letters: &[Letter]| {
        let texts = letters.iter().map(|letter| letter.words.plain());
        texts.collect::<Vec<_>>().join("\n")
    };
    Some(match &row.says {
        Says::Person(person) => (&*person.text).into(),
        Says::Own(own) => (&*own.text).into(),
        Says::Words(_) | Says::Aside { .. } | Says::Thinking { .. } => row.words()?.plain().into(),
        Says::Stretch(stretch) => stretch.done.join(", ").into(),
        Says::Call(call) => (&*call.title).into(),
        Says::Note(note) => (&*note.text).into(),
        Says::Arrivals { rows, .. } => letters(rows).into(),
        Says::BetweenFonsos(letter) => letter.words.plain().into(),
        Says::Notice(notice) => notice.letter.words.plain().into(),
        Says::VoiceCall(call) => (&*call.title).into(),
        Says::Question(question) => (&*question.question).into(),
        Says::Answer(answer) => answer.words.as_ref()?.plain().into(),
        Says::Changes(changes) => (&*changes.change).into(),
        Says::Pictures(pictures) => {
            let names = pictures.iter().filter_map(|its| its.name.as_deref());
            names.collect::<Vec<_>>().join(", ").into()
        }
        Says::Now { doing } => doing.as_deref()?.into(),
    })
}

/// How a message of the person stands. `None` for every other row.
pub fn stands(row: &Row) -> Option<&'static str> {
    Some(match &row.says {
        Says::Own(own) => match own.state {
            State::OnItsWay => "on_its_way",
            State::Waiting { .. } => "waiting",
            State::Taken { .. } => "taken",
            State::Stopped { .. } => "stopped",
        },
        Says::Person(person) => match person.stands {
            Stands::Waiting => "taken",
            Stands::Sent => "arrived",
            Stands::Failed => "stopped",
            Stands::Unknown => "unknown",
        },
        _ => return None,
    })
}

/// Why a message has stopped or what it waits for, and the computer's own code for it.
pub fn reason(row: &Row) -> (Option<String>, Option<&str>) {
    let Says::Own(own) = &row.says else {
        return (None, None);
    };
    match &own.state {
        State::Stopped { why, code: its, .. } => {
            let why = match why {
                Why::Refused { by, .. } => code(by),
                why => code(why),
            };
            (Some(why), its.as_deref())
        }
        State::Waiting { what, .. } => {
            let what = match what {
                WaitsFor::Refusal { by, .. } => code(by),
                what => code(what),
            };
            (Some(what), None)
        }
        State::OnItsWay | State::Taken { .. } => (None, None),
    }
}

/// The command by which a message is being taken back from its computer, as long as nobody knows whether that has worked.
fn taking_back(row: &Row) -> Option<&'static str> {
    match &row.says {
        Says::Own(own) => own.taking_back.map(|what| match what {
            TakingBack::Edit => "take_back",
            TakingBack::Delete => "delete",
            TakingBack::SendAgain => "send_again",
        }),
        Says::Person(person) => person.is_taken_back.then_some("delete"),
        _ => None,
    }
}

/// What the page offers for a message, by the names of the commands.
fn can(row: &Row) -> Vec<&'static str> {
    match &row.says {
        Says::Own(own) => {
            let offers = own.offers;
            let all = [
                (offers.edit, "take_back"),
                (offers.send_again, "send_again"),
                (offers.delete, "delete"),
            ];
            let offered = all.into_iter().filter(|(is_offered, _)| *is_offered);
            offered.map(|(_, name)| name).collect()
        }
        Says::Person(person) => match person.stands {
            Stands::Failed | Stands::Unknown => vec!["take_back"],
            Stands::Waiting if person.offers_delete => vec!["delete"],
            Stands::Waiting | Stands::Sent => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// What a row names, in its order. The place in this list is the number by which `document` opens it.
pub fn names(row: &Row) -> Vec<Named> {
    let in_words = |text: &str| -> Vec<Named> {
        let links = links(text).into_iter();
        links.map(|link| Named::Link(link.target)).collect()
    };
    let in_blocks = |words: &Written| -> Vec<Named> {
        let texts = words.blocks.iter().flat_map(|its| its.block.texts());
        let styles = texts.flat_map(|text| &text.styles);
        let links = styles.filter_map(|its| match &its.style {
            Style::Link { target, .. } => Some(Named::Link(target.clone())),
            _ => None,
        });
        links.collect()
    };
    let artifact = |id: &Option<String>, name: &Option<String>, mime: &Option<String>| {
        id.clone().map_or(Named::Nothing, |id| Named::Artifact {
            id,
            name: name.clone(),
            mime: mime.clone(),
        })
    };
    match &row.says {
        Says::Person(person) => in_words(&person.text),
        Says::Words(phone_core::phone_chat::Words { words, .. }) | Says::Aside { words, .. } => {
            in_blocks(words)
        }
        Says::Changes(changes) => {
            let whole = changes.artifact.is_some();
            let its = whole.then(|| artifact(&changes.artifact, &None, &None));
            its.into_iter().collect()
        }
        Says::Pictures(pictures) => {
            let all = pictures.iter();
            let each = all.map(|its| match (&its.artifact, &its.url) {
                (None, Some(url)) => Named::Link(Target::of(url)),
                _ => artifact(&its.artifact, &its.name, &its.mime),
            });
            each.collect()
        }
        _ => Vec::new(),
    }
}

/// The first letters of a text, and all of it only when it's short enough.
pub fn cut(text: &str, most: usize) -> &str {
    let end = text.char_indices().nth(most);
    end.map_or(text, |(at, _)| &text[..at])
}

fn named(row: &Row, with_words: bool) -> Vec<Value> {
    let each = names(row).into_iter().enumerate();
    let each = each.map(|(number, named)| {
        let mut its = json!({ "number": number });
        let mut says = |kind: &str, private: Option<(&str, &str)>| {
            its["kind"] = kind.into();
            if let Some((name, text)) = private.filter(|_| with_words) {
                its[name] = text.into();
            }
        };
        match &named {
            Named::Link(Target::Web { address: url, .. }) => says("web", Some(("url", url))),
            Named::Link(Target::File { path, line }) => {
                says("file", Some(("path", path)));
                its["line"] = (*line).into();
            }
            Named::Link(Target::Artifact { id, .. }) => {
                says("artifact", None);
                its["id"] = (&**id).into();
            }
            Named::Link(Target::Question(id)) => {
                says("question", None);
                its["id"] = (&**id).into();
            }
            Named::Artifact { id, name, mime } => {
                says("artifact", name.as_deref().map(|name| ("name", name)));
                its["id"] = (&**id).into();
                its["mime"] = mime.as_deref().into();
            }
            Named::Link(Target::Nothing) | Named::Nothing => says("nothing", None),
        }
        its
    });
    each.collect()
}

pub fn files(files: &[File], with_words: bool) -> Vec<Value> {
    let each = files.iter().map(|file| {
        let mut its = json!({"mime": file.mime, "bytes": file.bytes});
        if with_words {
            its["name"] = (&*file.name).into();
        }
        if let Some(sent) = file.sent {
            its["sent"] = sent.into();
        }
        its
    });
    each.collect()
}

/// One row, with at most so many letters of its words.
pub fn row(row: &Row, words: Option<usize>) -> Value {
    let mut its = Map::new();
    let mut say = |name: &str, value: Value| {
        // What there isn't isn't said, or a long chat would be mostly made of nothing.
        if !value.is_null() && value != json!([]) {
            its.insert(name.to_owned(), value);
        }
    };
    say("key", (&*row.key).into());
    say("kind", code(&row.says).into());
    say("under", row.under.as_deref().into());
    if let Some(text) = text(row) {
        say("length", text.chars().count().into());
        if let Some(most) = words {
            say("words", cut(&text, most).into());
        }
    }
    if let Some(flow) = row.flow().filter(|flow| flow.grows) {
        say("grows", flow.grows.into());
    }
    if let Some(is) = stands(row) {
        let (why, its_code) = reason(row);
        say("message", message_of(row).into());
        say("is", is.into());
        say("why", why.into());
        say("code", its_code.into());
        say("can", can(row).into());
        say("taking_back", taking_back(row).into());
        if let Says::Person(person) = &row.says {
            say("stays", person.stays.map(|why| code(&why)).into());
        }
    }
    match &row.says {
        Says::Person(person) => say("files", files(&person.files, words.is_some()).into()),
        Says::Own(own) => say("files", files(&own.files, words.is_some()).into()),
        Says::Stretch(stretch) => {
            say("open", stretch.open.into());
            say("failed", stretch.failed.into());
        }
        Says::Call(call) => {
            say("is", code(&call.state).into());
            say("failed", call.failed.into());
            say("call", call.call.as_deref().into());
        }
        Says::Note(note) => say("from", note.from.as_deref().into()),
        Says::BetweenFonsos(letter) => {
            if let Some(peer) = &letter.peer {
                say(
                    "thread",
                    json!({"other": peer.other, "message": peer.message}),
                );
            }
        }
        Says::Arrivals { rows, .. } => {
            say("count", rows.len().into());
            if let [letter] = rows.as_slice()
                && let Some(peer) = &letter.peer
            {
                say(
                    "thread",
                    json!({"other": peer.other, "message": peer.message}),
                );
            }
        }
        Says::Question(question) => {
            say("question", question.id.as_deref().into());
            say("waits", question.waits.into());
        }
        Says::Answer(answer) => say("question", answer.question.as_deref().into()),
        Says::Changes(changes) => {
            say("added", changes.added.into());
            say("removed", changes.removed.into());
        }
        _ => {}
    }
    say("names", named(row, words.is_some()).into());
    Value::Object(its)
}

/// The words that a step adds to a text. A block that comes as a whole is only counted.
fn new_words(change: &phone_core::phone_words::Change) -> Option<&str> {
    match change {
        phone_core::phone_words::Change::Words { words, .. } => Some(words),
        _ => None,
    }
}

/// One step from the page before to the one that is here now. `None` for a text of a row that has gone in the same batch.
pub fn change(rows: &[Row], change: &Change, words: Option<usize>) -> Option<Value> {
    Some(match change {
        Change::Put {
            row: new,
            after,
            was,
        } => {
            let mut put = json!({"put": row(new, words), "after": after.as_deref()});
            if let Some(was) = was {
                put["was"] = (&**was).into();
            }
            put
        }
        Change::Replace { row: new } => json!({"replace": row(new, words)}),
        // It has no words with it, so the row is told as it is now.
        Change::Beside { row: new } => {
            let held = rows.iter().find(|row| row.key == new.key)?;
            json!({"replace": row(held, words)})
        }
        Change::Remove { key } => json!({"remove": &**key}),
        Change::Words { key, changes, flow } => {
            let held = rows.iter().find(|row| row.key == *key)?;
            let held = text(held)?;
            let mut grown = json!({"grows": &**key, "length": held.chars().count(), "more_may_come": flow.grows});
            if let Some(most) = words {
                let new: Vec<&str> = changes.iter().filter_map(new_words).collect();
                grown["words"] = cut(&new.concat(), most).into();
            }
            grown
        }
        Change::Typed { key, text: new, .. } => {
            let held = rows.iter().find(|row| row.key == *key)?;
            let mut grown = json!({"grows": &**key, "length": text(held)?.chars().count(), "more_may_come": false});
            if let Some(most) = words {
                grown["words"] = cut(new, most).into();
            }
            grown
        }
    })
}

/// What the page says beside its rows.
pub fn facts(facts: &Facts) -> Value {
    let why = match &facts.shows {
        Shows::Trouble(why) | Shows::Closed(why) => Some(code(why)),
        Shows::Nothing | Shows::Chat | Shows::NoMessages => None,
    };
    json!({
        "shows": code(&facts.shows),
        "why": why,
        "above": code(&facts.above),
        "below": code(&facts.below),
        "works": facts.works,
        "stops": facts.stops.is_some(),
        "looking": code(&facts.looking),
        "not_answering": facts.not_answering,
        "taking_in": facts.taking_in,
        "host_unknown": facts.host_unknown,
    })
}

#[cfg(test)]
mod tests {
    use phone_core::phone_chat::{Above, Flow, Words, apply};
    use phone_core::phone_words::{Alone, Growing, Tags};

    use super::*;

    fn said(text: &str) -> Row {
        Row {
            key: "m1:say".into(),
            at: None,
            above: Above::Apart,
            under: None,
            is_stopped: false,
            language: Default::default(),
            says: Says::Words(Words {
                words: Growing::stored(text, Tags::None, &Alone).into_written(),
                bubble: true,
                quote: None,
                about: None,
                time: String::new(),
                flow: Flow::default(),
            }),
        }
    }

    #[test]
    fn without_being_asked_a_row_says_neither_words_nor_paths() {
        let text = "Look at [the plan](/home/ada/secret.md:3) and [this](art_0123456789ab)";
        let quiet = row(&said(text), None);
        assert!(!quiet.to_string().contains("secret"), "{quiet}");
        assert_eq!(quiet["length"], "Look at the plan and this".chars().count());
        let names = json!([
            {"number": 0, "kind": "file", "line": 3},
            {"number": 1, "kind": "artifact", "id": "art_0123456789ab"},
        ]);
        assert_eq!(quiet["names"], names);
        let loud = row(&said(text), Some(7));
        assert_eq!(loud["words"], "Look at");
        assert_eq!(loud["names"][0]["path"], "/home/ada/secret.md");
    }

    #[test]
    fn new_words_come_alone_and_only_as_far_as_was_asked_for() {
        let mut rows = vec![said("🌻 one")];
        let words = Change::Words {
            key: "m1:say".into(),
            changes: vec![phone_core::phone_words::Change::Words {
                block: 0,
                within: Vec::new(),
                from: 6,
                words: " two".to_owned(),
                styles: Vec::new(),
            }],
            flow: Flow::default(),
        };
        apply(&mut rows, std::slice::from_ref(&words)).expect("it goes on from there");
        let grown = |most| change(&rows, &words, most).expect("the row is there");
        assert_eq!(grown(None).get("words"), None);
        assert_eq!(grown(None)["length"], 9);
        assert_eq!(grown(Some(100))["words"], " two");
        assert_eq!(grown(Some(3))["words"], " tw");
    }
}
