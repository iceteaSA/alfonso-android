// Made by rust/phone-mirror from rust/phone-core/src/joining/said.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.join.OfferId
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.bridge.join.SignInWith
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.notes.Document

/**
 * What the person does while they sign in or pair. The meaning of each stands at the event of the same name in
 * `phone_join::Event`.
 *
 * One for a step that has just ended does nothing.
 */
sealed interface OnJoining {
    /** The person has chosen a way to sign in. An attempt that was open is dropped. */
    data class SignIn(val way: SignInWith) : OnJoining

    /**
     * "Open a second account anyway", on the page that says that the [address has an account
     * already][Trouble.AddressHasAccount]. The way that has led there begins anew, for a mail with the same address.
     * New random bytes each time; only the browser's ways use them. The word holds for this one attempt, and an end of
     * the app takes it back. Anywhere else it does nothing.
     */
    data object SecondAccount : OnJoining

    /** The person has typed the code from the mail. Spaces and dashes don't matter. */
    data class EnterCode(val code: Secret) : OnJoining

    /** The person wants another mail. */
    data object SendAgain : OnJoining

    /** The person wants to try again to join the account, after it couldn't be reached. */
    data object TryAgain : OnJoining

    /** The person doesn't want to wait for the approval any longer. */
    data object StopWaiting : OnJoining

    /** The person has scanned or pasted a text. It has to be unchanged. */
    data class Scanned(val text: Secret) : OnJoining

    /** The person knows that this is another computer with the name of a paired one, and wants to pair it, too. */
    data object PairItToo : OnJoining

    /** The person says whether the computer accepted the four words. */
    data class Accepted(val yes: Boolean) : OnJoining

    /**
     * The person wants to pair with this computer by comparing a code on another one that is paired with it. Also "Try
     * again" on the page of such an end.
     */
    data class Confirm(val computer: ComputerKey) : OnJoining

    /** The person says whether the other computer shows the same code as the page. */
    data class Compared(val code: String, val same: Boolean) : OnJoining

    /** "Cancel", while a pairing by comparing runs. Its page stays and says what that means. */
    data object Stop : OnJoining

    /**
     * "Check again": a computer whose answer is missing is asked what has become of the pairing. From the page of its
     * end, or from the list of what isn't finished.
     */
    data class LookAgain(val computer: ComputerKey) : OnJoining

    /** The person changes the phone's name. It counts only on the page for signing in. */
    data class Rename(val name: String) : OnJoining

    /** The person says yes to an offer. */
    data class AcceptOffer(val offer: OfferId, val computers: List<ComputerKey>) : OnJoining

    /** "Not now" or "Done", or the sheet was closed. */
    data class CloseOffer(val offer: OfferId) : OnJoining

    /** The person closes the page or goes back. */
    data object Close : OnJoining

    /**
     * The browser, or any other app, has opened the app's return address. This is the whole address.
     *
     * It has no number, because it may come to a new process of the app.
     */
    data class Returned(val address: Secret) : OnJoining
}

/** The steps of signing out and of removing one computer. [LeavingFacts] is the page for both. */
sealed interface OnLeaving {
    /** The person wants to. The page says what would be lost. */
    data object Ask : OnLeaving

    /** Remove one computer after reading the losses, or refresh a failed phone review without removing anything. */
    data object Yes : OnLeaving

    /**
     * Sign out although the phone may stay on the account's list. It counts only after [LeavingStep.Refused] or
     * [LeavingStep.NotConfirmed], with the offer from [LeavingFacts.anyway].
     */
    data class Anyway(val review: Long) : OnLeaving

    /** "Keep it". Nothing has changed. */
    data object Keep : OnLeaving
}

/** The page that stands before something is thrown away. While it's there, Kotlin shows it before every other one. */
data class LeavingFacts(
    /** What goes. */
    val what: Leaves,
    /** What the person has written or sent and what would be lost with it. */
    val lost: WouldBeLost,
    /** How far it is. */
    val step: LeavingStep,
    /** The one-use local sign-out action for the losses shown here, when offered. */
    val anyway: Long?,
)

/** What goes. */
sealed interface Leaves {
    /** The phone leaves its account. */
    data object Phone : Leaves

    /** This computer is removed from the phone. */
    data class Computer(val computer: ComputerKey) : Leaves
}

/** How far it is. */
sealed interface LeavingStep {
    /** The person decides whether to remove a computer. */
    data object Asks : LeavingStep

    /** The phone is reading the losses or preparing a removal that has not been authorized yet. */
    data object Checking : LeavingStep

    /** Both the phone's losses and the service's review are ready for a numbered press. */
    data class Reviewed(
        /** The only number that can confirm this review. */
        val review: Long,
        /** The service says removing this phone would leave no device that can approve a new one. */
        val warned: Boolean,
    ) : LeavingStep

    /** It's being done. It can't be stopped, and nothing new goes out. */
    data object UnderWay : LeavingStep

