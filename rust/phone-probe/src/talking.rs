//! What the commands in a chat do: writing, what the page offers for a message, and going somewhere.

use std::time::{Duration, Instant};

use phone_core::chat_outbox::{MessageId, State};
use phone_core::phone_changes::{Done, Stop, Tap};
use phone_core::phone_chat::{Edge, Goal, Key, Level, Looking, Place, Row, Says, Stands, Window};
use phone_core::{
    CommandId, ComputerKey, End as Ended, Field, FonsoId, Kind, OnChat, OnMessage, PageInput,
    ToFonso,
};
use serde_json::json;

use crate::attached::Attaching;
use crate::calling::Calling;
use crate::chat::{Chat, is_complete};
use crate::deeds::Showing;
use crate::lines::{self, Call, End, GoTo, PageName, Refusal, Speak, Speech, Way, Write};
use crate::phone::{Phone, refusal_code};
use crate::rows::{reason, stands};
use crate::shown::{code, page};
use crate::speaking::Speaking;
use phone_core::chat_outbox::Command;

/// So many rows are on a screen here. The core reads on when the first or the last of them is near an edge.
const SCREEN: usize = 10;

/// A page that has nothing new to say after a change says nothing at all. After so long nobody waits for it any more.
const NOTHING_CHANGES: Duration = Duration::from_secs(1);

/// A command in the chat of a Fonso. It brings the chat to the screen first, if it isn't there.
pub struct Talking {
    fonso: String,
    shows: Showing,
    does: Does,
}

enum Does {
    Write(Writing),
    Speak(Speaking),
    Call(Calling),
    Message {
        id: String,
        what: OnMessage,
        /// The command that does it.
        command: Option<CommandId>,
        /// How the message stood before. Until the page has something else, it says nothing about what has come of it.
        before: Option<State>,
        /// A message that waits at its computer has to be let go by that one first.
        from_there: Option<FromThere>,
        follows: Option<Following>,
    },
    Stop(Option<CommandId>),
    Scroll(Way, Option<Key>),
    GoTo(GoTo, Option<Looks>),
    /// The level, and the moment at which nobody waits for it any more.
    Level(Level, Option<Instant>),
}

/// How far it is with a message that waits at its computer.
struct FromThere {
    /// The page has said that it's being taken back.
    was_under_way: bool,
    /// The page can still say how the last try has ended. After this moment it's about this one.
    old_until: Instant,
}

/// A message that is looked for.
pub struct Looks {
    /// So often the page had gone somewhere before.
    moves: u64,
    /// What the page still says of the last one that was looked for.
    old: Option<Looking>,
}

impl Looks {
    /// Before the page is told to look for it.
    pub fn begins(chat: &Chat) -> Self {
        let looking = chat.facts.looking;
        let is_old = matches!(looking, Looking::Gone | Looking::Failed);
        Self {
            moves: chat.moves,
            old: is_old.then_some(looking),
        }
    }

    /// Ends when the page has gone to the message, or can't.
    pub fn arrives(&mut self, chat: &Chat) -> Option<End> {
        let looking = chat.facts.looking;
        if self.old != Some(looking) {
            self.old = None;
        }
        if chat.moves > self.moves
            && let Some(Place::Row { key, .. }) = &chat.place
        {
            return Some(Ok(json!({ "row": &**key })));
        }
        let why = match looking {
            _ if self.old.is_some() => return None,
            Looking::Gone => "gone",
            Looking::Failed => "failed",
            Looking::No | Looking::Looks => return None,
        };
        Some(Err(Refusal::new(why, "the page can't go to this message")))
    }
}

/// Writing a message.
struct Writing {
    text: String,
    files: Vec<String>,
    step: Step,
}

enum Step {
    /// Another command is at the field.
    Waits,
    /// It's looked up what stands in the field.
    Reads(CommandId, FonsoId, Option<ComputerKey>),
    /// With the edition of the words that stood there.
    Attaches(Attaching, FonsoId, u32),
    Sends(CommandId),
    Goes(Following),
}

