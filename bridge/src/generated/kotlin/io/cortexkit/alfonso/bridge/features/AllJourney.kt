// Made by rust/phone-mirror from rust/phone-all/src/journey.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.journey.Stamp

/** Opens what the tab "Setup" has about a move to another computer. The screen opens it beside that page. */
data class OpenJourney(
    /** Whose. */
    val fonso: FonsoId,
)

/** What the person does. */
sealed interface OnJourney {
    /**
     * The tab "Setup" is in front, or something else is: another tab, or another page over it. It's in front when the
     * page opens. **A sheet over the tab doesn't count,** also not the one of this page and not "Verify it's you",
     * because the page goes on below it.
     */
    data class InFront(val on: Boolean) : OnJourney

    /** They tap "Move to another computer…". */
    data object OpenSheet : OnJourney

    /** They close the sheet. What has left goes on. */
    data object CloseSheet : OnJourney

    /** "Try again" below a list that couldn't be read. */
    data object ReadAgain : OnJourney

    /** They choose this computer, by its [Target.member][io.cortexkit.alfonso.bridge.journey.Target.member]. */
    data class Pick(val member: String) : OnJourney

    /**
     * They tap the button of the sheet, with the [Picked.stamp][io.cortexkit.alfonso.bridge.journey.Picked.stamp] that
     * was on the screen.
     */
    data class Start(val stamp: Stamp) : OnJourney

    /** They tap "Stop the move" on the card of this [Card.cut][io.cortexkit.alfonso.bridge.journey.Card.cut]. */
    data class Stop(val cut: String) : OnJourney
}

/** What the tab "Setup" has about a move to another computer. */
data class JourneyPage(
    /** The Fonso's name. */
    val name: String?,
    /** The row, the sheet and the card. */
    val its: io.cortexkit.alfonso.bridge.journey.Page,
    /** A known cause in place of the general sentence about the part that stopped the move. */
    val stoppedExplanation: Trouble?,
)
