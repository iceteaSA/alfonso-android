// Made by rust/phone-mirror from rust/phone-devices/src/facts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.devices

import io.cortexkit.alfonso.bridge.sentences.Sentence

/**
 * Which list something is from. The ids of each are counted for themselves.
 *
 * Their order is the one of the bell: what takes something away comes first.
 */
enum class Kind {
    /** The whole account is being deleted. There's at most one, and it's no card: its facts are a [Deletion]. */
    Deletion,

    /** A device is being removed, or gets a new access token. */
    Removal,

    /** Two accounts are being linked. */
    Link,

    /** A device wants to join. */
    Device,
}

/** Names one card for its whole life. */
data class CardId(
    /** Which list it's from. */
    val kind: Kind,
    /** Its id there. */
    val id: String,
)

/** The section "Account" of the bell. */
data class Section(
    /** What waits, in the order in which it's shown. */
    val rows: List<Row>,
    /**
     * What it adds to the badge: every row, also one that this phone can't answer. The person has to know, and another
     * device may be able to.
     */
    val count: Long,
    /** How well this is known. */
    val check: Check,
    /**
     * Nothing waits, and the account has just said so. **Only this may be shown as "nothing is waiting".** An empty
     * list of rows alone isn't enough: perhaps the phone only couldn't ask.
     */
    val nothingWaits: Boolean,
)

/** How well the lists are known. */
enum class Check {
    /** They were never read since the start, and nobody is reading them. */
    NotYet,

    /** They're being read, or will be in a moment. */
    Checking,

    /** The last reading has brought them. */
    Checked,

    /**
     * The last reading has failed. What is shown is from an earlier one. "Couldn't check with your account. Try again."
     */
    Failed,
}

/** One row of the bell. */
sealed interface Row {
    /**
     * The account is being deleted. It stands above everything else, and its facts are those of `Devices::deletion`.
     */
    data object Deletion : Row

    /** A card with a page of its own. */
    data class Card(val row: CardRow) : Row

    /**
     * "A request on your account can't be read by this version of Alfonso." It's shown because somebody is trying
     * something.
     */
    data class Unreadable(
        /** Which list it's from. */
        val kind: Kind,
        /** Its id, if at least that could be read. */
        val id: String?,
    ) : Row

    /**
     * A computer that another device of the account has added. `Devices` knows nothing of it: whoever shows the section
     * puts it in.
     */
    data class Addition(val additionRow: AdditionRow) : Row
}

/**
 * A row about a computer that another device has added. Its words come from the shared rules.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class AdditionRow(
    /** Opens its card. */
    val life: Long,
    /** What has happened. */
    val title: Sentence,
    /** The new computer, and on which device somebody has said yes. */
    val text: Sentence,
    /** Only the new computer's name, for a screen on which the sentence doesn't fit into one line. */
    val name: Sentence,
) {
    override fun toString() = "AdditionRow(..)"
}

/**
 * The deletion of the account that somebody has asked for, on this device or on another one. The row in the bell and
 * the page have the same facts, and "Cancel deletion" stands on both.
 */
data class Deletion(
    /** Names it for its whole life. `Event::CancelDeletion` has to name it. */
    val id: CardId,
    /** "Asked": when, as the time of day in Unix milliseconds by the account's clock. */
    val asked: Long,
    /** "Sign-in": how the person who has asked for it signed in. */
    val signIn: SignIn,
    /**
     * When it starts. `null` until the account has said it: a notice was faster. Then the page only says that the
     * account will be deleted.
     */
    val starts: Start?,
    /** How it stands. */
    val stands: DeletionStands,
    /**
     * What became of the last try to cancel it, if there's something to say. For [Line.NotArrived] here: "The deletion
     * wasn't cancelled. Try again."
     */
    val line: Line?,
)

/** When a deletion starts, by the last word of the account. **It can change,** and later is always possible. */
data class Start(
    /**
     * The earliest time, as the time of day in Unix milliseconds by the account's clock. Show it as a moment, and never
     * as something that runs down to zero.
     */
    val at: Long,
    /** Something holds it back: "at the earliest". When that is over, the 48 hours begin anew. */
    val hold: Hold?,
    /** The time is over by the phone's clock, and it still waits. */
    val isDue: Boolean,
)

/** What holds a deletion back. */
enum class Hold {
    /** Not every device could be told yet. */
    NotAllDevicesKnow,

    /** The mail with the link for cancelling wasn't accepted yet. */
    MailNotAccepted,

    /** Something that this version doesn't know. */
    Other,
}

