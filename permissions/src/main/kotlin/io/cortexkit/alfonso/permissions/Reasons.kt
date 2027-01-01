package io.cortexkit.alfonso.permissions

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AboutPermission
import io.cortexkit.alfonso.bridge.PermissionTrouble
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.Place
import io.cortexkit.alfonso.bridge.permissions.Said
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.bridge.permissions.Row as Permission

/**
 * Why things on a page are so, where a computer has said it. A reason only explains: every button is the same with and without one.
 *
 * @property all those of this page alone.
 * @property actions what the links in a reason do. Null where they can't lead anywhere, and then there are none.
 */
@Immutable
data class Reasons(val all: List<PermissionTrouble>, val actions: TroubleActions?) {
    internal fun of(note: Note): Trouble? = when (note) {
        is Note.Silent -> about(AboutPermission.List(note.computer.key))
        is Note.NotAllowed -> about(AboutPermission.List(note.computer.key))
        is Note.ModuleOff -> about(AboutPermission.Module(note.computer.key, note.module.id))
        is Note.ModuleUnread -> about(AboutPermission.Module(note.computer.key, note.module.id))
        is Note.NotYetRead, is Note.StillStarting, is Note.NotKept, is Note.ModuleIncomplete, is Note.RowsUnreadable -> null
    }

    internal fun of(row: Permission, place: Place): Trouble? = about(AboutPermission.Place(row.key, place.computer.key))

    internal fun of(said: Said): Trouble? = about(AboutPermission.Said(said.id))

    /** Why nothing can be asked. */
    internal val question: Trouble? get() = about(AboutPermission.Question)

    /** Those of one card, so that a reason on another one doesn't draw this one anew. */
    internal fun only(card: Together): Reasons {
        val its = all.filter { reason -> (reason.about as? AboutPermission.Place)?.let { card.has(it.row) } == true }
        return if (its.isEmpty()) NoReasons else copy(all = its)
    }

    private fun about(what: AboutPermission): Trouble? = if (all.isEmpty()) null else all.find { it.about == what }?.trouble
}

val NoReasons = Reasons(emptyList(), null)

/** The app has words for exactly this, so they can stand in place of a general sentence. */
internal val Trouble.isExact get() = code == null

/** A reason below the row that it's about, where the words of that row begin. */
@Composable
internal fun ReasonBelow(trouble: Trouble, actions: TroubleActions?) =
    Box(Modifier.padding(start = 50.dp, end = 16.dp, bottom = 12.dp)) { TroubleLines(trouble, actions, inCard = true) }
