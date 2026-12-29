package io.cortexkit.alfonso.writing

import android.os.SystemClock
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalFocusManager
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.NameInRoom
import io.cortexkit.alfonso.bridge.OnCommands
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.chat.Stops
import io.cortexkit.alfonso.bridge.commands.Opens
import io.cortexkit.alfonso.bridge.panel.OnPanel
import io.cortexkit.alfonso.bridge.rooms.Answers
import io.cortexkit.alfonso.bridge.voice.Strip
import io.cortexkit.alfonso.drawing.DrawingScreen
import io.cortexkit.alfonso.drawing.PhotoScreen
import io.cortexkit.alfonso.exchange.Added
import io.cortexkit.alfonso.exchange.Exchange
import io.cortexkit.alfonso.ui.Covered
import io.cortexkit.alfonso.ui.ListKey
import io.cortexkit.alfonso.ui.OnBarField
import io.cortexkit.alfonso.ui.WholePageOver
import io.cortexkit.alfonso.ui.WithBar
import io.cortexkit.alfonso.voice.HoldState
import io.cortexkit.alfonso.voice.MicrophonePermission

/** Where something in the bar leads. The bar knows no other page. */
sealed interface ToWriting {
    /** To the approval with this id, which lifts a spending limit. */
    data class Approval(val id: String) : ToWriting

    /** To what a command has made. */
    data class Made(val what: Opens) : ToWriting
}

/**
 * What the page above knows of the chat or the room.
 *
 * @property field whose words these are.
 * @property computer where the Fonso or the room is now.
 * @property chat the number of the open chat, for the commands with "/". Null in a room.
 * @property stops the reply that a "Stop" would end, by the chat.
 * @property thinks a message was sent and nothing of an answer has come, by the chat.
 * @property room what the page of a room says for its field.
 * @property creature the panel of a Fonso.
 */
@Immutable
data class Written(
    val field: Field, val computer: ComputerKey?, val to: To, val chat: Long? = null, val stops: Stops? = null, val thinks: Boolean = false, val room: InRoom? = null,
    val creature: CreaturePage = CreaturePage(isOpen = false),
)

/**
 * What a room knows about the words for it.
 *
 * @property answers the post that they answer, and what is known of it. [Writing.answer] chooses it.
 */
@Immutable
data class InRoom(val names: List<NameInRoom>, val offersAll: Boolean, val answers: Answers?)

/**
 * A chat or a room with the bar at its foot, and everything that opens from it.
 *
 * @param onCreature what the person does with the panel of the Fonso. It's open when [CreaturePage.isOpen] says so.
 * @param note a notice that belongs above the field and counts as part of the room the bar takes.
 * @param page the list. It keeps its last line above what [Covered] says.
 */
