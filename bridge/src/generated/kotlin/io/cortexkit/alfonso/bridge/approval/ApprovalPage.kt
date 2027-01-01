// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

import io.cortexkit.alfonso.bridge.approvalstanding.Note
import io.cortexkit.alfonso.bridge.signed.PermissionLine

/**
 * Words that somebody wrote into the card: the program that asks, or a Fonso.
 *
 * They are data. Without a translation the screen draws `text` in a look of its own, never as Markdown or links,
 * because the one who asks may write anything.
 */
data class CardText(
    /** What the page shows without a translation. */
    val text: String,
    /** Where these words came from. */
    val at: At,
)

/** How the page obtained a text from the card. */
sealed interface At {
    /** A whole text, at the same path as in `card_words::Words::all`. */
    data class Card(val path: String) : At

    /** A cut or joined text, or a sentence of the filing program without a translation path. */
    data object Piece : At

    /**
     * A name, data (such as a command or path), or somebody's own words. Show it as it stands, set apart, without
     * claiming a language.
     */
    data object AsWritten : At
}

/**
 * The page of one approval.
 *
 * The caller compares it with the last one as a whole, and sends it on when it differs.
 */
data class Page(
    /**
     * The card's id. Two computers can have different cards with the same one.
     *
     * **It can become another one while the page is open.** See "A newer card takes over" at the top of the crate.
     */
    val id: String,
    /**
     * Names what can be read and tapped here. It goes up when the card, its options or the state change, and never when
     * only a time, a name, a choice, [Offer.needsCheck] or [Offer.thenATapIsEnough] does. It never comes twice, not
     * even on the pages of different cards.
     */
    val version: Version,
    /**
     * Names what is chosen in the [Page.sections] and what stands below them in [Page.ticksAllow], and which
     * [folder][Page.folderChoice] is chosen.
     */
    val choices: ChoicesVersion,
    /** How the request stands. Only in [State.Open] can an answer be tapped. */
    val state: State,
    /** Where it counts. It's always there and always has to be shown. */
    val place: Place,
    /**
     * Who asks. `null` until the card is there, and on a card whose yes is a signature when nothing that is signed
     * names somebody. For a change of settings it's the computer itself, and for access to the vault the facts say it.
     */
    val who: Who?,
    /**
     * “From Browser and Computer Use.” The part of CortexKit that has filed the request, when [Page.who] is a Fonso, a
     * worker or a quick session and so doesn't say it. `null` on a command, which only one part files, and on a card
     * whose yes is a signature, because nobody signed it.
     */
    val filedBy: CardText?,
    /** What a yes would allow. `null` until the card is there. */
    val what: What?,
    /** When the request is over. */
    val end: End,
    /** Until this moment on the steady clock the one who asks waits for the answer, and can go on at once with it. */
    val continueUntil: Long?,
    /** What happens without an answer. */
    val silence: Silence,
    /** What there is to choose before a yes, in the card's order. */
    val sections: List<Choosing>,
    /**
     * What the ticks in the [Page.sections] allow for good, to stand below the list. `null` if nothing that is ticked
     * does, and while too few or too many are.
     */
    val ticksAllow: TicksAllow?,
    /** The text that the person has to read before a yes. It's there while the card waits, and only on such a card. */
    val text: ToRead?,
    /** The programs that a yes can allow for good, on the card of a command. */
    val programs: Programs?,
    /**
     * “Underlined characters can look like other characters. Check them before you tap Run once.” This hint does not
     * limit the yes.
     */
    val hasLookalikes: Boolean,
    /**
     * The answers that are offered here, in the card's order, except that the yes for programs always stands behind
     * "Run once". They are there while the request is open, and they stand still while an answer is on its way and in
     * [State.GivesWay].
     *
     * For a card whose yes is a signature that's only the no. The yes is in [Page.signed].
     */
    val options: List<Offer>,
    /**
     * The folder group and its current selection, if the host draws it. The confirmation still uses an entry in
     * `options`.
     */
    val folderChoice: FolderChoice?,
    /** Why this version offers no yes, if it doesn't. For a card whose yes is a signature see [Signed.noYes]. */
    val onlyDecline: OnlyDecline?,
    /**
     * What a card says and offers whose yes is a signature. `null` for every other card.
     *
     * If it's there, nothing else on this page is from the card's own words: they aren't signed, and could say
     * something else than what is.
     */
    val signed: Signed?,
    /**
     * What the person has to know about this phone before they answer, on a card of changed settings. It stands above
     * the buttons and is there only while they are.
     *
     * With [Note.Waits][io.cortexkit.alfonso.bridge.approvalstanding.Note.Waits] the buttons are as ever. With
     * [Note.NotListed][io.cortexkit.alfonso.bridge.approvalstanding.Note.NotListed] no answer from this phone counts on
     * that computer. Then the page offers none, neither here nor in [Page.signed], and the app draws "Close" and the
     * way to the computer's page.
     */
    val keyNote: Note?,
    /** What just happened. */
    val line: Line?,
)

