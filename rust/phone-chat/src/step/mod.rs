//! The page of one step of the work: what the Fonso has asked a tool to do, and what came of it.
//!
//! It opens with what the row knows. Then the message is read whole, because the chat's own copy has shortened arguments and
//! only the size of the output. While a command runs, its output comes from Agent Foundational Toolkit instead.
//!
//! The shared rules know all calls of the chat and their order. `calls` is one of them, `first` makes what stands at the top, `change` the
//! lines of a changed file, `drawn` has what stands in the place of all that, the page of the tool, and `beside` asks for what
//! that page needs besides. What follows a command, and what gives the screen the lines that it shows, are in `phone-shells`, because the
//! page of a Fonso's commands needs the same.

mod beside;
mod calls;
mod change;
mod drawn;
mod first;

use std::collections::BTreeMap;
use std::sync::Arc;

use alfonso_chat::clock::Zone;
use alfonso_chat::files::{chat_file_name, is_picture};
use alfonso_chat::list::messages::{Call as Told, Messages};
use alfonso_chat::list::shared::Held;
use alfonso_chat::list::shown::Place;
use alfonso_chat::list::thing::Outside as _;
use alfonso_chat::rows::ending::stored_failed;
use alfonso_chat::rows::items::Entry;
use alfonso_chat::rows::steps::{Parts, Thing};
use alfonso_chat::transcript::{Part, ToolFile, exact_message, exact_params};
use phone_display::{Media, Works};
use phone_documents::{Picture, PictureKey};
use phone_shells::{Body, Printed, Shell, Shells, as_lines};
pub use phone_shells::{
    Changed as How, Copied, End, Head, StepLine, StepLines, Text, TextId, What,
};
use serde_json::{Value, json};

pub use self::beside::DetailState;
use self::beside::{Asks, Beside};
use self::calls::{Name, arguments_of, own_row, part_of, size_of, tool_of};
pub(crate) use self::drawn::Around;
pub use self::drawn::{Conversation, PassedOn, SpokenLine, StepPage};
pub use self::first::{Change as FileChange, Field, First};
use crate::asking::{self, Refused, Watch};
use crate::events::{Address, Failure, Millis, Number, OfAWork, PageId, Service};
use crate::facts::NamedFonso;
use crate::known::Known;
use crate::names;
use crate::rows::{Call, CallState, File, FileOpens, call_of};
use crate::turn::{Pause, Turn};

const SECOND: Millis = 1_000;

/// So long the whole call may take, each of the two times that it's asked for.
const PATIENCE: Millis = 20 * SECOND;

/// The page is drawn anew at most this often, however fast a command prints.
const DRAWN: Millis = 250;

/// A command whose result is stored can still be called running for a moment, because the two are told on two ways. Only
/// after this long it's one that goes on in the background.
const SETTLES: Millis = 2 * SECOND;

/// After a command has ended, its result is stored a moment later. So often it's looked for, unless the chat says first
/// that it's there.
const LOOKS: u32 = 4;

/// A watch that has stood for so long was fine, whatever ended it.
const STOOD: Millis = 10 * SECOND;

/// What the person does on the page of a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepAct {
    /// A tap on the row of a call opens its page. If one is open, it shows this call from now on.
    Open {
        /// The name of the call, from its row ([`Call::call`]).
        call: String,
    },
    /// The arrow to the next call.
    Next,
    /// The arrow to the call before this one.
    Before,
    /// "Try again".
    Again,
    /// The page was closed. Nothing is asked for it any more.
    Closed,
}

/// The page of a step, as it is now. Its long texts are asked for by their names, with
/// [`Chats::step_lines`](crate::Chats::step_lines).
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// The call, by the name that its row had when the page came to it. While it's the same one, the page is the same, and
    /// the person's place in its texts stays.
    pub call: Arc<str>,
    /// Which one of the chat's calls it is, counted from one, and how many there are. None when the chat doesn't hold it any
    /// more.
    pub place: Option<(u32, u32)>,
    /// There is one before it.
    pub has_before: bool,
    /// There is one after it.
    pub has_next: bool,
    /// The tool's own name.
    pub tool: String,
    /// What its row says. A command that goes on in the background says so here and not in the chat, because only Code
    /// Tools knows.
    pub row: Call,
    /// How the whole call stands.
    pub whole: Whole,
    /// What it was asked to do.
    pub first: First,
    /// Something of [`first`](Self::first) was shortened on its way to the phone. By how much isn't known.
    pub is_shortened: bool,
    /// What came of it.
    pub output: Option<Printing>,
    /// How large the output is, as long as it isn't here.
    pub size: Option<u64>,
    /// How the command has ended, if Agent Foundational Toolkit has said it.
    pub end: Option<End>,
    /// Pictures that the call has given back. `phone-documents` loads them by these names.
    pub pictures: Vec<Picture>,
    /// Everything else that it has given back.
    pub files: Vec<File>,
    /// What stands in the place of all this. For a message of a module, and for a voice call, there's little else.
    pub page: StepPage,
    /// How the detail stands that the maker's page shows. The page comes without it when it takes long, and once more with it.
    pub detail: DetailState,
    /// The Fonsos that the maker's page shows, each once. Each is drawn with its creature.
    pub fonsos: Arc<[NamedFonso]>,
}

