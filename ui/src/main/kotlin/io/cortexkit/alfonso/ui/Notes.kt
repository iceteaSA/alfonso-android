package io.cortexkit.alfonso.ui

import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

// The parts of the notes on a document.

/**
 * The number of a note beside the line on which its passage begins.
 *
 * @param isDraft it isn't sent, and so it's only a ring.
 * @param name what TalkBack says: "Note 2, Comment".
 * @param news something is new in it, and what TalkBack says of that.
 */
@Composable
fun NoteNumber(number: Int, isDraft: Boolean, name: Words, onPress: () -> Unit, news: Words? = null) {
    val says = Modifier.semantics {
        contentDescription = name.said
        if (news != null) stateDescription = news.said
    }
    // It's touched on 48 all the same: Compose looks around something small when nothing else is there, and here only words are.
    Box(says.pressed(Press.Yes, 10.dp, onPress = onPress)) { Numbered(number, isDraft, 19, news != null) }
}

@Composable
private fun Numbered(number: Int, isDraft: Boolean, size: Int, isNew: Boolean) = CompositionLocalProvider(LocalDensity provides barDensity()) {
    val look = colors
    Box(Modifier.clearAndSetSemantics {}) {
        Box(
            Modifier.heightIn(min = size.dp).widthIn(min = size.dp).then(if (isDraft) Modifier.box(look.paper, (size / 2f).dp, look.amber, 1.5.dp) else Modifier.box(look.amber, (size / 2f).dp))
                .padding(horizontal = 3.dp),
            Alignment.Center,
        ) { Text(own(number.toString()), TextLook.badge, if (isDraft) look.amber else look.onBadge, align = TextAlign.Center) }
        if (isNew) Dot(Stands.Wrong, 8, Modifier.align(Alignment.TopEnd), ring = look.paper)
    }
}

/**
 * A note in a list.
 *
 * @param kind what sort of note it is.
 * @param words what somebody has written. A suggestion can be without any.
 * @param quote the passage. In the list it's the first lines of it.
 * @param state how it stands: "Open · 1 new answer", or why it couldn't go.
 */
@Composable
fun NoteCard(number: Int, isDraft: Boolean, kind: Words, words: Words?, quote: Words?, state: Words, tone: Tone, onPress: () -> Unit, isNew: Boolean = false, place: Words? = null) {
    val look = colors
    Row(
        Modifier.padding(start = 16.dp, end = 16.dp, bottom = 9.dp).fillMaxWidth().cardBack(LocalLook.current).pressed(Press.Yes, 18.dp, onPress = onPress)
            .padding(horizontal = 15.dp, vertical = 14.dp),
        Arrangement.spacedBy(11.dp),
    ) {
        Numbered(number, isDraft, 21, isNew)
        Column(Modifier.weight(1f)) {
            WordsAndEnd({ Text(kind, TextLook.meta, look.soft) }, { if (place != null) Text(place, TextLook.meta, look.soft) })
            if (words != null) Text(words, TextLook.body, look.ink, Modifier.padding(top = 1.dp).across(words))
            if (quote != null) Text(quote, TextLook.second, look.soft, Modifier.padding(top = 2.dp).across(quote))
            Text(state, TextLook.meta, tone.color(look), Modifier.padding(top = 3.dp))
        }
    }
}

/** What a note is about, above it: the words of the document. */
@Composable
fun Quoted(words: Words) {
    val look = colors
    Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp).fillMaxWidth().box(look.wash, 12.dp).padding(horizontal = 14.dp, vertical = 11.dp)) {
        Text(words, TextLook.sheetWords, look.soft, Modifier.across(words))
    }
}

/**
 * What somebody has said in the talk about a note, over the whole width.
 *
 * @param who who and when, or that it isn't sent: "You · 13:20".
 */
@Composable
fun SaidCard(isOwn: Boolean, who: Words, content: @Composable ColumnScope.() -> Unit) {
    val look = colors
    val back = if (isOwn) Modifier.cardBack(LocalLook.current) else Modifier.box(look.reply, 18.dp)
    Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 10.dp).fillMaxWidth().then(back).padding(horizontal = 14.dp, vertical = 12.dp)) {
        Text(who, TextLook.meta, look.soft, Modifier.padding(bottom = 2.dp))
        content()
    }
}

/** How a note is marked, and what else is to say of it, with what can be done about that at its end. */
@Composable
fun MarkedLine(state: Words, tone: Tone, action: (@Composable () -> Unit)? = null) =
    WordsAndEnd({ Text(state, TextLook.label, tone.color(colors)) }, { action?.invoke() }, Modifier.fillMaxWidth().padding(start = 20.dp, end = 16.dp, bottom = 8.dp))

/**
 * A field for an answer with the round button that adds it to what is sent later.
 *
 * @param text what the core knows of it, see [FromCore].
 * @param add what the button does, for TalkBack.
 * @param isEditing the words were added before and are changed now. The button is a tick then.
 * @param speaks the way to speak into it. Null where there's none.
 */
@Composable
fun AnswerField(
    hint: Words, text: FromCore, onType: (text: String, number: Long) -> Unit, add: Words, onAdd: () -> Unit, press: Press = Press.Yes, isEditing: Boolean = false, speaks: SpeaksInto? = null,
) {
    val look = colors
    val state = rememberTextFieldState(text.text)
    val touches = remember { MutableInteractionSource() }
    val isWriting by touches.collectIsFocusedAsState()
    val field = rememberSpokenField(state)
    FollowsCore(state, text, onType, field.takeIf { speaks != null })
    val stands = speaks?.stands == true
    val canAdd = press == Press.Yes && state.text.isNotBlank() && !stands
    Column(Modifier.padding(start = 16.dp, end = 12.dp, bottom = 6.dp)) {
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(6.dp), Alignment.Bottom) {
            val box = Modifier.fillMaxWidth().box(look.card, 18.dp, if (isWriting) look.ink else look.hairline, if (isWriting) 1.5.dp else 0.75.dp).heightIn(min = 48.dp)
            PlaceOfWords(speaks, Modifier.weight(1f), box) {
                Writes(
                    state, touches, Typed.Words, isLong = true, press, null, null, Modifier.isCovered(stands).semantics { contentDescription = hint.said },
                    takesLetters = speaks?.let { { it.takesLetters(field.number) } },
                ) { inner ->
                    Box(box.padding(horizontal = 14.dp, vertical = 12.dp)) {
                        if (state.text.isEmpty()) Text(hint, TextLook.body, look.soft)
                        inner()
                    }
                }
            }
            speaks?.Button(field, isFree = press == Press.Yes)
            Box(Modifier.semantics { contentDescription = add.said }.roomForFinger().pressed(if (canAdd) Press.Yes else Press.UnderWay.takeIf { press == Press.UnderWay } ?: Press.Not(add), 24.dp, onPress = onAdd), Alignment.Center) {
                Box(Modifier.size(40.dp).alpha(if (canAdd) 1f else 0.45f).box(look.amber, 20.dp), Alignment.Center) { Drawn(if (isEditing) Sign.Tick else Sign.Plus, 22.dp, look.onBadge) }
            }
        }
        speaks?.Below()
        Reason(press, Modifier.padding(horizontal = 6.dp))
    }
}
