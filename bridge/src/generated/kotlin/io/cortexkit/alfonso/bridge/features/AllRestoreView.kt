// Made by rust/phone-mirror from rust/phone-all/src/restore/view.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The current run, or the last one that still needs attention. */
data class RestoreRun(
    /** The sheet with the parts follows only this run. Without an id nobody can tell it from another one. */
    val id: String?,
    /** What stands above the card and above the sheet. */
    val heading: Sentence,
    /** What it's doing now, where there are words for it. */
    val phase: Sentence?,
    /** How much of the backup has come, over all parts. */
    val progress: RestoreProgress?,
    /** Why it stands as it does. */
    val causes: List<RestoreCause>,
    /** Said only when nothing at all was changed. */
    val unchanged: Sentence?,
    /** Said only when the lost computer has really left the account. */
    val lostRemoved: Sentence?,
    /** What happens next, or where the person can go on with it. The phone itself can't. */
    val continuation: Sentence?,
    /** It ended before everything was back, and nobody goes on with it by itself. */
    val isUnfinished: Boolean,
    /** What can't be done in the chats meanwhile. */
    val chats: Sentence?,
    /** The parts, in the order in which they come back. */
    val parts: List<RestorePart>,
)

/** How much has come, in words and for a bar. */
data class RestoreProgress(
    /** Both sizes. */
    val text: Sentence,
    /** The bytes that are there. */
    val done: Long,
    /** All of them. */
    val total: Long,
)

/** One part of the backup. */
data class RestorePart(
    /** Its name for people, never the id of a service. */
    val name: Sentence,
    /** How it stands, when this app knows the word for it. */
    val state: Sentence?,
    /** It's back. */
    val isBack: Boolean,
    /** How much of it has come. */
    val progress: RestoreProgress?,
    /** Why it stands as it does. */
    val causes: List<RestoreCause>,
)

/** What the computer leaves to the person. */
data class RestoreChecklist(
    /** Goes back with each tap. It can be another run than the one shown above the list. */
    val run: String?,
    /** What stands above the list. */
    val heading: Sentence,
    /** The tasks in the computer's order. Finished ones can stay until the page is closed. */
    val rows: List<RestoreTask>,
)

/** One thing to do. */
data class RestoreTask(
    /** The computer's id for it. An id alone doesn't mean that the box can be pressed. */
    val id: String?,
    /** Whether the box can be pressed now. */
    val canTick: Boolean,
    /** Whether the box looks ticked. It may show a tick that is still on its way. */
    val done: Boolean?,
    /** The tick waits for its answer, or for a fresh reading after it. */
    val pending: Boolean,
    /** What there is to do. A task that is newer than this app has the general sentence for its kind. */
    val causes: List<RestoreCause>,
)

/** What has become of the last tick, when it didn't go through. */
data class RestoreNotice(
    /** What has happened to it. */
    val text: Sentence,
    /** Why, when the computer has said so. */
    val causes: List<RestoreCause>,
)

/** A reason in the app's own words, without anything that the computer has written for a technician. */
data class RestoreCause(
    /** What it is. */
    val text: Sentence,
    /** What helps. */
    val advice: Sentence?,
    /** Where the phone can open what helps. It never stands for the tick. */
    val step: Leads?,
)