/// Follows a message to its place in the chat.
struct Following {
    /// Its id. Later ones are found by it, too.
    id: String,
    told: Option<(&'static str, Option<String>)>,
    /// The page has had its row.
    was_seen: bool,
}

/// The id under which a message goes that is sent with this command.
fn message_id(command: CommandId) -> String {
    format!("{command:016x}")
}

fn on_the_page(phone: &mut Phone, input: OnChat) {
    let number = phone.pages.chat.as_ref().and_then(|chat| chat.number);
    if let Some(number) = number {
        if let OnChat::ToEnd = input {
            phone.goes_on_from_the_hit();
        }
        phone.command(Kind::OnPage(number, PageInput::Chat(input)));
    }
}

/// The person's finger leaves these rows on the screen.
fn sees(phone: &mut Phone, first: usize, is_at_end: bool) {
    let rows = phone.pages.chat.as_ref().map(|chat| &chat.rows[..]);
    let rows = rows.unwrap_or_default();
    let last = (first + SCREEN).min(rows.len()).saturating_sub(1);
    let Some((first, last)) = rows.get(first).zip(rows.get(last)) else {
        return;
    };
    let window = Window {
        first: first.key.clone(),
        offset: 0,
        last: last.key.clone(),
        is_at_end,
        by_hand: true,
    };
    on_the_page(phone, OnChat::Sees(window));
}

impl Following {
    fn new(id: String) -> Self {
        Self {
            id,
            told: None,
            was_seen: false,
        }
    }

    /// Tells how the message stands when that is news. Ends when it's in its place in the chat, or when it doesn't go by itself any
    /// more.
    fn goes_on(&mut self, chat: &Chat, id: u64) -> Option<End> {
        let Some(row) = chat.message(&self.id) else {
            // While the page shows another part of the chat, the message is only out of sight.
            if self.was_seen && chat.is_at_the_end() {
                let why = Refusal::new("gone", "another command or device has ended it");
                return Some(Err(why.with("message_id", &*self.id)));
            }
            return None;
        };
        self.was_seen = true;
        let is = stands(row)?;
        let (why, its_code) = reason(row);
        let said = Some((is, why.clone()));
        if self.told != said {
            self.told = said;
            self.tells(id, is, why.as_deref());
        }
        match is {
            "arrived" => Some(Ok(json!({"message": self.id, "row": &*row.key}))),
            "stopped" => {
                let message = "it doesn't go by itself any more";
                let refusal = Refusal::new("stopped", message).with("message_id", &*self.id);
                Some(Err(refusal.with("why", why).with("its_code", its_code)))
            }
            _ => None,
        }
    }

    fn tells(&self, id: u64, is: &str, why: Option<&str>) {
        let mut message = json!({"id": self.id, "is": is});
        if let Some(why) = why {
            message["why"] = why.into();
        }
        lines::tell(id, json!({ "message": message }));
    }
}

fn no_such_message() -> Option<End> {
    let message = "the page has no message with this id";
    Some(Err(Refusal::new("no_such_message", message)))
}

impl Talking {
    fn new(fonso: String, does: Does) -> Self {
        let name = PageName::Chat {
            fonso: fonso.clone(),
            level: None,
            words: None,
        };
        Self {
            fonso,
            shows: Showing::new(name),
            does,
        }
    }

    pub fn write(write: Write) -> Self {
        let Write { fonso, text, files } = write;
        let step = Step::Waits;
        Self::new(fonso, Does::Write(Writing { text, files, step }))
    }

    pub fn speak(speak: Speak) -> Self {
        Self::new(speak.fonso, Does::Speak(Speaking::says(speak.file)))
    }

    pub fn speech(speech: Speech) -> Self {
        Self::new(speech.fonso, Does::Speak(Speaking::about(speech.what)))
    }