@Composable
fun WithMessageBar(
    core: Core, writings: Writings, exchange: Exchange, written: Written, goes: (ToWriting) -> Unit, onCreature: (OnCreature) -> Unit = {},
    note: (@Composable () -> Unit)? = null, onCursor: (Boolean) -> Unit = {},
    troubleActions: io.cortexkit.alfonso.ui.things.TroubleActions? = null, page: @Composable (Covered) -> Unit,
) {
    val place = remember(writings, written.field) { writings.of(written.field) }
    val writing = place.writing
    val speaking = place.speaking
    val activity = LocalActivity.current
    val context = LocalContext.current
    val room = written.room
    SideEffect { writing.computer = written.computer }
    Lives(writing)

    val fields by core.pages.fields.collectAsStateWithLifecycle()
    val facts = fields?.facts?.fields?.find { (it.field as? WritingField.Message)?.field == written.field }
    val home by core.pages.home.collectAsStateWithLifecycle()
    val commandsPage by core.pages.commands.collectAsStateWithLifecycle()
    val commands = commandsPage?.takeIf { it.number == written.chat }?.facts
    val added by exchange.intoFields.files.collectAsStateWithLifecycle()
    val its = added.filter { it.field == FileField.Draft(written.field) }
    LaunchedEffect(writing, written.chat) { writing.chatIs(written.chat) }
    val number = written.chat
    if (commands != null && number != null) LaunchedEffect(writing, commands.emptied) { writing.emptied(number, commands.emptied) }

    val focus = LocalFocusManager.current
    val isOpen = written.creature.isOpen
    // The panel stands where the keyboard was.
    val opensPanel = {
        focus.clearFocus()
        onCreature(OnCreature.Opens)
    }
    var isWriting by remember { mutableStateOf(false) }
    // The id of the photo that is open large, and that of the one that is drawn on. Both stay when Android makes the page anew.
    var looksAt by rememberSaveable(written.field) { mutableStateOf<String?>(null) }
    var drawsOn by rememberSaveable(written.field) { mutableStateOf<String?>(null) }
    val takesFiles = written.field is Field.Fonso
    SpeaksHere(speaking, opensPanel)

    val card = commands?.page?.card

    // ---- What stands above the bar ----
    val rows = home?.rows
    val people by rememberUpdatedState(remember(rows, room?.names, room?.offersAll) { room?.run { names.mentioned(offersAll) } ?: rows.orEmpty().mentioned() })
    val names = remember { NamesOf { people } }
    val typing by remember(writing) {
        derivedStateOf {
            val selection = writing.text.selection
            // While the keyboard still puts signs together, its letters aren't words yet, but those of most languages stand there as they are.
            if (!selection.collapsed) null else typingAt(writing.text.text, selection.end)
        }
    }
    val fits = typing?.takeIf { isWriting }?.let { fitting(people, it.letters) }.orEmpty().filterNot { typing?.letters == it.name }
    var at by remember(typing?.from, commands?.page?.list) { mutableStateOf<Int?>(null) }
    var closed by remember(writing, typing?.from) { mutableStateOf<Int?>(null) }
    val takes = writing.takes
    val photos = writing.files.count { it.mime.startsWith("image/") } + its.count { it.state == Added.State.Coming }
    val photosLeft = ((takes?.photos ?: PHOTOS) - photos).toInt()
    val filesLeft = ((takes?.files ?: FILES) - writing.files.count { !it.mime.startsWith("image/") }).toInt()
    val list = commands?.page?.list.orEmpty()
    val end = commands?.page?.end
    val over: OverPage? = when {
        card != null -> OverPage.ACard(card)
        list.isNotEmpty() -> OverPage.Commands(list, at)
        fits.isNotEmpty() && closed != typing?.from -> OverPage.Names(fits, at)
        end != null -> OverPage.AnEnd(end)
        else -> null
    }
    val opens = rememberWays(writing, exchange, photosLeft)

    fun mentions(name: Mentioned) {
        val now = typing ?: return
        writing.mentions(now, name.name)
    }
    fun does(what: OnCommands) {
        if (number != null) writing.does(number, what)
    }
    val shown by rememberUpdatedState(over)
    val hasCursor by rememberUpdatedState(onCursor)
    val reportsWriting by rememberUpdatedState<(Boolean) -> Unit> { isWriting = it }
    // The words have just gone out, but the core still says how many bytes too long they are.
    val tooManyBytes = facts?.tooManyBytes?.takeIf { !writing.isSending }
    val canSend by rememberUpdatedState(facts?.strip == null && tooManyBytes == null && speaking.state !is HoldState.Recording && its.none { it.state == Added.State.Coming })
    val onField = remember(writing) {
        object : OnBarField {
            override fun focuses(hasFocus: Boolean) = hasCursor(hasFocus)

            override fun writes(isWriting: Boolean) {
                reportsWriting(isWriting)
                writing.writes(isWriting)
            }

            override fun returns(): Boolean {
                if (!writing.hasSomething) return false
                // While a voice message stands in the place of the words, a file isn't ready or the words are too many, the button can't send either.
                if (canSend) writing.send()
                return true
            }

            override fun list(key: ListKey): Boolean {
                val now = shown
                val count = when (now) {
                    is OverPage.Names -> now.names.size
                    is OverPage.Commands -> now.commands.size
                    else -> return false
                }
                when (key) {
                    // The list stands above the field, so the first way up leads to its last line.
                    ListKey.Up -> at = ((at ?: count) - 1 + count) % count
                    ListKey.Down -> at = ((at ?: -1) + 1) % count
                    ListKey.Close -> if (now is OverPage.Names) closed = typing?.from else return false
                    ListKey.Choose -> {
                        // The first one fits best. A command that is chosen hasn't run yet: its card comes.
                        val chosen = at ?: 0
                        if (now is OverPage.Names) mentions(now.names[chosen]) else if (now is OverPage.Commands) does(OnCommands.Pick(now.commands[chosen].key))
                    }
                }
                return true
            }
        }
    }
    val closesPanel = { onCreature(OnCreature.Closes) }
    if (isOpen) BackHandler { if (written.creature.isList) onCreature(OnCreature.WithModel(OnPanel.ClosesList)) else closesPanel() }

    val hold = speaking.state as? HoldState.Recording
    val since = remember(speaking.recording, hold != null) { SystemClock.elapsedRealtime() }
    val bar = BarPage(
        to = written.to,
        files = writing.files,
        coming = its.filter { it.state == Added.State.Coming }.map { it.number },
        above = listOfNotNull(
            facts?.inRoom?.takeIf { it.mayBeUrgent }?.let { Above.Urgent(writing.isUrgent, it.addresses) },
            // When the person takes the answered post away or sends, the core's page still has it for a moment.
            room?.answers?.takeIf { it.seq == writing.answers }?.let { Above.Answers(it.post) },
            Above.TooLong.takeIf { (facts?.left ?: 0) < 0 && !writing.isSending || writing.remark == Writing.TOO_LONG },
            writing.trouble?.let(Above::Files),
            // While the line below the field says by how much the words are too many, the refusal of the same words needn't say it again.
            writing.remark?.takeIf { it != Writing.TOO_LONG && !(it.isTooLong && tooManyBytes != null) }?.let(Above::Said), speaking.notSpoken?.let(Above::NotSpoken),
        ) +
            its.mapNotNull { one -> (one.state as? Added.State.Not)?.let { Above.NotAFile(one.number, it.why) } },
        // The core says it a moment after the finger, and the person mustn't wait for that.
        strip = facts?.strip ?: hold?.let { speaking.recording }?.let { Strip.Recording(it, since) },
        offers = facts?.offers,
        trouble = facts?.trouble,
        held = when {
            hold != null -> Held(hold.letGoCancels, hold.hasButtons)
            // It has just been let go, and the core is about to say what comes of it.
            (facts?.strip as? Strip.Recording)?.id.let { it != null && it == speaking.recording } -> Held(letGoCancels = false, hasButtons = false)
            else -> null
        },
        isMicrophoneOff = speaking.isMicrophoneOff,
        hasButton = facts?.hasButton == true,
        shakes = speaking.shakes,
        canBeStopped = written.stops != null,
        isStopping = written.stops != null && writing.stopping == written.stops.run,
        card = card,
        thinks = written.thinks,
        isWriting = isWriting,
        choosesCommand = over is OverPage.Commands,
        asks = writing.asks,
        tooManyBytes = tooManyBytes,
    )
    val message: @Composable () -> Unit = {
            MessageBar(
                bar, writing.text, speaking.levels, speaking, names, onField, writings.previews,
                does = { what ->
                    when (what) {
                        OnBar.Send -> writing.send()
                        OnBar.Stop -> written.stops?.let(writing::stop)
                        OnBar.TapsFace -> opensPanel()
                        is OnBar.TakesOut -> writing.takesOut(what.file)
                        is OnBar.Opens -> {
                            drawsOn = null
                            looksAt = what.photo.id.text
                        }
                        is OnBar.CallsOff -> exchange.intoFields.takeOut(what.number)
                        is OnBar.TurnsUrgent -> writing.turnsUrgent(what.isOn)
                        is OnBar.HasRead -> when (val line = what.what) {
                            is Above.Answers -> writing.answer(null)
                            is Above.Urgent, Above.TooLong -> Unit
                            is Above.Files -> writing.hasReadTrouble()
                            is Above.Said -> writing.hasRead()
                            is Above.NotAFile -> exchange.intoFields.forget(line.number)
                            is Above.NotSpoken -> speaking.hasRead()
                        }
                        OnBar.Speaks -> speaking.starts()
                        is OnBar.StopsSpeaking -> speaking.stops(what.recording)
                        is OnBar.CancelsSpeaking -> speaking.cancels(what.recording)
                        is OnBar.UsesRecording -> speaking.uses(what.recording)
                        is OnBar.DiscardsRecording -> speaking.discards(what.recording)
                        is OnBar.OpensApproval -> goes(ToWriting.Approval(what.card))
                        OnBar.OpensSettings -> {
                            speaking.microphoneIs(isOff = false)
                            context.startActivity(MicrophonePermission.settings(context))
                        }
                        OnBar.LeavesMicrophoneOff -> speaking.microphoneIs(isOff = false)
                        OnBar.DropsCommand -> does(OnCommands.Drop)
                        is OnBar.Runs -> does(OnCommands.Press(what.seen, what.wasHeld))
                    }
                },
                onPictures = if (takesFiles) ({ exchange.intoFields.add(FileField.Draft(written.field), written.computer, it) }) else null,
                troubleActions = troubleActions,
            )
    }
    WithBar(
        bar = if (note == null) message else ({ Column { note(); message() } }),
        over = if (isOpen && written.to is To.AFonso) ({
            CreaturePanel(
                written.creature,
                listOfNotNull(Way.Photo.takeIf { photosLeft > 0 }, Way.Camera.takeIf { photosLeft > 0 && hasCamera(activity) }, Way.File.takeIf { filesLeft > 0 }, Way.Draw.takeIf { photosLeft > 0 }),
                (takes?.photos ?: PHOTOS) + (takes?.files ?: FILES), written.to,
                adds = { way ->
                    closesPanel()
                    if (way == Way.Draw) drawsOn = EMPTY_SHEET else opens(way)
                },
                does = onCreature,
            )
        }) else over?.let {
            {
                OverMessageBar(it, written.to) { what ->
                    when (what) {
                        is OnOver.Mentions -> mentions(what.name)
                        is OnOver.Picks -> does(OnCommands.Pick(what.command))
                        is OnOver.Sets -> does(OnCommands.Set(what.key, what.given))
                        OnOver.Dismisses -> does(OnCommands.Dismiss)
                        is OnOver.OpensIt -> goes(ToWriting.Made(what.what))
                    }
                }
            }
        },
        onBeside = if (isOpen) closesPanel else null,
        isOverBar = isOpen,
        page = page,
    )
    val closes = {
        looksAt = null
        drawsOn = null
    }
    val large = writing.files.find { it.id.text == (drawsOn ?: looksAt) }
    val folder = core.outgoingFolder
    if (drawsOn != null && (large != null || drawsOn == EMPTY_SHEET)) WholePageOver {
        DrawingScreen(large?.let { java.io.File(folder, it.storedAs) }, folder, { drawsOn = null }) { drawn ->
            exchange.intoFields.addDrawn(FileField.Draft(written.field), written.computer, drawn.file.name, large)
            closes()
        }
    } else if (large != null) WholePageOver {
        PhotoScreen(
            java.io.File(folder, large.storedAs), isReady = true, closes,
            onRemove = {
                writing.takesOut(large)
                closes()
            },
            onDraw = { drawsOn = large.id.text },
        )
    }
}

/** In the place of a photo's id. */
private const val EMPTY_SHEET = ""

/** What a chat takes that has said nothing yet: the default of `Limits` in `rust/phone-files`. */
private const val PHOTOS = 4L
private const val FILES = 4L

/** The field comes and goes with this, and each new text is told. */
@Composable
private fun Lives(writing: Writing) {
    val life = LocalLifecycleOwner.current.lifecycle
    DisposableEffect(writing, life) {
        writing.opens()
        val watches = LifecycleEventObserver { _, event ->
            // Android can end the app from here on without another word.
            if (event == Lifecycle.Event.ON_PAUSE || event == Lifecycle.Event.ON_STOP) writing.leaves()
        }
        life.addObserver(watches)
        onDispose {
            life.removeObserver(watches)
            writing.leaves()
        }
    }
    LaunchedEffect(writing) { snapshotFlow { writing.text.text }.collect { writing.typed() } }
}