impl Step {
    /// All texts of the page whose lines can be asked for, from the top to the bottom.
    pub fn texts(&self) -> Vec<&Text> {
        let mut texts = match &self.first {
            First::Nothing | First::Read { .. } => Vec::new(),
            First::Command { command, about, .. } => about.iter().chain([command]).collect(),
            First::Change(change) => vec![&change.lines],
            First::Fields(fields) => fields.iter().map(|field| &field.value).collect(),
            First::Arguments(text) => vec![text],
        };
        texts.extend(self.output.as_ref().map(|output| &output.text));
        texts
    }
}

/// How the whole call stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Whole {
    /// It's being read. The page shows what the chat holds.
    #[default]
    Reading,
    /// This is it.
    Here,
    /// Its result isn't stored, or not yet. It comes by itself. If the call has ended long ago, there will be none.
    NotStored,
    /// It couldn't be read, so this is what the chat holds. [`StepAct::Again`] tries it once more, and so does the page
    /// itself when the computer is back or the chat's copy of the call changes.
    Failed,
}

/// The output of a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Printing {
    /// The text.
    pub text: Text,
    /// Where it's from.
    pub from: Origin,
    /// So many bytes were printed before the first line that is here.
    pub earlier: u64,
    /// The call failed, and this says why.
    pub has_failed: bool,
    /// The page has shown the output of the running command until now, and this is the stored one. What was line `n` is line
    /// `n + shift` from here on. A list that holds a line in its place goes there.
    pub shift: i64,
}

/// Where an output is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// It's stored with the call, as the Fonso has read it.
    Stored,
    /// The command prints it, and Agent Foundational Toolkit tells it.
    Running,
    /// The screen of a program that draws on a whole one.
    Screen,
}

/// The whole call, once it was read.
#[derive(Debug)]
struct Exact {
    has_failed: bool,
    pictures: Vec<Picture>,
    files: Vec<File>,
    shift: i64,
    /// The arguments, the output and what else came back, for the page of the tool's maker.
    input: Option<Arc<Value>>,
    output: Option<Arc<str>>,
    media: Vec<Media>,
    /// How it has ended, in the word of its runner.
    status: Option<String>,
}

/// What the chat's copy of a call said when the whole one was asked for. When it says something else, asking again helps.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Copy {
    message: String,
    ordinal: u64,
    has_ended: bool,
    size: Option<u64>,
}

/// The chat whose calls the page goes through.
#[derive(Clone, Copy)]
pub(crate) struct Source<'a> {
    pub held: &'a Held,
    /// Rises whenever something in `held` has changed.
    pub revision: u64,
    /// Which part of the chat its page shows.
    pub place: Place<'a>,
    /// What the rows of the page are made from.
    pub parts: Option<&'a Parts>,
    /// Where it can be asked about.
    pub at: Option<&'a Address>,
    /// What the Fonso of the chat is called.
    pub speaker: &'a str,
    /// The work whose transcript the chat is, if it's one.
    pub work: Option<&'a OfAWork>,
    /// The names of the others.
    pub known: &'a Known,
    /// The time of day, and in which zone it's written.
    pub now: i64,
    pub zone: Zone,
    pub language: sentences::Language,
}

impl Source<'_> {
    /// What the row of a call says, also when a line stands for it.
    fn row(&self, call: Told) -> Call {
        let key =
            alfonso_chat::list::thing::key(call.entry, alfonso_chat::list::shared::Kind::Call);
        let part = self.parts.and_then(|parts| parts.get(&key));
        let name_of = |fonso: &str| self.known.name(fonso);
        let ask_to = self.known.ask_to(self.work);
        match part.map(|part| &part.what) {
            Some(Thing::Entry(entry)) => match &**entry {
                Entry::Call(row) => call_of(row, &phone_words::Alone, calls::is_unanswered(&call)),
                _ => own_row(call, &ask_to, &name_of, self.language),
            },
            _ => own_row(call, &ask_to, &name_of, self.language),
        }
    }
}

/// One call, and what the page has of it.
#[derive(Debug)]
struct Shown {
    /// The name of its entry.
    call: Arc<str>,
    name: Name,
    /// Where it stands among the calls, counted from one, or stood when the chat still held it.
    number: usize,
    /// The calls beside it, by their entries.
    before: Option<String>,
    after: Option<String>,
    is_held: bool,
    tool: String,
    row: Call,
    size: Option<u64>,
    has_failed: bool,
    has_ended: bool,
    copy: Option<Copy>,

    whole: Whole,
    /// It's to be asked for as soon as that is possible.
    is_due: bool,
    /// An answer was lost already.
    is_second: bool,
    /// How often it was looked for after the command's end, and when next.
    looks: u32,
    look_at: Option<Millis>,
    /// The call has ended and its message isn't stored yet. So long that is waited for.
    stored_until: Option<Millis>,
    /// It was waited for in vain.
    is_given_up: bool,
    pause: Pause,
    exact: Option<Exact>,

    first: First,
    is_shortened: bool,
    /// The first part is made from the whole arguments, so nothing better comes.
    is_first_whole: bool,
    /// The whole arguments as they were written, once they were read. The message can be stored while its call still runs, and then
    /// they are here before the result.
    arguments: Option<Arc<str>>,
    /// From how much of the arguments it's made: their length, and in which form they came.
    seen: Option<(Option<usize>, bool, bool, bool)>,
    texts: BTreeMap<TextId, Body>,
    /// The last number that a text of the page has got.
    last_name: u64,

