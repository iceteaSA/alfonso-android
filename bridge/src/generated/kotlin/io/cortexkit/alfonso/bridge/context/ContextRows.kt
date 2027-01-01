// Made by rust/phone-mirror from rust/phone-context/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.context

/** A number of tokens. */
data class Tokens(
    /** How many. */
    val count: Long,
    /** The computer has estimated it, or it's made of a number that is an estimate. */
    val isEstimate: Boolean,
)

/** A part of a whole. It isn't rounded. */
data class Share(
    /** 1.0 is the whole. It can be more, as when a chat is past its window. */
    val part: Double,
    /** A number that it's made of is an estimate. */
    val isEstimate: Boolean,
)

/** What the page says beside its steps. */
data class Facts(
    /** How the reading of the steps stands. */
    val steps: StepsStand,
    /** Whether there are older steps than those that are here. */
    val older: Older,
    /**
     * Down to this row nothing is missing. Between the rows below it there can be others that nobody has told. The
     * service sends an old step once more when something about it has changed, and not those beside it. And a step that
     * was told late can be among those that were lost in a long break.
     *
     * `null` if that is so for no row that is here.
     */
    val wholeDownTo: StepKey?,
    /**
     * So many steps of the chat have no time, so the computer doesn't say what they are. They aren't among the rows.
     */
    val undated: Long,
    /** So many steps couldn't be read. They aren't among the rows. */
    val unreadable: Long,
    /** The numbers above the steps. */
    val cache: Cache,
    /** What fills the context. */
    val fills: Fills,
    /** The last reading of it has failed. What [Facts.fills] says is from before, and the app tries again. */
    val fillsFailed: Boolean,
    /** The summary under way, or how the last one has ended. `null` if there is nothing to say. */
    val summary: Summary?,
)

/** How the reading of the steps stands. The rows that are here stay in every case. */
sealed interface StepsStand {
    /** They are being read, for the first time or after a break. Some may be missing. */
    data object Reading : StepsStand

    /** All that the computer has announced is here. */
    data object Current : StepsStand

    /** The last reading has failed, so some may be missing. The app tries again by itself. */
    data object NotRead : StepsStand

    /** Nobody looks, or there is no session with the computer. The page is as it was at `heard_at`. */
    data object Resting : StepsStand

    /** This computer doesn't show them, and asking again wouldn't change that. */
    data class Unavailable(val noSteps: NoSteps) : StepsStand
}

/** Why a computer doesn't show the steps of a chat. */
enum class NoSteps {
    /** It doesn't share them with this phone. */
    NotPermitted,

    /** It can't yet read the steps of one chat alone. */
    CannotFilter,

    /** It doesn't keep them. */
    NotOffered,
}

/** Whether there are older steps than those that are here. The foot of the list says it. */
enum class Older {
    /** Nobody knows, because the older ones couldn't be read. There can also be holes between the rows then. */
    Unknown,

    /** There are none: the first step that was recorded is here. */
    Nothing,

    /**
     * There are some, on the computer. The next ones come after `NearTheEnd`, and until then there's nothing to say.
     */
    Exist,

    /** The next ones are on their way, or will be asked for as soon as that is possible. */
    Loading,

    /**
     * The next ones couldn't be loaded. They are asked for again after `NearTheEnd`, which is also what "Try again"
     * leads to.
     */
    NotLoaded,

    /**
     * There are some, and this phone doesn't get them: the computer can't read further back, or the phone holds as many
     * as it can.
     */
    NotShown,
}

/** The numbers above the steps. They are about the steps that are here. */
data class Cache(
    /** How much of the prompts came from the cache, over the steps that have reported it. `null` if none has. */
    val read: Share?,
    /** How many steps have lost cache that they should have kept. */
    val busts: Long,
    /** How many steps there are. */
    val steps: Long,
)

/** What a step is known by, within its chat: the id that its program has given it. */
@JvmInline
value class StepKey(val text: String)

/** One step: a question to the model, and what became of the cache. */
data class StepRow(
    /** What it's known by. */
    val key: StepKey,
    /** When it happened, in milliseconds since 1970. */
    val at: Long,
    /** What the computer says of its cache. */
    val verdict: Verdict,
    /** By that word, the step has lost cache that it should have kept. Such a row is red. */
    val isBust: Boolean,
    /** How much it kept of the cache that it could expect. It can be more than 1.0. */
    val kept: Double?,
    /** "Read": what came from the cache. */
    val read: Tokens?,
    /** "Wrote": what was put into the cache. */
    val wrote: Tokens?,
    /** "New": what was sent and didn't come from the cache. */
    val new: Tokens?,
    /** "Out": what the model has answered. */
    val out: Tokens?,
    /** Something was estimated from what had come before the answer stopped. */
    val isEstimatedFromTheAnswer: Boolean,
    /** Something was estimated from the request. */
    val isEstimatedFromTheRequest: Boolean,
    /** The prompt is much smaller than that of the step before. */
    val promptGotSmaller: Boolean,
    /** Why cache was lost. Only for a step that has lost some. */
    val cause: Cause?,
    /** Why Magic Context has rebuilt the history, if that was the [StepRow.cause] and Magic Context has said it. */
    val rebuilt: Rebuilt?,
)

