// Made by rust/phone-mirror from alfonso-rules/crates/add-computer-page/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.addcomputerpage

/**
 * The color of the card.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Ground {
    /** The usual one. */
    Usual,

    /** That of a warning. */
    Warning,
}

/**
 * Where the code comes in.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Field {
    /**
     * The picture of the camera. It runs only while this stands on the page. Hand in what it reads with
     * `Event::Scanned`.
     */
    Scanner,

    /**
     * The field for the twelve digits. It's empty when it appears, and after each code that wasn't good. See `typed`).
     */
    Digits,
}

/**
 * The title.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Title {
    /** “Add a computer”. */
    AddAComputer,

    /** The question. */
    Add,

    /** The question for one that's in the account already. */
    Connect,

    /** After the yes. */
    Adding,

    /** The same for one that's in the account already. */
    Connecting,

    /** The service has the approval. */
    Added,

    /** One that was in the account already can connect now. */
    CanConnect,

    /** It's being taken back. */
    Removing,

    /** It was taken back. */
    Removed,

    /**
     * The person wanted to take it back, and the check was stopped or wasn't possible. Nothing is under way, and
     * “Remove” works again.
     */
    Remove,

    /** On the card of another device: a computer was added. */
    WasAdded,
}

/**
 * By what a row is known again. It stays the same as long as the page lives.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface RowKey {
    /** A computer, by the key that the app gave. */
    data class Computer(val text: String) : RowKey {
        override fun toString() = "Computer(..)"
    }

    /** The device on which the page stands. */
    data object ThisDevice : RowKey
}

/**
 * What stands on the right of a row.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Says {
    /** It's on now. */
    data object OnNow : Says

    /** The new computer works with it when it's on again. */
    data object WhenOnAgain : Says

    /** The connection stands. */
    data object Connected : Says

    /** The connection comes when it's on again. */
    data object ConnectsWhenOn : Says

    /** It lets the new computer in at this moment. */
    data class LetsInAt(val number: Long) : Says {
        override fun toString() = "LetsInAt(..)"
    }

    /** It asks somebody there first. That can be known before the yes or only after it. */
    data object AsksThere : Says

    /** It didn't take it. The reason stands below the rows, so that no row gets higher. */
    data object NotTaken : Says

    /** It needs an update first. */
    data object NeedsUpdate : Says
}

/**
 * What a button does.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Press {
    /** Go from the scanner to the digits. */
    TypeInstead,

    /** The same from the page about the camera. */
    TypeCode,

    /** Open the device's settings. */
    OpenSettings,

    /**
     * Hand in the digits. The app does it itself, with `Event::Typed`, and draws the button gray until `typed`) says
     * that it can be pressed.
     */
    Continue,

    /** Leave before there is a question. */
    Cancel,

    /** Yes. */
    Add,

    /** Yes, for one that's in the account already. */
    Connect,

    /** The first press for one from another network. */
    AddAnyway,

    /** The same for one that's in the account already. */
    ConnectAnyway,

    /** The second press. */
    PressAgainToAdd,

    /** The same for one that's in the account already. */
    PressAgainToConnect,

    /** No. */
    DontAdd,

    /** No, for one that's in the account already. */
    NotNow,

    /** Leave. What was begun goes on. */
    Close,

    /** Leave, everything is done. */
    Done,

    /** Take the new computer back. */
    Remove,

    /** Open the new computer's page. */
    Open,

    /** Scan another code. */
    ScanAgain,

    /** Type another code. */
    TypeAgain,

    /** Go to the person's computers. */
    OpenComputers,

    /** Sign in. */
    SignIn,

    /** On the card of another device: that wasn't me, remove it. */
    NotMe,
}

/**
 * How a button looks.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Look {
    /** The one to press. */
    Strong,

    /** With an outline. */
    Plain,

    /** In the color of a no. */
    Red,
}