    printed: Printed,
    task: Option<String>,
    folder: Option<String>,
    output_watch: Option<Watch>,
    /// Agent Foundational Toolkit doesn't give this output.
    is_silent: bool,
    output_again_at: Option<Millis>,
    output_pause: Pause,
    /// Since when the result is stored while the command is called running.
    since: Option<Millis>,
    /// It goes on in the background, or did.
    is_behind: bool,
    is_running_behind: bool,

    /// It's no call but something else that has a page.
    other: Option<drawn::Other>,
    /// What the Fonso was called when the page was made.
    speaker: String,
    page: StepPage,
    fonsos: Arc<[NamedFonso]>,
    /// What the call itself calls them.
    names: BTreeMap<String, String>,
    /// What the cards know of it.
    told: Option<drawn::Told>,
    /// The pieces of work that its page was made with. It remembers which others the page has named.
    works: Works,
    /// Somebody was asked already for those that nobody knows.
    has_asked_for_works: bool,
    /// The page isn't given out before the cards have said how it looks.
    waits: bool,
    /// What the maker's page reads beside the call.
    beside: Beside,
    /// How often what the command prints was drawn.
    prints: u64,
}

impl Shown {
    /// The page of a voice call, or of a message of a module.
    fn of_other(entry: &str, new: (drawn::Other, Call), source: Source) -> Self {
        let mut shown = Self {
            whole: Whole::Here,
            is_due: false,
            has_ended: true,
            is_first_whole: true,
            ..Self::empty(entry, String::new(), new.1.clone())
        };
        shown.take_other(new, source);
        shown
    }

    fn new(call: Told, source: Source) -> Self {
        let tool = tool_of(call.part).to_owned();
        Self {
            name: Name::of(call.part),
            ..Self::empty(call.entry, tool, source.row(call))
        }
    }

    fn empty(entry: &str, tool: String, row: Call) -> Self {
        Self {
            call: entry.into(),
            name: Name::default(),
            number: 0,
            before: None,
            after: None,
            is_held: true,
            tool,
            row,
            size: None,
            has_failed: false,
            has_ended: false,
            copy: None,
            whole: Whole::Reading,
            is_due: true,
            is_second: false,
            looks: 0,
            look_at: None,
            stored_until: None,
            is_given_up: false,
            pause: Pause::default(),
            exact: None,
            first: First::Nothing,
            is_shortened: false,
            is_first_whole: false,
            arguments: None,
            seen: None,
            texts: BTreeMap::new(),
            last_name: 0,
            printed: Printed::default(),
            task: None,
            folder: None,
            output_watch: None,
            is_silent: false,
            output_again_at: None,
            output_pause: Pause::default(),
            since: None,
            is_behind: false,
            is_running_behind: false,
            other: None,
            speaker: String::new(),
            page: StepPage::Plain,
            fonsos: Arc::default(),
            names: BTreeMap::new(),
            told: None,
            works: Works::default(),
            has_asked_for_works: false,
            waits: false,
            beside: Beside::default(),
            prints: 0,
        }
    }

    /// The page of a call, or of something else that a row names. None when the chat doesn't hold it.
    fn of(entry: &str, messages: &Messages, source: Source) -> Option<Self> {
        if let Some(call) = messages.call(entry) {
            return Some(Self::new(call, source));
        }
        Some(Self::of_other(entry, source.other(entry)?, source))
    }

    fn make_first(&mut self, tool: &str, arguments: first::Arguments) {
        let folder = self.folder.as_deref();
        let asked = first::of(
            tool,
            arguments,
            folder,
            &mut self.texts,
            &mut self.last_name,
        );
        self.first = asked.first;
        self.is_shortened = asked.is_cut;
    }

    /// Gives a number to each text that the screen hasn't heard of.
    fn name_texts(&mut self) {
        let outputs = self.texts.values_mut().chain([&mut self.printed.body]);
        for body in outputs.filter(|body| body.name == 0) {
            self.last_name += 1;
            body.name = self.last_name;
        }
    }

    /// Takes over what the chat holds of the call, and says whether anything of it is new.
    fn take(&mut self, call: Told, source: Source) -> bool {
        let row = source.row(call);
        let (part, size) = (call.part, size_of(call.part));
        let (has_ended, has_failed) = (!call.runs, stored_failed(part));
        let copy = call.message.ordinal.map(|ordinal| Copy {
            message: call.message.message_id.clone(),
            ordinal,
            has_ended,
            size,
        });
        let is_new_copy = copy != self.copy;
        let mut is_new = is_new_copy
            || !self.is_held
            || row != self.row
            || size != self.size
            || has_ended != self.has_ended
            || has_failed != self.has_failed;
        // The arguments of a call grow while the Fonso writes them.
        let arguments = arguments_of(part, call.runs);
        let seen = (
            arguments.json.map(str::len),
            arguments.is_cut,
            arguments.input.is_some(),
            arguments.runs,
        );
        if !self.is_first_whole && (is_new_copy || self.seen != Some(seen)) {
            self.seen = Some(seen);
            self.tool = tool_of(part).to_owned();
            let before = std::mem::take(&mut self.first);
            let tool = self.tool.clone();
            self.make_first(&tool, arguments);
            is_new |= before != self.first;
        }
        if is_new_copy && self.whole != Whole::Here {
            self.is_due = true;
            self.is_second = false;
        }
        if copy.is_none() && self.whole != Whole::Here {
            // It's stored when the reply is, and only then it can be read.
            self.whole = Whole::NotStored;
        }
        self.name = Name::of(part);
        self.is_held = true;
        self.row = row;
        self.size = size;
        self.has_ended = has_ended;
        self.has_failed = has_failed;
        self.copy = copy;
        is_new
    }

