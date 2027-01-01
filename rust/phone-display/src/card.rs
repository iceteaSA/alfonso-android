//! What the screens draw: the row and the page of one call as finished lists.
//!
//! Everything in it is ready to be drawn. It holds words, meanings and shares of the width, and no size in pixels and no
//! color. Texts are cut, and signs that nobody can see are written as codes.

use std::sync::Arc;

use phone_merge::Millis;

use crate::opens::{Opens, Spot};

/// The row of a call.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// How high it is. This stays for as long as the row is on the screen, whatever comes in the meantime.
    pub form: Form,
    /// The card that the maker of the tool has drawn. `None` shows the plain row, inside the same form.
    pub card: Option<Arc<RowCard>>,
}

/// How high a row is: one line, and what is below it. It's known before the content is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Form {
    /// The box below the row's line. Whatever doesn't fit into it is cut off, and it stays when there's nothing in it.
    pub below: Below,
}

/// The box below a row's line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Below {
    /// There is none.
    #[default]
    Nothing,
    /// So many lines of ordinary text, three at most.
    Lines {
        /// How many.
        count: u8,
    },
    /// A box for code, with so many lines of small code and the room around them.
    Code {
        /// How many.
        lines: u8,
    },
}

/// The maker's row for a call.
///
/// On its line, the end takes its width first, then the sign, then the detail, which gets at most 40% of what is left, and the
/// title gets the rest.
#[derive(Clone, Debug, PartialEq)]
pub struct RowCard {
    /// What stands before it.
    pub sign: ToolSign,
    /// What was done. Never empty.
    pub title: String,
    /// The quieter second part. Empty if there is none.
    pub detail: String,
    /// A title that is too long is cut in its middle, so that its end stays.
    pub cut_middle: bool,
    /// It failed, so the sign is red.
    pub failed: bool,
    /// What the card says about how the call stands. `None` leaves this place to the plain row's own word or spinner: the card
    /// says nothing about it, or it can't know yet.
    pub end: Option<RowEnd>,
    /// What stands in the box below. `None` leaves the box to the plain row's own text, or it stays empty.
    pub below: Option<Vec<Part>>,
}

/// The end of a row's line.
#[derive(Clone, Debug, PartialEq)]
pub struct RowEnd {
    /// How wide its place is. The content stands at its far side.
    pub width: Width,
    /// What stands there.
    pub parts: Vec<Part>,
}

/// What stands instead of the plain page of a call.
#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    /// Nothing: the plain page is shown.
    Plain,
    /// There will be a page of its own, but what it's made from is still on its way. It's said only before the first page.
    Comes,
    /// The app's own page of a thing is the page of the call.
    Goes(Opens),
    /// The page of the tool, drawn by its maker or, if that has drawn none, as all our apps draw it. "Details" at its foot opens the
    /// plain one.
    Card(Arc<PageCard>),
}

/// The page of a tool for a call. It has one part at least.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PageCard {
    /// Its parts from the top to the bottom, each after the one that it's in.
    pub parts: Vec<Part>,
}

/// A part of a card.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// The place in the list of the part that this one is in. `None` for one that stands on the page or in the row's box itself.
    pub inside: Option<u32>,
    /// Its share of the width.
    pub width: Width,
    /// What it shows.
    pub shows: Shows,
}

/// How wide a part is, in the one that it's in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Width {
    /// All of it.
    Whole,
    /// As wide as its content, and never wider than what is left. Such parts get their width before those that share.
    Own,
    /// As wide as so many digits of the ordinary text. Such parts get their width before all others.
    Digits {
        /// How many.
        count: u8,
    },
    /// The parts with this share what the others leave, each with the same width.
    Share,
}

/// What a box of a fixed height has in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    /// The parts in it. Without any, it's an empty box: there would be something, but it couldn't be read.
    Parts,
    /// Nothing yet. It's on its way.
    Comes,
    /// Nothing. The computer has said everything that it has, and this isn't among it.
    NotKept,
}