/** Names one state of what can be read and tapped on a page. */
@JvmInline
value class Version(val number: Long)

/** Names one state of what is chosen on a page. */
@JvmInline
value class ChoicesVersion(val number: Long)

/** How the request stands. */
sealed interface State {
    /** The card is being read. Nothing can be said yet. */
    data object Looking : State

    /**
     * The card couldn't be read, nearly always because the computer doesn't answer. It's read again as soon as that is
     * back. With [Line.PhoneNotAccepted] the computer has answered, and doesn't let this device read it.
     */
    data object Away : State

    /** It waits for an answer. Without [Page.options] see [Without]. */
    data class Open(
        /** Why there's nothing to tap, if there isn't. */
        val without: Without?,
    ) : State

    /** the device checks that it's the person. */
    data class Checking(
        /** The option that it's for. */
        val option: String,
    ) : State

    /** An answer is on its way. */
    data class Sending(
        /** The option that was sent. */
        val option: String,
    ) : State

    /**
     * The device signs and checks the person once, whatever the card asks for. For a yes that takes only a tap, the
     * device asks nothing, and this passes at once.
     */
    data class Signing(
        /**
         * The length that was tapped: the id of a [Choice][io.cortexkit.alfonso.bridge.signed.Choice]. On an ordinary
         * card it's the id of the option.
         */
        val length: String,
    ) : State

    /**
     * The computer has withdrawn this change of settings, and a newer one may come right behind it. For at most a
     * second the page stands as it was, with its buttons. None of them does anything, and nothing is said.
     */
    data object GivesWay : State

    /**
     * A signed yes is with the Credential Vault, or the vault's last word is known and isn't an end that the card has,
     * too.
     */
    data class AtTheVault(val step: AtVault) : State

    /** Nobody knows whether the answer has arrived, and the card is being read. */
    data object Unsure : State

    /**
     * Nobody knows whether the answer has arrived, and the card couldn't be read or didn't settle it. "It isn't known
     * whether this was allowed. Look on studio."
     */
    data object NotKnown : State

    /** Its time is over, and the card is being read for how it has ended. */
    data object Over : State

    /** It has ended. */
    data class Settled(val settled: io.cortexkit.alfonso.bridge.approval.Settled) : State

    /**
     * The computer has sent something that isn't a card, or not one of which this version can say how it stands.
     * "Answer this on another device."
     */
    data object Unreadable : State

    /** The request isn't here any more, and nothing is known about how it ended. */
    data class Gone(val gone: io.cortexkit.alfonso.bridge.approval.Gone) : State

    /**
     * A card of this kind has a page of its own, which reads it again: [Kind.RecoveryFile]. There's nothing to do here,
     * however the card stands, and it isn't read here any more.
     */
    data object HasItsOwnPage : State
}

/**
 * How a yes stands with the vault. While one of these is there, nothing can be tapped, not even the no: a no to the
 * card beside a permission in the vault would be a lie.
 */
enum class AtVault {
    /** "Asking the vault on home…" */
    Asking,

    /** Nobody knows what the vault has made of it, and it's asked again. "Checking what happened" */
    Unsure,

    /** The vault has allowed it, and the one who asked is being told. */
    Telling,

    /**
     * The vault has allowed it, and the one who asked couldn't be told. "This is allowed, but Ada hasn't been told. See
     * Permissions."
     */
    NotHeard,

