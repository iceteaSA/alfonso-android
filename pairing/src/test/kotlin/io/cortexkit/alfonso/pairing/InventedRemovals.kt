package io.cortexkit.alfonso.pairing

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.RemovalOffer
import io.cortexkit.alfonso.bridge.devices.Dismissal
import io.cortexkit.alfonso.bridge.devices.DisplayedActions
import io.cortexkit.alfonso.bridge.devices.EffectiveAction
import io.cortexkit.alfonso.bridge.devices.LossFactsStatus
import io.cortexkit.alfonso.bridge.devices.OtherConnection
import io.cortexkit.alfonso.bridge.devices.RemovalPage
import io.cortexkit.alfonso.bridge.devices.RemovalSheet
import io.cortexkit.alfonso.bridge.devices.Sheet
import io.cortexkit.alfonso.bridge.devices.System
import io.cortexkit.alfonso.bridge.removecomputer.Button
import io.cortexkit.alfonso.bridge.removecomputer.Card
import io.cortexkit.alfonso.bridge.removecomputer.KeyNames
import io.cortexkit.alfonso.bridge.removecomputer.KeyRow
import io.cortexkit.alfonso.bridge.removecomputer.Page
import io.cortexkit.alfonso.bridge.removecomputer.Press
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence

// The pages of a removal as the core writes them, word for word. The computers, the Fonsos and the keys are invented.

/** Nobody but the core says which page an answer belongs to, so the tests have to go around the locked door. */
private inline fun <reified T : Any> madeByCore(vararg of: Any): T = T::class.java.declaredConstructors.first { it.parameterCount == of.size }.newInstance(*of) as T

internal fun actions(sheet: Long, revision: Long): DisplayedActions = madeByCore(madeByCore<Sheet>(1L, sheet), revision)

private const val NAME = "Anna’s laptop"

/** The name stands as a piece of its own in it, as in the core's sentences. */
internal fun line(words: String): Sentence = Sentence(
    Language.English,
    words.split(NAME).flatMapIndexed { at, part -> listOfNotNull(if (at == 0) null else Piece.Name(NAME, Of.Computer, null), part.takeIf { it.isNotEmpty() }?.let(Piece::Words)) },
)

private const val PLACE = "Its place in your account"
private const val CONNECTION = "Its connection to your other computers and phones"
private const val FILES = "Its files, and the keys and passwords that were synced to it. Change those afterwards."
private const val BACKUP = "If it used your cloud backup, it may still be able to read your backups."
private const val FONSOS = "Cedar and Mae. They work on that computer and won’t show in this app any more."
internal const val LAST_APPROVER = "After this, none of your devices can approve a new one."
internal const val CHANGED = "Something changed on your account. Read it again."
internal const val UNREACHED = "Your account didn’t answer, so nothing can be removed now."

internal fun question(
    lines: List<String> = emptyList(), press: Press = Press.Remove, works: Boolean = true, loses: Boolean = false, primary: EffectiveAction? = null,
    lossFacts: LossFactsStatus = LossFactsStatus.Readable, dismissal: Dismissal = Dismissal.Allowed, sheet: Long = 3, revision: Long = 1,
) = RemovalSheet(
    actions(sheet, revision),
    RemovalPage(
        Page(
            line("Remove $NAME from your account?"), line("For a computer that you lost, sold or gave away."),
            listOfNotNull(
                Card.List(line("What it loses"), listOf(PLACE, CONNECTION).map(::line)), Card.List(line("What stays on it"), listOf(FILES, BACKUP, FONSOS).map(::line)),
                if (loses) Card.Lost(line("Lost if you remove it")) else null,
            ),
            lines.map(::line), Button(press, line(if (press == Press.Remove) "Remove it" else "Try again"), works), line("Keep it"),
        ),
        others = emptyList(),
    ),
    primary ?: if (!works) EffectiveAction.Disabled else if (press == Press.Remove) EffectiveAction.Remove else EffectiveAction.TryAgain,
    dismissal, lossFacts, openChecklist = false,
)

private val rows = listOf(
    "OpenAI" to "API key", "Google" to "Sign-in", "sudo" to "Password on Studio", "build-key" to "API key for Fonsos",
).map { (name, kind) -> KeyRow(name, line(kind), changed = false, state = line("Not changed yet")) }

internal fun names(more: Int = 0) = KeyNames(
    if (more == 0) rows else rows.take(3), if (more == 0) null else line("$more more"), line("This list may be incomplete. Check your other computers, too."), line("Open the list"),
)

/** The end after something was removed. */
internal fun removed(
    title: String = "$NAME is removed from your account", text: String = "It has lost its connection to your other devices.", others: List<OtherConnection> = emptyList(),
    names: KeyNames? = null, dismissal: Dismissal = Dismissal.Allowed, sheet: Long = 3, revision: Long = 9,
) = RemovalSheet(
    actions(sheet, revision),
    RemovalPage(
        Page(
            line(title), line(text),
            listOf(
                Card.Others(
                    line("Other connections"),
                    line("Alfonso on a computer, or an older version of CortexKit, can have a connection of its own in your account. Remove one only if it belonged to $NAME."),
                    line("Remove…"),
                ),
                Card.Keys(
                    line("Change the keys and passwords that it had"),
                    line("Whoever has the computer may be able to use them. Change each one at the company that gave it to you, then save the new one in Sign-ins & keys."),
                    names, line("Open Sign-ins & keys"),
                ),
            ),
            emptyList(), button = null, close = line("Done"),
        ),
        others,
    ),
    EffectiveAction.None, dismissal, LossFactsStatus.Readable, openChecklist = names != null && dismissal == Dismissal.Allowed,
)

/** An end without a removal. */
internal fun ended(title: String, text: String, again: Boolean? = null, dismissal: Dismissal = Dismissal.Allowed) = RemovalSheet(
    actions(3, 9),
    RemovalPage(Page(line(title), line(text), emptyList(), emptyList(), again?.let { Button(Press.TryAgain, line("Try again"), it) }, line("Close")), emptyList()),
    when (again) {
        null -> EffectiveAction.None
        true -> EffectiveAction.TryAgain
        false -> EffectiveAction.Disabled
    },
    dismissal, LossFactsStatus.Readable, openChecklist = false,
)

internal val unknown = ended("It isn’t known whether $NAME was removed", "Your account didn’t answer. Try again: it can’t be removed twice.", again = true)
internal val refused = ended("$NAME wasn’t removed", "There were too many tries. Try again later.")
internal val gone = ended("$NAME is no longer in this list", "Its other entry may still be in your account. Check with “ck account” on a computer.")

internal fun others(now: Long) = listOf(
    OtherConnection(NAME, System.MacOs, now - 3 * 86_400_000L, "4f2a91c0", 71), OtherConnection("Office PC", System.Windows, now - 2 * 3_600_000L, null, 72),
    OtherConnection(null, System.Linux, now - 20 * 86_400_000L, "91b7e350", 73),
)

internal fun offer(computer: ComputerKey) = RemovalOffer(computer, line("Don’t have this computer any more?"), line("Remove it from your account…"), open = 41)
