// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

import io.cortexkit.alfonso.bridge.approval.Pale
import io.cortexkit.alfonso.bridge.approval.Rows
import io.cortexkit.alfonso.bridge.approval.SignedLine
import io.cortexkit.alfonso.bridge.approval.TicksAllow

/**
 * The sheet of one installation, update or approval.
 *
 * The caller compares it with the last one as a whole, and sends it on when it differs.
 */
data class Page(
    /** What the person tapped. It's there from the first moment. */
    val asked: Asked,
    /** The computer that has made the review and gets the yes. */
    val computer: Computer,
    /** Names what can be read and tapped here. It never comes twice, not even on different sheets. */
    val version: Version,
    /** Names what is chosen and what that allows. It goes up with every change of it. */
    val choices: ChoicesVersion,
    /** How it stands. */
    val state: State,
    /** The review. It stays on the page while its request is under way. */
    val review: Review?,
    /**
     * What is different, if this review has taken the place of another one that was on the page: "The review changed".
     */
    val changed: Changes?,
    /** What there is to choose, and what is chosen. */
    val choosing: List<Choosing>,
    /** What was chosen can't be changed, because the same request goes once more. */
    val choicesAreFixed: Boolean,
    /** What each automation can do after the update that it couldn't before. All boxes need a tick, even on a retry. */
    val access: List<AccessBox>,
    /**
     * What the ticks allow for good, on all computers that it names. It stands below the lists as on an approval card.
     * `null` if no tick allows such a thing.
     */
    val ticksAllow: TicksAllow?,
    /**
     * How many permissions the ticks lead to, and how many one yes can sign. It's there from the tick on, without the
     * computer. `null` if no tick on this page can allow something for good.
     */
    val permissions: Permissions?,
    /**
     * The rows in [Page.ticksAllow], as soon as they're there. **The yes waits until the last one was on the screen,**
     * and whoever draws them says that with `Event::RowsWereRead`. If they stand [on a sheet][Rows.onASheet] of their
     * own, the button of the yes opens it, and the yes itself stands at its end.
     */
    val rows: Rows?,
    /**
     * The person will be asked who they are two times, and the button says it before: once by this phone for what the
     * ticks allow, and once by the computer, because something here isn't CortexKit's own. With other ticks it can be
     * another word. The computer can still ask when this is `false`.
     */
    val asksTwice: Boolean,
    /** When the review runs out. */
    val end: End?,
    /** Why there's no yes, if there isn't. The button then stays where it is and is gray. */
    val noYes: NoYes?,
    /** Somebody can say yes to it, from [Page.yesReadyAt] on. */
    val canSayYes: Boolean,
    /**
     * "Scroll to the end to see what you allow." Nothing speaks against a yes but that: the last one of the [Page.rows]
     * wasn't on the screen yet. The sentence stands above the button of the yes, on the page or on the sheet, wherever
     * the rows are.
     */
    val waitsForTheEnd: Boolean,
    /**
     * On the steady clock: before this moment a yes does nothing. It's never before [Page.readyAt], and later when what
     * the ticks allow has only just appeared.
     */
    val yesReadyAt: Long,
    /**
     * On the steady clock: before this moment nothing that names the [Page.version] does anything, because it has only
     * just appeared under the finger. So no button may look ready before.
     */
    val readyAt: Long,
    /** A page of its own over the review: a program or a comparison. */
    val text: TextPage?,
    /** The button that asks once more is there. What it does depends on the state, see `Event::CheckAgain`. */
    val canCheckAgain: Boolean,
    /** What just happened. */
    val line: Line?,
)

/** Names one state of what can be read and tapped on a page. */
@JvmInline
value class Version(val number: Long)

/** Names one state of what is chosen on a page. */
@JvmInline
value class ChoicesVersion(val number: Long)

/** A computer on the page. */
data class Computer(
    /** Its id. */
    val id: String,
    /** What the person calls it. Empty if that isn't known. */
    val name: String,
    /** Another paired computer has the same name. Then something of the id has to stand beside it. */
    val sharesItsName: Boolean,
)

/** How the sheet stands. */
sealed interface State {
    /** "Checking this package and what it needs…" Nothing is installed by that. */
    data object Checking : State

    /** The review is there. */
    data object Reviewing : State

    /**
     * Android asks the person who they are, because their yes signs what the ticks allow. Nothing has been written or
     * sent. The review stays on the page, and nothing on it can be tapped but closing.
     */
    data object Signing : State

