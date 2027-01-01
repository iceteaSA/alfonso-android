// Made by rust/phone-mirror from rust/phone-programs/src/show.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.programs

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.causes.Trouble

/**
 * Words of a computer, limited to a single line.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class TheirWords(val text: String) {
    override fun toString() = "TheirWords(..)"
}

/** How far an install is. */
sealed interface Bar {
    /** There are no byte counts to show, before a download or during a step after it. */
    data object Starting : Bar

    /** So much has arrived. */
    data class Loading(
        /** In bytes. */
        val received: Long,
        /** The whole length in bytes, if the computer knows it. */
        val total: Long?,
    ) : Bar

    /** Everything has arrived, and the computer checks it. */
    data object Checking : Bar
}

/** Why an install has failed. */
sealed interface FailedWhy {
    /** The computer couldn't download it. */
    data object Download : FailedWhy

    /** What stopped the computer from connecting for the download. */
    data class Connection(val downloadConnection: DownloadConnection) : FailedWhy

    /** The program started and didn't answer in time. */
    data object TookTooLong : FailedWhy

    /** The computer sent the sentence to show instead of a reason code. */
    data class Message(val theirWords: TheirWords) : FailedWhy

    /** What it downloaded isn't what the list of tested versions names. */
    data object WrongFile : FailedWhy

    /** The computer's disk is full. */
    data object DiskFull : FailedWhy

    /** What is recorded as installed there isn't an ordinary file. Trying again changes nothing. */
    data object UnsafePath : FailedWhy

    /** Something in CortexKit went wrong. */
    data object Internal : FailedWhy

    /** Another reason, or none. */
    data object Other : FailedWhy
}

/** A connection problem reported by a failed download. */
enum class DownloadConnection {
    /** The proxy couldn't be reached or didn't answer. */
    ProxyUnreachable,

    /** The proxy didn't let the download through. */
    ProxyRefused,

    /** The proxy requires credentials. */
    ProxyWantsSignIn,

    /** The computer doesn't trust the server's certificate. */
    TlsUntrusted,

    /** The certificate is expired or isn't valid yet. */
    TlsExpired,

    /** The certificate belongs to another address. */
    TlsWrongHost,
}

/** Why the computer hasn't begun an install. */
sealed interface Refusal {
    /** It has no current list of tested versions. */
    data object NoList : Refusal

    /** Its list doesn't name this program. */
    data object NotListed : Refusal

    /** The program is in use, or something is just being done with it. */
    data object Busy : Refusal

    /** The same install is already waiting for an answer on the computer. */
    data object AlreadyAsking : Refusal

    /** Too many other questions are waiting for an answer. */
    data object TooManyQuestions : Refusal

    /** Nobody answered the computer's question in time. */
    data object NobodyAnswered : Refusal

    /** The computer sent the sentence to show for an expired list or a wrong clock. */
    data class Message(val theirWords: TheirWords) : Refusal

    /** The listed version needs a newer CortexKit on this computer. */
    data object UpdateRequired : Refusal

    /** There is none for this kind of computer. */
    data object UnsupportedPlatform : Refusal

    /** The computer's settings name a copy, and that one doesn't work. */
    data class NamedInSettings(
        /** Why not. */
        val reason: TheirWords?,
    ) : Refusal

    /** It can't read its record of the lists. */
    data object ListDamaged : Refusal

    /** It can't read its record of what is installed. */
    data object StateDamaged : Refusal

    /** What is recorded as installed isn't an ordinary file. */
    data object UnsafePath : Refusal

    /** CortexKit doesn't install this program. */
    data object NotManaged : Refusal

    /** There is no copy of the program to set up. */
    data object NotInstalled : Refusal

    /** It can't take the request. That's a mistake of ours. */
    data object Invalid : Refusal

    /** "Verify it's you" wasn't answered with a yes. */
    data object NotVerified : Refusal

    /** It has refused with a code that this version doesn't know. */
    data object Other : Refusal
}

/** Why nothing can be installed from the phone. */
sealed interface NoInstall {
    /**
     * It has to be installed at the computer: that one doesn't let a phone do it, or CortexKit doesn't install this
     * program.
     */
    data object There : NoInstall

