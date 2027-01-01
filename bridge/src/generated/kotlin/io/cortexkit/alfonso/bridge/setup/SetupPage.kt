// Made by rust/phone-mirror from rust/phone-setup/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.setup

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The page behind the chat of one Fonso, without the tab "Context". */
data class Page(
    /** Whose page it is. */
    val fonso: FonsoId,
    /** The computer that it runs on, for "Change it on studio.". */
    val computer: ComputerKey?,
    /** How far the first reading is. Without it the page shows what the list of Fonsos says. */
    val details: Known,
    /**
     * When the details were read, by the phone's time of day. To be said beside them if they aren't [Page.isCurrent].
     */
    val readAt: Long?,
    /** Its computer is there, and the last reading has worked. */
    val isCurrent: Boolean,
    /** The tab "Team". */
    val team: Team,
    /** The tab "Setup". */
    val setup: SetupTab,
)

/** How far something is that has to be read. */
enum class Known {
    /** It's here. */
    Yes,

    /** It's on its way, or will be in a moment. */
    NotYet,

    /** It couldn't be read. That is tried again. */
    Failed,

    /** The computer doesn't offer it. */
    NotOffered,
}

/** The tab "Setup". */
data class SetupTab(
    /** What the computer says about this Fonso's persona, independently of its harness. */
    val persona: PersonaInfo?,
    /** The value of "Harness". */
    val harness: Harness?,
    /** The value of "Model". */
    val model: Model?,
    /**
     * The row "New plan". It isn't there when nothing waits, and neither when the plan begins with the next message
     * anyway.
     */
    val plan: PlanRow?,
    /** The row "Move to another harness…" is there. It isn't while the Fonso moves to another computer. */
    val canMove: Boolean,
    /** How far the list of harnesses is. */
    val targets: Known,
    /** How the last yes to a move stands, as long as there's something to say about it. */
    val start: Start?,
    /** The card of a move. */
    val card: MoveCard?,
    /** The rows "Do not disturb" and "Sleep". */
    val quiet: List<QuietRow>,
    /** The sheet "New plan", while it's open. */
    val planSheet: PlanSheet?,
    /** The sheet "Move to another harness…", while it's open. It closes by itself when a move has begun. */
    val moveSheet: MoveSheet?,
)

/** What has become of a tap that didn't do what it was for. */
sealed interface Trouble {
    /** The computer or the phone has refused it, and nothing has happened. */
    data class Refused(val refusal: Refusal) : Trouble

    /** "The request didn't reach the computer. Nothing changed." */
    data object NotSent : Trouble

    /** Nobody can say whether it was done. */
    data object NotKnown : Trouble
}

/** Which tap on the page behind the chat was refused. */
enum class Refused {
    /** The one on a plan that waits. */
    Plan,

    /** The start of a move to another harness. */
    StartMove,

    /** The stop of one. */
    StopMove,

    /** The one on "Do not disturb". */
    DoNotDisturb,

    /** The one on "Sleep". */
    Sleep,
}

/** The sheet "Juniper's next plan". */
sealed interface PlanSheet {
    /** It's being read. */
    data object Reading : PlanSheet

    /** "Couldn't load the new plan." It's tried again, and at once with `Event::ReadAnew`. */
    data object Failed : PlanSheet

    /** The computer doesn't offer it. */
    data object NotOffered : PlanSheet

    /** "Juniper is using the latest plan." */
    data object Latest : PlanSheet

    /**
     * "No plan change is waiting.": after a tap whose answer was lost, and nobody says that it was this plan that was
     * taken over.
     */
    data object NothingWaits : PlanSheet

    /** A plan waits. */
    data class Waits(val plan: Plan) : PlanSheet
}

/** A plan that waits. */
data class Plan(
    /** Its number, for `Event::Apply`. */
    val generation: Long?,
    /** When it begins by itself. `null` if the computer says something that this version doesn't know. */
    val begins: Begins?,
    /** What changes. */
    val changes: PlanChanges,
    /** "Internal plan details changed.": there is nothing in [Plan.changes], because the Fonso sees nothing of it. */
    val isInternal: Boolean,
    /** The model that the Fonso has now. */
    val seesNow: Model?,
    /**
     * The buttons, the first one as the main one. While there are any, the sentence about the cost stands above them.
     */
    val buttons: List<ApplyButton>,
    /**
     * They can be tapped. They can't while a tap is on its way, or when the list of Fonsos already knows of another
     * plan than this one.
     */
    val canTap: Boolean,
    /** "This runner can't wait for a context reduction." */
    val cannotWait: Boolean,
    /** "Juniper may lose earlier thinking." */
    val mayLoseThinking: Boolean,
    /** It works just now, so nothing begins before the end of this turn. */
    val isWorking: Boolean,
    /** Where the last tap is. */
    val tap: OnItsWay?,
    /** What has to be said about the last tap. */
    val news: PlanNews?,
)

/** Where a tap is that hasn't ended for the page. */
enum class OnItsWay {
    /** It's on its way to the computer. */
    Sending,

