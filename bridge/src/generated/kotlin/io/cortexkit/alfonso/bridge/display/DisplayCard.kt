// Made by rust/phone-mirror from rust/phone-display/src/card.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.display

import io.cortexkit.alfonso.bridge.CardRow
import io.cortexkit.alfonso.bridge.words.Written

/** How high a row is: one line, and what is below it. It's known before the content is there. */
data class Form(
    /**
     * The box below the row's line. Whatever doesn't fit into it is cut off, and it stays when there's nothing in it.
     */
    val below: Below,
)

/** The box below a row's line. */
sealed interface Below {
    /** There is none. */
    data object Nothing : Below

    /** So many lines of ordinary text, three at most. */
    data class Lines(
        /** How many. */
        val count: Long,
    ) : Below

    /** A box for code, with so many lines of small code and the room around them. */
    data class Code(
        /** How many. */
        val lines: Long,
    ) : Below
}

/**
 * The maker's row for a call.
 *
 * On its line, the end takes its width first, then the sign, then the detail, which gets at most 40% of what is left,
 * and the title gets the rest.
 */
data class RowCard(
    /** What stands before it. */
    val sign: ToolSign,
    /** What was done. Never empty. */
    val title: String,
    /** The quieter second part. Empty if there is none. */
    val detail: String,
    /** A title that is too long is cut in its middle, so that its end stays. */
    val cutMiddle: Boolean,
    /** It failed, so the sign is red. */
    val failed: Boolean,
    /**
     * What the card says about how the call stands. `null` leaves this place to the plain row's own word or spinner:
     * the card says nothing about it, or it can't know yet.
     */
    val end: RowEnd?,
    /** What stands in the box below. `null` leaves the box to the plain row's own text, or it stays empty. */
    val below: List<Part>?,
)

/** The end of a row's line. */
data class RowEnd(
    /** How wide its place is. The content stands at its far side. */
    val width: Width,
    /** What stands there. */
    val parts: List<Part>,
)

/** The page of a tool for a call. It has one part at least. */
data class PageCard(
    /** Its parts from the top to the bottom, each after the one that it's in. */
    val parts: List<Part>,
)

/** A part of a card. */
data class Part(
    /**
     * The place in the list of the part that this one is in. `null` for one that stands on the page or in the row's box
     * itself.
     */
    val inside: Long?,
    /** Its share of the width. */
    val width: Width,
    /** What it shows. */
    val shows: Shows,
)

/** How wide a part is, in the one that it's in. */
sealed interface Width {
    /** All of it. */
    data object Whole : Width

    /**
     * As wide as its content, and never wider than what is left. Such parts get their width before those that share.
     */
    data object Own : Width

    /** As wide as so many digits of the ordinary text. Such parts get their width before all others. */
    data class Digits(
        /** How many. */
        val count: Long,
    ) : Width

    /** The parts with this share what the others leave, each with the same width. */
    data object Share : Width
}

/** What a box of a fixed height has in it. */
enum class Holds {
    /** The parts in it. Without any, it's an empty box: there would be something, but it couldn't be read. */
    Parts,

    /** Nothing yet. It's on its way. */
    Comes,

    /** Nothing. The computer has said everything that it has, and this isn't among it. */
    NotKept,
}

/** What a part shows. */
sealed interface Shows {
    /** A box of a fixed height, whatever is in it. Its content is cut off at its edge. */
    data class Slot(
        /** So many lines, three at most. */
        val lines: Long,
        /** It's a box for code, and the lines are small code. */
        val code: Boolean,
        /** What it has in it. Only [Holds.Parts] has parts. */
        val holds: Holds,
    ) : Shows

    /** A group of parts. */
    data class Group(val group: io.cortexkit.alfonso.bridge.display.Group) : Shows

    /** The line of a tool: its sign and what was done. A part inside it's the end of the line. */
    data class Header(val header: io.cortexkit.alfonso.bridge.display.Header) : Shows

    /** What the parts below it are, up to the next one. */
    data class Caption(
        /** Its words, such as "Output". They begin with a capital, and the screen draws all captions alike. */
        val label: String,
        /** Short facts beside it, such as "12 lines". */
        val facts: List<String>,
        /** What its Copy takes. `null` for one without a Copy. */
        val copies: Copies?,
    ) : Shows