    /**
     * Nobody can find out any more. "This may already be allowed. If Ada still needs it, she asks again. See
     * Permissions."
     */
    MayBeAllowed,
}

/** Why an open request offers nothing to tap. */
enum class Without {
    /** The card only informs. "Nothing to answer here. The details below say what to do." */
    OnlyInforms,

    /** This version can't even decline it. "Answer this on another device." */
    Elsewhere,

    /**
     * The computer takes no answer from this phone to a change of its settings. [Page.keyNote] says so, and the app
     * draws only "Close".
     */
    KeyNotListed,
}

/** Why a request isn't here any more. */
enum class Gone {
    /** The computer doesn't have it, or not any more. */
    NotThere,

    /** It isn't the person's turn. A Fonso decides. */
    FonsoDecides,
}

/** How a request has ended, by the word of the computer. */
data class Settled(
    /** What it ended with. */
    val how: Ending,
    /** Who did it. */
    val by: By,
    /** When, as the time of day in Unix milliseconds by the computer's clock. */
    val at: Long?,
    /**
     * What was allowed for good: "Always allowed: …" with these sentences, made from what was signed. Empty if the
     * option had no permission behind it. **It names no computer,** because where it counts only the Permissions page
     * says: an older app can have answered with the same option for its own computer alone.
     */
    val lasting: List<PermissionLine>,
    /**
     * What became of the thing that was allowed. `null` if the computer says nothing about it, and for many requests
     * nothing ever comes.
     */
    val outcome: Outcome?,
    /**
     * Another card that has taken the place of this one and waits on the same computer. The page offers to open it, and
     * never does it by itself. A change of settings that names the cards it stands for isn't here: the page goes over
     * to it.
     */
    val replacedBy: String?,
)

/** What a request has ended with. */
sealed interface Ending {
    /** It was allowed, with this option. */
    data class Allowed(val text: CardText?) : Ending

    /** The giving computer recorded this device's signed recovery approval. This does not attest delivery. */
    data object ApprovalRecorded : Ending

    /** It was declined, with this option if the card names one. */
    data class Declined(val text: CardText?) : Ending

    /**
     * It was answered with something that is neither a plain yes nor a plain no, or nobody here can say with what. It
     * must not be shown as allowed. With the words of the option, if the card has it.
     */
    data class Unclear(val text: CardText?) : Ending

    /** Its time ran out. */
    data object Expired : Ending

    /** The one who asked has taken it back. */
    data object Withdrawn : Ending

    /** The one who asked has taken it back, because somebody has signed in at the service and it has what it needs. */
    data object AccessAdded : Ending

    /** It was taken back, because the person has stopped the Fonso that asked. */
    data object PersonStopped : Ending
}

/** Who has ended a request. */
enum class By {
    /** The person, on this device. The only one that may be shown as "you". */
    ThisPhone,

    /** The person, on another device. */
    AnotherDevice,

    /** The person, and nobody can say on which device. */
    Somebody,

    /** A Fonso. */
    Fonso,

    /** Nobody. It ran out or was taken back. */
    Nobody,
}

/** What became of something that was allowed. */
sealed interface Outcome {
    /** The one who asked can still say it. This ends by itself after a while, because the report can be lost. */
    data object Awaited : Outcome

    /** It was done. */
    data object Done : Outcome

    /**
     * It wasn't done and won't be, with the computer's word for the reason, such as `session_ended`. New words can
     * come.
     */
    data class NotDone(val reason: String?) : Outcome

    /** The one who asked doesn't know it. */
    data object NotKnown : Outcome

    /** Something this version doesn't know. It must not be shown as done. */
    data class Other(val word: String) : Outcome
}

/** Where a yes counts. */
sealed interface Place {
    /** On the computer with this name. */
    data class On(val computer: String) : Place

    /** On every computer of the person. The name is the one of the computer that asks. */
    data class EveryComputer(
        /** The computer that has the card. */
        val askedOn: String,
    ) : Place
}

/** Who asks. */
sealed interface Who {
    /** A Fonso. */
    data class Fonso(val fonso: io.cortexkit.alfonso.bridge.approval.Fonso) : Who