/// What a part shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Shows {
    /// A box of a fixed height, whatever is in it. Its content is cut off at its edge.
    Slot {
        /// So many lines, three at most.
        lines: u8,
        /// It's a box for code, and the lines are small code.
        code: bool,
        /// What it has in it. Only [`Holds::Parts`] has parts.
        holds: Holds,
    },
    /// A group of parts.
    Group(Group),
    /// The line of a tool: its sign and what was done. A part inside it's the end of the line.
    Header(Header),
    /// What the parts below it are, up to the next one.
    Caption {
        /// Its words, such as "Output". They begin with a capital, and the screen draws all captions alike.
        label: String,
        /// Short facts beside it, such as "12 lines".
        facts: Vec<String>,
        /// What its Copy takes. `None` for one without a Copy.
        copies: Option<Copies>,
    },
    /// The title of the page.
    Title {
        /// The title.
        title: String,
        /// The quieter line below it. Empty if there is none.
        detail: String,
    },
    /// A few words in a box, with more parts in it.
    Callout {
        /// What it means.
        tone: Tone,
        /// Its title. Empty if there is none.
        title: String,
        /// Its text. Empty if there is none, or if the text comes as parts.
        text: String,
    },
    /// A text in one look.
    Text(Text),
    /// A paragraph of words, with small parts among them.
    Words(Words),
    /// A quote. What is quoted are the parts in it.
    Quote,
    /// A list of paragraphs. Its items are the parts in it.
    Bullets,
    /// An item of such a list.
    Bullet {
        /// Its number, if the list has numbers.
        number: Option<u64>,
        /// Whether it's done, if it's something to do.
        done: Option<bool>,
    },
    /// A small label.
    Badge {
        /// The words.
        text: String,
        /// What they mean.
        tone: Tone,
    },
    /// A short piece of code.
    Code(String),
    /// A number with a word.
    Stat {
        /// What is counted.
        label: String,
        /// The value.
        value: String,
        /// A line below it. Empty if there is none.
        caption: String,
        /// What it means.
        tone: Tone,
    },
    /// How far something is.
    Progress {
        /// How many hundredths, from 0 to 100. `None` while nobody knows.
        value: Option<u8>,
        /// What it's about. Empty if there is nothing.
        label: String,
        /// What it means.
        tone: Tone,
    },
    /// A thin line across.
    Divider,
    /// A Fonso, by its id, or whatever stands in the place of one.
    Fonso {
        /// The id.
        id: String,
    },
    /// A model, by its id.
    Model {
        /// The id.
        id: String,
    },
    /// How long something took, or takes: the screen goes on counting while there's no end.
    Elapsed {
        /// Its beginning, in Unix milliseconds.
        began: Millis,
        /// Its end.
        ended: Option<Millis>,
    },
    /// A table.
    Table(Table),
    /// A list with a title, a second line and an end for each item.
    Items {
        /// The items.
        items: Vec<Item>,
        /// So many more aren't here.
        left_out: u32,
        /// What stands there when there are none.
        empty: String,
    },
    /// A source text: code, a file, a long text that is folded, or written words.
    Source(Source),
    /// Changes to files.
    Changes(Changes),
    /// Lines of one file.
    Lines(Lines),
    /// What a search has found.
    Matches(Matches),
    /// What a command has printed.
    Output(Output),
    /// What the command of this call prints while it runs. An app that can follow it draws it in the place of the parts in it.
    Printing {
        /// The command that goes on in the background. `None` for the one of the call itself.
        task: Option<String>,
    },
    /// A picture that the call has given back, by its name there.
    Picture {
        /// Its name.
        name: String,
    },
    /// Something that a tap opens.
    Opens {
        /// What it is.
        opens: Opens,
        /// What it's called.
        label: String,
    },
    /// A few facts, each with its name.
    Facts {
        /// In their order.
        facts: Vec<Fact>,
    },
    /// How the thing stands that the page is about.
    State(State),
    /// A quiet sentence in the place of something that there isn't.
    Hint(String),
    /// Rows, each with a state at its end.
    Rows {
        /// The rows.
        rows: Vec<StateRow>,
        /// So many more aren't here.
        left_out: u32,
    },
    /// Who wrote to whom.
    Parties {
        /// The Fonso that wrote, by its id.
        from: String,
        /// The Fonsos that it's for, by their ids.
        to: Vec<String>,
        /// The room that it's for. Empty if it's for none.
        room: String,
        /// A quiet line about it. Empty if there is none.
        note: String,
    },
}

