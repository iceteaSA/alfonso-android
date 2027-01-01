// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/signed.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

import io.cortexkit.alfonso.bridge.VaultCode
import io.cortexkit.alfonso.bridge.signed.Choice
import io.cortexkit.alfonso.bridge.signed.Facts
import io.cortexkit.alfonso.bridge.signed.OnlyNo
import io.cortexkit.alfonso.bridge.signed.Timing

/** What a card says and offers whose yes is a signature. */
data class Signed(
    /** What is signed, as facts. The screen makes its sentences from them. `null` if they can't be read. */
    val facts: Facts?,
    /** Why the card can only be declined, whatever the person or the device does. */
    val onlyNo: List<OnlyNo>,
    /**
     * On the card of an automation, what it says about itself. **Nobody has signed it.** It's drawn apart from all
     * else, under "What it says about itself", and never as a reason for a yes.
     */
    val saysItself: SaysItself?,
    /**
     * The changes on a card of changed settings, in the order in which they are drawn and in the computer's words.
     * **Nobody has signed the words.** Empty for every other card.
     */
    val changes: List<ChangeRow>,
    /** What the no does on such a card. On every other card it's nothing to go by. */
    val noDoes: NoDoes,
    /**
     * The requests of a Fonso, each with its switch. They stand in the order of
     * [SecretUse.requests][io.cortexkit.alfonso.bridge.signed.SecretUse.requests], one for each. Empty for every other
     * card.
     */
    val things: List<Switch>,
    /**
     * How long it can be allowed, the narrowest first. With one, there's nothing to choose. Empty if the things
     * switched on share none.
     */
    val lengths: List<Choice>,
    /** The id of the one that is chosen. */
    val length: String?,
    /**
     * The button for the yes. It's there while the request is open, and stands still while the device signs or the
     * answer is on its way.
     */
    val yes: Yes?,
    /**
     * Why there's no such button. Of several reasons it's the one that the person can do least about. `null`, too,
     * where [Page.keyNote] says that the computer takes no answer from this phone.
     */
    val noYes: NoYes?,
    /** The vault that a yes goes to first. `null` if it goes only to the card, or if there's only the no. */
    val vault: VaultPlace?,
)

/** What an automation says about itself. It's data and unsigned, like every [CardText]. */
data class SaysItself(
    /** A short title. */
    val title: CardText?,
    /** What it does. */
    val explanation: Labeled?,
    /**
     * The author's account of what is new. It isn't here beside a [SaysItself.comparison], which says the same more
     * exactly.
     */
    val changes: Labeled?,
    /** What is odd about it, each in a sentence of the service. */
    val warnings: List<CardText>,
    /** "What changed": the version that the person has allowed, beside this one. */
    val comparison: Comparison?,
    /** "What it can do". */
    val capabilities: List<Fact>,
    /** What it would show or send. */
    val preview: Labeled?,
    /** Its program. */
    val source: Source?,
    /** What a trial has shown. */
    val dryRun: DryRun?,
    /** The card's facts. They aren't the signed ones. */
    val facts: List<Fact>,
)

/** The switch of one request. */
data class Switch(
    /** Names it in `Event::Switch` and in a yes. `null` if the card gives it no id. Then it can't be switched on. */
    val id: String?,
    /** It's on. */
    val isOn: Boolean,
    /**
     * A box or a switch belongs beside it. There's none with only one request, on a card that can only be declined, and
     * once the answer is on its way: an empty box would say that a yes to it could still follow.
     */
    val canChange: Boolean,
    /** Why it stays off for good. */
    val staysOff: StaysOff?,
    /** The vault has allowed the others and not this one. "Left out. The computer won't allow this one." */
    val leftOut: VaultCode?,
)

/** Why a request can't be switched on. */
sealed interface StaysOff {
    /** Something in it can't be allowed on this device. */
    data class CannotBeAllowed(val why: OnlyNo) : StaysOff

    /** Its own time is over, by the clock of the vault's computer. */
    data object Over : StaysOff
}

/** The button for the yes. Its words come from the length and from what is switched on. */
data class Yes(
    /** What it allows and how. */
    val choice: Choice,
    /** The ids of the requests that it's for, in the card's order. Empty where nothing can be switched. */
    val things: List<String>,
    /**
     * The first of two taps was made. The button says "Tap again to allow". It takes two if
     * [Choice.reachesFar][io.cortexkit.alfonso.bridge.signed.Choice.reachesFar].
     */
    val isArmed: Boolean,
)

/** Why no yes is offered. */
sealed interface NoYes {
    /** The reasons are in [Signed.onlyNo]. */
    data object OnlyNo : NoYes

    /**
     * What the automation's author has written, its source, its changes or what a trial of it did can't be read. It
     * isn't signed, but it stands nowhere else, and the person should have seen it. Title, prompt and facts never lead
     * here.
     */
    data object WordsNotReadable : NoYes