    /** The computer has no list of tested versions yet, for any program. */
    data object NoList : NoInstall

    /** The computer has a list, and no version of this program in it that it can install. */
    data object NoVersion : NoInstall

    /** There is no copy of the Pi chat program on the computer for CortexKit to use. */
    data object NoPi : NoInstall

    /** A copy doesn't work, and CortexKit can't put a working one beside it. */
    data class Broken(val broken: io.cortexkit.alfonso.bridge.programs.Broken) : NoInstall

    /** The computer gave its own reason why the operation is unavailable. */
    data class Unavailable(val theirWords: TheirWords) : NoInstall

    /** The computer's settings name a copy, and that one doesn't work. Another one wouldn't be used. */
    data class NamedInSettings(
        /** Why it doesn't work. */
        val reason: TheirWords?,
    ) : NoInstall
}

/** What a line about a program says. */
sealed interface Says {
    /** The person switched the program off on the computer. An ongoing install can still be shown. */
    data class SwitchedOff(
        /** Progress of an install already running. */
        val progress: Bar?,
    ) : Says

    /** The computer doesn't have it. */
    data object Missing : Says

    /** The person's own copy is there, but CortexKit doesn't use it yet. */
    data object Found : Says

    /** The copy that is there doesn't work. */
    data class Broken(
        /** Its version. */
        val version: String?,
        /** Why it doesn't work. */
        val reason: TheirWords?,
    ) : Says

    /**
     * The person has pressed "Install", and the computer hasn't said yet that it has begun. It may ask first who is
     * there.
     */
    data object Asked : Says

    /** It's being installed. */
    data class Installing(val bar: Bar) : Says

    /** It couldn't be installed. */
    data class Failed(val failedWhy: FailedWhy) : Says

    /** It's there and works. The computer has said it. */
    data object Ready : Says
}

/** The button of a line. Each opens the sheet, with `Event::Open`. */
enum class OpenWith {
    /** "Install…" */
    Install,

    /** "Set up…" */
    SetUp,

    /** "Try again…" */
    TryAgain,
}

/** A program on a computer, as a line below a sign-in or on the card of a message. */
data class Line(
    /** The computer. */
    val computer: ComputerKey,
    /** The program. */
    val program: Program,
    /** How it stands. */
    val says: Says,
    /** What CortexKit would do, or is doing, with this program. */
    val kind: InstallKind,
    /** The button, if there is one. */
    val button: OpenWith?,
    /** Why there is no button, if that has to be said. */
    val noInstall: NoInstall?,
    /** What the service's known cause explains. */
    val explanation: Explanation?,
)

/** A known cause and the words it replaces. */
data class Explanation(
    /** Where the sentence belongs. */
    val place: ExplanationPlace,
    /** The shared words, and the original prose for copying if there was any. */
    val trouble: Trouble,
)

/** Which part of the existing program notice the explanation replaces. */
enum class ExplanationPlace {
    /** The whole reason, in place of its original heading or a general refusal. */
    Heading,

    /** The service's prose below a heading that stays. */
    Reason,

    /** There's already a sentence for the cause. Only advice or copyable details may be shown. */
    Advice,
}

/** Why a model picker has no choices, including the program's installation state. */
sealed interface ModelsWhy {
    /** The same program line as below a sign-in that needs it. */
    data class Program(val line: Line) : ModelsWhy

    /** The program hasn't said yet which models it has. */
    data object Pending : ModelsWhy

    /** No sign-in or key on the computer works with this program. */
    data object NoLoginFits : ModelsWhy

    /** The person's own settings leave no model for it. */
    data object SwitchedOff : ModelsWhy

    /**
     * AI Model Routing isn't allowed to see some of the saved keys. That is allowed at the computer and never from the
     * phone.
     */
    data object KeysWithheld : ModelsWhy
}

/** What a sign-in needs on one computer. */
data class Needs(
    /** Every program that it needs and that isn't ready there. Empty as long as the computer hasn't said anything. */
    val lines: List<Line>,
    /** The computer has answered since somebody began to look, so an empty list means that nothing is needed. */
    val isKnown: Boolean,
)

