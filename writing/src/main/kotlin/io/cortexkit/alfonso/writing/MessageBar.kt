package io.cortexkit.alfonso.writing

import android.net.Uri
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.commands.Card
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.rooms.Answered
import io.cortexkit.alfonso.bridge.voice.Strip
import io.cortexkit.alfonso.exchange.NotThere
import io.cortexkit.alfonso.files.Trouble
import io.cortexkit.alfonso.ui.AboveField
import io.cortexkit.alfonso.ui.Bar
import io.cortexkit.alfonso.ui.BarBox
import io.cortexkit.alfonso.ui.BarContent
import io.cortexkit.alfonso.ui.BarField
import io.cortexkit.alfonso.ui.BarSign
import io.cortexkit.alfonso.ui.BarWords
import io.cortexkit.alfonso.ui.BelowField
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.ByName
import io.cortexkit.alfonso.ui.CommandInBar
import io.cortexkit.alfonso.ui.FaceButton
import io.cortexkit.alfonso.ui.FileTile
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.LittlePictures
import io.cortexkit.alfonso.ui.Levels
import io.cortexkit.alfonso.ui.MicrophoneButton
import io.cortexkit.alfonso.ui.NamesIn
import io.cortexkit.alfonso.ui.OnBarField
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.PhotoTile
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.QuietButton
import io.cortexkit.alfonso.ui.RunButton
import io.cortexkit.alfonso.ui.SendButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.SpeakingStrip
import io.cortexkit.alfonso.ui.StopButton
import io.cortexkit.alfonso.ui.SwitchAboveField
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Touches
import io.cortexkit.alfonso.ui.Tray
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.TroubleLines
import io.cortexkit.alfonso.ui.things.TroubleLook
import io.cortexkit.alfonso.ui.things.troubleStep
import io.cortexkit.alfonso.voice.Why
import io.cortexkit.alfonso.words.CommandWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.RoomWords
import io.cortexkit.alfonso.words.TapWords
import io.cortexkit.alfonso.words.VoiceWords
import io.cortexkit.alfonso.words.WritingWords
import io.cortexkit.alfonso.words.fonsoName
import io.cortexkit.alfonso.words.size

/**
 * The bar at the foot of a chat or a room.
 *
 * @param text the words. While somebody types, nothing but the field itself is composed.
 * @param levels how loud the person is while they speak.
 * @param touches hears the finger on the button that is held to speak.
 * @param field hears of the cursor and of a real keyboard.
 * @param onPictures gets pictures that are pasted. Null where none can be sent.
 */
@Composable
fun MessageBar(
    page: BarPage, text: TextFieldState, levels: Levels, touches: Touches, names: NamesIn, field: OnBarField, previews: LittlePictures, does: (OnBar) -> Unit,
    onPictures: ((List<Uri>) -> Unit)? = null,
    troubleActions: TroubleActions? = null,
) {
    val to = page.to
    val face: (@Composable () -> Unit)? = if (to !is To.AFonso) null else ({
        // While somebody speaks, the button has to stay the one that their finger is on.
        val canSpeak = page.hasButton || page.held != null
        FaceButton(
            to.face, say(fonsoName(to.name)), { does(OnBar.TapsFace) }, if (canSpeak) touches else null,
            if (canSpeak) ByName(say(VoiceWords.buttonLabel())) { does(OnBar.Speaks) } else null, page.thinks, page.shakes,
        )
    })
    val lines: (@Composable androidx.compose.foundation.layout.ColumnScope.() -> Unit)? = if (page.above.isEmpty()) null else ({
        // The switch stays the same one while it's turned.
        for (one in page.above) key(if (one is Above.Urgent) Above.Urgent::class else one) { Line(one, to, does) }
    })
    val instead = page.instead()
    // While a voice message or a command stands in the place of the words, nobody could make them shorter.
    val tooLong = page.tooManyBytes?.takeIf { instead == null }?.let { say(WritingWords.tooLongBy(it)) }
    Bar(page.isWriting, face, lines, if (tooLong == null) null else ({ BelowField(tooLong) })) {
        BarBox {
            val hasTray = page.files.isNotEmpty() || page.coming.isNotEmpty()
            if (hasTray) Files(page, previews, does)
            Row(verticalAlignment = Alignment.Bottom) {
                Box(Modifier.weight(1f)) {
                    BarField(
                        text, say(if (to is To.ARoom) WritingWords.toRoom(to.title) else WritingWords.toFonso((to as To.AFonso).name)), field, names,
                        WritingWords::quote, say(R.string.writing_remove_quote), onPictures, page.asks, isOff = instead == Instead.Closed || instead == Instead.Command, isHidden = instead != null,
                    )
                    when (instead) {
                        null -> Unit
                        Instead.Closed -> BarWords(say(R.string.room_cant_post))
                        Instead.MicrophoneOff -> MicrophoneOff(does)
                        Instead.Voice -> Spoken(SpokenPage(page.strip, page.offers, page.trouble, page.held, to.computer), levels, does, troubleActions)
                        Instead.Command -> InField(page.card!!, to, does)
                    }
                }
                AtEnd(page, text, instead, tooLong, touches, does)
            }
        }
    }
}

