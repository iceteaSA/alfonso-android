package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.features.ThreadsPage
import io.cortexkit.alfonso.bridge.threads.Phase
import io.cortexkit.alfonso.bridge.threads.Side
import io.cortexkit.alfonso.bridge.threads.ThreadPage
import io.cortexkit.alfonso.bridge.threads.Urgency

/** The words for the messages between two Fonsos. */
object ThreadWords {
    /** "Juniper ⇄ Moss". The one whose chat was open is the first. */
    fun title(page: ThreadsPage): Sentence = say(R.string.thread_title, name(page.name), name(page.otherName))

    fun name(page: ThreadsPage, side: Side): Sentence = fonsoName(if (side == Side.Chat) page.name else page.otherName)

    /** The button that leads to the other one. */
    fun open(page: ThreadsPage): Sentence = say(R.string.thread_open, name(page.otherName))

    fun urgency(urgency: Urgency): Sentence = when (urgency) {
        Urgency.High -> say(R.string.room_urgent)
        Urgency.Low -> say(R.string.thread_low)
    }

    /**
     * Why nothing comes. Null when it could be read, and as long as nobody knows. With messages on the page it's only said that no new ones come, and
     * never that the conversation can't be read.
     *
     * @param computer the one that is asked. Null when nobody knows its name.
     */
    fun trouble(page: ThreadPage, computer: ComputerName?): Sentence? = when (page.phase) {
        Phase.Loading, Phase.Read -> null
        Phase.Failed -> if (page.groups.isEmpty()) say(R.string.thread_failed) else ChatWords.noNews(computer)
        Phase.Refused -> say(if (page.groups.isEmpty()) R.string.thread_refused else R.string.thread_refused_new)
    }

    private fun name(name: String?): Filling = calledFonso(name)
}