    /** The title of the page. */
    data class Title(
        /** The title. */
        val title: String,
        /** The quieter line below it. Empty if there is none. */
        val detail: String,
    ) : Shows

    /** A few words in a box, with more parts in it. */
    data class Callout(
        /** What it means. */
        val tone: Tone,
        /** Its title. Empty if there is none. */
        val title: String,
        /** Its text. Empty if there is none, or if the text comes as parts. */
        val text: String,
    ) : Shows

    /** A text in one look. */
    data class Text(val text: io.cortexkit.alfonso.bridge.display.Text) : Shows

    /** A paragraph of words, with small parts among them. */
    data class Words(val words: io.cortexkit.alfonso.bridge.display.Words) : Shows

    /** A quote. What is quoted are the parts in it. */
    data object Quote : Shows

    /** A list of paragraphs. Its items are the parts in it. */
    data object Bullets : Shows

    /** An item of such a list. */
    data class Bullet(
        /** Its number, if the list has numbers. */
        val number: Long?,
        /** Whether it's done, if it's something to do. */
        val done: Boolean?,
    ) : Shows

    /** A small label. */
    data class Badge(
        /** The words. */
        val text: String,
        /** What they mean. */
        val tone: Tone,
    ) : Shows

    /** A short piece of code. */
    data class Code(val text: String) : Shows

    /** A number with a word. */
    data class Stat(
        /** What is counted. */
        val label: String,
        /** The value. */
        val value: String,
        /** A line below it. Empty if there is none. */
        val caption: String,
        /** What it means. */
        val tone: Tone,
    ) : Shows

    /** How far something is. */
    data class Progress(
        /** How many hundredths, from 0 to 100. `null` while nobody knows. */
        val value: Long?,
        /** What it's about. Empty if there is nothing. */
        val label: String,
        /** What it means. */
        val tone: Tone,
    ) : Shows

    /** A thin line across. */
    data object Divider : Shows

    /** A Fonso, by its id, or whatever stands in the place of one. */
    data class Fonso(
        /** The id. */
        val id: String,
    ) : Shows

    /** A model, by its id. */
    data class Model(
        /** The id. */
        val id: String,
    ) : Shows

    /** How long something took, or takes: the screen goes on counting while there's no end. */
    data class Elapsed(
        /** Its beginning, in Unix milliseconds. */
        val began: Long,
        /** Its end. */
        val ended: Long?,
    ) : Shows

    /** A table. */
    data class Table(val table: io.cortexkit.alfonso.bridge.display.Table) : Shows

    /** A list with a title, a second line and an end for each item. */
    data class Items(
        /** The items. */
        val items: List<Item>,
        /** So many more aren't here. */
        val leftOut: Long,
        /** What stands there when there are none. */
        val empty: String,
    ) : Shows

    /** A source text: code, a file, a long text that is folded, or written words. */
    data class Source(val source: io.cortexkit.alfonso.bridge.display.Source) : Shows

    /** Changes to files. */
    data class Changes(val changes: io.cortexkit.alfonso.bridge.display.Changes) : Shows

    /** Lines of one file. */
    data class Lines(val lines: io.cortexkit.alfonso.bridge.display.Lines) : Shows

    /** What a search has found. */
    data class Matches(val matches: io.cortexkit.alfonso.bridge.display.Matches) : Shows

    /** What a command has printed. */
    data class Output(val output: io.cortexkit.alfonso.bridge.display.Output) : Shows

    /**
     * What the command of this call prints while it runs. An app that can follow it draws it in the place of the parts
     * in it.
     */
    data class Printing(
        /** The command that goes on in the background. `null` for the one of the call itself. */
        val task: String?,
    ) : Shows

    /** A picture that the call has given back, by its name there. */
    data class Picture(
        /** Its name. */
        val name: String,
    ) : Shows

    /** Something that a tap opens. */
    data class Opens(
        /** What it is. */
        val opens: io.cortexkit.alfonso.bridge.display.Opens,
        /** What it's called. */
        val label: String,
    ) : Shows

    /** A few facts, each with its name. */
    data class Facts(
        /** In their order. */
        val facts: List<Fact>,
    ) : Shows

    /** How the thing stands that the page is about. */
    data class State(val state: io.cortexkit.alfonso.bridge.display.State) : Shows