/// What the Copy of a caption takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Copies {
    /// The text of the part that follows it, as that part has it.
    Below,
    /// This text.
    Text(String),
}

/// A group of parts, one below the other or side by side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group {
    /// It's drawn as a card, with an edge and room around what's in it.
    pub card: bool,
    /// Its parts stand side by side.
    pub beside: bool,
    /// The room between two of them.
    pub gap: Gap,
    /// Where a part stands that is lower than the others beside it, or narrower than the group.
    pub align: Place,
    /// Where the parts stand when there is room left.
    pub justify: Place,
    /// Parts for which there's no room side by side go to the next line.
    pub wraps: bool,
}

/// The room between two parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    /// None.
    None,
    /// The smallest.
    Tiny,
    /// A small one.
    Small,
    /// The usual one.
    Usual,
    /// A large one.
    Large,
}

/// A place in the room that there is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// At its beginning.
    Start,
    /// In its middle.
    Center,
    /// At its end.
    End,
    /// Over all of it, or with the room between the parts.
    Spread,
}

/// The line of a tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    /// What stands before it.
    pub sign: ToolSign,
    /// What was done.
    pub title: String,
    /// The quieter second part. Empty if there is none.
    pub detail: String,
    /// A title that is too long is cut in its middle.
    pub cut_middle: bool,
    /// It failed, so the sign is red.
    pub failed: bool,
}

/// What stands before the line of a tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolSign {
    /// A pen.
    Edit,
    /// A terminal.
    Terminal,
    /// A file.
    File,
    /// A magnifying glass.
    Search,
    /// A message.
    Message,
    /// A room with several people.
    Room,
    /// A question.
    Question,
    /// The web.
    Globe,
    /// The window of a program.
    Window,
    /// A Fonso.
    Fonso,
    /// Something to do.
    Task,
    /// A tool of any kind.
    Tool,
    /// A list with ticks.
    Checklist,
    /// A worker.
    Worker,
    /// An open book.
    Reader,
    /// A stamp.
    Stamp,
    /// What is remembered.
    Memory,
}

impl ToolSign {
    /// Every sign that there is, by the name that the makers write.
    pub const ALL: &'static [(&'static str, Self)] = &[
        ("edit", Self::Edit),
        ("terminal", Self::Terminal),
        ("file", Self::File),
        ("search", Self::Search),
        ("message", Self::Message),
        ("room", Self::Room),
        ("question", Self::Question),
        ("globe", Self::Globe),
        ("window", Self::Window),
        ("agent", Self::Fonso),
        ("task", Self::Task),
        ("tool", Self::Tool),
        ("checklist", Self::Checklist),
        ("worker", Self::Worker),
        ("reader", Self::Reader),
        ("stamp", Self::Stamp),
        ("memory", Self::Memory),
    ];
}

/// What words or a sign mean, for their color. The colors are the app's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// Ordinary words.
    #[default]
    Plain,
    /// Quiet ones.
    Quiet,
    /// Something goes on, or is worth knowing.
    Info,
    /// It went well.
    Good,
    /// It needs a look.
    Careful,
    /// It went wrong.
    Bad,
}

/// A text in one look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    /// The text.
    pub source: Source,
    /// Its font.
    pub font: Font,
    /// Its size.
    pub size: Size,
    /// What it means.
    pub tone: Tone,
    /// It has so many lines at most, and what is longer ends with "…". `None` shows all of it.
    pub most_lines: Option<u8>,
}

/// A font.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Font {
    /// The ordinary one.
    #[default]
    Body,
    /// The one for code, in which all signs have the same width.
    Mono,
    /// One with serifs, for a text to read.
    Serif,
}

