// Made by rust/phone-mirror from rust/phone-all/src/context.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.context.Facts
import io.cortexkit.alfonso.bridge.context.PanelFills
import io.cortexkit.alfonso.bridge.context.StepRow

/** Whose context, and where it's shown. */
data class OpenContext(
    /** The Fonso, one of the person's AI partners. */
    val fonso: FonsoId,
    /** Which of the two. */
    val view: ContextView,
)

/** The two places that show it. */
enum class ContextView {
    /** The tab "Context" behind the chat. It lives while it's seen. */
    Tab,

    /**
     * The panel that opens with a tap on the Fonso's creature. It gets one reading for each time that it's opened.
     * **It's seen as long as it's open and the app is in front:** the panel is made of three pages, and another one of
     * them lies uppermost.
     */
    Panel,
}

/** What the person does on the tab. */
enum class OnContext {
    /**
     * They are near the last rows, or have tapped "Try again" there. The screen says it while the last rows are near
     * and there are [older ones][Older.Exist], also after another page. Too often does no harm.
     */
    NearTheEnd,

    /** They have pulled the tab down. */
    Pulled,
}

/** The page. */
data class ContextPage(
    /** The Fonso. */
    val fonso: ContextOf,
    /** The computer that has the chat. `null` while nobody knows where it is, or when that one isn't paired. */
    val on: ContextOn?,
    /**
     * The services of the computer are still starting. "Not offered" anywhere on the page only means "not yet" then,
     * **so the screen shows the skeleton for it and never says that the computer is too old.**
     */
    val isStarting: Boolean,
    /** What it's opened for. */
    val shown: ContextShown,
)

/** The Fonso of the page. */
data class ContextOf(
    /** Its id. */
    val id: FonsoId,
    /** Its name, if some computer has said it. */
    val name: String?,
    /** Its creature. */
    val face: Face,
)

/** The computer of the chat. */
data class ContextOn(
    /** Its name. */
    val name: ComputerName,
    /** Whether it answers. */
    val reach: Reach,
)

/** What the page is opened for. */
sealed interface ContextShown {
    /** The tab. */
    data class Tab(val contextTab: ContextTab) : ContextShown

    /** The panel. */
    data class Panel(val panelFills: PanelFills) : ContextShown
}

/** The tab "Context". */
data class ContextTab(
    /**
     * The steps, the newest one first, in pieces that follow each other. **A piece that hasn't changed is the same one
     * as on the page before,** so a screen only has to look at those that are others.
     */
    val steps: List<StepsPiece>,
    /** Everything else. */
    val facts: Facts,
    /** What stopped the summary, when there are words for the first of the computer's cause codes. */
    val summaryTrouble: Trouble?,
    /**
     * In milliseconds since 1970: when the computer has last said something of this. Only while the steps are [at
     * rest][StepsStand.Resting], because then the page is as it was at that moment.
     */
    val heardAt: Long?,
)

/** Some steps in a row. There is one at least. */
data class StepsPiece(
    /** The steps, the newest one first. */
    val steps: List<StepRow>,
)
