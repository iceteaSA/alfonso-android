// Made by rust/phone-mirror from rust/phone-all/src/automations.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Fonso
import io.cortexkit.alfonso.bridge.automations.Action
import io.cortexkit.alfonso.bridge.automations.AutomationKey
import io.cortexkit.alfonso.bridge.automations.Facts
import io.cortexkit.alfonso.bridge.automations.Line
import io.cortexkit.alfonso.bridge.automations.QuestionId
import io.cortexkit.alfonso.bridge.automations.Sheet
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.causes.Trouble

/** What the person does on the page. */
sealed interface OnAutomations {
    /** The card on which the person pressed, not just the computer that supplied it. */
    data class Review(
        /** The computer whose review was shown. */
        val computer: ComputerKey,
        /** Identifies this presentation of the choices. */
        val seen: Long,
        /** The control the person pressed. */
        val action: ReviewAction,
    ) : OnAutomations

    /**
     * They look at something else: a kind, a template, what is paused or was removed, or the same list with another
     * letter in the search.
     */
    data class Look(val view: View) : OnAutomations

    /** They want the next ones that were removed on this computer, or another try to read them. */
    data class MoreRemoved(val computer: ComputerKey) : OnAutomations

    /** They open the sheet of one automation. It lies over what they look at. */
    data class OpenSheet(val automation: AutomationKey) : OnAutomations

    /** They close it. */
    data object CloseSheet : OnAutomations

    /** They want its details to be read once more. */
    data object ReadAgain : OnAutomations

    /**
     * They tap a button, in a list or on the sheet.
     * [Action.Uninstall][io.cortexkit.alfonso.bridge.automations.Action.Uninstall] asks first, and only the sheet has
     * the question.
     */
    data class Press(val automation: AutomationKey, val action: Action) : OnAutomations

    /** They say yes to this question. */
    data class Confirm(val question: QuestionId) : OnAutomations

    /** They don't want to. */
    data object Dismiss : OnAutomations
}

/** The page as it is now. */
data class AutomationsPage(
    /** What the lines are about. The screen may be further by now, because it skips pages. */
    val view: View,
    /** The lines. */
    val lines: List<Line>,
    /** What stands beside them. */
    val facts: Facts,
    /** The open sheet. */
    val sheet: Sheet?,
    /** What is in the way of the automation on the open sheet. */
    val standingExplanation: Trouble?,
    /** Why its details could not be read. */
    val detailsExplanation: Trouble?,
    /** The failed runs that have a shared sentence. */
    val runExplanations: List<RunExplanation>,
    /** General refusals of recent changes that have a shared sentence. */
    val changeExplanations: List<AutomationRefusal>,
    /** So many characters a text field for a search takes, as Unicode counts them. */
    val longestSearch: Long,
    /**
     * All Fonsos, with their names and faces. The lines and the sheet have only ids, and the filter has a choice of
     * them.
     */
    val fonsos: List<Fonso>,
    /** The workspaces that these Fonsos are in, by name. The filter has a choice of them, too. */
    val workspaces: List<InFilter>,
    /** The restore reviews, in the order of pairing. No search and no filter hides them. */
    val reviews: List<ReviewPage>,
    /** Every automation that waits for a review, whatever is looked at. */
    val held: List<HeldAutomation>,
    /** Why the automations of these lines need the person or ended, as far as their computers have said it. */
    val rowExplanations: List<RowExplanation>,
)

/** A workspace that the list can be narrowed to. */
data class InFilter(
    /** Its id, for the filter. */
    val id: String,
    /** Its name. */
    val name: String,
)

/** Why one automation in a list needs the person or ended. */
data class RowExplanation(
    /** The automation. */
    val key: AutomationKey,
    /** The explanation, without an action to take. */
    val trouble: Trouble,
)

/** A recent run whose failure has a shared explanation. */
data class RunExplanation(
    /** The run the explanation is for. */
    val id: String,
    /** What went wrong. */
    val trouble: Trouble,
)

/** A refusal of a change to an automation. */
data class AutomationRefusal(
    /** The automation that was to change. */
    val key: AutomationKey,
    /** What went wrong. */
    val trouble: Trouble,
    /** Only a confirmed filing on the automation's own computer has a request to open. */
    val approval: ApprovalId?,
)
