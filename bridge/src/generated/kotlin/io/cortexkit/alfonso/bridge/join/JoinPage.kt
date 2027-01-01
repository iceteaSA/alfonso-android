// Made by rust/phone-mirror from rust/phone-join/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.join

import io.cortexkit.alfonso.bridge.ComputerKey

/**
 * What the app is waiting for, with everything a screen needs to know about it.
 *
 * The caller compares it with the last one as a whole, and sends it on when it differs.
 */
sealed interface Page {
    /** The person chooses a way to sign in. */
    data class SignIn(
        /** The way that was chosen, while it's under way. The person may choose another one meanwhile. */
        val underWay: Way?,
        /** The address that was typed last, for its field. */
        val address: Address?,
        /** Why the person is here again, or why the last try came to nothing. */
        val trouble: Trouble?,
        /** What the phone is called, as it goes out with the sign-in. */
        val phoneName: String,
        /**
         * The person has changed the name to one with nothing in it to read: "Type a name." The old one stays. It's
         * over with the next name, and when the person closes the field.
         */
        val nameIsEmpty: Boolean,
    ) : Page

    /** The person types the code from the mail. */
    data class EmailCode(
        /** Where the mail went. */
        val address: Address,
        /** When another mail can be asked for, on the steady clock. It can be over already. */
        val sendAgainAt: Long,
        /** Another mail is being asked for. A code can't be checked meanwhile. */
        val sending: Boolean,
        /** A code is being checked. */
        val checking: Boolean,
        /** Why the last code or the last mail came to nothing. */
        val trouble: Trouble?,
    ) : Page

    /** The sign-in is done, and the phone joins the account. */
    data class Joining(
        /** Why the phone couldn't join. The person can try again, or go back. */
        val trouble: Trouble?,
    ) : Page

    /** Another device of the account has to approve this phone. */
    data class WaitingForApproval(
        /** The code to compare with the other device. */
        val code: String,
        /** Since when the request waits, as the time of day in Unix milliseconds. */
        val since: Long,
        /** Whether the person has stopped it. */
        val stopping: Stopping,
        /** The latest reply didn't prove that the account's signing key comes from CortexKit. */
        val accountKeyUnproven: Boolean,
    ) : Page

    /** The phone belongs to the account and has no computer yet. */
    data class NoComputer(
        /**
         * The person had stopped waiting for the approval, and somebody has given it all the same. The page says that
         * this has just happened, and that the phone can be removed from the account. **The app never does that by
         * itself.** Closing the page or scanning a code ends it.
         */
        val afterAll: Boolean,
    ) : Page

    /** A computer is being paired. */
    data class Pairing(
        /** Its name, as soon as it's sure. */
        val name: String?,
        /**
         * The computer was paired before, and this proves the phone to it again. Nobody is asked whether the computer
         * accepted the words.
         */
        val provesAgain: Boolean,
        /** How far it is. */
        val phase: Phase,
    ) : Page

    /** The computer is paired. */
    data class Paired(
        /** Its name. */
        val name: String,
        /** What it says about the phone's proof. */
        val proof: Proof,
    ) : Page

    /** The pairing has ended with nothing. */
    data class PairingEnded(
        /** The computer's name, if it was sure. */
        val name: String?,
        /** Why. */
        val why: PairingEnd,
        /** What can be tried again. */
        val again: Again,
    ) : Page

    /** A computer is being paired by a code that the person compares with another computer. */
    data class Confirming(
        /** The computer that the phone pairs with. */
        val computer: ComputerKey,
        /** Its name, from the account's list. */
        val name: String,
        /** How far it is. */
        val phase: ConfirmPhase,
    ) : Page

    /** That has ended without a new computer. */
    data class ConfirmingEnded(
        /** The computer. */
        val computer: ComputerKey,
        /** Its name. */
        val name: String,
        /** The other computer, if it was known already. */
        val confirmer: String?,
        /** Why. */
        val why: ConfirmEnd,
        /** The button. */
        val again: ConfirmAgain,
        /** The person has pressed "Check again", and the computer is being asked. */
        val isChecking: Boolean,
        /** More about [ConfirmEnd.Failed], if the library knows why. */
        val trouble: io.cortexkit.alfonso.bridge.causes.Trouble?,
    ) : Page

    /** Nothing of all this is open. The ordinary pages are there. */
    data object Done : Page
}