    /** A quiet sentence in the place of something that there isn't. */
    data class Hint(val text: String) : Shows

    /** Rows, each with a state at its end. */
    data class Rows(
        /** The rows. */
        val rows: List<StateRow>,
        /** So many more aren't here. */
        val leftOut: Long,
    ) : Shows

    /** Who wrote to whom. */
    data class Parties(
        /** The Fonso that wrote, by its id. */
        val from: String,
        /** The Fonsos that it's for, by their ids. */
        val to: List<String>,
        /** The room that it's for. Empty if it's for none. */
        val room: String,
        /** A quiet line about it. Empty if there is none. */
        val note: String,
    ) : Shows
}

/** What the Copy of a caption takes. */
sealed interface Copies {
    /** The text of the part that follows it, as that part has it. */
    data object Below : Copies

    /** This text. */
    data class Text(val text: String) : Copies
}

/** A group of parts, one below the other or side by side. */
data class Group(
    /** It's drawn as a card, with an edge and room around what's in it. */
    val card: Boolean,
    /** Its parts stand side by side. */
    val beside: Boolean,
    /** The room between two of them. */
    val gap: Gap,
    /** Where a part stands that is lower than the others beside it, or narrower than the group. */
    val align: Place,
    /** Where the parts stand when there is room left. */
    val justify: Place,
    /** Parts for which there's no room side by side go to the next line. */
    val wraps: Boolean,
)

/** The room between two parts. */
enum class Gap {
    /** None. */
    None,

    /** The smallest. */
    Tiny,

    /** A small one. */
    Small,

    /** The usual one. */
    Usual,

    /** A large one. */
    Large,
}

/** A place in the room that there is. */
enum class Place {
    /** At its beginning. */
    Start,

    /** In its middle. */
    Center,

    /** At its end. */
    End,

    /** Over all of it, or with the room between the parts. */
    Spread,
}

/** The line of a tool. */
data class Header(
    /** What stands before it. */
    val sign: ToolSign,
    /** What was done. */
    val title: String,
    /** The quieter second part. Empty if there is none. */
    val detail: String,
    /** A title that is too long is cut in its middle. */
    val cutMiddle: Boolean,
    /** It failed, so the sign is red. */
    val failed: Boolean,
)

/** What stands before the line of a tool. */
enum class ToolSign {
    /** A pen. */
    Edit,

    /** A terminal. */
    Terminal,

    /** A file. */
    File,

    /** A magnifying glass. */
    Search,

    /** A message. */
    Message,

    /** A room with several people. */
    Room,

    /** A question. */
    Question,

    /** The web. */
    Globe,

    /** The window of a program. */
    Window,

    /** A Fonso. */
    Fonso,

    /** Something to do. */
    Task,

    /** A tool of any kind. */
    Tool,

    /** A list with ticks. */
    Checklist,

    /** A worker. */
    Worker,

    /** An open book. */
    Reader,

    /** A stamp. */
    Stamp,

    /** What is remembered. */
    Memory,
}

/** What words or a sign mean, for their color. The colors are the app's. */
enum class Tone {
    /** Ordinary words. */
    Plain,

    /** Quiet ones. */
    Quiet,

    /** Something goes on, or is worth knowing. */
    Info,

    /** It went well. */
    Good,

    /** It needs a look. */
    Careful,

    /** It went wrong. */
    Bad,
}

/** A text in one look. */
data class Text(
    /** The text. */
    val source: Source,
    /** Its font. */
    val font: Font,
    /** Its size. */
    val size: Size,
    /** What it means. */
    val tone: Tone,
    /** It has so many lines at most, and what is longer ends with "…". `null` shows all of it. */
    val mostLines: Long?,
)

/** A font. */
enum class Font {
    /** The ordinary one. */
    Body,

    /** The one for code, in which all signs have the same width. */
    Mono,

    /** One with serifs, for a text to read. */
    Serif,
}

/** The size of a text. */
enum class Size {
    /** Smaller than the ordinary one. */
    Small,

    /** The ordinary one. */
    Usual,

    /** Larger. */
    Large,
}

/**
 * A text as it was written, and what it is.
 *
 * These are the texts that the one form for written words, code and files draws. They come whole, but for what a card
 * may show at most.
 */
