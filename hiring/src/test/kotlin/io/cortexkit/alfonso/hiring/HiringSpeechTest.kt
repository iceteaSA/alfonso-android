@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.hiring

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTextReplacement
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.hiring.Field
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.Words
import io.cortexkit.alfonso.ui.BarSign
import io.cortexkit.alfonso.ui.BarWords
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Levels
import io.cortexkit.alfonso.ui.QuietButton
import io.cortexkit.alfonso.ui.RoundMicrophone
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.SpeakingStrip
import io.cortexkit.alfonso.ui.SpeaksInto
import io.cortexkit.alfonso.ui.SpokenField
import io.cortexkit.alfonso.ui.SpokenFields
import io.cortexkit.alfonso.ui.Touches
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.VoiceWords
import org.junit.Test

class HiringSpeechTest : ScreenTest() {
    @Test
    fun picturesOfDictation() {
        val pictured = form.copy(form = form.form.copy(purpose = form.form.purpose.copy(text = Words("Keep the harbour signs up to date."))))
        looks("134-purpose-microphone", Display.all) { ShowsSpeech(pictured, Speech.Ready) }
        looks("134-purpose-recording", Display.all) { ShowsSpeech(pictured.checking(), Speech.Recording) }
        looks("134-purpose-working", Display.all) { ShowsSpeech(pictured.checking(), Speech.Working) }
        looks("134-purpose-no-computer", Display.all) { ShowsSpeech(form.withoutPlace, null) }
    }

    @Test
    fun microphoneIsOnlyInThePurpose() {
        screen({ ShowsSpeech(form, Speech.Ready) }) {
            onNodeWithContentDescription("Dictate text in this field").assertExists()
        }
    }

    @Test
    fun noMicrophoneWithoutAComputer() {
        screen({ ShowsSpeech(form.withoutPlace, null) }) {
            onNodeWithContentDescription("Dictate text in this field").assertDoesNotExist()
        }
    }

    @Test
    fun theCheckingButtonIsDisabledWhileWordsAreOnTheirWay() {
        screen({ ShowsSpeech(form.checking(), Speech.Working) }) {
            onNodeWithText("Checking…").assertExists()
            onNodeWithText("Hire Harbour-letters").assertIsNotEnabled()
        }
    }

    @Test
    fun onlyTheSnapshotCanBringBackThePurpose() {
        val saved = form.form.purpose.text.text
        restoringScreen({ ShowsSpeech(form, Speech.Ready) }, Display.Light) { restore ->
            onNodeWithText(saved).performTextReplacement("A newer draft not in the snapshot")
            onNodeWithText("A newer draft not in the snapshot").assertExists()
            restore()
            onNodeWithText(saved).assertExists()
            onNodeWithText("A newer draft not in the snapshot").assertDoesNotExist()
        }
    }
}

private fun HiringAt.Form.checking() = copy(form = form.copy(can = Allowed.No(NotYet.Checking)))

@Composable
private fun ShowsSpeech(page: HiringAt.Form, speech: Speech?) = HiringForm(page, 19, emptyList(), emptyList(), {}, {}, speaks = speech)

private enum class Speech : SpokenFields<Field>, SpeaksInto {
    Ready, Recording, Working;

    @Composable
    override fun into(field: Field) = takeIf { field == Field.Purpose }
    override fun waits(field: Field) = field == Field.Purpose && stands
    override val stands get() = this != Ready
    override val hasButton get() = this == Ready
    override fun takesLetters(number: Long) = !stands

    @Composable
    override fun Button(field: SpokenField, isFree: Boolean) {
        if (hasButton && isFree) RoundMicrophone(say(VoiceWords.dictateLabel()), {}, IdleTouches)
    }

    @Composable
    override fun Instead() {
        when (this) {
            Ready -> Unit
            Recording -> {
                val levels = remember { Levels().apply { repeat(40) { add((it % 7 + 1) / 8f) } } }
                SpeakingStrip(levels, own("0:07"), own("0:07")) {
                    QuietButton(say(R.string.voice_cancel)) {}
                    SmallButton(say(R.string.stop), {}, look = ButtonLook.Dark)
                }
            }
            Working -> BarWords(say(R.string.voice_working), sign = BarSign.Works) { QuietButton(say(R.string.voice_cancel)) {} }
        }
    }

    @Composable
    override fun Below() = Unit
}

private object IdleTouches : Touches {
    override fun down(width: Int, height: Int, at: Long) = Unit
    override fun move(x: Float, y: Float, at: Long) = Unit
    override fun up(x: Float, y: Float, at: Long) = Unit
    override fun takenAway(at: Long) = Unit
}