/// The size of a text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    /// Smaller than the ordinary one.
    Small,
    /// The ordinary one.
    #[default]
    Usual,
    /// Larger.
    Large,
}

/// A text as it was written, and what it is.
///
/// These are the texts that the one form for written words, code and files draws. They come whole, but for what a card may
/// show at most.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// The text.
    pub text: String,
    /// Finished Markdown, made from the visible text. Copy still takes [`Self::text`].
    pub written: Option<Arc<phone_words::Written>>,
    /// What it is.
    pub kind: SourceKind,
    /// It's shown with its beginning only, until the person asks for all of it.
    pub folds: bool,
    /// So many more lines aren't here.
    pub left_out: u32,
}

/// What a source text is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceKind {
    /// Words without any marks.
    Plain,
    /// Markdown.
    Markdown,
    /// Markdown of which only the marks within a line count: code, bold and slanted words, struck ones, and links as their
    /// words.
    Inline,
    /// Code, in this language if the maker names one.
    Code {
        /// Its name.
        language: Option<String>,
    },
    /// All of a file, by its path. The path says how it's drawn.
    File {
        /// The path.
        path: String,
    },
}

/// A paragraph of the maker's own words.
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    /// The level of a heading, from 1 to 6. `None` for a paragraph.
    pub heading: Option<u8>,
    /// Its pieces, in their order.
    pub pieces: Vec<Piece>,
}

/// A piece of a paragraph.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    /// Words.
    Words {
        /// The words.
        text: String,
        /// How they look.
        look: Look,
    },
    /// A small label.
    Badge {
        /// The words.
        text: String,
        /// What they mean.
        tone: Tone,
    },
    /// A Fonso, by its id.
    Fonso {
        /// The id.
        id: String,
    },
    /// A model, by its id.
    Model {
        /// The id.
        id: String,
    },
    /// How long something took, or takes.
    Elapsed {
        /// Its beginning, in Unix milliseconds.
        began: Millis,
        /// Its end.
        ended: Option<Millis>,
    },
    /// Something that a tap opens.
    Opens {
        /// What it is.
        opens: Opens,
        /// What it's called.
        label: String,
    },
}

/// How a few words of a paragraph look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// Bold.
    pub bold: bool,
    /// Slanted.
    pub slanted: bool,
    /// Struck out.
    pub struck: bool,
    /// They are code.
    pub code: bool,
    /// What they mean.
    pub tone: Tone,
}

/// A table.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// Its columns, all of the same width unless their content needs more.
    pub columns: Vec<Column>,
    /// Its rows. Each has as many cells as there are columns.
    pub rows: Vec<Vec<Vec<Piece>>>,
    /// So many more aren't here.
    pub left_out: u32,
}

/// A column of a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// What stands at its head.
    pub label: String,
    /// It holds numbers, which stand at its right side.
    pub numbers: bool,
}

/// An item of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Its title.
    pub title: String,
    /// The line below it. Empty if there is none.
    pub detail: String,
    /// What stands at its end. Empty if there is nothing.
    pub end: String,
    /// What the point before it means. `None` for no point.
    pub tone: Option<Tone>,
}

/// Changes to one or more files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changes {
    /// The files. One without a path stands on a page that names its file elsewhere.
    pub files: Vec<FileChange>,
    /// So many more lines aren't here.
    pub left_out: u32,
}

/// The changes to one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileChange {
    /// The file. Empty if the part doesn't name it.
    pub path: String,
    /// Its name before it was moved. Empty if it wasn't, or if nobody says so.
    pub was: String,
    /// What was done to it.
    pub how: How,
    /// So many lines are new.
    pub added: u32,
    /// So many lines went.
    pub removed: u32,
    /// The places in it.
    pub places: Vec<ChangedPlace>,
}

/// What was done to a file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum How {
    /// Some of it was changed.
    #[default]
    Changed,
    /// It's new.
    New,
    /// It's gone.
    Deleted,
    /// It has another name.
    Moved,
}

/// Lines that belong together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedPlace {
    /// What stands above them. Empty if nothing does.
    pub title: String,
    /// The lines.
    pub lines: Vec<ChangedLine>,
}