data class Source(
    /** The text. */
    val text: String,
    /** Finished Markdown, made from the visible text. Copy still takes [Source.text]. */
    val written: Written?,
    /** What it is. */
    val kind: SourceKind,
    /** It's shown with its beginning only, until the person asks for all of it. */
    val folds: Boolean,
    /** So many more lines aren't here. */
    val leftOut: Long,
)

/** What a source text is. */
sealed interface SourceKind {
    /** Words without any marks. */
    data object Plain : SourceKind

    /** Markdown. */
    data object Markdown : SourceKind

    /**
     * Markdown of which only the marks within a line count: code, bold and slanted words, struck ones, and links as
     * their words.
     */
    data object Inline : SourceKind

    /** Code, in this language if the maker names one. */
    data class Code(
        /** Its name. */
        val language: String?,
    ) : SourceKind

    /** All of a file, by its path. The path says how it's drawn. */
    data class File(
        /** The path. */
        val path: String,
    ) : SourceKind
}

/** A paragraph of the maker's own words. */
data class Words(
    /** The level of a heading, from 1 to 6. `null` for a paragraph. */
    val heading: Long?,
    /** Its pieces, in their order. */
    val pieces: List<Piece>,
)

/** A piece of a paragraph. */
sealed interface Piece {
    /** Words. */
    data class Words(
        /** The words. */
        val text: String,
        /** How they look. */
        val look: Look,
    ) : Piece

    /** A small label. */
    data class Badge(
        /** The words. */
        val text: String,
        /** What they mean. */
        val tone: Tone,
    ) : Piece

    /** A Fonso, by its id. */
    data class Fonso(
        /** The id. */
        val id: String,
    ) : Piece

    /** A model, by its id. */
    data class Model(
        /** The id. */
        val id: String,
    ) : Piece

    /** How long something took, or takes. */
    data class Elapsed(
        /** Its beginning, in Unix milliseconds. */
        val began: Long,
        /** Its end. */
        val ended: Long?,
    ) : Piece

    /** Something that a tap opens. */
    data class Opens(
        /** What it is. */
        val opens: io.cortexkit.alfonso.bridge.display.Opens,
        /** What it's called. */
        val label: String,
    ) : Piece
}

/** How a few words of a paragraph look. */
data class Look(
    /** Bold. */
    val bold: Boolean,
    /** Slanted. */
    val slanted: Boolean,
    /** Struck out. */
    val struck: Boolean,
    /** They are code. */
    val code: Boolean,
    /** What they mean. */
    val tone: Tone,
)

/** A table. */
data class Table(
    /** Its columns, all of the same width unless their content needs more. */
    val columns: List<Column>,
    /** Its rows. Each has as many cells as there are columns. */
    val rows: List<CardRow>,
    /** So many more aren't here. */
    val leftOut: Long,
)

/** A column of a table. */
data class Column(
    /** What stands at its head. */
    val label: String,
    /** It holds numbers, which stand at its right side. */
    val numbers: Boolean,
)

/** An item of a list. */
data class Item(
    /** Its title. */
    val title: String,
    /** The line below it. Empty if there is none. */
    val detail: String,
    /** What stands at its end. Empty if there is nothing. */
    val end: String,
    /** What the point before it means. `null` for no point. */
    val tone: Tone?,
)

/** Changes to one or more files. */
data class Changes(
    /** The files. One without a path stands on a page that names its file elsewhere. */
    val files: List<FileChange>,
    /** So many more lines aren't here. */
    val leftOut: Long,
)

/** The changes to one file. */
data class FileChange(
    /** The file. Empty if the part doesn't name it. */
    val path: String,
    /** Its name before it was moved. Empty if it wasn't, or if nobody says so. */
    val was: String,
    /** What was done to it. */
    val how: How,
    /** So many lines are new. */
    val added: Long,
    /** So many lines went. */
    val removed: Long,
    /** The places in it. */
    val places: List<ChangedPlace>,
)

/** What was done to a file. */
enum class How {
    /** Some of it was changed. */
    Changed,

    /** It's new. */
    New,

    /** It's gone. */
    Deleted,

    /** It has another name. */
    Moved,
}