/**
 * How far a pairing is whose code is compared with another computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface ConfirmPhase {
    /** "Connecting to home-pc…" */
    data object Connecting : ConfirmPhase

    /** It makes its proof. */
    data object GettingReady : ConfirmPhase

    /** The person compares the codes. */
    data class Compare(
        /**
         * The code that this phone has computed: two groups of three digits. What the person says about it has to name
         * it.
         */
        val code: String,
        /** The computer that has to show the same one. */
        val confirmer: String,
    ) : ConfirmPhase {
        override fun toString() = "Compare(..)"
    }

    /**
     * The person has said that the codes are the same: "Waiting for home-pc…", "Confirm on studio if you haven't."
     */
    data class Waiting(
        /** The other computer. */
        val confirmer: String,
    ) : ConfirmPhase {
        override fun toString() = "Waiting(..)"
    }
}

/** Why comparing a code has ended without a new computer. */
enum class ConfirmEnd {
    /** The person has said that the codes differ: "Nothing was paired. The codes didn't match." */
    DidntMatch,

    /** "The pairing was cancelled." */
    Cancelled,

    /** "home-pc didn't add this phone. It was declined, ran out of time, or was cancelled." */
    NotAdded,

    /**
     * The computer never answered, nearly always because nobody has begun on the other one: "Start Add a phone or app
     * on another computer first, then try again. If you already did, check that home-pc is on and reachable."
     */
    NoConnection,

    /** "home-pc doesn't accept phones." */
    PhonesNotAccepted,

    /** "home-pc refused to add this phone." */
    Refused,

    /** "This phone couldn't save the pairing." */
    NotSaved,

    /** "Pairing with home-pc failed. Nothing was saved." */
    Failed,

    /**
     * The person has stopped waiting after they had said that the codes are the same: "Stopped waiting for home-pc. It
     * may still have added this phone."
     */
    Stopped,

    /** They had said it, and no answer came: "home-pc didn't answer in time." It may have added this phone. */
    NoAnswer,

    /**
     * The phone has nothing left to ask the computer with, because a day has passed or the computer was removed from
     * the account: "There's nothing left to check."
     */
    NothingLeft,
}

/** The button of a [ConfirmEnd]. */
enum class ConfirmAgain {
    /** "Back". */
    Back,

    /** "Try again", with the same computer. */
    TryAgain,

    /** "Check again": the computer is asked what has become of it. Nothing is paired anew. */
    CheckAgain,
}

/**
 * The sheet of a computer that offers to pair this phone with others, too. It lies over whatever is open and takes
 * nothing away.
 */
data class OfferSheet(
    /** The number of the offer. Every answer names it. */
    val id: OfferId,
    /** The computer that makes it. */
    val from: String,
    /** How far it is. */
    val step: OfferStep,
    /**
     * The computers that can be paired, by their names in the account's list. **A yes counts only with exactly their
     * keys.**
     */
    val computers: List<OfferRow>,
    /** Computers that were offered and that the account's list doesn't have. They're never paired. */
    val leftOut: List<LeftOut>,
)

/** One computer of an offer. */
data class OfferRow(
    /** Its key. */
    val computer: ComputerKey,
    /** Its name in the account's list. */
    val name: String,
    /** How far it is. [OfferState.Waiting] until the person has said yes. */
    val state: OfferState,
    /** More about [WhyNotPaired.Failed], if the library knows why. */
    val trouble: io.cortexkit.alfonso.bridge.causes.Trouble?,
)

/** How far an offer is. */
sealed interface OfferStep {
    /** "Pair with 2 more computers?" */
    data object Asks : OfferStep

    /** The person has said yes: "Keep Alfonso open until it finishes." It can't be closed. */
    data object Pairs : OfferStep

    /** "Paired with 1 of 2 computers", "Done". */
    data class Over(
        /** So many of them are paired now. */
        val paired: Long,
    ) : OfferStep

    /**
     * It ended while the person was looking at it, before they had said anything: "This offer ended. Nothing was
     * paired.", "Done".
     */
    data object Ended : OfferStep

    /** All that was offered was [left out][OfferSheet.leftOut]. Only that is said, and "Done". */
    data object NothingToPair : OfferStep
}

/** A way to sign in. */
enum class Way {
    /** A code by mail. */
    Email,

    /** A passkey. */
    Passkey,

    /** GitHub's page in the browser. */
    GitHub,

    /** Android's button for Google. */
    Google,

    /** Apple's page in the browser. */
    Apple,
}

/**
 * The ways that lead to an account, in the order in which the service has named them, each once. **It can be empty,**
 * when this app knows none of them.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class AccountWays(val list: List<Way>) {
    override fun toString() = "AccountWays(..)"
}

/** Why the person has to do something again. */
sealed interface Trouble {
    /** The code from the mail is wrong. */
    data object WrongCode : Trouble

    /** Too many wrong codes. This one can't be used any more. */
    data object TooManyTries : Trouble

    /** It took too long. */
    data object Expired : Trouble

