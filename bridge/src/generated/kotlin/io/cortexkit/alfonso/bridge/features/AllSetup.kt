// Made by rust/phone-mirror from rust/phone-all/src/setup.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.setup.ApplyButton
import io.cortexkit.alfonso.bridge.setup.Model
import io.cortexkit.alfonso.bridge.setup.MoveExplanation
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.bridge.setup.QuestionId
import io.cortexkit.alfonso.bridge.setup.QuietKind
import io.cortexkit.alfonso.bridge.setup.Refused
import io.cortexkit.alfonso.bridge.setup.Until
import io.cortexkit.alfonso.bridge.setup.Zone

/** Opens the page behind the chat with a Fonso. */
data class OpenSetup(
    /** Whose. */
    val fonso: FonsoId,
    /**
     * Which tab. **[Place.Chat][io.cortexkit.alfonso.bridge.setup.Place.Chat] is for the chat itself:** the screen
     * opens this page beside it, unseen, and gets the card of a move. It never says that this one lies uppermost, and
     * it closes it with the chat. **[Place.Panel][io.cortexkit.alfonso.bridge.setup.Place.Panel] is for the panel
     * beside the message field:** its page is made of this one and two others, one of which lies uppermost. It closes
     * all three together.
     */
    val place: Place,
    /** The time zone of the phone, with its changes in the next two days. "Until 08:00" needs it. */
    val zone: Zone,
)

/** What the person does on the page, and what only the screen knows. */
sealed interface OnSetup {
    /** They turn to another tab. */
    data class Turn(val place: Place) : OnSetup

    /** The phone's time zone is another one, or a day has passed and its next changes are others. */
    data class Zone(val zone: io.cortexkit.alfonso.bridge.setup.Zone) : OnSetup

    /** "Try again", or they pull the page down. */
    data object ReadAnew : OnSetup

    /** They open the sheet "New plan". */
    data object OpenPlan : OnSetup

    /** They close it. */
    data object ClosePlan : OnSetup

    /** They tap one of its buttons. */
    data class Apply(
        /** The number of the plan that was on the screen. */
        val generation: Long,
        /** The button. */
        val button: ApplyButton,
    ) : OnSetup

    /** They open the sheet "Move to another harness…". */
    data object OpenMove : OnSetup

    /** They close it. */
    data object CloseMove : OnSetup

    /** They choose a harness. */
    data class ChooseHarness(
        /** Its id. */
        val harness: String,
    ) : OnSetup

    /** They choose a model. */
    data class ChooseModel(val model: Model) : OnSetup

    /** They go one page back in the sheet. */
    data object BackInMove : OnSetup

    /**
     * **The computer's notice was on the screen,** all of it, under this question. Without this word there's no yes to
     * a move that has a notice.
     */
    data class NoticeShown(val question: QuestionId) : OnSetup

    /** They say yes to the move. */
    data class Confirm(val question: QuestionId) : OnSetup

    /**
     * They tap "Try again" at a move that is stuck, named by its
     * [MoveCard.switch][io.cortexkit.alfonso.bridge.setup.MoveCard.switch].
     */
    data class TryAgain(
        /** Which move. */
        val switch: String,
    ) : OnSetup

    /** They tap "Stop the move". */
    data class StopMove(
        /** Which move. */
        val switch: String,
    ) : OnSetup

    /** They turn on "Do not disturb" or "Sleep". */
    data class Quieten(val quietKind: QuietKind, val until: Until) : OnSetup

    /** They end one of the two. */
    data class EndQuiet(val quietKind: QuietKind) : OnSetup
}

/** The page behind the chat. */
data class SetupPage(
    /** Which tab is chosen. */
    val place: Place,
    /** The Fonso's name. */
    val name: String?,
    /** Its picture in the head of the page. */
    val face: Face,
    /** What the person calls its computer. */
    val on: ComputerName?,
    /**
     * The services of the computer are still starting. **So the screen shows the skeleton for what isn't there,** and
     * never says that the computer is too old.
     */
    val isStarting: Boolean,
    /** The tabs. `null` until the page was seen for the first time, see [OpenSetup.place]. */
    val its: io.cortexkit.alfonso.bridge.setup.Page?,
    /** The pictures of the Fonsos on the tab "Team", in the size of a row. */
    val faces: List<FaceOf>,
    /** What the models on the page are called. One that isn't in here is shown by its id. */
    val models: List<NameOfModel>,
    /** Why the selected program has no models to offer. */
    val modelsTrouble: Trouble?,
    /** More about refused taps on the page, where it says only that they didn't work and the computer has said why. */
    val refused: List<SetupRefused>,
    /** Why the chat move on the Setup tab stopped, if there are words for its cause. */
    val stoppedExplanation: MoveExplanation?,
)

/** Why a tap was refused. */
data class SetupRefused(
    /** Which one. */
    val of: Refused,
    /** Why. */
    val trouble: Trouble,
)