    fn close_output(&mut self, turn: &mut Turn) {
        if let Some(watch) = self.output_watch.take() {
            watch.close(turn);
        }
    }

    /// Whether the page shows what the command prints, and not what is stored.
    fn shows_printed(&self) -> bool {
        self.printed.has_something()
            && (self.is_behind || self.exact.is_none() || self.since.is_some())
    }

    fn output(&self) -> Option<Printing> {
        let has_failed = self
            .exact
            .as_ref()
            .map_or(self.has_failed, |exact| exact.has_failed);
        if first::changes_files(&self.tool) && matches!(self.first, First::Change(_)) && !has_failed
        {
            // It would say what stands above already.
            return None;
        }
        if self.shows_printed() {
            return Some(Printing {
                text: self.printed.body.facts(TextId::Output),
                from: if self.printed.is_screen {
                    Origin::Screen
                } else {
                    Origin::Running
                },
                earlier: self.printed.earlier,
                has_failed: false,
                shift: 0,
            });
        }
        let body = self.texts.get(&TextId::Output)?;
        Some(Printing {
            text: body.facts(TextId::Output),
            from: Origin::Stored,
            earlier: 0,
            has_failed,
            shift: self.exact.as_ref().map_or(0, |exact| exact.shift),
        })
    }

    fn body(&self, id: TextId) -> Option<&Body> {
        if id == TextId::Output && self.shows_printed() {
            return Some(&self.printed.body);
        }
        self.texts.get(&id)
    }
}

/// The open page of a step, and what it goes through the network for.
pub(crate) struct Steps {
    pub page: PageId,
    /// The work whose transcript the page's chat is, if it's one.
    work: Option<OfAWork>,
    at: Option<Address>,
    /// The chat, told by its messages and their calls.
    messages: Messages,
    count: usize,
    shown: Shown,
    language: sentences::Language,
    asking: asking::Calls<Asks>,

    shells: Shells,
    shells_watch: Option<Watch>,
    /// Agent Foundational Toolkit isn't there, or doesn't tell a phone of commands.
    has_no_shells: bool,
    shells_again_at: Option<Millis>,
    shells_pause: Pause,

    is_new: bool,
    /// When the output was last drawn, and when it's drawn next.
    drawn: Option<Millis>,
    draw_at: Option<Millis>,
    /// The app is in the back, and nothing is asked for.
    is_resting: bool,
}

impl Steps {
    /// Opens the page of a call that a row names. None when the chat doesn't hold it.
    pub fn open(page: PageId, call: &str, source: Source) -> Option<Self> {
        let mut messages = Messages::default();
        messages.take(source.held, source.revision, source.place);
        let shown = Shown::of(call, &messages, source)?;
        Some(Self {
            page,
            work: source.work.cloned(),
            at: source.at.cloned(),
            count: 0,
            shown,
            language: source.language,
            messages,
            asking: asking::Calls::default(),
            shells: Shells::default(),
            shells_watch: None,
            has_no_shells: false,
            shells_again_at: None,
            shells_pause: Pause::default(),
            is_new: true,
            drawn: None,
            draw_at: None,
            is_resting: false,
        })
    }

    /// Goes to the call beside this one. When this one is gone meanwhile, those that stood beside it still count.
    pub fn go(&mut self, to_next: bool, source: Source, turn: &mut Turn) {
        let beside = if to_next {
            &self.shown.after
        } else {
            &self.shown.before
        };
        if let Some(call) = beside.clone() {
            self.go_to(&call, source, turn);
        }
    }

    /// Goes to the call that a row names.
    pub fn go_to(&mut self, call: &str, source: Source, turn: &mut Turn) {
        self.messages
            .take(source.held, source.revision, source.place);
        if let Some(shown) = Shown::of(call, &self.messages, source) {
            self.show(shown, turn);
        }
    }

    fn show(&mut self, mut shown: Shown, turn: &mut Turn) {
        self.asking.give_up(turn);
        self.shown.close_output(turn);
        // No text of this call may be taken for one of the last.
        shown.last_name = self.shown.last_name;
        self.shown = shown;
        self.drawn = None;
        self.draw_at = None;
        self.is_new = true;
    }

    /// The person wants the call read once more.
    pub fn again(&mut self) {
        if self.shown.whole == Whole::Failed && !self.asking.has(|asks| *asks == Asks::Whole) {
            self.shown.is_due = true;
            self.shown.is_second = false;
        }
        self.shown.beside.again();
    }

    pub fn close(mut self, turn: &mut Turn) {
        self.stop(turn);
    }

    fn stop(&mut self, turn: &mut Turn) {
        self.asking.give_up(turn);
        self.shown.close_output(turn);
        if let Some(watch) = self.shells_watch.take() {
            watch.close(turn);
        }
        self.shells.cut_off();
    }

    /* ------------------------------------------------------- after each event */