/** How a deletion stands. */
sealed interface DeletionStands {
    /** It waits for its time, and "Cancel deletion" is offered. */
    data object Waits : DeletionStands

    /** This phone is cancelling it, or is looking what has become of that. The button stands still. */
    data object BeingCancelled : DeletionStands

    /**
     * Nobody knows whether it was cancelled, because the account couldn't be asked. "Check again" is offered, which
     * sends `Event::LookAgain`, and "Cancel deletion", because it does no harm twice.
     */
    data object Unsure : DeletionStands

    /** "Deletion cancelled." It's gone from the bell. This stays until `Event::DeletionSeen`. */
    data class Cancelled(val by: io.cortexkit.alfonso.bridge.devices.Cancelled) : DeletionStands
}

/** Who has cancelled a deletion. */
enum class Cancelled {
    /** The person, here. When the answer was lost, it can have been another device in the same moment. */
    ByThisPhone,

    /** The person has pressed the button here, and it was cancelled already. */
    Already,

    /** Somebody else: another device, or the link in the mail. */
    Elsewhere,

    /** The account itself, because an organization would be left without its only admin. */
    OnlyAdmin,
}

/** The row of a card. */
data class CardRow(
    /** Which card. */
    val id: CardId,
    /** What it's about. */
    val about: About,
    /** Whom it's about. */
    val who: Who,
    /** What the device calls itself. See [Page.name]. */
    val name: String?,
    /** What happens without an answer. */
    val silence: Silence,
)

/** What a card is about. */
enum class About {
    /** It wants to join the account. */
    Joins,

    /** It's being removed from the account. */
    IsRemoved,

    /** Its access token is being replaced. */
    GetsNewToken,

    /**
     * "Two accounts are being linked." The account and another one. **Nobody is asked to allow it: it happens at its
     * time, and can only be stopped,** by a device of either of the two.
     */
    Links,
}

/** Whom a card is about. */
enum class Who {
    /** This very phone. */
    ThisPhone,

    /** A computer. */
    Computer,

    /** Another device. */
    Device,

    /** No device, but the account itself: it's being linked with another one. */
    Account,
}

/** What happens when nobody answers. **It's the most important line on the page:** whoever does nothing says yes. */
data class Silence(
    /** What happens by itself. */
    val then: Then,
    /** When, as the time of day in Unix milliseconds by the account's clock. */
    val at: Long,
    /**
     * The account holds the request, so this is only the earliest time: "at the earliest". **The time then passes and
     * nothing happens.** So it's never shown as something that runs down to zero.
     */
    val isEarliest: Boolean,
    /**
     * The time is over by the phone's clock, and the card still waits: "soon", "It was due at". Together with
     * [Silence.isEarliest] not even "soon" is right.
     */
    val isDue: Boolean,
)

/** What happens by itself. */
enum class Then {
    /** The device joins. */
    Joins,

    /** The device loses its access. */
    IsRemoved,

    /** Its access token is replaced. */
    GetsNewToken,

    /** The accounts are linked. */
    Links,
}

/** The page of one card. */
data class Page(
    /** Which card. */
    val id: CardId,
    /**
     * Names what can be read and tapped here. A tap has to name it. It goes up when the request or what can be done
     * with it changes, and never when only a time or the typed code does. It never comes twice.
     */
    val version: Version,
    /** What it's about. */
    val about: About,
    /** Whom it's about. */
    val who: Who,
    /**
     * What the device calls itself, without characters that nobody can see. **It's the device's own word, so it's
     * always shown in quotation marks.**
     *
     * `null` if nothing visible is in it, or if it has 12 digits or more: a device knows its code and could write it
     * into its name, and then the page would show what has to be read from the device itself.
     */
    val name: String?,
    /** How it signed in. For a link that says nothing, because it's about no device. */
    val signIn: SignIn,
    /** Its system, if it's one that is shown. */
    val system: System?,
    /** When it was asked, as the time of day in Unix milliseconds by the account's clock. */
    val asked: Long,
    /**
     * "Approving lets it use your account and connect to your other devices." Only for a computer that joins with both
     * of its parts: for one with a single part, half of the sentence is wrong.
     */
    val joinsAsWholeComputer: Boolean,
    /** The device that a yes removes, too. */
    val replaces: Replaced?,
    /** What happens without an answer. `null` when it has ended. */
    val silence: Silence?,
    /** The code to be typed again. **Only for a removal,** and there not while the same device also wants to join. */
    val code: Digits?,
    /** How the request stands. */
    val state: State,
    /** Whether the no is offered. It always comes first. For a link it's "Stop", and the only answer. */
    val no: Boolean,
    /** Whether the yes is offered. */
    val yes: Yes,
    /** What just happened. */
    val line: Line?,
    /** How well the lists are known. */
    val check: Check,
    /** How this phone stands with its approval key. Without it, neither answer is offered. */
    val approvals: Approvals,
)