    pub fn call(call: Call) -> Self {
        Self::new(call.fonso, Does::Call(Calling::new(call.costs_money)))
    }

    pub fn message(fonso: String, id: String, what: OnMessage) -> Self {
        let does = Does::Message {
            id,
            what,
            command: None,
            before: None,
            from_there: None,
            follows: None,
        };
        Self::new(fonso, does)
    }

    pub fn stop(fonso: String) -> Self {
        Self::new(fonso, Does::Stop(None))
    }

    pub fn scroll(fonso: String, to: Way) -> Self {
        Self::new(fonso, Does::Scroll(to, None))
    }

    pub fn go_to(fonso: String, to: GoTo) -> Self {
        Self::new(fonso, Does::GoTo(to, None))
    }

    pub fn level(fonso: String, level: Level) -> Self {
        Self::new(fonso, Does::Level(level, None))
    }

    /// What the script has to know when the time is over: which message it is, and how it stands. It still goes on.
    pub fn in_the_end(&self, phone: &Phone, why: Refusal) -> Refusal {
        let following = match &self.does {
            Does::Write(Writing {
                step: Step::Goes(following),
                ..
            }) => Some(following),
            Does::Message { follows, .. } => follows.as_ref(),
            _ => None,
        };
        match (&self.does, following) {
            (Does::Write(_) | Does::Message { .. }, following) => {
                let id = following.map(|its| &*its.id);
                let chat = phone.pages.chat_of(&self.fonso);
                let row = id.and_then(|id| chat?.message(id));
                let is = row.and_then(stands);
                why.with("message_id", id).with("is", is)
            }
            (Does::Speak(speaking), _) => why.with("strip", speaking.stands()),
            (Does::Call(calling), _) => {
                calling.is_given_up(phone);
                why.with("call", calling.stands())
            }
            _ => why.with("page", page(&phone.pages, &self.shows.name)),
        }
    }

