// Made by rust/phone-mirror from alfonso-rules/crates/package-words/src/install.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.packagewords

import io.cortexkit.alfonso.bridge.approvalwords.TicksWords
import io.cortexkit.alfonso.bridge.sentences.Sentence

data class OnlyHereSays(val list: String, val choice: String, val words: Sentence)

/** Everything on the sheet that changes while the person looks at it. */
data class InstallSays(
    /** What the sheet is for. */
    val title: Sentence,
    /** The title of the package that was tapped. It's there before the review. */
    val `package`: Line,
    /** Its exact name. */
    val name: Line,
    /** How it stands, from top to bottom. Empty while the person decides. */
    val state: List<Sentence>,
    /** Something is under way, so a sign of that belongs beside the first line. */
    val isBusy: Boolean,
    /** The packages that a refusal is about, each on a line of its own. */
    val about: List<Line>,
    /**
     * How the package stands on each computer after a yes, by the computer's own word. **Nothing else says that
     * something is there.**
     */
    val computers: List<Pair<Sentence, Sentence>>,
    /** What has just happened. */
    val news: Sentence?,
    /** What is different from the review that was on the page before. */
    val changed: ChangedSays?,
    /** What automations could do after the update that they can't now. Each needs a tick of its own. */
    val access: List<AccessSays>,
    /** The choices that count on this computer alone, by the key of their list and their id. */
    val onlyHere: List<OnlyHereSays>,
    /** What the ticks allow for good. */
    val ticks: TicksSays?,
    /** The yes. It stands there for every review. */
    val yes: YesSays?,
    /** When the review runs out. */
    val end: Sentence?,
    /** The button that asks once more. It never installs anything. */
    val checkAgain: Sentence?,
    /** The button that closes the sheet. A request that is under way goes on. */
    val close: Sentence,
)

/** What is different in a review that has taken the place of another one. */
data class ChangedSays(
    /** That the review has changed. */
    val words: Sentence,
    /** The heading over the packages. */
    val title: Sentence,
    /** Each package by its exact name, and what about it is different. */
    val packages: List<Pair<Line, List<Sentence>>>,
)

/** The box that allows an automation what is new in an update. */
data class AccessSays(
    /** The automation's package, for the tap. */
    val `package`: String,
    /** That it can do more. */
    val title: Sentence,
    /** Every new right, none joined with another one. */
    val rights: List<RightSays>,
    /** The words beside the tick. */
    val allow: Sentence,
)

/** The permissions behind the ticks. */
data class TicksSays(
    /**
     * The heading, or why they aren't there, and where each one counts. The lines of each permission stay on the page.
     */
    val words: TicksWords,
    /** How many there are. */
    val count: Sentence?,
    /** That there are too many of them, or that they need too much room. */
    val tooMany: List<Sentence>,
)

/** The yes, and what belongs to it. */
data class YesSays(
    /** The words on the button. */
    val button: Sentence,
    /** The system is asking who is there. */
    val isVerifying: Boolean,
    /**
     * Why there's no yes. If it speaks of a command, the app shows it below, with the fingerprint from
     * [NotHere.VaultWantsAWord][io.cortexkit.alfonso.bridge.approval.NotHere.VaultWantsAWord].
     */
    val whyNot: Sentence?,
    /** That everything has to be read first, above the button. */
    val scroll: Sentence?,
    /** That the computer asks once more afterwards. **Always show it with the button.** */
    val asksOnceMore: Sentence?,
)

/** A request that was given and that nobody has seen the end of, on the page of its package. */
data class UnderWaySays(
    /** What was asked for. */
    val title: Sentence,
    /** How it stands. */
    val state: Sentence,
)