/** What stands in the place of the field. */
private enum class Instead { Closed, Voice, MicrophoneOff, Command }

private fun BarPage.instead() = when {
    to is To.ARoom && !to.canPost -> Instead.Closed
    strip != null -> Instead.Voice
    isMicrophoneOff -> Instead.MicrophoneOff
    card != null -> Instead.Command
    else -> null
}

internal val To.computer get() = when (this) {
    is To.AFonso -> computer
    is To.ARoom -> computer
}
private val To.fonso get() = (this as? To.AFonso)?.name

/**
 * The button at the end of the field. It has one place, and the first that fits: send, stop, speak where there's no other button for it.
 *
 * @param tooLong why the words can't be sent, as it stands below the field.
 */
@Composable
private fun AtEnd(page: BarPage, text: TextFieldState, instead: Instead?, tooLong: Words?, touches: Touches, does: (OnBar) -> Unit) {
    // A finger may be on the small microphone. Without the button Android would take the touch away, and the recording would end.
    val isHeldHere = page.to is To.ARoom && page.held?.hasButtons == false
    if (instead != null && !isHeldHere) return
    // Another value only with the first letter and with the last one, so this isn't composed for those between.
    val hasWords by remember(text) { derivedStateOf { text.text.isNotBlank() } }
    when {
        page.choosesCommand -> Unit
        hasWords || page.files.isNotEmpty() || page.coming.isNotEmpty() ->
            SendButton(say(R.string.writing_send), { does(OnBar.Send) }, if (page.coming.isNotEmpty()) Press.UnderWay else if (tooLong != null) Press.Not(tooLong, isSaidElsewhere = true) else Press.Yes)
        page.canBeStopped || page.isStopping -> StopButton(say(R.string.stop), { does(OnBar.Stop) }, if (page.isStopping) Press.UnderWay else Press.Yes)
        page.to is To.ARoom && (page.hasButton || isHeldHere) -> MicrophoneButton(say(VoiceWords.buttonLabel()), { does(OnBar.Speaks) }, touches, page.shakes)
    }
}

@Composable
private fun Files(page: BarPage, previews: LittlePictures, does: (OnBar) -> Unit) = Tray(page.files.size + page.coming.size) {
    for (file in page.files) key(file.id.text) { There(file, previews, { does(OnBar.Opens(file)) }) { does(OnBar.TakesOut(file)) } }
    for (number in page.coming) key(number) {
        PhotoTile(null, say(WritingWords.preparing()), say(WritingWords.remove(null)), { does(OnBar.CallsOff(number)) })
    }
}

@Composable
private fun There(file: File, previews: LittlePictures, onOpen: () -> Unit, onRemove: () -> Unit) {
    val remove = say(WritingWords.remove(file.name))
    if (file.mime.startsWith("image/")) {
        val picture = remember(previews, file.storedAs) { previews.picture(file.storedAs) }
        PhotoTile(picture, say(WritingWords.photo(file.name)), remove, onRemove, open = say(R.string.written_open), onOpen = onOpen)
    } else FileTile(exact(file.name), say(size(file.size)), isComing = false, remove, onRemove)
}