    /** The service takes no more requests for a while. */
    data class TooManyRequests(
        /** So many minutes. */
        val minutes: Long,
    ) : Trouble

    /** No account uses this passkey, or the phone has none. */
    data object NoSuchPasskey : Trouble

    /** This way isn't switched on, or the phone doesn't have what it needs. Another way may work. */
    data class WayNotThere(val way: Way) : Trouble

    /** It didn't work, and nobody can say more. */
    data object DidntWork : Trouble

    /** The account couldn't be reached. */
    data object NoConnection : Trouble

    /** The account's signing key couldn't be proven, so the phone didn't join. */
    data object AccountKeyUnproven : Trouble

    /** The phone's network prevented it from reaching the account. */
    data class Proxy(val why: ProxyTrouble) : Trouble

    /**
     * The answer about the code from the mail was lost, and the second try found the code used up or too old. So it may
     * have been right, and nobody knows. Only a new one helps.
     */
    data object MaybeAccepted : Trouble

    /**
     * The app was ended after the sign-in was used up and before it had led anywhere. Or the person has come back from
     * the browser, and the sign-in that they had begun there isn't known any more.
     */
    data object Interrupted : Trouble

    /**
     * No mail can ever reach the address that was typed, so none was sent. It's still in its field: "We can't send
     * email to this address. Check the spelling, or sign in another way."
     */
    data object NoMailReachesIt : Trouble

    /**
     * The person has proven an address that has an account already, and this way would have opened another one: "This
     * address already has a CortexKit account. Sign in with GitHub, as you did before." Nothing was opened, and this
     * sign-in is over. Beside these ways, the person can open a second account all the same.
     */
    data class AddressHasAccount(val ways: AccountWays) : Trouble

    /** The account has refused this phone. */
    data class Refused(val why: Refusal) : Trouble

    /**
     * The service takes no calls from an app this old any more: "This version of Alfonso is too old. Please update it."
     */
    data object AppTooOld : Trouble
}

/** Why the phone can't reach the account through its network. */
enum class ProxyTrouble {
    /** It can't be reached or says nothing, or it can't be trusted itself. */
    NoAnswer,

    /** It answers, and doesn't let the phone through to the account's service. */
    Refuses,

    /** It wants a name and a password, and has none or not the right ones. */
    WantsSignIn,

    /** The proxy address or protocol can't be used. */
    CannotBeUsed,

    /** The phone doesn't trust the certificate it received. */
    Untrusted,

    /** The certificate isn't valid at the time shown by the phone's clock. */
    Expired,

    /** The certificate belongs to a different host. */
    WrongHost,
}

/** Why the account doesn't take this phone, or doesn't keep it. */
sealed interface Refusal {
    /** Another device has declined the request, or it was withdrawn. */
    data object Declined : Refusal

    /** The account isn't active. */
    data object AccountNotActive : Refusal

    /** The account was deleted. */
    data object AccountDeleted : Refusal

    /** The account is about to be deleted. */
    data object AccountDeletionPending : Refusal

    /** The service doesn't know the request any more. */
    data object RequestNotFound : Refusal

    /**
     * The request was given up on this phone, and nobody knows how the account took it: it may still wait there, or may
     * have been approved. Only the list of devices on another device says it.
     */
    data object Unconfirmed : Refusal

    /** The phone was removed from the account's list. */
    data object DeviceRemoved : Refusal

    /**
     * This phone still belongs to another account, or waits there to be let in. Signing in again doesn't help: it has
     * to be removed there first.
     */
    data object InAnotherAccount : Refusal

    /** The account holds as many devices as it can. Signing in again helps only after one of them was removed. */
    data object AccountFull : Refusal

    /**
     * The last request from this phone was withdrawn or declined, and it may ask again only a day later. Trying again
     * before that is useless.
     */
    data class AskedBefore(
        /** When it may ask again, in Unix milliseconds. `null` when that isn't known. */
        val until: Long?,
    ) : Refusal

    /**
     * The account has as many open requests as it takes. Waiting doesn't help: one of them has to be answered on
     * another device first.
     */
    data object TooManyWaiting : Refusal

    /** Too many tries within a short time. */
    data class TooManyTries(
        /** When the next one is taken, in Unix milliseconds. `null` when that isn't known. */
        val until: Long?,
    ) : Refusal

    /** Any other no. */
    data object Refused : Refusal
}

/** Whether a request that waits for approval is being withdrawn. */
enum class Stopping {
    /** No. */
    No,

    /** Yes. */
    UnderWay,

    /**
     * It couldn't be withdrawn, nearly always because there is no connection. So it still waits on the other devices.
     * The person can stop it again. Also after an end of the app in the middle of it, and when somebody has approved
     * the phone already and the account can't let it in just now: then the app finishes the joining when it asks the
     * account again.
     */
    Failed,