    /** It has ended, and the page reads how things stand now. */
    Checking,
}

/** What has to be said about a tap on a plan's button. */
sealed interface PlanNews {
    /**
     * Another plan has taken the place of the one that was on the screen. Nothing was applied, and this is the new one.
     */
    data object Replaced : PlanNews

    /** "This runner can't wait for a context reduction right now. The plan is still waiting." */
    data object CannotWaitNow : PlanNews

    /** It didn't work. */
    data class Trouble(val trouble: io.cortexkit.alfonso.bridge.setup.Trouble) : PlanNews
}

/** How the last yes to a move stands. */
data class Start(
    /** Where it goes. */
    val to: Harness,
    /** How it stands. */
    val state: StartState,
)

/** How a yes to a move stands before there is a move. */
sealed interface StartState {
    /** It's on its way. */
    data class OnItsWay(val onItsWay: io.cortexkit.alfonso.bridge.setup.OnItsWay) : StartState

    /** It didn't work. */
    data class Trouble(val trouble: io.cortexkit.alfonso.bridge.setup.Trouble) : StartState
}

/** The card of a move. */
data class MoveCard(
    /** The move, for "Stop the move" and "Try again". */
    val switch: String,
    /** The harness that it goes to. */
    val to: Harness,
    /** How it stands, by the word of its computer. */
    val state: MoveState,
    /** Its steps in their order. Empty until the computer has said them. */
    val steps: List<Step>,
    /** "Stop the move" is there and can be tapped. */
    val canStop: Boolean,
    /** Where the last tap on it is. */
    val stop: OnItsWay?,
    /** What has to be said about it. */
    val stopNews: StopNews?,
    /** "Try again" is there and can be tapped. */
    val canTryAgain: Boolean,
)

/** Words for why a move stopped, without service details or actions. */
data class MoveExplanation(
    /** Why the move stopped. */
    val says: Sentence,
    /** What to do before starting a new move. */
    val help: Sentence?,
)

/** How a move stands. */
sealed interface MoveState {
    /** "Moving to Claude Code". */
    data object Moves : MoveState

    /** It goes back, because somebody has stopped it or it couldn't go on. It hasn't ended yet. */
    data object GoesBack : MoveState

    /** "The move didn't finish. Juniper is paused until it does." */
    data class Stuck(
        /**
         * The computer's own sentence, when a part of CortexKit has refused a step: "Magic Context refused a step of
         * the move, so the move couldn't finish." It says what became of the move, so it stands in the place of the
         * general words. Shown as it is.
         */
        val says: String?,
    ) : MoveState

    /** "Juniper now runs on Claude Code." */
    data object Done : MoveState

    /** "The move stopped. Juniper carries on as before." */
    data class Stopped(
        /** "You stopped the move." */
        val byPerson: Boolean,
        /** "It stopped while summarizing its history." */
        val during: StepName?,
        /**
         * As in [MoveState.Stuck]: "Third-Party Harnesses refused a step of the move, so nothing moved. The Fonso goes
         * on where it was."
         */
        val says: String?,
    ) : MoveState
}

/** What has to be said about "Stop the move". */
sealed interface StopNews {
    /** "The move can't be stopped any more. It finishes on its own." */
    data object TooLate : StopNews

    /** It didn't work. */
    data class Trouble(val trouble: io.cortexkit.alfonso.bridge.setup.Trouble) : StopNews
}

/** The sheet "Move to another harness…". */
sealed interface MoveSheet {
    /** Where to. */
    data class Harnesses(
        /** Each harness that there is. */
        val targets: List<Target>,
    ) : MoveSheet

    /** With which model. */
    data class Models(
        /** The harness that was chosen. */
        val to: Harness,
        /** The models, once they are here. */
        val models: ModelList?,
    ) : MoveSheet

    /** The question before the move. */
    data class Question(val question: MoveQuestion) : MoveSheet
}

/** "Move Juniper to Claude Code?" */
data class MoveQuestion(
    /** Its number, for the notice and for the yes. */
    val id: QuestionId,
    /** The harness. */
    val to: Harness,
    /** The model. */
    val model: Model,
    /** What becomes of the older messages. */
    val history: History,
    /**
     * The computer's own words, to be shown exactly as they are. `Event::NoticeShown` says when they were on the
     * screen.
     */
    val notice: String?,
    /** The computer says something else about this move than a moment ago. */
    val hasChanged: Boolean,
    /** The yes can be tapped. */
    val canConfirm: Boolean,
)

/** The row "Do not disturb" or "Sleep", with its sheet. */
data class QuietRow(
    /** Which of the two. */
    val kind: QuietKind,
    /** Why it's on, or `null` if it's off. */
    val state: Quiet?,
    /** What the sheet offers. */
    val choices: List<Until>,
    /** The sheet also offers the end. */
    val canEnd: Boolean,
    /** The last tap is still on its way. Nothing can be tapped until it has ended. */
    val isSending: Boolean,
    /** What has to be said about the last tap. */
    val news: Trouble?,
)