/** One line above the field. */
@Composable
private fun Line(one: Above, to: To, does: (OnBar) -> Unit) {
    val close = say(R.string.command_dismiss)
    val read = { does(OnBar.HasRead(one)) }
    when (one) {
        is Above.Urgent -> return SwitchAboveField(Sign.Bell, say(R.string.room_urgent), say(WritingWords.urgent(one.isOn, one.addresses)), one.isOn) { does(OnBar.TurnsUrgent(it)) }
        is Above.Answers -> {
            val post = one.post as? Answered.Here ?: return AboveField(say(RoomWords.answered(one.post) ?: return), say(R.string.cancel), read, sign = Sign.Reply)
            return AboveField(own(post.beginning), say(R.string.cancel), read, say(RoomWords.author(post.author)), say(WritingWords.replyTo(post.author.name)), Sign.Reply)
        }
        Above.TooLong -> return AboveField(say(WritingWords.tooLong(to is To.ARoom)), tone = Tone.Brick)
        is Above.Files, is Above.Said, is Above.NotAFile, is Above.NotSpoken -> Unit
    }
    val words = one.sentence(to.computer, to.fonso) ?: return
    val isQuiet = one is Above.Said && one.remark == Remark.OnlyFirstPicture
    AboveField(say(words), close, read, tone = if (isQuiet) Tone.Soft else Tone.Brick)
}

internal fun Above.sentence(computer: ComputerName?, fonso: String?): Sentence? = when (this) {
    is Above.Answers, is Above.Urgent, Above.TooLong -> null
    is Above.Files -> TapWords.end(why, computer, fonso)
    is Above.Said -> when (val remark = remark) {
        Remark.OnlyFirstPicture -> Sentence(R.string.writing_only_first, null, emptyList())
        Remark.CameraOff -> Sentence(R.string.writing_camera_off, null, emptyList())
        Remark.NoApp -> Sentence(R.string.writing_no_app, null, emptyList())
        Remark.CameraFileNotMade -> Sentence(R.string.copy_not_made, null, emptyList())
        is Remark.Ended -> TapWords.end(remark.end, computer, fonso)
    }
    is Above.NotAFile -> when (val why = why) {
        is NotThere.Core -> TapWords.end(End.Refused(why.why), computer, fonso)
        NotThere.TooSlow -> Sentence(R.string.writing_file_unreadable, null, emptyList())
        is NotThere.Phone -> when (why.why) {
            Trouble.SaysPlace -> Sentence(R.string.writing_says_place, null, emptyList())
            Trouble.NoMemory -> Sentence(R.string.writing_photo_unreadable, null, emptyList())
            Trouble.NoSpace -> TapWords.end(End.Refused(Refused.StorageFull), computer, fonso)
            Trouble.Gone, Trouble.NotAllowed, Trouble.TooLarge, is Trouble.Other -> Sentence(R.string.writing_file_unreadable, null, emptyList())
        }
    }
    is Above.NotSpoken -> when (val why = why) {
        is NotSpoken.Core -> TapWords.end(why.end, computer, fonso)
        is NotSpoken.Phone -> when (why.why) {
            Why.Call -> VoiceWords.holdInCall()
            Why.MicrophoneTaken, Why.SoundTaken -> VoiceWords.holdMicBusy()
            Why.StorageFull -> VoiceWords.holdNoSpace()
            else -> Sentence(R.string.voice_not_begun, null, emptyList())
        }
    }
}

/** The person has said no to the microphone for good, and only Android's settings help. */
@Composable
internal fun MicrophoneOff(does: (OnBar.OnStrip) -> Unit) = BarWords(say(VoiceWords.micOff())) {
    QuietButton(say(VoiceWords.okLabel())) { does(OnBar.LeavesMicrophoneOff) }
    SmallButton(say(VoiceWords.settingsLabel()), { does(OnBar.OpensSettings) }, look = ButtonLook.Dark)
}