    /// Brings the page up to date with the chat, and asks for what is missing.
    pub fn after(&mut self, source: Source, turn: &mut Turn) {
        self.language = source.language;
        if self.at.as_ref() != source.at {
            self.at = source.at.cloned();
            self.start_over(turn);
        }
        self.look(source);
        self.shown.waits_for_the_store(source, turn.now.display);
        self.shown.beside.begins(turn.now.display);
        if !self.is_resting {
            self.read(turn);
            self.asks_for_the_maker(turn);
            self.follow(turn);
        }
    }

    /// Asks for what the maker's page reads beside the call, and decides whether its first showing waits for something.
    pub fn asks_for_the_maker(&mut self, turn: &mut Turn) {
        if !self.is_resting {
            let at = self.at.as_ref();
            self.shown.beside.ask(&mut self.asking, at, turn);
            let awaits_output = self.shown.whole == Whole::Reading;
            let awaits_page = self.shown.page == StepPage::Comes;
            self.shown
                .beside
                .holds(awaits_output, awaits_page, turn.now.display);
        }
    }

    /// The way to the computer is new, or the chat is somewhere else.
    fn start_over(&mut self, turn: &mut Turn) {
        self.stop(turn);
        self.has_no_shells = false;
        self.shells_again_at = None;
        self.shells_pause = Pause::default();
        let shown = &mut self.shown;
        shown.is_silent = false;
        shown.output_again_at = None;
        shown.output_pause = Pause::default();
        if shown.whole != Whole::Here {
            shown.is_due = true;
            shown.is_second = false;
        }
        shown.beside.starts_over();
    }

    pub fn session(&mut self, turn: &mut Turn) {
        self.start_over(turn);
    }

    /// The person looks at the app again. What has rested or was slow is asked anew.
    pub fn front(&mut self, turn: &mut Turn) {
        if std::mem::take(&mut self.is_resting) || self.asking.is_late(turn.now.display) {
            self.start_over(turn);
        }
    }

    /// The app goes to the back. The page keeps what it has, and an output goes on later from the byte where it stopped.
    pub fn back(&mut self, turn: &mut Turn) {
        self.stop(turn);
        self.is_resting = true;
        self.shown.beside.lets_go();
        if self.draw_at.take().is_some() {
            self.shown.printed.settle();
            self.is_new = true;
        }
    }

    fn look(&mut self, source: Source) {
        self.messages
            .take(source.held, source.revision, source.place);
        let beside = self.messages.neighbours(&self.shown.call);
        self.is_new |= self.count != beside.total;
        self.count = beside.total;
        if self.shown.other.is_none()
            && let Some(entry) = source.held.entry(&self.shown.call)
        {
            self.shown.beside.look(entry);
        }
        if self.shown.other.is_some() {
            match source.other(&self.shown.call) {
                Some(new) => self.is_new |= self.shown.take_other(new, source),
                None => self.shown.is_held = false,
            }
            return;
        }
        match self.messages.call(&self.shown.call) {
            Some(call) => {
                let shown = &mut self.shown;
                let (before, after) = (beside.before, beside.after);
                if (
                    shown.number,
                    shown.before.as_deref(),
                    shown.after.as_deref(),
                ) != (beside.number, before, after)
                {
                    shown.number = beside.number;
                    shown.before = before.map(str::to_owned);
                    shown.after = after.map(str::to_owned);
                    self.is_new = true;
                }
                self.is_new |= shown.take(call, source);
            }
            None => {
                self.is_new |= self.shown.is_held;
                self.shown.is_held = false;
            }
        }
    }

    fn set_whole(&mut self, whole: Whole) {
        self.is_new |= self.shown.whole != whole;
        self.shown.whole = whole;
    }

    /// Asks for the whole call, if it's to be asked for.
    fn read(&mut self, turn: &mut Turn) {
        let shown = &mut self.shown;
        let Some(copy) = shown.copy.clone().filter(|_| shown.is_due) else {
            return;
        };
        if shown.whole == Whole::Here || self.asking.has(|asks| *asks == Asks::Whole) {
            return;
        }
        let key = self
            .at
            .as_ref()
            .map(|at| (at.harness.clone(), at.session.clone()));
        let params = key.map(|key| exact_params(&key, copy.ordinal));
        let is_asked = params.is_some_and(|params| {
            let what = (Service::Occipital, names::PAGE);
            self.asking.ask(
                Asks::Whole,
                self.at.as_ref(),
                what,
                params,
                Some(PATIENCE),
                turn,
            )
        });
        if !is_asked {
            // It stays due, for when the computer is back.
            if shown.whole == Whole::Reading {
                self.set_whole(Whole::Failed);
            }
            return;
        }
        shown.is_due = false;
        shown.look_at = None;
        // A command that runs says so. That its result isn't there yet is no news.
        if shown.whole != Whole::NotStored {
            self.set_whole(Whole::Reading);
        }
    }