    /** A worker of a Fonso. */
    data class Worker(
        /** The Fonso it works for. */
        val of: io.cortexkit.alfonso.bridge.approval.Fonso,
        /** What it is working on. */
        val title: CardText?,
    ) : Who

    /** A quick session, which has no Fonso. */
    data class QuickSession(
        /** The name of the project that it works in, if there is one. */
        val project: CardText?,
    ) : Who

    /** A program of the computer that the computer knows by name. */
    data class Program(val text: CardText) : Who

    /** A program without a name. The page says just that, never a raw name. */
    data object NotNamed : Who
}

/** A Fonso, as far as it's needed here. Its picture is found by its id. */
data class Fonso(
    /** Its id. */
    val id: String,
    /** This phone's own name for it, or else the card's. `null` if nobody knows it. */
    val name: String?,
    /**
     * **The page has to show the id,** because this device doesn't know this Fonso by itself, or knows two that are
     * called so. The name is then no more than the word of the computer that has sent the card.
     */
    val needsId: Boolean,
)

/** When a request is over. */
sealed interface End {
    /** Never by itself. */
    data object Never : End

    /** At this moment on the steady clock. */
    data class At(val at: Long) : End

    /** At a moment that can't be told: by the device's clock it's over, and the computer says that it isn't. */
    data object NotKnown : End
}

/** What happens without an answer. */
sealed interface Silence {
    /** Exactly these words, in place of any other line. */
    data class Words(val text: CardText) : Silence

    /** The same as with this option, which declines. */
    data class Option(val text: CardText) : Silence

    /**
     * The card doesn't say it, or a media spending card's choice label is the app's own word rather than the card's.
     */
    data object NotSaid : Silence
}

/** A section, and what is chosen in it. */
data class Choosing(
    /** The section. */
    val section: Section,
    /**
     * The ids of the things chosen, in the section's order. What is allowed only through the thing that it lies in
     * isn't among them: draw the ticks from [Choosing.rows].
     */
    val chosen: List<String>,
    /** How each of the section's things stands, in its order. */
    val rows: List<Ticked>,
    /** Neither too few nor too many are chosen. */
    val fits: Boolean,
)

/** One answer that can be given. */
data class Offer(
    /** Names it in a tap. */
    val id: String,
    /**
     * What stands on it. Empty for the no of a card whose yes is a signature: nobody has signed the card's word for it,
     * and the screen has one of its own. **Empty, too, when a permission stands behind it:** the words are then those
     * of [Signs.choice]. Only if that can't be read, the card's own word stands here, so that the person sees which
     * choice it is that can't be given. **Also empty on both options of a readable media card ([What.media]):** the app
     * names its own `allow_once` grant and `deny` decline. On a marked media card that doesn't fit, the one safe `deny`
     * keeps its served label.
     */
    val label: CardText,
    /** What stands below it. */
    val detail: CardText?,
    /** It allows. Otherwise it declines. */
    val allows: Boolean,
    /**
     * It allows much more than was asked for. It stands apart, under "Danger zone", and is never drawn as the main one.
     */
    val isDangerous: Boolean,
    /**
     * The first tap only arms it, and the second one counts. That's so for every dangerous one, unless it allows a
     * single time what the person has just read as a whole.
     */
    val takesTwoTaps: Boolean,
    /** The first of the two taps was made. The button says "Tap again to allow". */
    val isArmed: Boolean,
    /**
     * the device asks for the person before it goes out. The button's words can say it. It can change while the button
     * stands there, because the person has a setting for the check. The button is no new one then: a tap on it still
     * means the same.
     */
    val needsCheck: Boolean,
    /**
     * "From then on a tap is enough for everyday permissions like this one." It stands below an option that asks for
     * the finger, and says that this finger is the last one for everyday permissions here. It changes as
     * [Offer.needsCheck] does.
     */
    val thenATapIsEnough: Boolean,
    /**
     * What a yes with it signs: what stands behind the option and behind the ticks. `null` if it takes no signature.
     */
    val signs: Signs?,
    /** Why it stands there pale: it can't be signed, or not now. The other answers can be given. */
    val pale: Pale?,
    /**
     * It can be tapped. If not, it's [Offer.pale], something in [Page.sections] is missing, [Page.ticksAllow] isn't
     * read yet, [Page.text] isn't there or wasn't read, or it [waits for the end][Offer.waitsForTheEnd] of its rows.
     */
    val isReady: Boolean,
    /**
     * "Scroll to the end to see what you allow." Nothing else keeps it from being tapped: the last one of its [Rows]
     * wasn't on the screen yet. The sentence stands above the button of the yes, on the page or on the sheet, wherever
     * the rows are.
     */
    val waitsForTheEnd: Boolean,
)