    pub fn goes_on(
        &mut self,
        phone: &mut Phone,
        id: u64,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<End> {
        phone.goes_back_to_the_chat(&self.fonso);
        if let Err(why) = self.shows.is_there(phone)? {
            return Some(Err(why));
        }
        match &mut self.does {
            Does::Write(writing) => writing.goes_on(phone, id, &self.fonso),
            Does::Speak(speaking) => speaking.goes_on(phone, id, &self.fonso, now, at),
            Does::Call(calling) => calling.goes_on(phone, &self.fonso),
            Does::Message {
                id: message,
                what,
                command,
                before,
                from_there,
                follows,
            } => {
                if let Some(follows) = follows {
                    let chat = phone.pages.chat_of(&self.fonso)?;
                    let row = chat.message(&follows.id).or_else(|| chat.message(message));
                    if before.is_some() && state_of(row?) == before.as_ref() {
                        return None;
                    }
                    *before = None;
                    if chat.message(&follows.id).is_none() {
                        follows.id.clone_from(message);
                    }
                    return follows.goes_on(chat, id);
                }
                let Some(sent) = *command else {
                    let chat = phone.pages.chat_of(&self.fonso)?;
                    let Some(row) = chat.message(message).cloned() else {
                        return chat.is_settled().then(no_such_message)?;
                    };
                    *before = state_of(&row).cloned();
                    if waits_there(&row) {
                        *from_there = Some(FromThere {
                            was_under_way: false,
                            old_until: now + NOTHING_CHANGES,
                        });
                    }
                    return match does_with(phone, &row, *what) {
                        Ok(its) => {
                            *command = Some(its);
                            None
                        }
                        Err(why) => Some(Err(why)),
                    };
                };
                if sent == ON_THE_PAGE {
                    let chat = phone.pages.chat_of(&self.fonso)?;
                    if let Some(row) = chat.message(message)
                        && let Some(there) = from_there
                    {
                        if *what == OnMessage::Edit && has_been_let_go(row) {
                            // As the app does it: the second "Edit" puts the words into the field.
                            let row = row.clone();
                            *from_there = None;
                            return match does_with(phone, &row, *what) {
                                Ok(its) => {
                                    *command = Some(its);
                                    None
                                }
                                Err(why) => Some(Err(why)),
                            };
                        }
                        if let Some(why) = there.stays(row, now, at) {
                            return Some(Err(why));
                        }
                    }
                    return ends_with_its_row(chat, message);
                }
                match phone.take_end(sent)? {
                    Ended::Done if *what == OnMessage::SendAgain => {
                        *follows = Some(Following::new(message_id(sent)));
                        None
                    }
                    Ended::Done => {
                        // The answer can be faster than the page, and the next command goes by what the page has.
                        *command = Some(ON_THE_PAGE);
                        let chat = phone.pages.chat_of(&self.fonso)?;
                        ends_with_its_row(chat, message)
                    }
                    end => {
                        let why = Refusal::new(refusal_code(&end), "it wasn't done");
                        Some(Err(why))
                    }
                }
            }
            Does::Stop(command) => stops(phone, &self.fonso, command),
            Does::Scroll(to, first) => scrolls(phone, &self.fonso, *to, first),
            Does::GoTo(to, looks) => goes_to(phone, &self.fonso, to, looks),
            Does::Level(level, asked) => {
                phone.pages.chat_of(&self.fonso)?;
                let until = *asked.get_or_insert_with(|| {
                    on_the_page(phone, OnChat::Shows(*level));
                    now + NOTHING_CHANGES
                });
                let chat = phone.pages.chat_of(&self.fonso)?;
                // The first batch can be one that only says that more has to be read.
                let is_there = chat.facts.level == *level && is_complete(chat);
                if now < until && !is_there {
                    *at = Some(until);
                    return None;
                }
                page(&phone.pages, &self.shows.name).map(Ok)
            }
        }
    }
}

/// Stops the reply that the page names, if there is one.
fn stops(phone: &mut Phone, fonso: &str, command: &mut Option<CommandId>) -> Option<End> {
    let Some(sent) = *command else {
        let facts = &phone.pages.chat_of(fonso)?.facts;
        let Some(its) = facts.stops.clone() else {
            let message = "the page offers no reply to stop";
            return (facts.is_current).then(|| Err(Refusal::new("nothing_to_stop", message)));
        };
        let on = phone.pages.fonso_named(fonso)?.on.clone();
        let tap = Tap::Stop(Stop {
            harness: its.harness,
            session: its.session,
            run: its.run,
        });
        *command = Some(phone.asks(on, Kind::Tap(tap)));
        return None;
    };
    Some(match phone.take_end(sent)? {
        Ended::Did(Done::Stopped { was_running }) => Ok(json!({ "was_running": was_running })),
        end => Err(Refusal::new(refusal_code(&end), "it wasn't stopped")),
    })
}

impl FromThere {
    /// Why a message of another device is still there after its "Delete".
    fn stays(&mut self, row: &Row, now: Instant, at: &mut Option<Instant>) -> Option<Refusal> {
        let Says::Person(person) = &row.says else {
            return None;
        };
        let message = "the message is still there";
        if person.stands == Stands::Sent {
            return Some(Refusal::new("has_arrived", message));
        }
        self.was_under_way |= person.is_taken_back;
        let why = person.stays?;
        if self.was_under_way || now >= self.old_until {
            return Some(Refusal::new(code(&why), message));
        }
        *at = Some(self.old_until);
        None
    }
}

/// Whether the message waits at its computer.
fn waits_there(row: &Row) -> bool {
    match &row.says {
        Says::Own(own) => matches!(own.state, State::Taken { .. }),
        Says::Person(person) => person.stands == Stands::Waiting,
        _ => false,
    }
}

/// Whether the computer has let go of the message, which still has its words.
fn has_been_let_go(row: &Row) -> bool {
    matches!(&row.says, Says::Own(own) if matches!(own.state, State::Stopped { .. }) && own.offers(Command::Edit))
}

fn state_of(row: &Row) -> Option<&State> {
    match &row.says {
        Says::Own(own) => Some(&own.state),
        _ => None,
    }
}

/// In the place of a command's number: only the page says what has come of it.
const ON_THE_PAGE: CommandId = 0;

/// The end of a command that deletes a message or takes it back: it comes when the message has no row any more.
fn ends_with_its_row(chat: &Chat, message: &str) -> Option<End> {
    let is_gone = chat.is_settled() && chat.message(message).is_none();
    is_gone.then(|| Ok(json!({ "message": message })))
}

/// Does something with a message, if its row offers it.
fn does_with(phone: &mut Phone, row: &Row, what: OnMessage) -> Result<CommandId, Refusal> {
    let is_offered = match &row.says {
        Says::Own(own) => own.offers(match what {
            OnMessage::Edit => Command::Edit,
            OnMessage::SendAgain => Command::SendAgain,
            OnMessage::Delete => Command::Delete,
            OnMessage::TryNow => Command::TryNow,
        }),
        Says::Person(person) => match what {
            OnMessage::Edit => matches!(person.stands, Stands::Failed | Stands::Unknown),
            OnMessage::Delete => person.offers_delete,
            OnMessage::SendAgain | OnMessage::TryNow => false,
        },
        _ => false,
    };
    if !is_offered {
        let why = Refusal::new("not_offered", "the page doesn't offer this now");
        return Err(why.with("is", stands(row)));
    }
    Ok(match &row.says {
        Says::Own(own) => {
            let id = MessageId::new(own.id.as_str());
            phone.asks(None, Kind::OnMessage(id, what))
        }
        _ => {
            on_the_page(phone, OnChat::TakesBack(row.key.clone()));
            ON_THE_PAGE
        }
    })
}

impl Writing {
    fn goes_on(&mut self, phone: &mut Phone, id: u64, named: &str) -> Option<End> {
        loop {
            match &mut self.step {
                Step::Waits => {
                    if phone.field.is_some_and(|its| its != id) {
                        return None;
                    }
                    phone.field = Some(id);
                    let row = phone.pages.fonso_named(named)?;
                    let (fonso, on) = (row.fonso.clone(), row.on.clone());
                    let reads = Kind::ReadDraft(Field::Fonso(fonso.clone()));
                    self.step = Step::Reads(phone.asks(None, reads), fonso, on);
                }
                Step::Reads(command, fonso, on) => {
                    let (before, edition) = match phone.take_end(*command)? {
                        Ended::Draft(field) => {
                            let files = field.files.into_iter().map(|file| file.id);
                            (files, field.edition)
                        }
                        end => {
                            let message = "the app can't read what stands in the field";
                            return Some(Err(Refusal::new(refusal_code(&end), message)));
                        }
                    };
                    let field = Field::Fonso(fonso.clone()).into();
                    let files = std::mem::take(&mut self.files);
                    if on.is_none() && !files.is_empty() {
                        let message = "nobody knows on which paired computer this Fonso is";
                        return Some(Err(Refusal::new("no_computer", message)));
                    }
                    let attaching = Attaching::new(field, on.clone(), files, before.collect());
                    self.step = Step::Attaches(attaching, fonso.clone(), edition);
                }
                Step::Attaches(attaching, fonso, edition) => {
                    if let Err(why) = attaching.goes_on(phone, id)? {
                        return Some(Err(why));
                    }
                    let message = ToFonso {
                        edition: *edition,
                        fonso: fonso.clone(),
                        text: std::mem::take(&mut self.text),
                        files: std::mem::take(&mut attaching.files),
                    };
                    self.step = Step::Sends(phone.asks(None, Kind::Send(message)));
                }
                Step::Sends(command) => {
                    let end = phone.take_end(*command)?;
                    phone.field = None;
                    if end != Ended::Done {
                        let message = "the app doesn't send this";
                        return Some(Err(Refusal::new(refusal_code(&end), message)));
                    }
                    let mut following = Following::new(message_id(*command));
                    // It's on the storage now, and goes also after this program was killed. The script has to know its id for that.
                    following.told = Some(("on_its_way", None));
                    following.tells(id, "on_its_way", None);
                    self.step = Step::Goes(following);
                    // The page that is here can be from before the message.
                    return None;
                }
                Step::Goes(following) => {
                    return following.goes_on(phone.pages.chat_of(named)?, id);
                }
            }
        }
    }
}

/// Scrolls one screen further at a time, until there is more than before or nothing more.
fn scrolls(phone: &mut Phone, named: &str, to: Way, first: &mut Option<Key>) -> Option<End> {
    let chat = phone.pages.chat_of(named)?;
    if !chat.is_settled() {
        return None;
    }
    let (count, edge) = match to {
        Way::Older => (0, chat.facts.above),
        Way::Newer | Way::End => (chat.rows.len(), chat.facts.below),
    };
    let ends = |new: usize| -> Option<End> {
        let above = code(&chat.facts.above);
        let below = code(&chat.facts.below);
        Some(Ok(
            json!({"new_rows": new, "above": above, "below": below, "rows": chat.rows.len()}),
        ))
    };
    let Some(begun) = first else {
        let row = match to {
            Way::Older => chat.rows.first(),
            Way::Newer | Way::End => chat.rows.last(),
        };
        let Some(row) = row else { return ends(0) };
        *first = Some(row.key.clone());
        let is_whole = edge == Edge::Whole;
        let end = is_whole.then(|| ends(0));
        let from = count.saturating_sub(SCREEN);
        match to {
            Way::Older => sees(phone, 0, false),
            Way::Newer | Way::End if is_whole => sees(phone, from, true),
            Way::Newer => sees(phone, from, false),
            Way::End => on_the_page(phone, OnChat::ToEnd),
        }
        return end?;
    };
    let place = chat.rows.iter().position(|row| row.key == *begun);
    let new = match (to, place) {
        // The page shows another part of the chat by now.
        (_, None) => chat.rows.len(),
        (Way::Older, Some(place)) => place,
        (Way::Newer | Way::End, Some(place)) => chat.rows.len() - 1 - place,
    };
    let is_done = match to {
        Way::End => edge == Edge::Whole,
        Way::Older | Way::Newer => new > 0 || edge == Edge::Whole,
    };
    is_done.then(|| ends(new))?
}

fn goes_to(phone: &mut Phone, named: &str, to: &GoTo, looks: &mut Option<Looks>) -> Option<End> {
    let chat = phone.pages.chat_of(named)?;
    let message = match to {
        GoTo::Row { row } => {
            let Some(place) = chat.rows.iter().position(|its| *its.key == **row) else {
                let message = "the page has no row with this key";
                let why = || Err(Refusal::new("no_such_row", message));
                return chat.is_settled().then(why);
            };
            sees(phone, place, false);
            return Some(Ok(json!({ "row": row })));
        }
        GoTo::Message { message } => message.clone(),
    };
    if let Some(looks) = looks {
        return looks.arrives(chat);
    }
    *looks = Some(Looks::begins(chat));
    let sent = None;
    let goal = Goal::Message { message };
    on_the_page(phone, OnChat::LookFor { goal, sent });
    None
}

/// How a message stands on this page, for a script that waits for it.
pub fn message_is(chat: &Chat, id: &str) -> Option<&'static str> {
    chat.message(id).and_then(stands)
}

/// The words of a chat, row by row, for a script that waits for some.
pub fn says(chat: &Chat, words: &str, kind: Option<&str>) -> bool {
    chat.rows.iter().any(|row| {
        let is_kind = kind.is_none_or(|kind| kind == code(&row.says));
        is_kind && crate::rows::text(row).is_some_and(|text| text.contains(words))
    })
}