/** The card of a message that was refused because the program is missing or broken. */
data class Card(
    /** The program. */
    val line: Line,
    /**
     * The last reading has brought nothing, and none is under way, so [Card.line] can be old. **Then the card says that
     * it couldn't be read and offers "Try again" in place of the line's button:** the program may be on its way
     * already, and an install that runs must never look like an offer to install it once more. "Try again" only looks
     * anew.
     */
    val couldNotBeRead: Boolean,
    /** Offer "Send again". Nothing is ever sent again by itself. */
    val sendAgain: Boolean,
)

/**
 * Which page of the sheet a press belongs to. A page that says something else, or has other buttons, has another
 * number. A screen only gives it back, and never makes one up.
 */
@JvmInline
value class PageId internal constructor(val number: Long)

/** The sheet about one program on one computer. */
data class Sheet(
    /** For `Event::Press`. */
    val id: PageId,
    /** The computer. */
    val computer: ComputerKey,
    /** The program. */
    val program: Program,
    /** What CortexKit would do, or is doing, with this program. */
    val kind: InstallKind,
    /** What it says. */
    val page: Page,
    /** Its buttons in their order. The first one is the quiet one if there are two. */
    val buttons: List<Button>,
    /** There is a session with the computer. Without one, nothing here goes on until it's back. */
    val isConnected: Boolean,
    /** What the service's known cause explains. */
    val explanation: Explanation?,
)

/** A page of the sheet. */
sealed interface Page {
    /** The person switched the program off on the computer. */
    data class SwitchedOff(
        /** Progress of an install already running. */
        val progress: Bar?,
    ) : Page

    /** The computer hasn't said yet how the program stands. */
    data object Looking : Page

    /** It couldn't be read. "Try again" reads once more, and installs nothing. */
    data object NotReached : Page

    /** A question about the operation named by [Sheet.kind]. */
    data class Asks(
        /** What the computer downloads, in bytes, if that's known. */
        val size: Long?,
    ) : Page

    /** The person has pressed, and the computer hasn't answered. It may ask first who is there. */
    data object Asked : Page

    /** It's being installed. It goes on when the sheet closes. */
    data class Runs(val bar: Bar) : Page

    /** It's there and works. */
    data object Ready : Page

    /** It couldn't be installed. */
    data class Failed(
        /** Why. */
        val why: FailedWhy,
        /** The reason in the computer's words. */
        val reason: TheirWords?,
    ) : Page

    /** The computer hasn't begun, and says why. */
    data class Refused(val refusal: Refusal) : Page

    /** Surely nothing has reached the computer. */
    data object NotSent : Page

    /** The answer was lost, and nobody can say whether the install has begun. */
    data object NotConfirmed : Page

    /** Nothing can be installed from the phone. */
    data class NoInstall(val noInstall: io.cortexkit.alfonso.bridge.programs.NoInstall) : Page
}

/** What the computer would install, or what it says it is using. */
sealed interface InstallKind {
    /** Install a program of CortexKit's own; there is no personal copy to mention. */
    data object Install : InstallKind

    /** Add what CortexKit needs to use the person's copy, without changing it. */
    data class SetUp(
        /** The version of the person's copy. */
        val version: String?,
    ) : InstallKind

    /** Install a working copy without changing the existing one. */
    data class Beside(val broken: Broken) : InstallKind

    /** Install OpenCode 2 without changing OpenCode 1 or its chats. */
    data class BesideOpenCode1(val broken: Broken) : InstallKind
}

/** A copy that doesn't work. */
data class Broken(
    /** Its version. */
    val version: String?,
    /** Why it doesn't work. */
    val reason: TheirWords?,
)

/** A button of the sheet. */
enum class Button {
    /** "Not now" */
    NotNow,

    /** "Install" */
    Install,

    /** "Set up" */
    SetUp,

    /** "Try again" */
    TryAgain,

    /** "Close" */
    Close,

    /** "Done" */
    Done,
}
