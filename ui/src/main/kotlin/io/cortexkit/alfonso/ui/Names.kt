package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.Sentence

/**
 * Somebody or something with a name. A part that takes one of these shows everything that belongs to the name, so no page has to think of it.
 * The function `named()` in `ui/things` makes it from the types of the core.
 */
@Immutable
sealed interface Named {
    val name: Sentence

    /**
     * @property apart what tells it from another Fonso with this name, or from one that this phone doesn't know. The core says when that's
     *   needed.
     */
    data class Fonso(override val name: Sentence, val face: FaceOf, val apart: String? = null) : Named

    /** The mark that tells two computers with one name apart is in [name] already. */
    data class Computer(override val name: Sentence) : Named

    /** @property id its exact id, which anybody who installs something has to be able to read. */
    data class Plugin(override val name: Sentence, val id: String) : Named
}

/** What stands in small letters below the name. */
internal val Named.below: String? get() = when (this) {
    is Named.Fonso -> apart
    is Named.Computer -> null
    is Named.Plugin -> id
}

/** A name where it stands by itself or in a card: with the Fonso's face, the computer's sign, or the plugin's id below it. */
@Composable
fun Name(of: Named, size: FaceSize = FaceSize.Row) {
    Row(Modifier.semantics(mergeDescendants = true) {}, Arrangement.Start, Alignment.CenterVertically) {
        when (of) {
            is Named.Fonso -> {
                Face(of.face, size)
                Spacer(Modifier.width(9.dp))
            }
            is Named.Computer -> {
                Drawn(Sign.Computer, 16.dp, colors.soft)
                Spacer(Modifier.width(6.dp))
            }
            is Named.Plugin -> Unit
        }
        Column {
            Text(say(of.name), if (of is Named.Computer) TextLook.toolDetail else TextLook.cardTitle, if (of is Named.Computer) colors.soft else colors.ink)
            of.below?.let { Text(exact(it), TextLook.code, colors.soft) }
        }
    }
}

/** A path, an address or an id by itself. As a value of a [Line] or a [Row], [exact] does the same. */
@Composable
fun Exact(text: String, tone: Tone = Tone.Soft) = Text(exact(text), TextLook.value, tone.color(colors))

/**
 * The id of somebody whose name isn't enough, below that name.
 *
 * TalkBack reads it after the name. Other [exact] words have a description for TalkBack, without the invisible signs for the line breaks, and a description
 * is read before all texts beside it. So here it's the text itself that is said without these signs.
 */
@Composable
fun IdBelow(id: String) {
    val words = exact(id)
    BasicText(words.shown, Modifier.semantics { text = AnnotatedString(words.said) }, LocalLook.current.style(TextLook.code).merge(color = colors.soft))
}
