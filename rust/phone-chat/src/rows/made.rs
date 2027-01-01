//! Makes a row of the page from a row of the shared rules.
//!
//! The shared rules say which rows there are and what each means. Here their contents become flat and complete, so that
//! the screen looks nothing up.

use std::collections::BTreeSet;
use std::sync::Arc;

use alfonso_chat::list::shared::Kind;
use alfonso_chat::rows::Room;
use alfonso_chat::rows::fold::Now;
use alfonso_chat::rows::items::{
    self, Arrival, AskCard, Call as SharedCall, Entry, Item, LineTone, MessageFile, Party, Said,
    SendingKind, Sent, Trailing, User,
};
use alfonso_chat::rows::steps::{Above as SharedAbove, What};
use alfonso_chat::rows::tools;
use chat_outbox::MessageId;
use phone_display::{Form, Row as Drawn, RowCard};
use phone_words::{Alone, Around, Growing, Tags, Written, one_line};

use super::account_wait::Timed;
use super::line::Delete;
use super::row::{
    Above, Answer, ArrivalOpens, Call, CallState, Changes, File, FileKey, FileOpens, Flow, Letter,
    Note, Notice, OnRefused, PeerThread, Person, Picture, Question, Remark, Row, Says, Stands,
    Stretch, Tone, VoiceCall, Who, Words,
};
use super::{Line, OwnRow, entry_in, entry_of, text};

/// What a row needs from beside the shared row.
#[derive(Clone, Copy)]
pub(crate) struct Beside<'a> {
    /// When the first entry that this row shows happened.
    pub at: Option<crate::events::Millis>,
    /// Whether its text still grows.
    pub grows: bool,
    /// What the Fonso does, for the line that says so.
    pub doing: &'a str,
    /// Who is meant by the names in it.
    pub around: &'a dyn Around,
    /// How the maker of the tool draws it, and how high it is.
    pub card: Option<&'a Drawn>,
    /// Peer routing metadata from the sent message's record.
    pub peer: Option<&'a PeerThread>,
    /// The list has only the beginning of a message of the person.
    pub is_cut: bool,
    /// What can be done after the rest of the text has been fetched.
    pub fetched: Option<Fetched>,
    /// The entry ended without the tool returning a result.
    pub unanswered: bool,
    /// The person can do nothing about a message in it.
    pub is_only_read: bool,
    pub account_wait: Option<&'a Timed>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fetched {
    pub can_edit: bool,
    pub can_retry: bool,
}

/// The words of a row, of which it has one kind at most.
#[derive(Debug, Default)]
pub(crate) struct Long {
    /// What a Fonso has written.
    pub words: Written,
    /// How much of a plain text goes with it, in bytes.
    pub typed: usize,
}

/// Whether the page has a row for it at all.
///
/// The page makes the room at its end itself, and a prompt or a heading never comes in a Fonso's chat.
pub(crate) fn has_row(line: &Line) -> bool {
    match &line.row().what {
        What::End => false,
        What::Item(item) => !matches!(
            &**item,
            Item::Prompt(_) | Item::Caption { .. } | Item::Work { .. } | Item::HandOff { .. }
        ),
        What::Entry(_) | What::Line { .. } | What::Now(_) => true,
    }
}

/// Whether the row shows something of an answer: what the Fonso has written, thought or done. What has only reached it is none.
/// `has_begun` is for the line of a stretch, which can stand for either.
pub(crate) fn is_of_an_answer(line: &Line, has_begun: bool) -> bool {
    match &line.row().what {
        What::Item(item) => match &**item {
            Item::Said(_)
            | Item::Reply(_)
            | Item::Commentary { .. }
            | Item::Ask(_)
            | Item::AskReply(_)
            | Item::Changes(_)
            | Item::Media { .. } => true,
            // It looks the same in both directions.
            Item::Message(_) => entry_of(&line.row().key, Kind::Arrival).is_none(),
            Item::User(_)
            | Item::Arrivals(_)
            | Item::CallCard(_)
            | Item::Line(_)
            | Item::Work { .. }
            | Item::Prompt(_)
            | Item::HandOff { .. }
            | Item::Caption { .. } => false,
        },
        What::Entry(entry) => matches!(&**entry, Entry::Call(_) | Entry::Reasoning(_)),
        What::Line { .. } => has_begun,
        What::Now(_) | What::End => false,
    }
}

