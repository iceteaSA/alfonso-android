package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.question.AgainAction
import io.cortexkit.alfonso.bridge.question.AgainBlocked
import io.cortexkit.alfonso.bridge.question.EarlierOutcome
import io.cortexkit.alfonso.bridge.question.Previous
import io.cortexkit.alfonso.bridge.question.ReopenedBy
import io.cortexkit.alfonso.bridge.question.Who

/** The words added when a closed question can be brought back or has been brought back. */
object AgainWords {
    fun action(action: AgainAction): Sentence = say(when (action) {
        AgainAction.Open -> R.string.again_open
        AgainAction.Park -> R.string.park
    })

    fun explains(action: AgainAction, who: Who?): Sentence = when (action) {
        AgainAction.Open -> asker(who, R.string.again_explained, R.string.again_explained__the_fonso, R.string.again_explained__the_worker, R.string.again_explained__worker_of)
        AgainAction.Park -> say(R.string.again_park_explained)
    }

    fun blocked(reason: AgainBlocked): Sentence = say(when (reason) {
        AgainBlocked.AskerGone -> R.string.again_blocked_asker_gone
        AgainBlocked.Fonso -> R.string.again_blocked_fonso
        AgainBlocked.Work -> R.string.again_blocked_work
        AgainBlocked.Permission -> R.string.again_blocked_permission
        AgainBlocked.Review -> R.string.again_blocked_review
        AgainBlocked.Other -> R.string.again_blocked_other
    })

    fun by(previous: Previous, who: Who?): Sentence? = when (previous.by) {
        ReopenedBy.Person -> say(R.string.again_by_you)
        ReopenedBy.Asker -> asker(who, R.string.again_by_asker, R.string.again_by_asker__the_fonso, R.string.again_by_asker__the_worker, R.string.again_by_asker__worker_of)
        null -> null
    }

    fun age(previous: Previous, now: Long): Timed? = previous.at?.let { Ages.short(it, now) }

    fun earlier(outcome: EarlierOutcome): Sentence? = when (outcome) {
        is EarlierOutcome.Answered -> say(R.string.again_earlier_answer)
        is EarlierOutcome.Defaulted -> say(R.string.again_earlier_default)
        EarlierOutcome.Dismissed -> say(R.string.again_earlier_dismissed)
        EarlierOutcome.Unknown -> null
    }

    internal fun moving(fonso: String?): Sentence = nameOf(fonso)?.let { say(R.string.again_moving, it) } ?: say(R.string.again_moving__the_fonso)

    private fun asker(who: Who?, named: Int, fonso: Int, worker: Int, workerOf: Int): Sentence {
        val name = nameOf(who?.fonso?.name)
        return when {
            who?.isWorker == true && name != null -> say(workerOf, name)
            who?.isWorker == true -> say(worker)
            name != null -> say(named, name)
            else -> say(fonso)
        }
    }
}