    /// Watches the commands of the Fonso, and the output of this one.
    fn follow(&mut self, turn: &mut Turn) {
        let now = turn.now.display;
        if !first::is_command(&self.shown.tool) {
            return;
        }
        if self.shells_watch.is_none()
            && !self.has_no_shells
            && self.shells_again_at.is_none_or(|at| now >= at)
        {
            let what = (Service::CodeTools, names::SHELLS);
            // A worker has no list of its own. Its commands are among those of the Fonso for whom it works, and each names its session.
            let params = match &self.work {
                Some(work) => json!({ "agent_ids": [&work.fonso], "include_workers": true }),
                None => json!({ "agent_ids": [&*self.page], "include_workers": false }),
            };
            self.shells_watch = Watch::open(self.at.as_ref(), what, params, turn);
            self.shells_again_at = None;
        }
        let shown = &mut self.shown;
        let shell = shown.name.id.as_deref().and_then(|id| self.shells.of(id));
        let was_unclear = shown.since.is_some();
        if let Some(shell) = shell {
            if shown.folder.is_none() && shell.cwd.is_some() {
                shown.folder.clone_from(&shell.cwd);
                if let First::Command { folder, .. } = &mut shown.first
                    && folder.is_none()
                {
                    *folder = shell.cwd.as_deref().map(alfonso_chat::rows::tools::home);
                    self.is_new = true;
                }
            }
            let runs = !shell.has_ended && shown.printed.end.is_none();
            if shown.whole == Whole::Here && !shown.is_behind && (runs || shell.is_behind) {
                let since = *shown.since.get_or_insert(now);
                if shell.is_behind || now >= since + SETTLES {
                    shown.is_behind = true;
                    self.is_new = true;
                }
            }
            if !runs {
                shown.since = None;
            }
            let runs_behind = shown.is_behind && runs;
            self.is_new |= shown.is_running_behind != runs_behind;
            shown.is_running_behind = runs_behind;
        } else {
            shown.since = None;
        }
        // The page may go from what was printed to what is stored.
        self.is_new |= was_unclear != shown.since.is_some();
        let Some(task) = self.wants_output().map(|shell| shell.task.clone()) else {
            let shown = &mut self.shown;
            if shown.whole == Whole::Here && !shown.is_behind && shown.since.is_none() {
                shown.close_output(turn);
            }
            return;
        };
        let shown = &mut self.shown;
        if shown.task.as_ref() != Some(&task) {
            // The call has run another command, so what was printed isn't its output.
            shown.close_output(turn);
            shown.printed = Printed::default();
            shown.task = Some(task.clone());
            self.is_new = true;
        }
        if shown.output_watch.is_none() && shown.output_again_at.is_none_or(|at| now >= at) {
            let what = (Service::CodeTools, names::SHELL_OUTPUT);
            let params = shown.printed.params(&task);
            shown.output_watch = Watch::open(self.at.as_ref(), what, params, turn);
            shown.output_again_at = None;
        }
    }

    /// The command whose output the page needs from Agent Foundational Toolkit, if it does.
    fn wants_output(&self) -> Option<&Shell> {
        let shown = &self.shown;
        let shell = shown.name.id.as_deref().and_then(|id| self.shells.of(id))?;
        let is_needed = match shown.whole {
            _ if shown.is_silent || shown.printed.end.is_some() => false,
            Whole::Here => shown.is_behind,
            // The stored output is on its way, and it's all there will be.
            Whole::Reading => shown.is_behind || !shell.has_ended,
            Whole::NotStored | Whole::Failed => true,
        };
        is_needed.then_some(shell)
    }

    /// Whether the page names a work that nobody has told of. It's said once for each call that is opened.
    pub fn wants_the_works(&mut self) -> bool {
        let shown = &mut self.shown;
        !shown.has_asked_for_works && {
            shown.has_asked_for_works = shown.works.has_missed_one();
            shown.has_asked_for_works
        }
    }

    /* --------------------------------------------------------------- answers */

    /// Takes in an answer, and says whether it was one to this page.
    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> bool {
        let Some(asks) = self.asking.answered(number, turn) else {
            return false;
        };
        let came = result.as_deref().map_err(Some);
        self.came(&asks, came, turn.now.display);
        true
    }

    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> bool {
        let asks = self.asking.too_slow(number, turn);
        if let Some(asks) = &asks {
            self.came(asks, Err(None), turn.now.display);
        }
        asks.is_some()
    }

    /// `None` in the place of the failure says that it took too long.
    fn came(&mut self, asks: &Asks, result: Result<&[u8], Option<&Failure>>, now: Millis) {
        match (asks, result) {
            (Asks::Detail, result) => {
                self.shown.beside.detail_came(result);
                self.is_new = true;
            }
            (Asks::Read(name), result) => self.shown.beside.read_came(name, result, now),
            (Asks::Whole, Ok(body)) => self.whole_came(body, now),
            (Asks::Whole, Err(failure)) => match failure.and_then(asking::code) {
                Some(_) => self.set_whole(Whole::Failed),
                None => self.lost(),
            },
        }
    }

    /// The answer was lost. A second try follows by itself, and no third one.
    fn lost(&mut self) {
        if self.shown.is_second {
            self.set_whole(Whole::Failed);
        } else {
            self.shown.is_second = true;
            self.shown.is_due = true;
        }
    }