/// Whether the maker of a tool, or of a module's message, can have a card for it.
pub(crate) fn can_have_a_card(line: &Line) -> bool {
    match &line.row().what {
        What::Item(item) => matches!(&**item, Item::Arrivals(_)),
        What::Entry(entry) => matches!(&**entry, Entry::Call(_)),
        _ => false,
    }
}

/// A line of so many signs fits on every phone, also with the largest letters.
const SHORT: usize = 28;

/// How many lines a text needs at most, up to three.
fn lines_of(text: &str) -> u8 {
    let lines = text
        .lines()
        .map(|line| line.chars().count().max(1).div_ceil(SHORT));
    lines.take(3).sum::<usize>().min(3) as u8
}

/// So many lines the plain form of a row with a call has below its first one. It's told before anybody has measured the text, so it's
/// what the narrowest screen needs.
pub(crate) fn lines_below(line: &Line) -> u8 {
    match &line.row().what {
        What::Item(item) => match &**item {
            // What came is shown with two lines of its words at most.
            Item::Arrivals(arrivals) => {
                (arrivals.rows.first()).map_or(0, |arrival| lines_of(&arrival.text).min(2))
            }
            _ => 0,
        },
        What::Entry(entry) => match &**entry {
            Entry::Call(call) => below_a_call(call),
            _ => 0,
        },
        _ => 0,
    }
}

fn below_a_call(call: &SharedCall) -> u8 {
    call.body.as_ref().map_or(0, |body| lines_of(&body.text))
}

/// The other Fonsos that have written what stands in this row, or that it was sent to, by their ids.
pub(crate) fn fonsos_of(line: &Line) -> BTreeSet<String> {
    let What::Item(item) = &line.row().what else {
        return BTreeSet::new();
    };
    let parties: Vec<&Party> = match &**item {
        // Everything in this list was sent to the Fonso whose chat this is, so only who has sent it is worth naming.
        Item::Arrivals(arrivals) => arrivals.rows.iter().map(|its| &its.from).collect(),
        Item::Message(its) => [&its.from].into_iter().chain(&its.to).collect(),
        _ => return BTreeSet::new(),
    };
    let ids = parties.into_iter().filter_map(|party| match party {
        Party::Alfonso { id, .. } => id.clone(),
        _ => None,
    });
    ids.collect()
}