/** What a computer says of the cache of a step. It judges over the whole chat, so the phone never does it itself. */
sealed interface Verdict {
    /** "Cold start": there was nothing to read yet. */
    data object ColdStart : Verdict

    /** "Stable". */
    data object Stable : Verdict

    /** "Warning": a part was lost. */
    data object Warning : Verdict

    /** "Bust": much was lost. */
    data object Bust : Verdict

    /** "Full bust": all was lost. */
    data object FullBust : Verdict

    /** "Unknown": the computer can't judge it. */
    data object Unknown : Verdict

    /** A word that this version of the app doesn't know. It's shown as it came. */
    data class Other(val word: String) : Verdict
}

/** Why a step has lost cache. */
sealed interface Cause {
    /** The account or model changed. */
    data object AccountOrModel : Cause

    /** The cache expired after a pause. */
    data object Expired : Cause

    /** The tools or the system prompt changed. */
    data object ToolsOrInstructions : Cause

    /** Magic Context rebuilt the history. [StepRow.rebuilt] says why. */
    data object HistoryRebuilt : Cause

    /** The model's saved reasoning from earlier turns had to be rebuilt. */
    data object SavedReasoning : Cause

    /** The computer doesn't know. */
    data object Unexplained : Cause

    /** A word that this version of the app doesn't know. The person reads "Other reason.", and never the word. */
    data class Other(val word: String) : Cause
}

/** Why and how Magic Context has rebuilt the history of a chat. */
data class Rebuilt(
    /** Why. */
    val why: RebuiltFor,
    /** It was done in an emergency. */
    val inAnEmergency: Boolean,
    /** What became of the new history, if that is worth a word. */
    val fate: Fate?,
    /** The model changed. */
    val model: OtherModel?,
    /** The system prompt changed. */
    val instructionsChanged: Boolean,
    /** The tools changed. */
    val toolsChanged: Boolean,
    /** Messages were dropped. */
    val dropped: Dropped?,
)

/** Why Magic Context has rebuilt a history. */
sealed interface RebuiltFor {
    /** The context was full. */
    data object Full : RebuiltFor

    /** The prompt's cache was lost. */
    data object CacheLost : RebuiltFor

    /** The history of the conversation changed. */
    data object HistoryChanged : RebuiltFor

    /** To refresh it. */
    data object Refresh : RebuiltFor

    /** To apply its changes. */
    data object OwnChanges : RebuiltFor

    /** Somebody has asked for it. */
    data object Asked : RebuiltFor

    /**
     * A word that this version of the app doesn't know. The person reads that it was another reason, and never the
     * word.
     */
    data class Other(val word: String) : RebuiltFor
}

/** What became of a rebuilt history that wasn't used. */
enum class Fate {
    /** It was refused. */
    Refused,

    /** It wasn't delivered. */
    NotDelivered,
}

/** A change of the model, with the names that the computer uses. */
data class OtherModel(
    /** The one before, if it's known. */
    val before: String?,
    /** The new one, if it's known. */
    val after: String?,
)

/** Messages that Magic Context has dropped from a history. */
data class Dropped(
    /** How many. There is one at least. */
    val messages: Long,
    /** How many tokens they had. */
    val tokens: Long?,
)

/** What fills the context, or why nobody can say it. */
sealed interface Fills {
    /** "Reading what fills the context…" */
    data object Reading : Fills

    /** Magic Context has measured it. */
    data class Measured(val breakdown: Breakdown) : Fills

    /** Magic Context doesn't manage this chat. */
    data class NotManaged(
        /** What the provider has counted in the last prompt, if that is known. */
        val provider: Tokens?,
    ) : Fills

    /** Magic Context can't break this chat's context down. */
    data object CannotBreakDown : Fills

    /**
     * "Magic Context starts with the next message." The chat was imported, or has moved to another program, and has had
     * no message since. Nothing is loading, and that can last for weeks.
     */
    data object StartsWithNextMessage : Fills

    /** It couldn't be read. The app tries again. */
    data object NotRead : Fills
}

/** What fills the context of a chat that Magic Context manages. */
data class Breakdown(
    /** All of it. */
    val total: Tokens?,
    /** How much the chat can use. */
    val window: Long?,
    /** Where the size of the window is from, if that is worth a word. */
    val windowFrom: WindowFrom?,
    /** The total as a part of the window. */
    val used: Share?,
    /** "Past the usable window, so the next reply may be cut short." */
    val isPastTheWindow: Boolean,
    /** The parts, in the order of the computer. */
    val parts: List<PartRow>,
    /** "Unattributed": what no part accounts for. `null` if there is nothing left over. */
    val rest: Tokens?,
    /**
     * The same parts as the colored parts of one bar, from the beginning. What is missing to 1.0 is the room that is
     * left.
     */
    val stretches: List<Stretch>,
    /** Something that is shown here is an estimate, so the sign for it needs its explanation. */
    val hasEstimates: Boolean,
    /** When it was measured, in milliseconds since 1970. */
    val measuredAt: Long?,
)

