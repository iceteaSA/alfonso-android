// Made by rust/phone-mirror from rust/phone-views/src/bell.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.approvalwords.GlanceWords

/** What a row of the bell is about. */
sealed interface NeedsKey {
    /** An approval, by its computer and its id there. */
    data class Approval(val approval: ApprovalKey) : NeedsKey

    /** A question. It keeps its id when it moves to another computer with its Fonso. */
    data class Question(val question: QuestionId) : NeedsKey

    /** Something that waits at one of the other pages of the app. */
    data class Feature(val waits: WaitsKey) : NeedsKey
}

/**
 * Something that waits for the person at a page that these lists don't know. The screens have the sentence for it, by
 * the code.
 */
data class WaitsKey(
    /** The name of the feature whose page it is. */
    val feature: String,
    /** What it is, in a word of that feature. */
    val code: String,
    /** The computer that it's about. */
    val computer: ComputerKey,
    /** Since when it waits. */
    val since: Long,
)

/** One thing that waits for the person. */
data class NeedsRow(
    /** What it is. */
    override val key: NeedsKey,
    /** The computer that gets the answer. */
    val computer: ComputerKey,
    /**
     * The revision of the question, or the round of the approval. An answer names it, and the computer refuses one to
     * an older version. `null` if the row can't be read.
     */
    val answerTo: Long?,
    /** The Fonso it counts for. `null` when it belongs to nobody that the computers list. */
    val fonso: Asker?,
    /** A worker of the Fonso asks, and not the Fonso itself. */
    val byWorker: Boolean,
    /** What it's about. Always [Words.Missing] for a [NeedsKey.Feature], which has a code instead. */
    val words: Words,
    /** The app's heading and headline for an approval, separate from the row's facts. */
    val approvalWords: GlanceWords?,
    /** What the asking Fonso changed or replied to, if it hasn't been seen on this phone. */
    val reviewNews: io.cortexkit.alfonso.bridge.sentences.Sentence?,
    /** Whoever asks stands still until it's answered. */
    val stops: Boolean,
    /**
     * The answer can hardly be taken back, or a wrong one does damage. Always `false` for a signed approval, because
     * the warning stands outside of the signed text.
     */
    val hardToUndo: Boolean,
    /** What the draft is called that comes with an approval. The draft itself is never in a row. */
    val draft: String?,
    /** The person has kept it for later. It stands at the end and isn't counted. */
    val kept: Boolean,
    /** When it was asked. */
    val askedAt: Long?,
    /** When the Fonso goes on by its own default if the person doesn't answer. `null` if it waits for the answer. */
    val decidesAt: Long?,
    /** When the approval ends by itself. */
    val endsAt: Long?,
    /**
     * That moment is over by this phone's clock. It isn't counted any more, and stays here until its computer says that
     * it's gone: the phone's clock may be wrong, and the computer decides.
     */
    val ended: Boolean,
    /**
     * The name of [NeedsRow.computer]. A question has it only when several computers are paired, an approval always:
     * whoever allows something has to see where.
     */
    val computerName: ComputerName?,
    /** Whether that computer answers. */
    val reach: Reach,
    /** `false` when this version of the app can't read it. It still waits, but it can't be opened. */
    val readable: Boolean,
    /** The Fonso is moving to another computer, and for the moment none lists the question. An answer has to wait. */
    val moving: Boolean,
) : Keyed

/** The Fonso that something waits at. */
data class Asker(
    /** The Fonso. */
    val fonso: FonsoId,
    /** Its name, as on the home page. */
    val name: String?,
    /** Its picture, in the size of a list, and its color. */
    val face: Face,
)

/** What stands beside the rows of the bell. */
data class BellFacts(
    /** How many approvals wait. What has ended isn't among them. */
    val approvals: Long,
    /** How many questions wait. What is kept for later isn't among them. */
    val questions: Long,
    /**
     * How many requests of the account wait: new devices and removals. They have a page of their own, and here is only
     * what they add to the badge, which is the sum of the five numbers: `approvals`, `questions`, this one, `features`
     * and `notices`.
     */
    val account: Long,
    /** How many things wait at other pages: the rows with a [NeedsKey.Feature]. */
    val features: Long,
    /**
     * How many notices are unread, by the last word of each computer. They have a page of their own, too. A computer
     * that is away counts with what it said before, and a single notice that was read on this phone counts until its
     * computer has heard of it. Those that were read all together don't count from then on, see `Input::NoticesRead`.
     */
    val notices: Long,
    /** The order that the person has chosen. */
    val order: BellOrder,
    /**
     * The computers that don't answer or don't accept this phone any more, in the order of pairing. One that is being
     * updated isn't among them, because it comes back by itself. Neither is one for which the person has switched the
     * alerts off.
     */
    val silent: List<SilentComputer>,
    /**
     * The computers whose questions or approvals couldn't be read when they last sent them, in the order of pairing.
     * Something may wait there that isn't in the rows, and rows that are there may be over. Without those whose alerts
     * are off, as in [BellFacts.silent].
     */
    val unreadable: List<UnreadableComputer>,
    /** The phone itself has no network. Then it isn't the computers' fault that they don't answer. */
    val offline: Boolean,
    /**
     * Whether the page may say that nothing waits. It may only when nothing does, every computer answers, the questions
     * and approvals of each have been read, and the account has just said that it has no request either. It's never
     * `true` beside something [BellFacts.unreadable].
     *
     * A computer whose alerts are off keeps nobody from it while it's away or can't be read. Otherwise the page would
     * wait for a word without saying whose.
     *
     * **Unread [BellFacts.notices] count, too,** although none of them needs an answer: they are in the badge, and a
     * page that said "nothing" beside a badge of three would be wrong.
     */
    val nothingWaits: Boolean,
)

/** A computer that doesn't answer, can't talk to this app, or doesn't accept this phone any more. */
data class SilentComputer(
    /** The computer. */
    val computer: ComputerKey,
    /** Its name. */
    val name: ComputerName,
    /** When it has answered last. `null` if it never has. */
    val lastAnswer: Long?,
    /** `true` if it doesn't accept this phone any more, `false` if it only doesn't answer. */
    val refused: Boolean,
    /** It and this app can't talk to each other until this one of the two is updated. */
    val tooOld: Older?,
)

/**
 * A computer that has sent a list which this version of the app can't read as a whole. It's gone from here as soon as
 * the list can be read again. A single row that can't be read isn't meant, see [NeedsRow.readable].
 */
data class UnreadableComputer(
    /** The computer. */
    val computer: ComputerKey,
    /** Its name. */
    val name: ComputerName,
    /** Which of its lists. Never empty. */
    val parts: List<BellPart>,
)

/** One of the two lists that a computer has for the bell. */
enum class BellPart {
    /** The questions. */
    Questions,

    /** The approvals. */
    Approvals,
}
