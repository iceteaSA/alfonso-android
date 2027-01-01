package io.cortexkit.alfonso.keys

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.TypedSecret
import io.cortexkit.alfonso.bridge.features.OnSecrets
import io.cortexkit.alfonso.bridge.keyedit.Button
import io.cortexkit.alfonso.bridge.keyedit.Kind
import io.cortexkit.alfonso.bridge.secrets.EditPage
import io.cortexkit.alfonso.bridge.secrets.Field
import io.cortexkit.alfonso.bridge.secrets.OnEdit
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.DiscardChanges
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.FieldInCard
import io.cortexkit.alfonso.ui.FieldLine
import io.cortexkit.alfonso.ui.FieldsCard
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NoScreenshots
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SecretField
import io.cortexkit.alfonso.ui.SectionAction
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Typed
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say as sayShared
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SecretWords
import io.cortexkit.alfonso.words.applicationSentence

/**
 * Changing the websites of a saved key, and the key itself.
 *
 * The core has the draft and says what is wrong with it, what can be pressed and how the last try has ended. Only the field for a new key is
 * different: its text goes to the core as bytes, and the page says no more than that something stands in it.
 *
 * What is pressed counts for the state of the page that the person saw when they put the finger down.
 *
 * @param isOpen false while the page slides away. Then it's only a picture of how it was.
 */
@Composable
internal fun KeyEditScreen(edit: EditPage, isOpen: Boolean, words: SecretWords, does: (OnSecrets) -> Unit) {
    // Not only with the sheet: a picture of this page tells where the key goes and what it's called.
    NoScreenshots()
    val page = edit.page
    var asks by remember { mutableStateOf(false) }
    val leaves = { does(OnSecrets.Dismiss(edit.seen.sheet)) }
    val closes = { if (edit.hasTyped) asks = true else leaves() }
    // It takes "back" before the pages do, which would already move this one aside while the person is asked.
    BackHandler(isOpen && edit.hasTyped) { asks = true }
    Seen(edit.seen) { seen ->
        val labels = page.labels
        val press = if (page.canType) Press.Yes else Press.UnderWay
        fun on(what: OnEdit) = does(OnSecrets.OnEdit(seen(), what))
        Page(
            sayShared(page.title), closes, say(R.string.page_back),
            foot = { if (page.missing == null) MainButton(sayShared(labels.saveWebsites), { on(OnEdit.SaveWebsites) }, pressOf(page.saveWebsites)) },
        ) {
            page.missing?.let { item("missing") { Failure(sayShared(it)) } }
            if (page.kind == null) return@Page
            section(say(labels.websites.applicationSentence()))
            item("websites") {
                val hint = say(words.websiteExample(page.kind == Kind.Login))
                val name = sayShared(labels.websites)
                val fields = edit.fields.map { field ->
                    FieldInCard(
                        field.id,
                        FieldLine(name, field.text, { on(OnEdit.Website(field.id, it)) }, hint, Typed.Address) { on(OnEdit.Left(field.id)) },
                        field.problem?.let { sayShared(it) },
                        if (page.canRemove) ({ on(OnEdit.Remove(field.id)) }) else null,
                        isFirst = field.text.isEmpty(),
                    )
                }
                FieldsCard(fields, sayShared(labels.remove), if (page.canAdd) SectionAction(sayShared(labels.add)) { on(OnEdit.Add) } else null, press)
            }
            item("below websites") {
                Column {
                    if (page.websiteHints.isNotEmpty()) Note(together(page.websiteHints.map { sayShared(it) }))
                    Ended(page.saveWebsites)
                    page.currentWebsites?.takeIf { !page.replaceOpen }?.let { Current(edit, it) }
                }
            }
            section(say(labels.key.applicationSentence()))
            item("key") {
                val replace = if (page.offerReplace || page.replaceOpen) Press.Yes else Press.Not()
                RowsCard { ActionRow(sayShared(labels.saved), Action.Button(sayShared(labels.replace), replace) { on(OnEdit.Replace) }, sayShared(labels.neverShown), about = sayShared(page.newValue)) }
                // While the sheet is there, it says this itself.
                if (!page.replaceOpen) Ended(page.replaceKey)
            }
        }
    }
    if (isOpen && page.replaceOpen) ReplaceSheet(edit, does)
    if (asks) {
        // Another page, or one on which nothing is typed any more, has nothing to ask about.
        LaunchedEffect(edit.hasTyped) { if (!edit.hasTyped) asks = false }
        DiscardChanges({ asks = false }) {
            asks = false
            leaves()
        }
    }
}

/** The new key, or the new password of a login. Closing the sheet throws away what stands in the field, and nothing else. */
@Composable
private fun ReplaceSheet(edit: EditPage, does: (OnSecrets) -> Unit) {
    val page = edit.page
    val isUnderWay = page.replaceKey.underWay
    // What is on its way can't be taken back here. Whoever leaves then leaves the whole page, and the list says that it isn't clear.
    val closes = { does(if (isUnderWay) OnSecrets.Dismiss(edit.seen.sheet) else OnSecrets.OnEdit(edit.seen, OnEdit.CancelReplace)) }
    Sheet(
        closes, sayShared(page.replaceTitle), sayShared(page.replacementGoes),
        foot = {
            Seen(edit.seen) { seen ->
                Column {
                    Ended(page.replaceKey)
                    MainButton(sayShared(page.labels.replaceKey), { does(OnSecrets.OnEdit(seen(), OnEdit.ReplaceKey)) }, pressOf(page.replaceKey))
                    MainButton(sayShared(page.labels.cancel), closes, look = ButtonLook.Plain)
                }
            }
        },
    ) {
        val field = if (page.kind == Kind.Login) Field.Password else Field.Key
        SecretField(
            sayShared(page.newValue), { does(OnSecrets.Types(edit.seen.sheet, field, TypedSecret(Bytes(it)))) }, wrong = page.keyProblem?.let { sayShared(it) },
            press = if (page.canType) Press.Yes else Press.UnderWay, isFilled = edit.isFilled, isKept = isUnderWay, showsLabel = false,
        )
        page.currentWebsites?.let { Current(edit, it) }
        page.replacementKeeps?.let { Card { Paragraph(sayShared(it), tone = Tone.Ink) } }
    }
}

/** How the last try has ended, if there's something to say about it. It's always called, so that TalkBack says it when it comes. */
@Composable
private fun Ended(button: Button) {
    val lines = button.lines.map { sayShared(it) }
    Failure(lines.firstOrNull(), lines.drop(1).takeIf { it.isNotEmpty() }?.let { together(it) })
}

/** The key's websites as they are now, beside a draft that was begun when it had others. */
@Composable
private fun Current(edit: EditPage, websites: List<String>) = Card {
    Paragraph(sayShared(edit.page.labels.currentWebsites), Letters.Small)
    for (website in websites) Paragraph(own(website), tone = Tone.Ink)
}

@Composable
private fun pressOf(button: Button): Press = when {
    button.underWay -> Press.UnderWay
    button.blocked == null -> Press.Yes
    else -> Press.Not(button.why?.let { sayShared(it) })
}