/** Where the size of a window is from. The provider's own word for it, the usual case, isn't named. */
sealed interface WindowFrom {
    /** "A lower limit learned from a refused request." */
    data object RefusedRequest : WindowFrom

    /** A word that this version of the app doesn't know. */
    data class Other(val word: String) : WindowFrom
}

/** One part of a context. */
data class PartRow(
    /** Which one. */
    val part: Part,
    /** How large. `null` is "not counted". */
    val tokens: Tokens?,
    /** How many things are in it, if the computer has counted some. */
    val things: Long?,
)

/** Which part of a context. */
sealed interface Part {
    /** "System prompt". */
    data object SystemPrompt : Part

    /** "Tool definitions". */
    data object ToolDefinitions : Part

    /** "Memory". */
    data object Memory : Part

    /** "Project docs". */
    data object ProjectDocs : Part

    /** "User profile". */
    data object UserProfile : Part

    /** "History summaries". */
    data object Summaries : Part

    /** "Recent messages". */
    data object RecentMessages : Part

    /** "Tool calls and results". */
    data object ToolCalls : Part

    /** "Reasoning". */
    data object Reasoning : Part

    /** "Your last message". */
    data object LastMessage : Part

    /** "Your messages". */
    data object YourMessages : Part

    /** "Notices". */
    data object Notices : Part

    /** "Runner notes". */
    data object RunnerNotes : Part

    /** One that this version of the app doesn't know, by the name that the computer uses. */
    data class Other(val word: String) : Part
}

/**
 * What fills the context, for the small panel that opens over a chat with a tap on its Fonso's picture, the creature.
 * It has a bar and no list of the parts.
 */
sealed interface PanelFills {
    /** It's being read. */
    data object Reading : PanelFills

    /** The bar. */
    data class Bar(val bar: io.cortexkit.alfonso.bridge.context.Bar) : PanelFills

    /** Magic Context doesn't manage this chat. */
    data class NotManaged(
        /** What the provider has counted in the last prompt, if that is known. */
        val provider: Tokens?,
    ) : PanelFills

    /** Magic Context can't break this chat's context down. */
    data object CannotBreakDown : PanelFills

    /** "Magic Context starts with the next message." */
    data object StartsWithNextMessage : PanelFills

    /** It couldn't be read. */
    data object NotRead : PanelFills
}

/** The total and the parts of a context as one bar. */
data class Bar(
    /** All of it. */
    val total: Tokens?,
    /** How much the chat can use. */
    val window: Long?,
    /** The total as a part of the window. */
    val used: Share?,
    /** "Past the usable window, so the next reply may be cut short." */
    val isPastTheWindow: Boolean,
    /** When it was measured, in milliseconds since 1970. */
    val measuredAt: Long?,
    /** Its colored parts, from the beginning. What is missing to 1.0 is the room that is left. */
    val stretches: List<Stretch>,
)

/** One colored part of a bar. */
data class Stretch(
    /** Which part. `null` for what no part accounts for: that one always comes, and is the last. */
    val part: Part?,
    /** How much of the bar. */
    val share: Double,
)

/** A summary of older messages, on its way or at its end. */
data class Summary(
    /** How it stands. */
    val stands: SummaryStands,
    /** The computer's own words about why a summary is waiting or paused. To be shown as they are. */
    val message: String?,
    /** "34 of 120" messages. */
    val progress: Progress?,
    /** So many messages wait for a summary. Only while Magic Context does it on its own, without a number to reach. */
    val waiting: Long?,
    /** Which run of the model it is, counted from one. */
    val run: Long?,
    /** When it began, in milliseconds since 1970. */
    val beganAt: Long?,
    /** When it goes on or is tried again. */
    val nextTry: Long?,
    /** When it ended. */
    val endedAt: Long?,
)

/** How a summary stands. */
enum class SummaryStands {
    /** "Summarizing history". */
    Running,

    /** It waits until an account may be used again. */
    WaitsForAccount,

    /** It waits until the person has signed an account in again. */
    WaitsForSignIn,

    /** It waits for a model to be free. */
    WaitsForModel,

    /** A spending limit prevents the summary from running. */
    WaitsForSpendLimit,

    /** The spending limit could not be checked; it might still have room. */
    WaitsForSpendCheck,

    /** It waits for something else. */
    Waits,

    /** It's paused and goes on with the next message. Nothing has failed. */
    Paused,

    /** A run has failed, and it's tried again at [Summary.nextTry]. */
    PausedAfterFailure,

    /** No model may write it, and waiting alone doesn't change that: a setting on the computer does. */
    NoModel,

    /** "History summarized". */
    Finished,

    /** "Summarizing history stopped". */
    Stopped,

    /** The same, because the chat's history changed while it ran. */
    StoppedByAChange,
}

/** How many messages of how many are summarized. */
data class Progress(
    /** Summarized already. */
    val done: Long,
    /** All of them. */
    val all: Long,
)