    /** The caller hasn't given the computer's name, so nobody could see where a yes would count. */
    data object NoComputerName : NoYes

    /** The vault has refused it for a reason that another try doesn't change. */
    data class VaultRefused(val code: VaultCode) : NoYes

    /** Its own time is over, by the clock of the vault's computer, although the card still waits. */
    data object RequestOver : NoYes

    /**
     * "Update CortexKit on studio to approve this here." Several things on the card need a signature, and its computer
     * says that one signature for all of them isn't taken there yet. The sentence names the computer that has the card,
     * see [Page.place]. After an update the yes comes by itself with the next reading.
     */
    data object ComputerTooOld : NoYes

    /**
     * Its computer hasn't been asked yet since the page was opened. If the app has ended while a yes was with the
     * vault, nobody knows of that yes any more but this computer. It's also so when the only card that is there came
     * with the reply to an answer: that one doesn't say whether the computer takes one signature for several things.
     */
    data object NotReadYet : NoYes

    /** This phone can't sign for it, or not yet. */
    data class NotHere(val why: io.cortexkit.alfonso.bridge.approval.NotHere) : NoYes

    /** Nothing is switched on, or what is on shares no length. */
    data class NothingOn(val why: io.cortexkit.alfonso.bridge.signed.NothingOn) : NoYes
}

/** Why this device can't sign for a card. */
sealed interface NotHere {
    /** "Setting this device up to approve on studio…" */
    data object Preparing : NotHere

    /** "To approve this, set up a screen lock on this device." */
    data object NoScreenLock : NotHere

    /** "To approve this, add a fingerprint or your face." See [NoCheck.NoFinger]. */
    data object NoFinger : NotHere

    /** "This device can't approve this." See [NoCheck.NoSensor]. */
    data object NoSensor : NotHere

    /**
     * "This phone isn't set up to approve permissions on studio yet. You can still decline." It names the computer that
     * has the card.
     */
    data object NotAccepted : NotHere

    /**
     * The same, but it's the computer whose vault it is that doesn't know the device's key, and that's another one than
     * the card's. The sentence names that one: [VaultPlace.name].
     */
    data object NotAcceptedAtTheVault : NotHere

    /** "Phone access is off for the vault on studio." */
    data object VaultTakesNoPhones : NotHere

    /** "This phone can't approve for this vault. Use a computer." */
    data object VaultRefusesThisPhone : NotHere

    /**
     * "Confirm this device on home first." Somebody has to do it at the vault's computer, in its window or with a
     * command.
     */
    data class VaultWantsAWord(
        /** This phone's fingerprint, for the command. */
        val phone: String,
    ) : NotHere

    /** This phone isn't paired with the computer whose vault it is. "Answer on a computer." */
    data object VaultIsElsewhere : NotHere

    /** "home can't be reached." */
    data object VaultIsAway : NotHere
}

/** The vault that a yes goes to first. */
data class VaultPlace(
    /** Its id. `null` if it doesn't know it. Then it's the one of the card's computer. */
    val id: String?,
    /** This phone's own name for its computer. `null` if the two aren't paired. */
    val name: String?,
)

/** What just happened to a yes that is a signature. */
sealed interface SignedLine {
    /** Something has changed while the device signed. "The request changed. Nothing was sent." */
    data object ChangedMeanwhile : SignedLine

    /** "The signature didn't work. Nothing was sent." */
    data object WrongSignature : SignedLine

    /** "This can't be approved on this device." */
    data object CannotBeWritten : SignedLine

    /** It can't be signed at this time, by this clock. */
    data class Time(val timing: Timing) : SignedLine

    /**
     * The computer has filed the change of settings once more, because it couldn't check the last approval. "The
     * approval couldn't be verified. Nothing was changed." It's also so when it doesn't know the key that a choice on
     * an ordinary card was signed with. Then the card still waits as it was.
     */
    data object NotVerified : SignedLine

    /**
     * "Couldn't set this up on studio. Try again." The finger was given so that a tap is enough from now on, and the
     * computer hasn't taken the device's second key, or that key couldn't sign. Nothing was allowed. The next yes takes
     * a finger again.
     */
    data object TapNotSetUp : SignedLine

    /** The vault has allowed nothing, or not all that an automation needs. */
    data class VaultNotAllowed(
        /** The requests that it would have allowed. */
        val granted: List<String>,
        /** The others. For an automation they are what is missing. */
        val refused: List<LeftOut>,
    ) : SignedLine

    /** The vault has refused the yes as a whole. Nothing was allowed. */
    data class VaultRefused(val code: VaultCode) : SignedLine

    /** "The vault couldn't be reached in time. Nothing was allowed." */
    data object VaultNotReached : SignedLine
}
