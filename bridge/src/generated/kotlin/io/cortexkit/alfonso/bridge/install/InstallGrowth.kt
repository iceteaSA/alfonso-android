// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/growth.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/** An operation named by Automations in the comparison of access. */
data class AccessOperation(
    /** The service's id. */
    val service: String,
    /** The exact name within the service. Show it even when the publisher supplies a description. */
    val name: String,
    /** The publisher's description, if sent. */
    val text: Prose?,
)

/** Who a new permission applies to. */
sealed interface Recipient {
    /** The Fonso running the automation. */
    data object Running : Recipient

    /** The Fonsos in its audience. */
    data object Audience : Recipient

    /** The recipient named in the review. */
    data class Named(
        /** Its name. */
        val name: String,
    ) : Recipient
}

/** One thing that a flow may do and couldn't before. */
sealed interface More {
    /** Use a new operation. */
    data class OperationAdded(val operation: AccessOperation) : More

    /** Change data with an operation. */
    data class OperationMutates(val operation: AccessOperation) : More

    /** Spend money on model calls (`model_cost_usd`, not a named service operation). */
    data class ModelSpend(
        /** The publisher's description, if sent. */
        val text: Prose?,
    ) : More

    /** Spend money on model calls with an operation. */
    data class OperationSpends(val operation: AccessOperation) : More

    /** Use an operation on behalf of another Fonso. */
    data class DelegateAdded(val operation: AccessOperation) : More

    /** Act on additional boards. */
    data object AdditionalBoards : More

    /** Read additional boards. */
    data object ReadAdditionalBoards : More

    /** Check the status of additional Fonsos. */
    data object AdditionalStatus : More

    /** Act on more Fonsos per run, up to this number. */
    data class MoreFonsosPerRun(
        /** The number. */
        val most: Long,
    ) : More

    /** Reach a different Fonso. */
    data object DifferentFonso : More

    /** Reach Fonsos in a new workspace. */
    data object NewWorkspace : More

    /** Reach Fonsos across all workspaces. */
    data object AllWorkspaces : More

    /** Send summaries to an additional recipient. */
    data object AdditionalSummaryRecipient : More

    /** Post in an additional room. */
    data object AdditionalRoom : More

    /** End waits on a board. */
    data object EndWaits : More

    /** Wake a Fonso to deliver a summary. */
    data object WakeForSummary : More

    /** Include a summary with another message without waking the Fonso. */
    data object SummaryWithMessage : More

    /** Store a summary silently. */
    data object SilentSummary : More

    /** Send notices to the owner. */
    data object OwnerNotices : More

    /** Mark notices as needing attention. */
    data object AttentionNotices : More

    /** Wake this recipient during their quiet hours. */
    data class BreakThrough(val recipient: Recipient) : More

    /** Mention additional Fonsos in this room. */
    data class RoomMentions(
        /** The room. */
        val room: String,
    ) : More

    /** Read facts about Fonsos. */
    data object ReadFacts : More

    /** Read facts about this recipient. */
    data class FactsAbout(val recipient: Recipient) : More

    /** Read the private text of facts. */
    data object ReadFactsText : More

    /** Request a claim; Agent Coordination does not act on it. */
    data class Claim(
        /** Who the claim is for. */
        val recipient: Recipient,
        /** What the claim is for. */
        val sourceKind: String,
    ) : More

    /** Access this additional folder. */
    data class FolderAdded(
        /** The folder. */
        val folder: String,
    ) : More

    /** Have more access to this folder. */
    data class FolderWider(
        /** The folder. */
        val folder: String,
    ) : More

    /** Write to this folder. */
    data class FolderWrite(
        /** The folder. */
        val folder: String,
    ) : More

    /** Contact this additional site. */
    data class SiteAdded(
        /** The site. */
        val host: String,
    ) : More

    /** Use another method on a site. */
    data class SiteMethod(
        /** The site. */
        val host: String,
        /** The method. */
        val method: String,
    ) : More

    /** Use an additional key. */
    data object KeyAdded : More

    /** Use a key for more types of requests. */
    data object KeyWider : More

    /** Send private content to this additional model provider. */
    data class PrivateProvider(
        /** The provider. */
        val provider: String,
    ) : More

    /** A model spending limit was removed. */
    data object SpendingLimitRemoved : More

    /** Spend more on model calls per run. */
    data object MoreSpendingPerRun : More

    /** Spend more on model calls. */
    data object MoreSpending : More

    /** Spend the allowed amount again sooner. */
    data object ShorterSpendingWindow : More

    /** Start when this source reports an event. */
    data class EventTrigger(
        /** The source. */
        val source: String,
    ) : More

    /** The template settings changed. */
    data object TemplateSettingsChanged : More

    /** The flow template changed. */
    data object TemplateChanged : More
}