/** What stands in the field while something was said for it that isn't text yet. */
@Composable
internal fun Spoken(page: SpokenPage, levels: Levels, does: (OnBar.OnStrip) -> Unit, troubleActions: TroubleActions?) {
    val strip = page.strip ?: return
    val computer = page.computer
    val said = if (strip is Strip.Failed) null else timed(isSteady = true) { now -> VoiceWords.stripSpoken(strip, now, computer) }
    when (strip) {
        is Strip.Recording -> {
            val time = timed(isSteady = true) { now -> VoiceWords.time(strip, now) } ?: return
            if (page.held?.letGoCancels == true) return BarWords(say(VoiceWords.releaseToCancel()), sign = BarSign.Throws) { Paragraph(time, Letters.Meta, Tone.Soft) }
            // Without a finger on the button only these can end it.
            val buttons: (@Composable () -> Unit)? = if (page.held?.hasButtons == false) null else ({
                QuietButton(say(R.string.voice_cancel)) { does(OnBar.CancelsSpeaking(strip.id)) }
                SmallButton(say(R.string.stop), { does(OnBar.StopsSpeaking(strip.id)) }, look = ButtonLook.Dark)
            })
            SpeakingStrip(levels, time, said ?: return, buttons)
        }
        is Strip.Working -> BarWords(say(VoiceWords.stripText(strip, computer) ?: return), said ?: return, BarSign.Works) {
            VoiceWords.primaryButton(strip, page.offers)?.let { QuietButton(say(it)) { does(OnBar.DiscardsRecording(strip.recording)) } }
        }
        is Strip.Stopped -> Waits(strip, strip.id, page, said, does, null)
        is Strip.Failed -> Waits(strip, strip.id, page, said, does, troubleActions)
    }
}

/** The person decides what becomes of a recording. */
@Composable
private fun Waits(strip: Strip, recording: io.cortexkit.alfonso.bridge.voice.RecordingId, page: SpokenPage, said: Words?, does: (OnBar.OnStrip) -> Unit, troubleActions: TroubleActions?) {
    val failure = (strip as? Strip.Failed)?.let { VoiceWords.failure(it.failure, page.computer, page.trouble) }
    val trouble = (failure as? VoiceWords.FailureText.Cause)?.trouble
    val buttons: @Composable () -> Unit = {
        VoiceWords.secondaryButton(strip)?.let { QuietButton(say(it)) { does(OnBar.DiscardsRecording(recording)) } }
        val card = page.offers?.card
        val approval = VoiceWords.openCard(strip, page.offers)
        if (card != null && approval != null) SmallButton(say(approval), { does(OnBar.OpensApproval(card)) })
        else troubleStep(trouble, troubleActions)?.let { (label, open) -> SmallButton(label, open) }
        VoiceWords.primaryButton(strip, page.offers)?.let { SmallButton(say(it), { does(OnBar.UsesRecording(recording)) }, look = ButtonLook.Dark) }
    }
    when (failure) {
        is VoiceWords.FailureText.Cause -> BarContent(buttons) { TroubleLines(failure.trouble, troubleActions, look = TroubleLook.Voice) }
        is VoiceWords.FailureText.Fallback -> BarWords(say(failure.says), say(failure.spoken), end = buttons)
        null -> {
            val words = say(VoiceWords.stripText(strip, page.computer) ?: return)
            BarWords(words, said ?: words, end = buttons)
        }
    }
}

@Composable
private fun InField(card: Card, to: To, does: (OnBar) -> Unit) {
    val words = remember(to) { CommandWords(to.fonso, to.computer) }
    val run = card.run
    val seen = card.preview.shown?.id
    CommandInBar(
        own(card.title), if (card.canBeDropped) say(R.string.command_remove) else null, { does(OnBar.DropsCommand) },
        if (run == null) null else ({
            RunButton(say(words.runShort(card)), run.press.isHeld, { wasHeld -> if (seen != null) does(OnBar.Runs(seen, wasHeld)) }, isOn = run.isOn && seen != null, said = say(words.run(card)))
        }),
    )
}