/** Names one state of what can be read and tapped on a page. */
@JvmInline
value class Version(val number: Long)

/** How a device signed in. */
enum class SignIn {
    /** With a code by email. */
    Email,

    /** With GitHub. */
    GitHub,

    /** With a passkey. */
    Passkey,

    /** With Apple. */
    Apple,

    /** With Google. */
    Google,

    /** The account hasn't recorded it, or there's no device that could have signed in. */
    NotRecorded,
}

/**
 * The systems that are shown by name. Anything else is a word of the device that nobody can vouch for, and has no line.
 */
enum class System {
    /** macOS */
    MacOs,

    /** Linux */
    Linux,

    /** Windows */
    Windows,

    /** Android */
    Android,
}

/** A device that is removed when another one takes its place. */
data class Replaced(
    /** Its name in the account's signed list. `null`: "the computer it replaces", "the device it replaces". */
    val name: String?,
    /** Whether it's certainly a computer. */
    val isComputer: Boolean,
)

/** How the request of a page stands. */
sealed interface State {
    /** It waits for an answer. */
    data object Waiting : State

    /** The yes was tapped, and the code has to be typed. The no can still be tapped. */
    data class Typing(val entry: Entry) : State

    /** An answer is under way. The buttons stand still. */
    data class Answering(
        /** Whether it's a yes. */
        val isYes: Boolean,
        /** How far it is. */
        val step: Step,
    ) : State

    /** The page can't say how it stands, and only "Check again" is offered, which sends `Event::LookAgain`. */
    data class Unsure(val doubt: Doubt) : State

    /** It has ended. The page stays until it's closed. The row is gone. */
    data class Ended(val ended: io.cortexkit.alfonso.bridge.devices.Ended) : State

    /** The account has sent something for this request that this version can't read. Nothing is offered. */
    data object Unreadable : State
}

/** What the typed code is worth. */
sealed interface Entry {
    /** There are fewer than 12 digits in the text. Nothing is said about those that are there. */
    data class Incomplete(
        /** How many are missing. */
        val missing: Long,
    ) : Entry

    /** There are more than 12 digits in the text, so nobody can say which are meant. The text stays as it is. */
    data object TooMany : Entry

    /** It isn't the code. "The code doesn't match. Check the code shown on “Name”." */
    data object Wrong : Entry

    /** It's the code. Only now can the button below the field be tapped. */
    data object Right : Entry
}

/** How far an answer is. */
enum class Step {
    /** The account is asked what has to be signed. Nothing was sent that counts. */
    Preparing,

    /** Android's prompt is open. */
    Asking,

    /** It's signed and on its way. Closing the page doesn't stop it any more. */
    Sending,
}

/** Why a page can't say how its request stands. */
enum class Doubt {
    /** "Your answer may not have reached your account. Check again to see what happened." */
    MayHaveArrived,

    /** The answer didn't count, and the lists couldn't be read afterwards. "That took too long. Try again." */
    TookTooLong,
}

/** How a request has ended. */
sealed interface Ended {
    /** The account has confirmed this phone's own answer. **Only this may be shown as "you".** */
    data class ByThisPhone(val how: How) : Ended

    /**
     * It was answered on another device while this page was open. **It's the most common end of all,** because every
     * device of the person shows the same card, and it's nothing that has gone wrong. This phone hasn't answered.
     */
    data class Elsewhere(val how: How?) : Ended

    /**
     * This phone has answered, too, and came too late, so the account hasn't taken its answer. Without a `How`:
     * "Someone already decided this."
     */
    data class Before(val how: How?) : Ended

    /**
     * It doesn't wait any more, and nobody can say who has ended it: its own time may have come, or an answer of this
     * phone has arrived after all. Without a `How`: "Already settled. Nothing to do here."
     */
    data class Over(val how: How?) : Ended
}

/** What a request has ended with, by the word of the account. */
enum class How {
    /** The device has joined. */
    Joined,

    /** The device doesn't join. */
    NotJoined,

    /** The device was removed. It may not have heard of it yet. */
    Removed,

    /** The device was removed, and has no access any more. */
    RemovedForGood,

    /** The device keeps its access. */
    Kept,

    /** Its access token was replaced. */
    TokenReplaced,

    /** Its access token stays the same. */
    TokenKept,

    /** A newer request has taken the place of this one. */
    Superseded,

