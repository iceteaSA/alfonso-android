package io.cortexkit.alfonso.writing

import android.content.Context
import android.os.SystemClock
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FieldFacts
import io.cortexkit.alfonso.bridge.FieldsFacts
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.voice.Strip
import io.cortexkit.alfonso.ui.BelowField
import io.cortexkit.alfonso.ui.RoundMicrophone
import io.cortexkit.alfonso.ui.SpeaksInto
import io.cortexkit.alfonso.ui.SpokenField
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.voice.HoldState
import io.cortexkit.alfonso.voice.MicrophonePermission
import io.cortexkit.alfonso.words.VoiceWords

// Speaking into the fields of a page: an answer, a question back, a note on a document. The page has their words and draws the fields. Here is what
// stands in their place while somebody speaks, and the button.

/**
 * The way to speak into the fields of the page that is open.
 *
 * @param computer the one that makes the text, for the sentences that name it.
 * @param goes to the approval that lifts a spending limit.
 * @param named the name of a field for the core. Null when the page doesn't know it yet.
 */
@Composable
fun <F> rememberSpokenFields(
    core: Core, writings: Writings, computer: ComputerName?, goes: (ToWriting) -> Unit, troubleActions: TroubleActions?, named: (F) -> WritingField?,
): SpokenFields<F> {
    val fields by core.pages.fields.collectAsStateWithLifecycle()
    return spokenFields(writings, fields?.facts, computer, goes, troubleActions, named)
}

@Composable
internal fun <F> spokenFields(
    writings: Writings, facts: FieldsFacts?, computer: ComputerName?, goes: (ToWriting) -> Unit, troubleActions: TroubleActions?, named: (F) -> WritingField?,
): SpokenFields<F> {
    val goesOn by rememberUpdatedState(goes)
    return remember(writings, facts, computer, troubleActions, named) { OfPage(writings, facts, computer, { goesOn(it) }, troubleActions, named) }
}

@Stable
private class OfPage<F>(
    private val writings: Writings, private val facts: FieldsFacts?, private val computer: ComputerName?, private val goes: (ToWriting) -> Unit, private val troubleActions: TroubleActions?,
    private val named: (F) -> WritingField?,
) : SpokenFields<F> {
    private fun factsOf(field: WritingField) = facts?.fields?.find { it.field == field }

    override fun waits(field: F): Boolean = named(field)?.let { factsOf(it)?.strip != null || writings.isRecording(it) } == true

    @Composable
    override fun into(field: F): SpeaksInto? {
        val name = named(field) ?: return null
        val speaking = remember(writings, name) { writings.shows(name) }.speaking
        val its = factsOf(name)
        return IntoField(speaking, its, spokenPage(speaking, its, computer), LocalContext.current, goes, troubleActions)
    }
}

@Stable
private class IntoField(
    private val speaking: Speaking, private val facts: FieldFacts?, private val page: SpokenPage, private val context: Context, private val goes: (ToWriting) -> Unit,
    private val troubleActions: TroubleActions?,
) : SpeaksInto {
    override val stands get() = page.strip != null || speaking.isMicrophoneOff

    // Keep the microphone under the person's finger until release, even if the core hides the button.
    override val hasButton get() = facts?.hasButton == true || page.held != null

    override fun takesLetters(number: Long) = !stands && speaking.state !is HoldState.Recording && (facts?.edition ?: 0) <= number

    private val does: (OnBar.OnStrip) -> Unit = { speaking.does(it, context, goes, facts?.recordingOn) }

    @Composable
    override fun Instead() {
        if (page.strip != null) Spoken(page, speaking.levels, does, troubleActions) else if (speaking.isMicrophoneOff) MicrophoneOff(does)
    }

    @Composable
    override fun Button(field: SpokenField, isFree: Boolean) {
        SpeaksHere(speaking, onTap = {}) {
            field.tellsNow()
            // The core has another text already, and a place in this one says nothing about that. Then the words go to its end.
            field.cursor.takeIf { (facts?.edition ?: 0) <= field.number }
        }
        if (hasButton && (isFree || page.held != null)) RoundMicrophone(say(VoiceWords.dictateLabel()), speaking::starts, speaking, speaking.shakes)
    }

    @Composable
    override fun Below() {
        val why = speaking.notSpoken ?: return
        Above.NotSpoken(why).sentence(page.computer, fonso = null)?.let { BelowField(say(it)) }
    }
}

/** What the strip of a field shows, by the core and by the button. */
@Composable
internal fun spokenPage(speaking: Speaking, facts: FieldFacts?, computer: ComputerName?): SpokenPage {
    val hold = speaking.state as? HoldState.Recording
    val since = remember(speaking.recording, hold != null) { SystemClock.elapsedRealtime() }
    return SpokenPage(
        // Show recording immediately, before the core reports the new state of the field.
        strip = facts?.strip ?: hold?.let { speaking.recording }?.let { Strip.Recording(it, since) },
        offers = facts?.offers,
        trouble = facts?.trouble,
        held = when {
            hold != null -> Held(hold.letGoCancels, hold.hasButtons)
            // It has just been let go, and the core is about to say what comes of it.
            (facts?.strip as? Strip.Recording)?.id.let { it != null && it == speaking.recording } -> Held(letGoCancels = false, hasButtons = false)
            else -> null
        },
        computer = if (facts?.recordingOn == null) computer else facts.recordingComputer,
    )
}

/** What the person does on the strip in the place of a field. */
internal fun Speaking.does(what: OnBar.OnStrip, context: Context, goes: (ToWriting) -> Unit, recordingOn: ComputerKey?) = when (what) {
    is OnBar.StopsSpeaking -> stops(what.recording)
    is OnBar.CancelsSpeaking -> cancels(what.recording)
    is OnBar.UsesRecording -> uses(what.recording)
    is OnBar.DiscardsRecording -> discards(what.recording)
    is OnBar.OpensApproval -> goes(ToWriting.Approval(what.card, recordingOn))
    OnBar.OpensSettings -> {
        microphoneIs(isOff = false)
        context.startActivity(MicrophonePermission.settings(context))
    }
    OnBar.LeavesMicrophoneOff -> microphoneIs(isOff = false)
}
