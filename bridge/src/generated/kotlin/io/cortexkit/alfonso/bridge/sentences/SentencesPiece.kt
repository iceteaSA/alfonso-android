// Made by rust/phone-mirror from alfonso-rules/crates/sentences/src/piece.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.sentences

/** A sentence, ready to be drawn. */
data class Sentence(
    /**
     * The language of the whole sentence. It isn't always the one that was asked for, so a screen reader's voice and
     * the form of numbers and times go by this.
     */
    val language: Language,
    /** What to draw, one behind the other, with nothing added between. */
    val pieces: List<Piece>,
)

/** One piece of a sentence. */
sealed interface Piece {
    /** The app's own words, with their spaces and marks. */
    data class Words(val text: String) : Piece

    /** A name, which the app draws as a name, so that it can't read as a part of the sentence. */
    data class Name(
        /** The name to show. */
        val text: String,
        /** Whose name it is, so that an app can put a face or a picture beside it. */
        val of: Of,
        /** The id as it came, to look something up. It isn't cleaned, so it's never shown. */
        val id: String?,
    ) : Piece

    /** Words from outside. The marks around them are in the [Piece.Words] beside them. */
    data class Quote(
        /** The words to show. */
        val text: String,
        /** Who said them, if that is known. */
        val from: String?,
    ) : Piece

    /** A whole number. */
    data class Count(val number: Long) : Piece

    /** Bytes. */
    data class Size(val bytes: Long) : Piece

    /**
     * An amount of money. Show at least two decimal digits and every digit up to the last nonzero one: a request can
     * cost less than a cent.
     */
    data class Money(
        /** Billionths of the currency's unit. */
        val nanos: Long,
        /** The currency's three letters, such as `USD`. */
        val currency: String,
    ) : Piece

    /** A moment. */
    data class Time(
        /** Since the beginning of 1970. */
        val at: Long,
        /** What of it is shown. */
        val form: TimeForm,
    ) : Piece

    /** Time left on the app's steady clock, not the clock that shows the time of day. */
    data class Countdown(
        /** The deadline in steady-clock milliseconds, not a duration. */
        val until: Long,
    ) : Piece

    /**
     * How long something takes, to the millisecond. An app shows seconds at the smallest and rounds up, so that nobody
     * reads "Try again in 0 seconds".
     */
    data class Duration(val millis: Long) : Piece
}

/** Whose name a name is. */
enum class Of {
    /** A Fonso. */
    Fonso,

    /** A computer. */
    Computer,

    /** A project. */
    Project,

    /** A provider of models. */
    Provider,

    /** A program. */
    Program,

    /** A part of CortexKit. */
    Module,

    /** A model. */
    Model,

    /** Something without an id or a picture, such as a file or a setting. */
    Other,

    /** A workspace. */
    Workspace,

    /** A plugin. */
    Plugin,

    /** An address, path or version written in plain characters. */
    Address,
}

/** What a sentence shows of a moment. */
enum class TimeForm {
    /** The time of day, with the day if it isn't today. */
    Moment,

    /** Only the day. */
    Day,

    /**
     * Only the time of day, because the words beside it name the day. The app writes it with 12 or 24 hours, as the
     * device is set.
     */
    Clock,

    /** How long it is from now until then. The app counts it down. */
    Left,
}