    /**
     * Somebody had approved it already, and what the account hands out can't be used here. The app goes on asking in
     * case joining can still finish. The person can sign out to remove this phone from the account.
     */
    AlreadyIn,
}

/**
 * How far a pairing is.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Phase {
    /** The phone looks at the code, and at the list of the account's devices. */
    data object LookingAtTheCode : Phase

    /** It connects to the computer. */
    data object Connecting : Phase

    /** It makes its proof. */
    data object GettingReady : Phase

    /** The person types these words on the computer. */
    data class Words(val words: List<String>) : Phase {
        override fun toString() = "Words(..)"
    }

    /** Did the computer accept the words? Only a yes saves it. */
    data object DidItAccept : Phase

    /** The person has said yes, or the proof is there, and the first session begins. */
    data object ConnectingAgain : Phase
}

/** What a computer says about the phone's proof. */
sealed interface Proof {
    /** It hasn't said anything yet. */
    data object NotKnownYet : Proof

    /** It trusts this phone. */
    data object Accepted : Proof

    /** It doesn't. */
    data class NotAccepted(val why: ProofReason) : Proof
}

/** Why a computer doesn't accept the phone's proof. */
enum class ProofReason {
    /** The phone's system protection is switched off. */
    Unlocked,

    /** The phone has no secure hardware for this. */
    NotHardware,

    /** Google had withdrawn the phone's key before the pairing. */
    Revoked,

    /** Google has withdrawn the phone's key after the computer had accepted it. */
    RevokedLater,

    /** The app isn't the released one. */
    OtherApp,

    /** The computer couldn't ask Google yet. It checks again by itself. */
    ListTooOld,

    /** The proof itself is wrong. */
    Invalid,

    /** A reason that this version doesn't know, or none. */
    Other,
}

/** Why the page is no longer waiting for a pairing to finish. */
sealed interface PairingEnd {
    /** The person's computer didn't accept the words. The code may be a fake. */
    data object NotConfirmed : PairingEnd

    /** The code isn't from a computer of this account. */
    data object NotInAccount : PairingEnd

    /** The account's list of devices isn't there, so the code couldn't be checked. */
    data object NotReady : PairingEnd

    /**
     * The computer didn't take this phone. Only the computer says why: somebody has declined, the words were others, or
     * it couldn't do it. So the page points there and doesn't call the words wrong.
     */
    data object Declined : PairingEnd

    /** The code was too old before there were any words. */
    data class ExpiredBeforeWords(
        /** The phone judges the age of a code by its own clock, so a wrong clock can be the reason. */
        val clock: PhoneClock,
    ) : PairingEnd

    /** Nobody typed the words in time. */
    data object ExpiredAfterWords : PairingEnd

    /** It broke off, and nobody can say more. Also when the app was ended in the middle of it. */
    data object DidntFinish : PairingEnd

    /** The person said yes. The save hasn't given an answer yet and can still finish. */
    data object StillSaving : PairingEnd

    /** The person was away from the app for too long in the middle of it. */
    data object TookTooLong : PairingEnd

    /**
     * The computer isn't connected to the account's service, and nothing has answered at its addresses. It can be off
     * or asleep, or have no internet.
     */
    data object ComputerOffline : PairingEnd

    /** The computer couldn't be reached, neither in the same network nor over the account's service. */
    data object NoNetworkPath : PairingEnd

    /**
     * The phone has no internet, so there was only the way through the local network, and Android doesn't allow that
     * one.
     */
    data object LocalNetworkNotAllowed : PairingEnd

    /** The text isn't one of our codes. */
    data object NotAPairingCode : PairingEnd

    /** The code is from a newer version than this app understands. */
    data object NewerVersion : PairingEnd

    /** The code was used before. */
    data object AlreadyUsed : PairingEnd

    /** Another computer with this name is paired already. */
    data object SameName : PairingEnd
}

/** Whether the phone's clock is right, by the time that the account service gave. */
enum class PhoneClock {
    /** No answer with a time has come since the app was started. */
    NotKnown,

    /** It's right, or nearly. */
    Right,

    /** It's off by more than two minutes. */
    Wrong,
}

/** What can be done from the page that says how a pairing stopped waiting. */
enum class Again {
    /** The same code. No computer has seen it yet. */
    ThisCode,

    /** Only a new code. */
    NewCode,

    /** The person can say that it's another computer, and pair it, too. */
    PairItToo,

    /** A code, after the app was updated. */
    AfterUpdate,

    /** The save goes on without another press. The person can leave the page. */
    Done,
}