/** Lines that belong together. */
data class ChangedPlace(
    /** What stands above them. Empty if nothing does. */
    val title: String,
    /** The lines. */
    val lines: List<ChangedLine>,
)

/** A line of a change. */
data class ChangedLine(
    /** What it is. */
    val kind: LineKind,
    /** Its number in the old file, if it's there and known. */
    val old: Long?,
    /** Its number in the new file, if it's there and known. */
    val new: Long?,
    /** The line. */
    val text: String,
    /** What of it's marked, from one place to another, in UTF-16 units. */
    val marks: List<Pair<Long, Long>>,
)

/** What a line of a change is. */
enum class LineKind {
    /** Both files have it. */
    Same,

    /** It's new. */
    New,

    /** It went. */
    Gone,

    /** Nobody says. */
    Plain,
}

/** Lines of one file. */
data class Lines(
    /** The file. Empty if it isn't named. */
    val path: String,
    /** The lines. */
    val lines: List<NumberedLine>,
    /** Not all of them stand next to each other in the file. */
    val sparse: Boolean,
    /** How many lines the file has. */
    val total: Long?,
    /** So many more aren't here. */
    val leftOut: Long,
)

/** A line with its number. */
data class NumberedLine(
    /** Its number. */
    val number: Long?,
    /** The line. */
    val text: String,
    /** What of it's marked, from one place to another, in UTF-16 units. */
    val marks: List<Pair<Long, Long>>,
    /** A tap opens the file of its [group][MatchGroup.opens] here. `null` when a tap does nothing. */
    val spot: Spot?,
)

/** What a search has found. */
data class Matches(
    /** Where, one after the other. */
    val groups: List<MatchGroup>,
    /** So many are shown, as the tool counts them. */
    val shown: Long?,
    /** So many were found. */
    val total: Long?,
    /** So many more lines aren't here. */
    val leftOut: Long,
)

/** What was found in one place. */
data class MatchGroup(
    /** The place: a file, a memory, a message. For a [file][MatchGroup.file] it's the last part of its path. */
    val title: String,
    /** The line below it. Empty if there is none. */
    val detail: String,
    /** What a tap opens. For a file it's the first of its lines. */
    val opens: Opens?,
    /** What else is known of the place if it's a file, whether or not it can be opened. */
    val file: InFile?,
    /** The lines. */
    val lines: List<NumberedLine>,
)

/** What was found in a file. */
data class InFile(
    /** The folder of the file as the call names it. Empty for one right in the folder of the project. */
    val folder: String,
    /** So many lines were found in it, also when not all of them are here. */
    val lines: Long,
)

/** What a command has printed. */
data class Output(
    /** Its streams. */
    val streams: List<Stream>,
    /** How many lines it has printed in all. */
    val lines: Long?,
    /** How many bytes. */
    val bytes: Long?,
    /** The number with which it has ended. */
    val exit: Long?,
    /** It still runs. */
    val runs: Boolean,
)

/** One of the two streams of a command. */
data class Stream(
    /** It's the one for errors. */
    val errors: Boolean,
    /** How it begins, or all of it. */
    val start: String,
    /** How it ends, if something between is missing. */
    val end: String?,
    /** So many lines are missing between the two. */
    val missingLines: Long?,
    /** So many bytes are. */
    val missingBytes: Long?,
)

/** A fact with its name. */
data class Fact(
    /** Its name. */
    val label: String,
    /** The fact. */
    val text: String,
    /** An id or a code that belongs to it. Empty if there is none. */
    val detail: String,
)

/** How something stands. */
data class State(
    /** In general. */
    val kind: StateKind,
    /** In the maker's words. */
    val text: String,
    /** It's about work that is delivered. */
    val delivery: Boolean,
)

/** How something stands, in general. */
enum class StateKind {
    /** It goes on. */
    Runs,

    /** It's over. */
    Ended,

    /** Somebody has accepted it. */
    Accepted,

    /** It failed. */
    Failed,

    /** Only the words say it. */
    Info,
}

/** A row with a state at its end. */
data class StateRow(
    /** What it's about. */
    val label: String,
    /** The line below it. Empty if there is none. */
    val detail: String,
    /** How it stands. */
    val state: State?,
    /** What a tap opens. */
    val opens: Opens?,
    /** It's a file: the label is its name, and the detail its folder. */
    val isFile: Boolean,
)