    /**
     * The account's service has said no, or the phone couldn't sign. The word is for the details and no text for a
     * person. Nothing has changed.
     */
    data class Refused(val word: String) : LeavingStep

    /**
     * Nobody knows whether the phone is off the account's list: there was no connection, no answer, or the service
     * doesn't know such a phone.
     */
    data object NotConfirmed : LeavingStep
}

/** What would be lost. Each list is in the order in which it was written. */
data class WouldBeLost(
    /** Posts that haven't arrived. */
    val posts: List<LostPost>,
    /** Messages to Fonsos that haven't arrived. */
    val messages: List<LostMessage>,
    /** Things that were sent to a computer and of which nobody knows yet whether they were done. */
    val changes: List<LostChange>,
    /**
     * Approvals on their way whose vault hasn't answered yet, or whose card hasn't heard it: "2 approvals are still on
     * their way". Whether they count is decided at the computers, and this phone won't hear it any more.
     */
    val approvals: Long,
    /** Answers to questions that are half written. */
    val answers: List<LostAnswer>,
    /** Words in a field that weren't sent. */
    val drafts: List<LostDraft>,
    /** Notes on documents that weren't sent, or of which nobody knows yet whether they have arrived. */
    val notes: List<LostNotes>,
    /** So many voice messages that aren't text yet. */
    val recordings: Long,
)

/** See [WouldBeLost.posts]. */
data class LostPost(
    /** The computer through which it goes. */
    val computer: ComputerKey,
    /** The room. */
    val room: RoomId,
    /** How it begins. */
    val words: Beginning,
    /**
     * It has gone out, and nobody knows whether it has arrived. **Say of it only that it's still on its way,** and not
     * that it's lost.
     */
    val mayHaveArrived: Boolean,
)

/** See [WouldBeLost.messages]. */
data class LostMessage(
    /** The computer that has the Fonso. `null` when nobody knows where it is. */
    val computer: ComputerKey?,
    /** The Fonso. */
    val fonso: FonsoId,
    /** How it begins. Empty when it has only files. */
    val words: Beginning,
    /** How many files go with it. */
    val files: Long,
    /** As in [LostPost]. */
    val mayHaveArrived: Boolean,
)

/** See [WouldBeLost.changes]. */
data class LostChange(
    /** The computer it went to. `null` if it isn't paired any more. */
    val computer: ComputerKey?,
    /** What it does. */
    val kind: io.cortexkit.alfonso.bridge.changes.Kind,
)

/** See [WouldBeLost.answers]. */
data class LostAnswer(
    /** The computer that asks. */
    val computer: ComputerKey,
    /** The question. */
    val question: QuestionId,
)

/** See [WouldBeLost.drafts]. */
data class LostDraft(
    /** The computer where the Fonso or the room is. */
    val computer: ComputerKey,
    /** The field. */
    val field: Field,
    /** How it begins. Empty when it has only files. */
    val words: Beginning,
    /** How many files are attached to it. */
    val files: Long,
)

/** See [WouldBeLost.notes]. One for each document: "3 notes to Juniper aren't sent". */
data class LostNotes(
    /** The computer that would get them. */
    val computer: ComputerKey,
    /** The document. `null` if another version of the app has written its name. */
    val document: Document?,
    /** The Fonso that would get them, if it's known. */
    val fonso: FonsoId?,
    /** So much isn't sent. */
    val drafts: Count,
    /** So much is on its way. */
    val onTheirWay: Count,
)

/**
 * How something begins that the person has written, enough to recognize it: 80 characters at most. It's for the page
 * alone and never for a record.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class Beginning(val text: String) {
    override fun toString() = "Beginning(..)"
}

/**
 * Why the phone belongs to no account since the last time, and how much was still open then. It stands on the sign-in
 * page until the person has read it, see [Kind.ForgetLost].
 */
data class SignedOut(
    /** Why. */
    val why: WhySignedOut,
    /** Posts in rooms **and messages to Fonsos** that surely hadn't arrived, both counted together. */
    val posts: Long,
    /**
     * Things of which nobody knows whether they were done. Approvals that were on their way are among them, and posts
     * and messages that had gone out without an answer. **Never say that these are lost.**
     */
    val changes: Long,
    /** Half-written answers. */
    val answers: Long,
    /** Words in fields. */
    val drafts: Long,
    /** Notes on documents. */
    val notes: Long,
    /** Voice messages that weren't text yet. */
    val recordings: Long,
)

/** Why. */
enum class WhySignedOut {
    /** The person has signed out on this phone, and the account has taken it off its list. */
    ByThePerson,

    /**
     * The person has signed out, and the phone may still be on the account's list. They can remove it there on another
     * device.
     */
    StillListed,

    /** The phone was removed from the account, on another device. */
    DeviceRemoved,

    /** The account was deleted. */
    AccountDeleted,
}