/** Why this version offers no yes. */
enum class OnlyDecline {
    /** It's answered with a signature, and this version can't give that one. */
    NotBuilt,

    /** A sort of request that this version doesn't know. */
    UnknownKind,

    /** An option that this version doesn't know. */
    UnknownChoice,

    /** Something in the card can't be read. */
    NotReadable,

    /** There are characters in it that can't be seen, so it may be something else than it looks like. */
    HiddenCharacters,

    /** The card asks for a form this version doesn't understand. */
    Input,

    /** The card has no way to say no, so it isn't what it should be. */
    NoDecline,

    /** The caller hasn't given the computer's name, so nobody could see where a yes would count. */
    NoComputerName,

    /**
     * “This device can’t prove that it runs the official Alfonso app, so it can’t approve running this command. You can
     * still decline.”
     */
    AppNotProven,
}

/** What just happened. The newest one wins. */
sealed interface Line {
    /** "The request changed. Review it again." */
    data object Changed : Line

    /** “This request changed while you were choosing. ‹Mail› is gone; your other choices are kept.” */
    data class ChoicesGone(
        /** Names of up to three previously chosen items, in the order they were offered. */
        val names: List<CardText>,
        /** How many more choices disappeared. */
        val more: Long,
    ) : Line

    /**
     * "This request changed while you had it open. Please look again." The page is about another card now, see
     * [Page.id].
     */
    data object Replaced : Line

    /** "The text has changed. Read it again." Nothing was allowed. */
    data object TextChanged : Line

    /** The choices in this section aren't accepted. */
    data class WrongChoices(
        /** Its key. */
        val section: String,
    ) : Line

    /** "Nothing was approved.": the check was cancelled, or the computer wants one. */
    data object NothingApproved : Line

    /** “Nothing was approved. This request now needs your confirmation.” */
    data object ConfirmationNowNeeded : Line

    /** The check can't be done on this device. */
    data class NoCheck(val why: io.cortexkit.alfonso.bridge.approval.NoCheck) : Line

    /** The computer doesn't offer this option any more. Nothing was allowed. */
    data object NotOffered : Line

    /** "This phone can't answer approvals on studio", with the way to its proof. */
    data object PhoneNotAccepted : Line

    /**
     * "This phone isn't set up to approve on studio yet. You can still decline.", with the way to its proof. The
     * computer has refused a yes.
     */
    data object YesNotAccepted : Line

    /** "The request wasn't answered. Try again." */
    data object NotAnswered : Line

    /** The answer surely wasn't sent, because the computer couldn't be reached in time. */
    data object NotSent : Line

    /** Something about a yes that is a signature. */
    data class Signed(val line: SignedLine) : Line
}

/** Why the check can't be done. */
enum class NoCheck {
    /** The phone has no screen lock. */
    NoScreenLock,

    /**
     * It has one, but this system takes only a fingerprint or a face for the check, and none of them is set up. Android
     * 10 is like that for a key that has to be unlocked each time.
     */
    NoFinger,

    /** The same, and the phone has no sensor for either. So nothing in its settings helps. */
    NoSensor,

    /** The key for approvals is gone, for example after a change of the screen lock. */
    KeyGone,

    /** Any other reason. */
    Other,
}

/**
 * Everything in the card that says what is asked for. Of a card whose yes is a signature it has only the [What.kind].
 * Of a readable media card it has `kind`, `target` and [What.media]; `title`, `prompt` and `facts` are empty because
 * what the page says comes from `media`, never the requester's words.
 */
