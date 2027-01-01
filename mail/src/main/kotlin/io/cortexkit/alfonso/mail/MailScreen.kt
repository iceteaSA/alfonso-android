package io.cortexkit.alfonso.mail

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.mail.Button
import io.cortexkit.alfonso.bridge.mail.Content
import io.cortexkit.alfonso.bridge.mail.MailContent
import io.cortexkit.alfonso.bridge.mail.OnMail
import io.cortexkit.alfonso.bridge.mail.SideEffect.Gmail
import io.cortexkit.alfonso.bridge.mail.SideEffect.Help
import io.cortexkit.alfonso.bridge.mail.SideEffect.SignIns
import io.cortexkit.alfonso.bridge.mailrules.PageWords
import io.cortexkit.alfonso.bridge.mailrules.Private
import io.cortexkit.alfonso.bridge.mailrules.Source
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.rememberOneTap
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.bridge.mailrules.Tone as LineTone

/** Where Mail leads. */
sealed interface ToMail {
    /** To the page from which it was opened. */
    data object Back : ToMail

    /**
     * The mailbox itself: in the app of Google if it's on this phone, and otherwise at [url] in the browser.
     *
     * Its text says nothing about what it holds, because that belongs into no record.
     */
    data class Mailbox(val address: Private, val url: Private) : ToMail {
        override fun toString() = "Mailbox(..)"
    }

    /**
     * The sign-ins and keys of this computer.
     *
     * @property credential the one that has to be renewed. Null for the place where a mail account is connected.
     */
    data class SignInsOf(val computer: ComputerKey, val credential: Private?) : ToMail {
        override fun toString() = "SignInsOf(..)"
    }
}

/**
 * What outlives the screen, as long as Mail is open: Android makes that anew when somebody turns the phone. It stays in memory and is never saved,
 * because there are addresses in it.
 */
@Stable
class MailKept {
    /** What a sheet lies over. The core says only what stands on the sheet. */
    internal var below: MailContent? = null

    private var done: Any? = null

    /** Whether this is to be done now. Only the first who asks hears yes. */
    internal fun isNew(effect: Any): Boolean = (done != effect).also { done = effect }
}

/**
 * The addresses whose mail a Fonso hears of: the list, the list to pick another one from, the page of one of them, and the question before it's taken away.
 *
 * The core says which of them stands there, has written each sentence, and decides what can be done. So "back" goes to the core as well, and only from the
 * list it leads away. Here is how it looks, and what only a finger and a keyboard know.
 *
 * What goes back to the core names the button that was seen when the finger came down. When the page has become another one since then, that button may be
 * gone, and the core takes nothing of it.
 *
 * @param content null before the core has said anything.
 * @param visit which opening of the core's page this is. Another core counts what it wants done from the beginning.
 * @param means how this phone checks the person. Null as long as Android hasn't said it.
 * @param isInFront nothing lies over Mail. Only then it leads to other apps and pages.
 */
@Composable
fun MailScreen(
    content: MailContent?, visit: Long, means: Means?, kept: MailKept, isInFront: Boolean, does: (OnMail) -> Unit, goes: (ToMail) -> Unit,
) = Seen(content) { seen ->
    val page = content?.page
    val tap = rememberOneTap(page)
    val leaves = page == null || page is Content.List
    // A second tap would go back once more, from a page that nobody has seen yet.
    val back: () -> Unit = { tap.takes { if (leaves) goes(ToMail.Back) else does(OnMail.Back) } }
    // Only then, because Android shows a preview of the page below as long as nobody else wants the gesture.
    BackHandler(!leaves, back)
    SideEffect { if (content != null && page !is Content.Unassign) kept.below = content }
    val list = rememberPage("list")
    val presses = remember(seen, does) { Presses(seen, does) }
    val shown = if (page is Content.Unassign) kept.below else content
    val its = shown?.page
    val words = shown?.words
    when {
        its is Content.List && words is PageWords.List -> ListPage(its.list, words.listWords, list, presses, back)
        its is Content.Pick && words is PageWords.Pick -> PickPage(its.pick, words.pickWords, presses, does, back)
        its is Content.Rule && words is PageWords.Rule -> RulePage(its.rule, words.ruleWords, means, presses, does, back)
        else -> Page(content?.rowWords?.label?.let { say(it) }, back, say(R.string.page_back), hasCome = page is Content.Unassign) {}
    }
    val question = content?.words
    if (page is Content.Unassign && question is PageWords.Unassign) UnassignSheet(page.unassign, question.unassignWords, means, presses) { does(OnMail.Back) }
    Effects(content, visit, kept, isInFront, does, goes)
}

/** Does what only Android can do, each once. The core goes on saying it until it hears that it was done. */
@Composable
private fun Effects(content: MailContent?, visit: Long, kept: MailKept, isInFront: Boolean, does: (OnMail) -> Unit, goes: (ToMail) -> Unit) {
    val (number, effect) = content?.effect ?: return
    val answers by rememberUpdatedState(does)
    val leads by rememberUpdatedState(goes)
    if (effect is Help) return HelpSheet((content.words as? PageWords.Rule)?.ruleWords?.whatCounts ?: content.rowWords.label, effect.paragraphs, number, does)
    if (isInFront) LaunchedEffect(visit, number) {
        if (!kept.isNew(visit to number)) return@LaunchedEffect
        when (effect) {
            is Gmail -> leads(ToMail.Mailbox(effect.address, effect.url))
            is SignIns -> leads(ToMail.SignInsOf(effect.computer, effect.credential))
            is Help -> Unit
        }
        answers(OnMail.Handled(number))
    }
}

/** Which mail counts, one paragraph for each thing that somebody could take for granted. */
@Composable
private fun HelpSheet(title: Sentence, paragraphs: List<Sentence>, number: Long, does: (OnMail) -> Unit) {
    // The core hears of it only when it's closed, so that it's still there after the phone was turned. Until the core has answered it would stay.
    var isClosed by remember(number) { mutableStateOf(false) }
    if (isClosed) return
    Sheet({ isClosed = true; does(OnMail.Handled(number)) }, say(title), closeAtStart = true) {
        for (one in paragraphs) Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { Paragraph(say(one), Letters.Body) }
    }
}

/** Hands back the button that stood in a place when the finger came down. */
@Stable
internal class Presses(private val seen: () -> MailContent?, private val does: (OnMail) -> Unit) {
    fun on(before: () -> Unit = {}, which: (Content) -> Button?) {
        val key = seen()?.page?.let(which)?.key ?: return
        before()
        does(OnMail.Pressed(key))
    }
}

internal val Button.asPress get() = if (waits) Press.UnderWay else if (works) Press.Yes else Press.Not()

/** The mark of whoever keeps the mailbox. */
internal val Source.onTile get() = when (this) {
    Source.Gmail -> OnTile.Gmail
    Source.AppleMail -> OnTile.AppleMail
}
internal val Source.start get() = Start.ATile(onTile)

/** The two that warn differ only in what the sentence says. */
internal val LineTone.asTone get() = when (this) {
    LineTone.Quiet -> Tone.Soft
    LineTone.Warning, LineTone.Stopped -> Tone.Amber
}

/** An address as it stands alone, see [io.cortexkit.alfonso.ui.address]. */
@Composable
internal fun address(sentence: Sentence): Words = io.cortexkit.alfonso.ui.address(say(sentence))