    fn whole_came(&mut self, body: &[u8], now: Millis) {
        let shown = &mut self.shown;
        let message = shown.copy.as_ref().map(|copy| copy.message.clone());
        // After a change of the history the number can mean another message. Then this one isn't in the answer.
        let read = message.and_then(|message| exact_message(body, &message, self.language).ok());
        let Some(mut read) = read else {
            self.set_whole(Whole::Failed);
            return;
        };
        let Some(part) = part_of(&read.message, &shown.name) else {
            self.set_whole(Whole::Failed);
            return;
        };
        let Part::Tool { tool, content, .. } = part else {
            return;
        };
        let arguments = arguments_of(part, false);
        let mut input = None;
        if !arguments.is_cut {
            let whole = arguments
                .json
                .and_then(|json| serde_json::from_str(json).ok());
            input = whole.filter(Value::is_object).map(Arc::new);
            shown.is_first_whole = arguments.json.is_some();
            shown.arguments = arguments.json.map(Arc::from);
            shown.make_first(tool, arguments);
            self.is_new = true;
        }
        if content.is_none() && read.unavailable.is_some() {
            self.set_whole(Whole::NotStored);
            if self.shown.printed.end.is_some() {
                self.look_soon(now);
            }
            return;
        }
        let has_failed = stored_failed(part);
        let at = read
            .message
            .parts
            .iter()
            .position(|one| std::ptr::eq(one, part));
        let part = at.map(|at| read.message.parts.swap_remove(at));
        let Some(Part::Tool {
            content,
            media,
            status,
            ..
        }) = part
        else {
            return;
        };
        let shown = &mut self.shown;
        let stored = content.map(|content| match as_lines(&content) {
            std::borrow::Cow::Borrowed(_) => Body::new(content),
            std::borrow::Cow::Owned(lines) => Body::new(lines),
        });
        shown.printed.settle();
        let shift = match &stored {
            Some(stored) if shown.printed.has_something() => shown.printed.shift(stored),
            _ => 0,
        };
        let output = stored.as_ref().map(|stored| Arc::from(&*stored.text));
        if let Some(stored) = stored {
            shown.texts.insert(TextId::Output, stored);
        }
        let named = media.iter().filter_map(|file| {
            Some(Media {
                id: file.sha256.clone()?,
                mime: file.mime.clone().unwrap_or_default(),
                bytes: file.bytes,
                size: file.width.zip(file.height),
            })
        });
        let named = named.collect();
        let (pictures, files) = returned(media, self.language);
        shown.exact = Some(Exact {
            has_failed,
            pictures,
            files,
            shift,
            input,
            output,
            media: named,
            status: status.map(String::from),
        });
        self.set_whole(Whole::Here);
    }

    /// The command has ended, and its result isn't stored yet.
    fn look_soon(&mut self, now: Millis) {
        let shown = &mut self.shown;
        if shown.looks < LOOKS {
            shown.looks += 1;
            shown.look_at = Some(now + shown.pause.next());
        }
    }

    /// Takes in what a watch has brought, and says whether it was one of this page.
    pub fn notice(&mut self, number: Number, body: &[u8], turn: &mut Turn) -> bool {
        let is = |watch: &Option<Watch>| watch.as_ref().is_some_and(|watch| watch.number == number);
        let (is_shells, is_output) = (is(&self.shells_watch), is(&self.shown.output_watch));
        if !is_shells && !is_output {
            return false;
        }
        turn.heard(self.at.as_ref());
        let entry = serde_json::from_slice::<Value>(body).unwrap_or_default();
        let entry = entry.get("result").unwrap_or(&entry);
        if is_shells {
            // Of other sessions nothing is kept.
            let session = self.at.as_ref().map(|at| at.session.as_str());
            let session = Some(session.unwrap_or_default());
            let ours = |shell: &Shell| shell.session.as_deref() == session;
            if self.shells.take(ours, entry).is_err() {
                if let Some(watch) = self.shells_watch.take() {
                    watch.close(turn);
                }
                self.shells_again_at = Some(turn.now.display + self.shells_pause.next());
            }
            return true;
        }
        let shown = &mut self.shown;
        if shown.printed.take(entry) && shown.shows_printed() {
            self.draw(turn.now.display);
        }
        if self.shown.printed.end.is_some() {
            self.is_new = true;
            self.shown.prints += 1;
            self.shown.printed.settle();
            if self.shown.whole != Whole::Here {
                self.shown.is_due = true;
            }
        }
        true
    }

    /// The output has changed. The screen hears of it at once, or a moment after the last time.
    fn draw(&mut self, now: Millis) {
        match self.drawn {
            Some(drawn) if now < drawn + DRAWN => self.draw_at = Some(drawn + DRAWN),
            _ => {
                self.shown.printed.settle();
                self.shown.prints += 1;
                self.drawn = Some(now);
                self.draw_at = None;
                self.is_new = true;
            }
        }
    }

    pub fn watch_ended(
        &mut self,
        number: Number,
        result: &Result<(), Failure>,
        turn: &mut Turn,
    ) -> bool {
        let now = turn.now.display;
        let stays = matches!(result, Err(refusal) if Refused::of(refusal) == Refused::Stays);
        let again = |watch: &Watch, pause: &mut Pause| {
            if now >= watch.since + STOOD {
                *pause = Pause::default();
            }
            Some(now + pause.next())
        };
        if let Some(watch) = self.shells_watch.take_if(|watch| watch.number == number) {
            self.shells.cut_off();
            self.has_no_shells = stays;
            self.shells_again_at = again(&watch, &mut self.shells_pause);
            return true;
        }
        let shown = &mut self.shown;
        if let Some(watch) = shown.output_watch.take_if(|watch| watch.number == number) {
            shown.is_silent = stays;
            shown.output_again_at = again(&watch, &mut shown.output_pause);
            return true;
        }
        false
    }

    /* ---------------------------------------------------------------- moments */