    /** There's no review. */
    data class Failed(val failure: Failure) : State

    /** "Saving your choice for your computers…" The sheet can be closed, and it goes on. */
    data object Saving : State

    /** "No reply yet." */
    data class NoReply(
        /** The computer is being asked right now. */
        val isAsking: Boolean,
    ) : State

    /**
     * The computer has never heard of the request, so nothing was installed. `Event::CheckAgain` brings the same review
     * back, and a new yes sends the same request.
     */
    data object NeverArrived : State

    /** A computer has said that it's done. **Nothing else on any page says "installed".** */
    data class Saved(val saved: io.cortexkit.alfonso.bridge.install.Saved) : State

    /** "Nothing has been installed." */
    data class Refused(val refusal: Refusal) : State

    /** Nothing has been installed, because the request surely never left the phone. */
    data class NotSent(val notSent: io.cortexkit.alfonso.bridge.install.NotSent) : State
}

/** Why a request never left the phone. */
enum class NotSent {
    /** The phone's storage couldn't write it down. */
    NotStored,

    /** The computer wasn't there in time. */
    NoWay,

    /** The review had run out by then. */
    Expired,
}

/** Why there's no review. */
sealed interface Failure {
    /** The computer didn't answer. It's asked again when it's there again. */
    data object NoAnswer : Failure

    /** The answer isn't a review that this version can read. "Update Alfonso to install this here." */
    data object NotReadable : Failure

    /** The computer has sent a review that is over already. */
    data object OldReview : Failure

    /** A program or a comparison doesn't fit to the review, so nothing of it can be trusted. */
    data class FileMismatch(
        /** The package. */
        val `package`: String,
    ) : Failure

    /** The computer has refused. */
    data class Refused(val refusal: Refusal) : Failure
}

/** What was installed. */
data class Saved(
    /** The version that is selected now. */
    val version: String,
    /** Every paired computer, with what it has said since then. */
    val computers: List<Pair<Computer, Here>>,
)

/** What is different in a new review. */
data class Changes(
    /** The review that was on the page before. */
    val before: Review,
    /** Each package with what is different about it. The values stand in the two reviews. */
    val packages: List<Difference>,
)

/** How many permissions the ticks lead to. */
data class Permissions(
    /** So many. Often it's one for each ticked Fonso, but one can be for several. */
    val ticked: Long,
    /** One yes signs at most so many. With more there's none: [NoYes.CannotSign]. */
    val most: Long,
    /** So many bytes they take when they're signed. `null` until the computer has said what they are. */
    val size: Long?,
    /**
     * So many bytes there's room for now. It's less while other installations with permissions aren't over. With more
     * there's no yes: [NoYes.TooLarge].
     */
    val room: Long,
)

/** One list of things to choose from, as it stands on the page. Its texts are in [Review.choices] at the same place. */
data class Choosing(
    /** The key of the list. */
    val list: String,
    /** The ids of what is chosen, in the order of the list. */
    val chosen: List<String>,
    /**
     * Those among them that count only on the [computer][Page.computer] of this page, "Only on studio". All others of a
     * list for Fonsos count on the computers that stand in [Page.ticksAllow]. Always empty for a list of something
     * else.
     */
    val onlyHere: List<String>,
)

/** An automation whose added access the person can allow for this review alone. */
data class AccessBox(
    /** The flow's package. */
    val `package`: String,
    /** The flow's title. */
    val title: Prose,
    /** What the flow can do after the update that it couldn't before. */
    val more: List<More>,
    /** Whether the person has allowed the new access in this review. */
    val ticked: Boolean,
)

/** When a review runs out. */
sealed interface End {
    /** At this moment on the steady clock. */
    data class At(
        /** The moment. */
        val at: Long,
    ) : End

    /** A clock is wrong, so no time is shown. The computer knows it. */
    data object NotKnown : End
}

/** Why nobody can say yes. */
sealed interface NoYes {
    /** The computer's name isn't known. */
    data object NoComputerName : NoYes

    /** The review is about something else than what was tapped. */
    data object NotWhatWasAsked : NoYes

    /** It belongs to a proposal. Only the page of that can answer it. */
    data object ForAProposal : NoYes