/// The row with these words of it.
pub(crate) fn row(line: &Line, long: Long, beside: Beside) -> Option<Row> {
    let Long { words, typed } = long;
    let typed = || text::shown(text::typed(line).unwrap_or_default(), 0, typed);
    let around = beside.around;
    let mut delete = Delete::default();
    let (row, own) = match line {
        Line::Shared(row) => (row, None),
        Line::Waits(row, its) => {
            delete = *its;
            (row, None)
        }
        Line::Sent(row, own) => (row, Some(&**own)),
        Line::Own(row, own) => {
            let mut shown = own.says.clone();
            shown.text = typed();
            shown.account_wait = beside
                .account_wait
                .and_then(Timed::watched)
                .map(str::to_owned);
            if let Some(Timed::Reset(reset)) = beside.account_wait
                && let Some(says) = &mut shown.standing.says
            {
                let text = says.text.get_or_insert_with(|| says.title.clone());
                let space = text.language.join_mark(sentences::JoinMark::Sentences);
                text.pieces
                    .push(sentences::Piece::Words(format!("{space}{reset}")));
            }
            return Some(Row {
                key: own.key.clone(),
                language: row.language.tag(),
                at: Some(own.written),
                above: Above::Apart,
                under: None,
                is_stopped: false,
                says: Says::Own(Box::new(shown)),
            });
        }
    };
    let flow = Flow {
        grows: beside.grows,
        fresh: None,
    };
    let says = match &row.what {
        What::Item(item) => match &**item {
            Item::User(user) => Says::Person(Person {
                offers_delete: delete.is_offered,
                is_taken_back: delete.is_under_way,
                stays: delete.stays,
                ..with_offers(
                    user,
                    &row.key,
                    beside,
                    person(
                        user,
                        own,
                        typed(),
                        row.show_standing,
                        beside.account_wait.and_then(Timed::watched),
                    ),
                )
            }),
            Item::Said(said) => Says::Words(said_words(said, words, true, flow)),
            Item::Reply(said) => Says::Words(said_words(said, words, false, flow)),
            Item::Commentary { .. } => Says::Aside { words, flow },
            Item::Arrivals(arrivals) => {
                let delivery = arrivals.delivery.as_ref().map(|delivery| {
                    use items::Delivery::{Arrived, WithResult, Woken};
                    let (Woken(time) | Arrived(time) | WithResult(time)) = delivery;
                    (delivery.label(row.language), time.clone())
                });
                match (beside.card, &arrivals.rows[..]) {
                    // Only a message that came alone has a card.
                    (Some(drawn), [arrival]) => Says::Notice(Box::new(Notice {
                        delivery,
                        letter: letter(arrival, around, None, row.language),
                        form: drawn.form,
                        card: drawn.card.clone(),
                        call: entry_in(&row.key).to_owned(),
                    })),
                    (_, rows) => Says::Arrivals {
                        delivery,
                        rows: rows
                            .iter()
                            .map(|arrival| letter(arrival, around, None, row.language))
                            .collect(),
                    },
                }
            }
            Item::Message(arrival) => {
                Says::BetweenFonsos(Box::new(letter(arrival, around, beside.peer, row.language)))
            }
            Item::Ask(card) => Says::Question(question(card, row.language)),
            Item::AskReply(reply) => Says::Answer(Answer {
                question: reply.ask.clone(),
                words: reply
                    .place
                    .text
                    .as_deref()
                    .map(|text| written(text, around)),
                earlier: reply.earlier.as_ref().map(|(asked, _)| asked.clone()),
            }),
            Item::Changes(changes) => Says::Changes(Changes {
                repo: changes.repo.clone(),
                change: changes.change.clone(),
                added: changes.added,
                removed: changes.removed,
                files: (changes.files.iter())
                    .map(|file| {
                        let (letter, path) = (file.letter.clone(), file.path.clone());
                        (letter, path, file.added, file.removed)
                    })
                    .collect(),
                more: changes.more.clone(),
                artifact: changes
                    .media
                    .as_ref()
                    .and_then(|media| media.artifact.clone()),
            }),
            Item::Media { items, .. } => Says::Pictures(items.iter().map(picture).collect()),
            Item::Line(line) => Says::Note(Note {
                from: None,
                text: typed(),
                tone: match line.tone {
                    LineTone::Failed => Tone::Bad,
                    LineTone::Waiting | LineTone::Stopped => Tone::Careful,
                    LineTone::Quiet => Tone::Quiet,
                    LineTone::Model => Tone::Model,
                },
                more: line.more.clone(),
                said: line
                    .said
                    .as_ref()
                    .map(|said| (said.from.clone(), said.text.clone())),
                time: String::new(),
            }),
            // See `has_row`.
            Item::Work { .. } | Item::HandOff { .. } | Item::Prompt(_) | Item::Caption { .. } => {
                return None;
            }
            Item::CallCard(card) => Says::VoiceCall(Box::new(VoiceCall {
                title: card.title.clone(),
                under: card.under.clone(),
                call: card.opens().then(|| entry_in(&row.key).to_owned()),
            })),
        },
        What::Entry(entry) => match &**entry {
            Entry::Call(one) => {
                let mut call = call(one, around, beside.unanswered);
                if let Some(drawn) = beside.card {
                    call.form = drawn.form;
                    call.card = card_beside(&call.state, drawn.card.as_ref());
                }
                Says::Call(Box::new(call))
            }
            Entry::Reasoning(reasoning) => Says::Thinking {
                words,
                dropped: reasoning.dropped.is_some(),
                flow,
            },
            Entry::Notice(notice) => Says::Note(Note {
                from: Some(notice.from.clone()),
                text: typed(),
                tone: Tone::Quiet,
                more: None,
                said: None,
                time: notice.time.clone(),
            }),
        },
        What::Line { summary, open } => Says::Stretch(Stretch {
            done: summary.phrases.clone(),
            failed: u32::try_from(summary.failed).unwrap_or(u32::MAX),
            took: summary.took.clone(),
            from_to: summary.long,
            tokens: summary.tokens.map(|count| count.tokens),
            open: *open,
        }),
        What::Now(now) => Says::Now {
            doing: (*now == Now::Doing).then(|| beside.doing.to_owned()),
        },
        What::End => return None,
    };
    Some(Row {
        key: row.key.clone(),
        language: row.language.tag(),
        at: beside.at,
        above: above(row.above),
        under: row.stretch.clone(),
        is_stopped: row.stopped,
        says,
    })
}