data class What(
    /** The sort of request. */
    val kind: Kind,
    /**
     * The typed facts of a media spending card, or `null` on every other card and on a media card that can't be read
     * exactly. When `Some`, the app draws its own sentences from these facts and its display names, not the card's
     * words.
     */
    val media: Media?,
    /**
     * For whom an ordinary spending limit would be crossed. The card's own words say only "This Alfonso", so the page
     * has to name it. `null` on every other card, also on a media card.
     */
    val spending: SpendingFor?,
    /** A short title. */
    val title: CardText?,
    /** The question in full. */
    val prompt: CardText?,
    /** What it's about. */
    val target: Target?,
    /** The command that would run outside the sandbox. All of it has to be shown, in letters of one width. */
    val command: Command?,
    /** What a tool wants to do, as filed. The words of the page decide which of it needs to be drawn separately. */
    val tool: Tool?,
    /** What a Fonso has written to a request that it passed on. The facts can have it, too. */
    val note: CardText?,
    /** The facts, for "Details". */
    val facts: List<Fact>,
    /** The author's account of what it does. */
    val explanation: Labeled?,
    /**
     * The author's account of what is new. It isn't here beside a [What.comparison], which says the same more exactly.
     */
    val changes: Labeled?,
    /** What is odd about it, each in a sentence of the service. They stand right below the question. */
    val warnings: List<CardText>,
    /** "What changed": what an automation could do until now, and what it can do with its new version. */
    val comparison: Comparison?,
    /** "What it can do": when it runs, what it reads, whom it writes to. */
    val capabilities: List<Fact>,
    /** For example the page that would be read. */
    val preview: Labeled?,
    /** The program that would be installed. */
    val source: Source?,
    /** What a trial has shown. */
    val dryRun: DryRun?,
    /** The sealed field of an open card. It never contains what the person typed. */
    val field: Field?,
    /**
     * The computer has a button beside this card with which somebody signs in at a service again. "Sign in on studio".
     * It's no answer to the card, and this page has no such button.
     */
    val hasSignIn: Boolean,
)

/**
 * Whose limit an ordinary card of the Spending Tracker is about. Each id only finds a name and is never shown, and what
 * a yes allows doesn't depend on any of them.
 */
data class SpendingFor(
    /** The Fonso that wants to spend. */
    val agentId: String?,
    /** The project, if it's the limit of a project. */
    val projectId: String?,
    /** The saved key or sign-in, if it's the limit of one, such as `apikey:openrouter:work`. */
    val credentialId: String?,
)

/** What the page can say about a field for a secret. */
data class Field(
    /** Which text belongs to this editor. A different version means the old text must be emptied. */
    val version: Version,
    /** The card's label. */
    val label: CardText,
    /** The service that filed the card and holds the key, not the Fonso on whose behalf it asks. */
    val requester: CardText?,
    /** The maximum UTF-8 byte count. */
    val maxBytes: Long,
    /** Whether a value would fit. */
    val state: FieldState,
    /** The editor must empty its text if it still has any. When open again, ask the person to type it anew. */
    val cleared: Boolean,
)

/** The only information about the editor's value that the page needs. */
enum class FieldState {
    /** Nothing has been typed. */
    Empty,

    /** The value fits in the field. */
    Ready,

    /** The value has more UTF-8 bytes than the field takes. */
    TooLong,
}

/** The sort of a request. */
sealed interface Kind {
    /** An ordinary request. */
    data object Consent : Kind

    /** A tool wants to read, write or run something. */
    data object ToolPermission : Kind

    /** macOS doesn't allow something, and the person has to change it there. */
    data object MacosPermission : Kind

    /**
     * A command wants to run outside the sandbox. "Runs outside the sandbox, with full access to your logins and
     * files."
     */
    data object SandboxEscape : Kind

    /**
     * An automation is to be installed, or a form of one from which Fonsos then make their own. It can be an ordinary
     * card or a signed one.
     */
    data object Install : Kind

    /**
     * Automations asks how an automation goes on: one that was stopped, that lost a permission, that the person
     * removed, or whose last run may not have finished. The card says all of it, and each answer is a button.
     */
    data object FlowDecision : Kind

    /** A permission is to be given, with a signature. */
    data object Permission : Kind

    /** The computer's settings are to be changed, with a signature. */
    data object Settings : Kind

    /** Saved keys, `sudo` or SSH are to be used, with a signature. */
    data object SecretUse : Kind