    /** "Stopped. The accounts stay separate." **"You stopped it" is only right within [Ended.ByThisPhone].** */
    LinkStopped,

    /**
     * "The accounts were linked", or are about to be, and nobody can stop it any more. Only the account's own word for
     * this link says so. That it refuses to stop one doesn't: it says the same when somebody else has stopped it.
     */
    Linked,
}

/** Whether a yes is offered. */
enum class Yes {
    /** It is. */
    Offered,

    /** There's nothing to say yes to any more, or the page can't say how it stands. */
    Over,

    /** There never is one: a link of two accounts happens without it, at the time in [Page.silence]. */
    Never,

    /** This phone can't sign. See [Page.approvals]. */
    NotSetUp,

    /** The card is about this phone, which can't approve itself: "If you didn't ask for this, cancel it." */
    ThisPhone,

    /**
     * The device that is being removed also wants to join again, with the same 12 digits. This page would show the code
     * that the other one has to be told: "This device is also asking to join your account. Answer that request first."
     */
    SameDeviceJoins,
}

/** What just happened, as far as the page has a sentence for it. */
enum class Line {
    /**
     * "This request changed. Check it again before you decide." **It's also why the field is closed and what was typed
     * is gone.**
     */
    RequestChanged,

    /** "That took too long. Try again." */
    TookTooLong,

    /** "Your answer didn't reach your account. Nothing changed. You can try again." */
    NotArrived,

    /**
     * "Your account has this removal but hasn't finished it. Remove it again to finish." **"Nothing changed" would be
     * wrong.**
     */
    RemovalNotFinished,

    /** "This phone couldn't sign your answer. Nothing was sent. Try again." */
    CouldNotSign,

    /** "Set up approvals on this phone first." */
    SetUpFirst,

    /** "Couldn't reach your account. Try again." */
    Unreachable,

    /** "Your account answered in a way this version of Alfonso can't read." */
    UnreadableReply,

    /** "This phone isn't signed in to an account." */
    NotSignedIn,

    /** "This account is no longer active." */
    AccountNotActive,

    /** "Your account didn't accept this phone's sign-in. Sign in again." */
    SignInAgain,

    /** "Your account didn't accept the signature. Nothing changed." */
    SignatureRefused,

    /** "This phone can no longer answer for this account." */
    PhoneRemoved,

    /** "This request is gone." */
    RequestGone,

    /** "Someone already decided this." */
    AlreadyDecided,

    /** "Your account has no room for another device. Remove one you don't use, then approve this one again." */
    NoRoom,

    /** "Your account is busy. Try again in a minute." */
    Busy,

    /** "Your account can't take this right now. Nothing changed." */
    NotNow,

    /** "Your account refused this. Nothing changed." */
    Refused,

    /** "This version of Alfonso is too old. Please update it." */
    AppTooOld,
}

/**
 * How this phone stands with its approval key. It's shown on the page of a card and in the settings, never in the bell.
 */
data class Approvals(
    /** Where the key stands. */
    val key: Key,
    /** It's being set up. */
    val isSettingUp: Boolean,
    /** How the last attempt to set it up ended, if there's something to say. */
    val line: SetUpLine?,
)

/** Where the approval key stands. */
enum class Key {
    /** Nobody has looked yet, or Android couldn't say it. Nothing is offered. */
    NotLooked,

    /** "Set up approvals" */
    ToSetUp,

    /** The answers are offered. */
    Ready,

    /** "Set a screen lock first. Alfonso uses it to verify it's you." */
    NoScreenLock,

    /** Android 10 needs a fingerprint or face in addition to the screen lock. */
    NoFinger,

    /** Android 10 needs a sensor this phone doesn't have. */
    NoSensor,

    /**
     * The account knows another key of this phone, or Android has lost ours. "This phone can't approve new devices any
     * more. Sign out and in again to change that."
     */
    Elsewhere,
}

/** How setting up ended. */
sealed interface SetUpLine {
    /** "This phone couldn't make a key for approvals." */
    data object NoKey : SetUpLine

    /** "Set-up may not have finished. Try again." */
    data object MayNotHaveFinished : SetUpLine

    /** "Something didn't match your account. Nothing was set up." */
    data object Mismatch : SetUpLine

    /** One of the sentences for an answer. */
    data class Same(val line: Line) : SetUpLine
}

/** The page after a tap on an alert, or on a row that is gone, as long as there's no other place to go. */
enum class Arrival {
    /** "Checking with your account…" */
    Checking,

    /** "This request is no longer waiting. Nothing to do here." */
    NothingWaits,

    /** "Couldn't check with your account. The request will show under the bell once this phone can check." */
    Failed,
}