/// A line of a change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedLine {
    /// What it is.
    pub kind: LineKind,
    /// Its number in the old file, if it's there and known.
    pub old: Option<u32>,
    /// Its number in the new file, if it's there and known.
    pub new: Option<u32>,
    /// The line.
    pub text: String,
    /// What of it's marked, from one place to another, in UTF-16 units.
    pub marks: Vec<(u32, u32)>,
}

/// What a line of a change is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// Both files have it.
    Same,
    /// It's new.
    New,
    /// It went.
    Gone,
    /// Nobody says.
    Plain,
}

/// Lines of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines {
    /// The file. Empty if it isn't named.
    pub path: String,
    /// The lines.
    pub lines: Vec<NumberedLine>,
    /// Not all of them stand next to each other in the file.
    pub sparse: bool,
    /// How many lines the file has.
    pub total: Option<u64>,
    /// So many more aren't here.
    pub left_out: u32,
}

/// A line with its number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberedLine {
    /// Its number.
    pub number: Option<u64>,
    /// The line.
    pub text: String,
    /// What of it's marked, from one place to another, in UTF-16 units.
    pub marks: Vec<(u32, u32)>,
    /// A tap opens the file of its [group](MatchGroup::opens) here. `None` when a tap does nothing.
    pub spot: Option<Spot>,
}

/// What a search has found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matches {
    /// Where, one after the other.
    pub groups: Vec<MatchGroup>,
    /// So many are shown, as the tool counts them.
    pub shown: Option<u64>,
    /// So many were found.
    pub total: Option<u64>,
    /// So many more lines aren't here.
    pub left_out: u32,
}

/// What was found in one place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchGroup {
    /// The place: a file, a memory, a message. For a [file](Self::file) it's the last part of its path.
    pub title: String,
    /// The line below it. Empty if there is none.
    pub detail: String,
    /// What a tap opens. For a file it's the first of its lines.
    pub opens: Option<Opens>,
    /// What else is known of the place if it's a file, whether or not it can be opened.
    pub file: Option<InFile>,
    /// The lines.
    pub lines: Vec<NumberedLine>,
}

/// What was found in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InFile {
    /// The folder of the file as the call names it. Empty for one right in the folder of the project.
    pub folder: String,
    /// So many lines were found in it, also when not all of them are here.
    pub lines: u32,
}

/// What a command has printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    /// Its streams.
    pub streams: Vec<Stream>,
    /// How many lines it has printed in all.
    pub lines: Option<u64>,
    /// How many bytes.
    pub bytes: Option<u64>,
    /// The number with which it has ended.
    pub exit: Option<i64>,
    /// It still runs.
    pub runs: bool,
}

/// One of the two streams of a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    /// It's the one for errors.
    pub errors: bool,
    /// How it begins, or all of it.
    pub start: String,
    /// How it ends, if something between is missing.
    pub end: Option<String>,
    /// So many lines are missing between the two.
    pub missing_lines: Option<u64>,
    /// So many bytes are.
    pub missing_bytes: Option<u64>,
}

/// A fact with its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    /// Its name.
    pub label: String,
    /// The fact.
    pub text: String,
    /// An id or a code that belongs to it. Empty if there is none.
    pub detail: String,
}

/// How something stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// In general.
    pub kind: StateKind,
    /// In the maker's words.
    pub text: String,
    /// It's about work that is delivered.
    pub delivery: bool,
}

/// How something stands, in general.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateKind {
    /// It goes on.
    Runs,
    /// It's over.
    Ended,
    /// Somebody has accepted it.
    Accepted,
    /// It failed.
    Failed,
    /// Only the words say it.
    Info,
}

/// A row with a state at its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateRow {
    /// What it's about.
    pub label: String,
    /// The line below it. Empty if there is none.
    pub detail: String,
    /// How it stands.
    pub state: Option<State>,
    /// What a tap opens.
    pub opens: Option<Opens>,
    /// It's a file: the label is its name, and the detail its folder.
    pub is_file: bool,
}
