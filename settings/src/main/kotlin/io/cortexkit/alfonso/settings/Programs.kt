package io.cortexkit.alfonso.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.programs.Bar
import io.cortexkit.alfonso.bridge.programs.Button
import io.cortexkit.alfonso.bridge.programs.FailedWhy
import io.cortexkit.alfonso.bridge.programs.Page
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Sheet
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Meter
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.ProgramWords

/**
 * A program on a computer: how it stands there, and installing it, or setting up the copy that the person has. Nothing is downloaded before they press the button for it, and closing the sheet stops nothing.
 *
 * @param opens a page of the web, with the terms of the program's maker.
 */
@Composable
fun ProgramSheet(sheet: Sheet, words: ProgramWords, presses: (Button) -> Unit, opens: (String) -> Unit) = io.cortexkit.alfonso.ui.Sheet(
    { presses(Button.Close) }, say(words.title(sheet)),
    foot = {
        // The core names the quiet one first. On a sheet it stands below the other, where a thumb rests.
        for (button in sheet.buttons.asReversed()) {
            val isQuiet = button == Button.NotNow || button == Button.Close
            val label = say(words.button(button))
            // The other failures name the computer themselves.
            val why = (sheet.page as? Page.Failed)?.why
            val retry = if (button == Button.TryAgain && (why is FailedWhy.Message || why == FailedWhy.Other)) dotted(listOf(label, say(words.retryComputer()))) else label
            MainButton(retry, { presses(button) }, look = if (isQuiet) ButtonLook.Plain else ButtonLook.Dark)
        }
    },
) {
    val page = sheet.page
    Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 16.dp), Arrangement.spacedBy(10.dp)) {
        val progress = when (page) {
            is Page.Runs -> page.bar
            is Page.SwitchedOff -> page.progress
            else -> null
        }
        progress?.part()?.let { Meter(it, Tone.Ink) }
        for (sentence in words.text(sheet)) Paragraph(say(sentence))
        words.reason(sheet)?.let { Paragraph(say(it), io.cortexkit.alfonso.ui.Letters.Small) }
        val terms = words.termsApply(sheet.program)
        val address = sheet.program.terms()
        if (page is Page.Asks && terms != null && address != null) TextLink(say(terms), { opens(address) }, isAddress = true)
    }
}

/** How much of it is there. Null when the computer doesn't know how much there will be, and then the words say how much has come. */
private fun Bar.part(): Float? = when (this) {
    Bar.Starting -> 0f
    is Bar.Loading -> total?.takeIf { it > 0 }?.let { (received.toDouble() / it).toFloat() }
    Bar.Checking -> 1f
}

/** The same pages as on the iPhone. */
private fun Program.terms(): String? = when (this) {
    Program.ClaudeCode -> "https://code.claude.com/docs/en/legal-and-compliance"
    Program.Antigravity -> "https://antigravity.google/terms"
    Program.OpenCode, Program.Pi, is Program.Other -> null
}