    /** A program wants into the Credential Vault, with a signature. */
    data object VaultAccess : Kind

    /** The giving vault asks whether to give its recovery key to another computer. */
    data object RecoveryTransfer : Kind

    /**
     * A file that brings the Credential Vault of a computer back is to be made with a passkey. It has a [page of its
     * own][State.HasItsOwnPage].
     */
    data object RecoveryFile : Kind

    /** One that this page has no yes for. */
    data class Other(val word: String) : Kind
}

/** What a request is about. */
data class Target(
    /** Its sort, such as `app` or `site`, for a symbol. New words can come. */
    val kind: String,
    /** Its name. */
    val label: CardText,
    /** What finds its picture: the name of the package in the catalog. Only a plugin's service has one. */
    val id: String?,
    /**
     * The headline asks about it by its whole name, as in "Let Cedar use Editor?". Then don't draw it once more below.
     */
    val isNamed: Boolean,
)

/** A command that would run outside the sandbox. */
data class Command(
    /** The command, with every space and line break. */
    val text: CardText,
    /** The folder it runs in. */
    val folder: CardText,
    /** The shell it runs in. */
    val shell: CardText,
    /** The same command, folder and shell, with lookalikes marked for display only. */
    val marked: CommandParts,
    /** The sandbox that it leaves: `credentials`, `standard` or `strict`. New words can come. */
    val level: String,
    /** "Keeps running after you answer." */
    val keepsRunning: Boolean,
    /** "Fonso's words": why it's needed. */
    val reason: CardText,
    /** The service's own sentence right below the command, for one of which it couldn't read every part. */
    val note: CardText?,
)

/**
 * The pieces of a sandbox command and its paths, with lookalikes distinguished from characters that cannot be drawn.
 */
data class CommandParts(
    /** One paragraph per command line, including empty lines. */
    val lines: List<Paragraph>,
    /** The folder it runs in. */
    val folder: Paragraph,
    /** The shell it runs in. */
    val shell: Paragraph,
)

/** What a tool wants to do. */
data class Tool(
    /** The command. */
    val command: CardText?,
    /** The files and folders. */
    val paths: List<CardText>,
    /** The pattern of what a lasting yes covers. */
    val covers: CardText?,
    /** The filed operation, such as `read` or `write`. */
    val operation: String?,
    /** The home folder on the computer that asks, as filed. */
    val home: String?,
    /** What the suggested folder is, if the card says. */
    val suggestedIs: String?,
    /** The card includes a lasting yes for this pattern. */
    val hasLastingYes: Boolean,
)

/** One fact. */
data class Fact(
    /** Its name. */
    val label: CardText,
    /** What it says. */
    val value: CardText,
)

/** A text with a heading. */
data class Labeled(
    /** The heading. */
    val label: CardText,
    /** The text. */
    val text: CardText,
)

/** An automation beside the version that the person has allowed. All words in it are the service's own. */
data class Comparison(
    /** With what it's compared, for "Everything else is the same as version 2, which you approved." */
    val against: CardText,
    /** The author's account of what is new. */
    val note: CardText?,
    /** What is different, one thing each. */
    val rows: List<Difference>,
)

/** One thing that is different in a new version. */
data class Difference(
    /** What it's about, such as "Runs". */
    val label: CardText,
    /** What was, and what is. */
    val change: Change,
)

/** What was, and what is. */
sealed interface Change {
    /** It's another one now. */
    data class Changed(
        /** What it was, if the service says it. */
        val before: CardText?,
        /** What it is. */
        val after: CardText,
    ) : Change

    /** It's new. */
    data class Added(val text: CardText) : Change

    /** It's gone. */
    data class Removed(val text: CardText) : Change

    /** A word for a change that this version doesn't know. The texts stand there as they are, one after the other. */
    data class Other(val list: List<CardText>) : Change
}

/** The text of a program. */
data class Source(
    /** Its language, such as `typescript`. */
    val language: String,
    /** The program. */
    val text: CardText,
)

/** What a trial has shown. */
data class DryRun(
    /** All in one sentence. */
    val summary: CardText,
    /** What would happen. */
    val would: List<CardText>,
    /** What went wrong. */
    val problems: List<CardText>,
)