fn above(above: SharedAbove) -> Above {
    match above {
        SharedAbove::SameBlock => Above::SameBlock,
        SharedAbove::Room(Room::UnderLine) => Above::UnderLine,
        // The others belong to prompts and to the end of the page.
        SharedAbove::Room(_) => Above::Apart,
    }
}

/// `own` is what the outbox had of the message until it arrived.
fn person(
    user: &User,
    own: Option<&OwnRow>,
    text: String,
    shows_stands: bool,
    account_wait: Option<&str>,
) -> Person {
    Person {
        id: None,
        offers: Vec::new(),
        text,
        quote: own.map_or(&user.quote, |own| &own.says.quote).clone(),
        about: user.about.as_ref().map(|about| about.label.clone()),
        files: match own {
            Some(own) => files_of_both(&own.says.files, user),
            None => user.files.iter().map(file).collect(),
        },
        stands: match user.sending.as_ref().map(|sending| sending.kind) {
            None => Stands::Sent,
            Some(SendingKind::Failed | SendingKind::Unsent) => Stands::Failed,
            Some(SendingKind::Unconfirmed) => Stands::Unknown,
            Some(SendingKind::Floating | SendingKind::TemporaryRefusal) => Stands::Waiting,
        },
        says: account_wait
            .map(str::to_owned)
            .or_else(|| user.sending.as_ref().map(|sending| sending.text.clone())),
        why: (user.sending.as_ref()).and_then(|sending| sending.reason.clone()),
        shows_stands,
        offers_delete: false,
        is_taken_back: false,
        stays: None,
        time: user.time.clone(),
    }
}

/// The same with what can be done about a message of another device that couldn't be sent. The shared rules say what there is and in which
/// order. This phone can also have the end of a long text from a separate read.
fn with_offers(user: &User, key: &str, beside: Beside, person: Person) -> Person {
    if beside.is_only_read {
        return person;
    }
    let is_cut = beside.is_cut;
    let actions = user.sending.iter().flat_map(|sending| &sending.actions);
    let offers = actions.filter_map(|action| match action.does.as_ref()? {
        items::Does::TryAgain => (!is_cut).then_some(OnRefused::SendAgain),
        items::Does::Edit => (!is_cut).then_some(OnRefused::Edit),
        items::Does::ChooseModel => Some(OnRefused::ChooseModel),
        items::Does::Delete => Some(OnRefused::Delete),
        _ => None,
    });
    let mut offers: Vec<_> = offers.collect();
    // The shared renderer sees only the prefix in the entry. Once the rest has been read,
    // Android can offer the actions that keep the words, if the message can be taken back.
    if let Some(fetched) = beside.fetched
        && let Some(before) = offers.iter().position(|offer| *offer == OnRefused::Delete)
    {
        if fetched.can_edit && !offers.contains(&OnRefused::Edit) {
            offers.insert(before, OnRefused::Edit);
        }
        if fetched.can_retry && !offers.contains(&OnRefused::SendAgain) {
            offers.insert(0, OnRefused::SendAgain);
        }
    }
    let id = entry_of(key, Kind::Person).filter(|_| !offers.is_empty());
    Person {
        id: id.map(MessageId::new),
        offers,
        ..person
    }
}

fn file(file: &MessageFile) -> File {
    File {
        name: file.name.clone(),
        mime: file.mime.clone(),
        bytes: file.bytes,
        size: file.width.zip(file.height),
        sha256: file.sha256.clone(),
        own: None,
        sent: None,
        opens: FileOpens::sent(file.sha256.as_ref(), &file.name, file.mime.as_ref()),
    }
}

/// The files as the person has sent them, with what the computer says by which their pictures are fetched.
///
/// A file that went into the project comes back only as a line in the text, and a photo in the order in which it was sent,
/// sometimes without its name.
fn files_of_both(own: &[File], user: &User) -> Vec<File> {
    let mut stored: Vec<&MessageFile> = user.files.iter().collect();
    let mut both: Vec<File> = Vec::with_capacity(own.len());
    for own in own {
        let is_it = |its: &&MessageFile| its.name == own.name;
        let is_alike = |its: &&MessageFile| its.mime == own.mime;
        let place = (stored.iter().position(is_it)).or_else(|| stored.iter().position(is_alike));
        let its = place.map(|place| stored.remove(place));
        both.push(File {
            sha256: its
                .and_then(|its| its.sha256.clone())
                .or_else(|| own.sha256.clone()),
            // The app knows the size of its own photo, unless it was too busy to look.
            size: own.size.or(its.and_then(|its| its.width.zip(its.height))),
            sent: None,
            // The phone's own copy is deleted now, so only what the computer has can be opened.
            opens: its.and_then(|its| {
                let mime = its.mime.as_ref().or(own.mime.as_ref());
                FileOpens::sent(its.sha256.as_ref(), &own.name, mime)
            }),
            ..own.clone()
        });
    }
    both.extend(stored.into_iter().map(file));
    both
}