    /** There is something in the review that this version doesn't know. "Update Alfonso to install this here." */
    data class UpdateTheApp(
        /** At so many places, see [Review.flaws]. */
        val places: Long,
    ) : NoYes

    /** Parts of the review can't be read, or say different things. */
    data class NotClear(
        /** At so many places, see [Review.flaws]. */
        val places: Long,
    ) : NoYes

    /** Something that gives access or names something holds characters that nobody can see. */
    data class Hidden(
        /** At so many places, see [Review.flaws]. */
        val places: Long,
    ) : NoYes

    /** So many packages couldn't be checked, see [Review.notChecked]. */
    data class Incomplete(
        /** How many. */
        val packages: Long,
    ) : NoYes

    /**
     * A flow would be updated, and that can't be approved on a phone. "Review this update in Alfonso on the computer."
     */
    data class FlowUpdate(
        /** The flow's package. */
        val `package`: String,
        /** Why. */
        val why: FlowUpdateWhy,
    ) : NoYes

    /** At least one box in [Page.access] isn't ticked. The boxes explain why the button is pale. */
    data object AllowMoreAccess : NoYes

    /** The review has run out, or what the ticks allow can't be given any more. */
    data object Expired : NoYes

    /**
     * What the ticks allow is being read, or will be in a moment. [Page.ticksAllow] says it, so the button needs no
     * reason.
     */
    data object ReadingTicks : NoYes

    /** "Couldn't read what this allows. Try again." The latter is `Event::ReadTicksAgain`. */
    data object TicksNotRead : NoYes

    /**
     * What the ticks allow can't be signed, or not here. Without these ticks the same package can be installed. The
     * sentences are those of an approval card. [Pale.NotReadYet][io.cortexkit.alfonso.bridge.approval.Pale.NotReadYet]
     * never stands here.
     */
    data class CannotSign(val pale: Pale) : NoYes

    /** What the ticks allow takes more room than there is, see [Page.permissions]. With fewer ticks it works. */
    data object TooLarge : NoYes

    /** Too few or too many things are chosen. */
    data class Choose(
        /** The key of the list. */
        val list: String,
        /** At least so many. */
        val least: Long,
        /** At most so many. */
        val most: Long,
        /** So many are. */
        val chosen: Long,
    ) : NoYes
}

/** Why the update of a flow can't be approved on a phone. */
enum class FlowUpdateWhy {
    /** The computer couldn't compare what the two versions may do. */
    NotCompared,

    /** What the flow has saved would be erased. */
    ErasesValues,
}

/** A page of its own over the review. */
data class TextPage(
    /** Its number. The text itself has come with `Action::ShowText`. */
    val id: TextId,
    /** What it is. */
    val of: TextOf,
    /** How it stands. */
    val state: TextState,
)

/** What a text is. */
sealed interface TextOf {
    /** The program of this package's flow. */
    data class Source(
        /** Its name. */
        val `package`: String,
    ) : TextOf

    /** The files of this package, before and after. */
    data class Files(
        /** Its name. */
        val `package`: String,
    ) : TextOf
}

/** How a text stands. */
sealed interface TextState {
    /** It's on its way. */
    data class Loading(
        /** So many bytes are here. */
        val here: Long,
        /** Of so many. Zero if that isn't known. */
        val of: Long,
    ) : TextState

    /** It's there, whole and checked. */
    data object Ready : TextState

    /** It didn't come. "Try again" reads only this one. */
    data object Failed : TextState
}

/** What just happened. */
sealed interface Line {
    /** The review changed before the yes counted. Nothing has been installed. */
    data object ReviewChanged : Line

    /** The yes surely never left the phone, so nothing has been installed. It can be given again. */
    data class NotSent(val notSent: io.cortexkit.alfonso.bridge.install.NotSent) : Line

    /** The computer didn't answer. */
    data object NoAnswer : Line

    /**
     * "This has changed meanwhile." The computer has other permissions behind the ticks than those that were signed.
     * Nothing has been installed. They are read again, and only a new yes with a new check goes.
     */
    data object PermissionsChanged : Line

    /** The person has cancelled the check. Nothing has been installed. */
    data object NothingApproved : Line

    /** The check can't be done on this phone. Nothing has been installed. */
    data class NoCheck(val why: io.cortexkit.alfonso.bridge.approval.NoCheck) : Line

    /** Something about the signature, with the sentences of an approval card. Nothing has been installed. */
    data class Signed(val line: SignedLine) : Line
}