    pub fn wake_at(&self) -> Option<Millis> {
        if self.is_resting {
            return None;
        }
        let shown = &self.shown;
        let may_watch = first::is_command(&shown.tool) && self.at.is_some();
        let shells = self
            .shells_again_at
            .filter(|_| may_watch && self.shells_watch.is_none() && !self.has_no_shells);
        let output = shown
            .output_again_at
            .filter(|_| may_watch && shown.output_watch.is_none() && self.wants_output().is_some());
        let settles = shown.since.filter(|_| !shown.is_behind);
        [
            self.draw_at,
            shells,
            output,
            settles.map(|since| since + SETTLES),
            shown.look_at.filter(|_| shown.whole != Whole::Here),
            shown.stored_until,
            shown.beside.wake_at(),
            self.asking.wake_at(),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    pub fn tick(&mut self, turn: &mut Turn) {
        let now = turn.now.display;
        self.asking.tick(turn);
        self.shown.beside.tick(now);
        if self.draw_at.is_some_and(|at| now >= at) {
            self.shown.printed.settle();
            self.shown.prints += 1;
            self.drawn = Some(now);
            self.draw_at = None;
            self.is_new = true;
        }
        if self.shown.look_at.is_some_and(|at| now >= at) {
            self.shown.look_at = None;
            self.shown.is_due = true;
        }
        for again_at in [&mut self.shells_again_at, &mut self.shown.output_again_at] {
            // Without a session nothing goes out, and the next one makes it begin anew.
            again_at.take_if(|at| now >= *at);
        }
    }

    /* ------------------------------------------------------------- the screen */

    pub fn has_news(&self) -> bool {
        self.is_new && !self.shown.waits && !self.shown.beside.holds_back()
    }

    pub fn view(&mut self) -> Step {
        self.is_new = false;
        self.shown.beside.is_shown = true;
        // More can have been printed since the page was drawn, and what it says of a text has to be about one text. So this is a
        // drawing, too, and the one that was due would have nothing new.
        self.shown.printed.settle();
        self.draw_at = None;
        self.shown.name_texts();
        let shown = &self.shown;
        let small = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let mut row = shown.row.clone();
        if shown.is_running_behind {
            row.state = CallState::RunsBehind;
        }
        let output = shown.output();
        let exact = shown.exact.as_ref();
        Step {
            call: shown.call.clone(),
            place: (shown.is_held && shown.other.is_none())
                .then(|| (small(shown.number), small(self.count))),
            has_before: shown.before.is_some(),
            has_next: shown.after.is_some(),
            tool: shown.tool.clone(),
            row,
            whole: shown.whole,
            first: shown.first.clone(),
            is_shortened: shown.is_shortened,
            size: shown.size.filter(|_| exact.is_none() && output.is_none()),
            output,
            end: shown.printed.end.clone(),
            pictures: exact
                .map(|exact| exact.pictures.clone())
                .unwrap_or_default(),
            files: exact.map(|exact| exact.files.clone()).unwrap_or_default(),
            page: shown.page.clone(),
            detail: shown.beside.detail,
            fonsos: shown.fonsos.clone(),
        }
    }

    pub fn lines_from(&self, text: TextId, first: u64) -> Option<StepLines> {
        Some(self.shown.body(text)?.from(first))
    }

    pub fn lines_before(&self, text: TextId, end: u64) -> Option<StepLines> {
        Some(self.shown.body(text)?.before(end))
    }

    pub fn copy(&self, text: TextId) -> Option<Copied> {
        let is_printed = text == TextId::Output && self.shown.shows_printed();
        let missing = if is_printed {
            self.shown.printed.earlier
        } else {
            0
        };
        Some(self.shown.body(text)?.copied(missing))
    }

    pub fn text(&self, text: TextId) -> Option<&str> {
        Some(&self.shown.body(text)?.text)
    }

    /// Whether the page still has the text that the screen knows by this number.
    pub fn has_text(&self, text: TextId, number: u64) -> bool {
        self.shown.body(text).is_some_and(|its| its.name == number)
    }

    /// A whole text for a file. A change has its signs, as on the clipboard.
    pub fn whole_text(&self, text: TextId) -> Option<std::borrow::Cow<'_, str>> {
        Some(self.shown.body(text)?.whole())
    }

    /// How many bytes of texts are held for the page.
    pub fn work(&self) -> usize {
        let texts: usize = self.shown.texts.values().map(|body| body.text.len()).sum();
        texts + self.shown.printed.body.text.len()
    }
}

/// What a call has given back beside its text.
fn returned(media: Vec<ToolFile>, language: sentences::Language) -> (Vec<Picture>, Vec<File>) {
    let (mut pictures, mut files) = (Vec::new(), Vec::new());
    for file in media {
        let given = file.name.filter(|name| !name.trim().is_empty());
        let name = given.unwrap_or_else(|| chat_file_name(file.mime.as_deref(), language));
        let size = file.width.zip(file.height);
        let is_picture = file.mime.as_deref().is_some_and(is_picture);
        match &file.sha256 {
            Some(sha256) if is_picture => pictures.push(Picture {
                key: PictureKey::Checksum(sha256.as_str().into()),
                size,
                bytes: file.bytes,
                is_video: false,
            }),
            _ => files.push(File {
                opens: FileOpens::sent(file.sha256.as_ref(), &name, file.mime.as_ref()),
                name,
                mime: file.mime,
                bytes: file.bytes,
                size,
                sha256: file.sha256,
                own: None,
                sent: None,
            }),
        }
    }
    (pictures, files)
}