/// What a Fonso has written in one go, somewhere else than in this chat. It has no tags.
fn written(text: &str, around: &dyn Around) -> Written {
    Growing::stored(text, Tags::None, around).into_written()
}

fn said_words(said: &Said, words: Written, bubble: bool, flow: Flow) -> Words {
    Words {
        words,
        bubble,
        quote: said.quote.clone(),
        about: said.about.as_ref().map(|about| about.label.clone()),
        time: said.time.clone(),
        flow,
    }
}

fn remark(note: &items::Note) -> Remark {
    Remark {
        text: note.text.clone(),
        tone: match note.tone {
            items::Tone::Muted => Tone::Quiet,
            items::Tone::Plain => Tone::Plain,
            items::Tone::Danger => Tone::Bad,
            items::Tone::Warning => Tone::Careful,
            items::Tone::Success => Tone::Good,
        },
    }
}

fn state(trailing: Option<&Trailing>) -> CallState {
    match trailing {
        None => CallState::Over,
        Some(Trailing::Running { .. }) => CallState::Runs,
        Some(Trailing::Background { .. }) => CallState::RunsBehind,
        Some(Trailing::Changes { added, removed }) => CallState::Changed {
            added: *added,
            removed: *removed,
        },
        Some(Trailing::Text(note)) => CallState::Ended(remark(note)),
    }
}

/// The row of a call that isn't among the parts of the chat. Its own words say how it stands when `state_now` doesn't.
pub(crate) fn call_of_input(
    own: tools::Row,
    state_now: Option<Trailing>,
    failed: bool,
    took: String,
    began: i64,
) -> Call {
    let state = state(state_now.or(own.trailing).as_ref());
    let began = if state == CallState::Runs { began } else { 0 };
    Call {
        sign: own.icon,
        title: own.title,
        detail: own.subtitle,
        code: own.mono,
        cut_middle: own.cut_middle,
        state,
        failed,
        unanswered: false,
        dropped: false,
        form: Form::plain(own.body.as_ref().map_or(0, |body| lines_of(&body.text))),
        card: None,
        body: own.body.map(|body| written(&body.text, &Alone)),
        took,
        began,
        call: None,
    }
}

pub(crate) fn call(call: &SharedCall, around: &dyn Around, unanswered: bool) -> Call {
    Call {
        sign: call.icon,
        title: call.title.clone(),
        detail: call.subtitle.clone(),
        code: call.mono,
        cut_middle: call.cut_middle,
        state: state(call.trailing.as_ref()),
        failed: call.failed,
        unanswered,
        dropped: call.dropped || call.stamped,
        form: Form::plain(below_a_call(call)),
        card: None,
        body: (call.body.as_ref()).map(|body| written(&body.text, around)),
        took: call.took.clone(),
        began: call.running_since().unwrap_or_default(),
        // The key that its runner has given it, or else the row's own name, which is made of its reply and its id. A row
        // that is only named by its place can't be found again.
        call: entry_of(&call.id, Kind::Call).map(str::to_owned),
    }
}

/// The card for a row that says this about how its call stands.
///
/// A card is made as soon as the computer says that a call has ended. The row says it when the words above it have appeared, which can be a
/// moment later. Until then the row runs, and its card mustn't say anything else.
fn card_beside(state: &CallState, card: Option<&Arc<RowCard>>) -> Option<Arc<RowCard>> {
    let card = card?;
    if *state != CallState::Runs || (card.end.is_none() && !card.failed) {
        return Some(card.clone());
    }
    Some(Arc::new(RowCard {
        end: None,
        failed: false,
        ..(**card).clone()
    }))
}

fn who(party: &Party, language: sentences::Language) -> Who {
    match party {
        Party::Alfonso { name, id } => Who::Fonso(name.clone(), id.clone()),
        Party::Worker { kind } => Who::Worker(kind.clone()),
        Party::Mark(items::Mark::Mail, _) => Who::Mail,
        Party::Mark(mark, name) => Who::Other(mark.name(language), name.clone()),
    }
}

fn letter(
    arrival: &Arrival,
    around: &dyn Around,
    sent: Option<&PeerThread>,
    language: sentences::Language,
) -> Letter {
    let peer = match &arrival.reading.opens {
        ArrivalOpens::Conversation { from, message, .. } => Some(PeerThread {
            other: from.clone(),
            message: (!message.is_empty()).then(|| message.clone()),
        }),
        _ => sent.cloned(),
    };
    Letter {
        key: arrival.id.clone(),
        from: who(&arrival.from, language),
        to: arrival.to.as_ref().map(|party| who(party, language)),
        subject: arrival.subject.clone(),
        lead: arrival.lead.clone(),
        words: if matches!(arrival.from, Party::Mark(items::Mark::Mail, _)) {
            // An address can contain Markdown punctuation. Never parse it as a link.
            Written {
                blocks: vec![phone_words::Numbered {
                    number: 1,
                    block: phone_words::Block::Paragraph(phone_words::StyledText::plain(
                        &arrival.text,
                    )),
                }],
                of: None,
            }
        } else {
            written(&arrival.text, around)
        },
        time: arrival.time.clone(),
        urgent: arrival.urgent,
        ended: arrival.ended.as_ref().map(remark),
        status: arrival.status.as_ref().map(remark),
        opens: arrival.reading.opens.clone(),
        peer,
    }
}

fn question(card: &AskCard, language: sentences::Language) -> Question {
    let question = one_line(&card.question, Tags::None, &[]).text;
    let heading = match card.stub {
        true => AskCard {
            question: question.clone(),
            ..card.clone()
        }
        .stub_line(language),
        false => card.heading(language),
    };
    Question {
        id: card.opens.as_ref().map(|opens| opens.ask.clone()),
        heading,
        question,
        is_earlier: card.stub,
        count: card.count.clone(),
        answers: card.answers.clone(),
        waits: card.open,
        stands: card.stands.clone(),
    }
}

fn picture(sent: &Sent) -> Picture {
    let media = &sent.media;
    let video = media.video.as_ref();
    Picture {
        kind: media.kind.clone(),
        name: media.title.clone().or_else(|| media.name.clone()),
        mime: media.mime.clone(),
        bytes: media.byte_count,
        size: video
            .map(|video| (video.width, video.height))
            .or(media.width.zip(media.height)),
        length: video
            .and_then(|video| video.duration_ms)
            .and_then(|length| length.try_into().ok()),
        url: media.url.clone(),
        artifact: media.artifact.clone(),
        opens: media.artifact.clone().map(|id| {
            Box::new(FileOpens {
                by: FileKey::Artifact {
                    id,
                    message: sent.message.clone(),
                },
                name: media.title.clone().or_else(|| media.name.clone()),
                mime: media.mime.clone(),
            })
        }),
        note: sent.note.clone(),
    }
}

#[cfg(test)]
mod tests {
    use alfonso_chat::ask_calls::Recipient;

    use super::*;

    /// All words are those of the rules that this app shares with the computer's (`alfonso_chat`).
    #[test]
    fn a_question_says_whom_the_fonso_asked() {
        let card = |recipient: Option<Recipient>, open, stub| AskCard {
            id: "call".into(),
            opens: None,
            wake_words: None,
            recipient,
            question: "Which **build**\nshall I take?".into(),
            stub,
            count: None,
            answers: Vec::new(),
            open,
            stands: String::new(),
        };
        let ada = Recipient {
            agent: Some("ada".into()),
            name: Some("Ada".into()),
        };
        let heading = |card: &AskCard| question(card, sentences::Language::English).heading;
        assert_eq!(heading(&card(None, Some(true), false)), "Asks you");
        assert_eq!(heading(&card(None, None, false)), "Asks you");
        assert_eq!(heading(&card(None, Some(false), false)), "Asked you");
        assert_eq!(
            heading(&card(Some(ada.clone()), Some(false), false)),
            "Asked Ada"
        );
        let earlier = question(
            &card(Some(ada), Some(false), true),
            sentences::Language::English,
        );
        assert_eq!(earlier.question, "Which build shall I take?");
        assert_eq!(earlier.heading, "Asked Ada: Which build shall I take?");
        let earlier = question(&card(None, None, true), sentences::Language::English);
        assert_eq!(earlier.heading, "Asked you: Which build shall I take?");
    }
}
