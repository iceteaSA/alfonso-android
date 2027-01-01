package io.cortexkit.alfonso

import android.app.Application
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.drawable.Icon
import android.view.View
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallOrder
import io.cortexkit.alfonso.bridge.CallReport
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.call.State
import io.cortexkit.alfonso.bridge.readFace
import io.cortexkit.alfonso.call.Calls
import io.cortexkit.alfonso.call.Order
import io.cortexkit.alfonso.call.Report
import io.cortexkit.alfonso.call.Side
import io.cortexkit.alfonso.call.SoundWay
import io.cortexkit.alfonso.call.SoundWays
import io.cortexkit.alfonso.call.Who
import io.cortexkit.alfonso.words.fonsoName
import io.cortexkit.alfonso.words.textsOf
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.transformLatest
import kotlinx.coroutines.launch

/** From this level on somebody counts as heard: `HEARD` in rust/phone-call/src/limits.rs, which a test compares with this one. */
internal const val HEARD = 0.02f

private const val STILL_SPEAKS = 2_200L

/** The action of the intent with which [MainActivity] opens after a tap on the notification of a call. */
internal const val SHOW_CALL = "io.cortexkit.alfonso.SHOW_CALL"

/** What is used of the module `:call`. A test plays it. */
internal interface CallModule {
    fun give(order: Order)
    fun hangUp(call: io.cortexkit.alfonso.call.CallNumber)
    fun choose(way: SoundWay)
    fun ownPicture(context: Context): View
}

/**
 * Gives the core's orders about calls to the module `:call`, and what Android says about a call to the core. It decides nothing: the types of
 * the one become those of the other, see `CallTable.kt`.
 *
 * There is one for the life of the app, and each core gets the same. The call goes on while no page of the app is on the screen.
 *
 * @param who whom Android shows in its notification, in a car and on a watch.
 * @param command what the person does about a call.
 * @param isWorking says that a call goes on, and that it's over. A call goes on in the back, too, and there the core hears of no network otherwise.
 * @param module makes the module, which says everything to this listener.
 */
class CallsForCore internal constructor(
    private val who: (CallOrder.Prepare) -> Who,
    private val says: (CallReport) -> Unit,
    private val command: (CallNumber, OnCall) -> Unit,
    private val isWorking: (Boolean) -> Unit,
    module: (Calls.Listener) -> CallModule,
) {
    /**
     * What only the page of the call can do: show Android's questions. All of it is for the main thread.
     *
     * An answer goes to [CallsForCore] and not to whoever has asked. So it also counts when Android has made the page anew behind its
     * question, as it does when somebody turns the phone.
     */
    interface Page {
        /**
         * Show Android's question for the microphone, or the way to the settings when Android doesn't show it any more (see
         * `voice.MicrophonePermission`). **Say [microphoneIsAnswered] when that is over, whatever the person has said.** What counts is what
         * Android says then.
         */
        fun askForMicrophone()

        /** The same for the camera, with [cameraIsAnswered]. */
        fun askForCamera()
    }

    /** The page of the call while it's on the screen. It sets this when it starts, and null when it stops. Main thread. */
    var page: Page? = null

    private val waysNow = MutableStateFlow(SoundWays.None)

    /** For the list behind "Speaker". Without a call there are none. The page asks for `BLUETOOTH_CONNECT` when it opens the list. */
    val soundWays: StateFlow<SoundWays> get() = waysNow

    private val voiceWasHeard = MutableSharedFlow<Unit>(extraBufferCapacity = 1, onBufferOverflow = BufferOverflow.DROP_OLDEST)

    /**
     * The voice speaks just now, so the creature on the page moves. `:call` looks once a second how loud it is, and that can be just between two
     * words. So it counts as speaking until two looks in a row have found it quiet.
     */
    @OptIn(ExperimentalCoroutinesApi::class)
    val speaks: Flow<Boolean> = voiceWasHeard.transformLatest {
        emit(true)
        delay(STILL_SPEAKS)
        emit(false)
    }.distinctUntilChanged()

    /** The call that Android was told to get ready for last. Used only with the lock. */
    private var last: CallNumber? = null
    private val lock = Any()

    /** The calls that have begun and aren't hung up yet. The orders come one after the other, and only they change it. */
    private val goOn = HashSet<CallNumber>()

    private var afterMicrophone = {}
    private var afterCamera = {}
    private val calls = module(Reports())

    // ---- For the page of the call, on the main thread ----

    /**
     * "End call". Everything on this phone ends first, and only then the core hears of it, so a core that hangs keeps nobody on a call. It
     * hears it twice, once from Android's side, and that does nothing. Before Android knows of the call, only the core can end it.
     */
    fun hangUp(call: CallNumber) {
        calls.hangUp(call.forCalls())
        command(call, OnCall.HangUp)
    }

    /** The person has chosen where the sound comes out. */
    fun choose(way: SoundWay) = calls.choose(way)

    /** A view with the person's own picture, empty while the camera is off. The page may make a new one whenever it's built anew. */
    fun ownPicture(context: Context): View = calls.ownPicture(context)

    /**
     * The person has tapped the camera, to switch it on. The question for the permission comes first, because the core waits only ten seconds
     * for a camera. The order goes out also after a no: the core then says on the page of the call that the camera isn't allowed.
     */
    fun startCamera(call: CallNumber) {
        afterCamera = { command(call, OnCall.Camera(on = true)) }
        page?.askForCamera()
    }

    /** Android's question for the microphone is answered, or was closed. */
    fun microphoneIsAnswered() {
        val then = afterMicrophone
        afterMicrophone = {}
        then()
    }

    /** Android's question for the camera is answered, or was closed. */
    fun cameraIsAnswered() {
        val then = afterCamera
        afterCamera = {}
        then()
    }

    // ---- For the core ----

    /**
     * Does these orders for as long as the process lives. Each one is done on the thread that gives it, before anything else happens there:
     * what silences or ends a call waits neither for a busy main thread nor for a free one. And when a core has ended, its call is hung up
     * before the next core can begin one.
     */
    internal fun follow(orders: Flow<CallOrder>) {
        CoroutineScope(Dispatchers.Unconfined).launch { orders.collect(::give) }
    }

    /** Says of each call once that its voice is ready. On hold the core gives no order for it, because another call has the sound. */
    internal fun tellsOfVoices(ready: Flow<CallNumber?>) {
        CoroutineScope(Dispatchers.Unconfined).launch {
            ready.distinctUntilChanged().collect { if (it != null) calls.give(Order.VoiceReady(it.forCalls())) }
        }
    }

    private fun give(order: CallOrder) {
        when (order) {
            // The core says it also when it knows of no call, because the one before may have left one.
            CallOrder.HangUpAll -> {
                isLast(null)?.let { calls.give(Order.HangUp(it.forCalls())) }
                goOn.toList().forEach(::isOver)
            }
            is CallOrder.Prepare -> {
                if (goOn.add(order.call)) isWorking(true)
                isLast(order.call)
                calls.give(Order.Prepare(order.call.forCalls(), who(order)))
            }
            is CallOrder.Gate -> calls.give(Order.Gate(order.call?.forCalls(), order.sound, order.picture, order.until))
            is CallOrder.MakeOffer -> calls.give(Order.MakeOffer(order.call.forCalls(), order.kind.forCalls()))
            is CallOrder.Close -> calls.give(Order.Close(order.call.forCalls(), order.close.number))
            is CallOrder.Say -> calls.give(Order.Say(order.call.forCalls(), order.say.number, order.message.bytes.array))
            is CallOrder.Connect -> calls.give(Order.Connect(order.call.forCalls(), order.sdp.forCalls()))
            is CallOrder.Activate -> calls.give(Order.Activate(order.call.forCalls()))
            is CallOrder.StartCamera -> calls.give(Order.StartCamera(order.call.forCalls(), order.camera.number, order.lens.forCalls()))
            is CallOrder.StopCamera -> calls.give(Order.StopCamera(order.call.forCalls()))
            is CallOrder.Farewell -> calls.give(Order.Farewell(order.call.forCalls()))
            // The last order of each call, whatever has ended it, unless it's prepared anew after a notice about another provider. A farewell isn't the last one: the channel for messages stays
            // open after it, because the voice service still reports there what the call has cost.
            is CallOrder.HangUp -> {
                calls.give(Order.HangUp(order.call.forCalls()))
                isOver(order.call)
            }
        }
    }

    private fun isOver(call: CallNumber) {
        if (goOn.remove(call)) isWorking(false)
    }

    /** @return the one before. */
    private fun isLast(call: CallNumber?) = synchronized(lock) { last.also { last = call } }

    private inner class Reports : Calls.Listener {
        /**
         * With the lock, so that nothing is said about a call any more once `HangUpAll` was done. The next core would take it for its own: each
         * one counts its cameras and connections from the beginning.
         */
        override fun onReport(report: Report) {
            synchronized(lock) { if (last != null) says(report.forCore()) }
            if (report is Report.Heard && report.side == Side.Fonso) voiceWasHeard.tryEmit(Unit)
        }

        /** Without a page nobody can be asked. `:call` then finds that the microphone still isn't allowed, and tells the core. */
        override fun askForMicrophone(then: () -> Unit) {
            val page = page ?: return then()
            afterMicrophone = then
            page.askForMicrophone()
        }

        override fun onSoundWays(ways: SoundWays) {
            waysNow.value = ways
        }
    }
}

/** Makes the app's one [Calls]. In `Application.onCreate`. It costs nothing before the first call. */
internal fun callsFor(application: Application, core: Core): CallsForCore {
    val its = CallsForCore(
        who = { whoIsCalled(application, core, it) },
        says = core::says,
        command = { call, what -> core.command(Kind.Call(call, what)) },
        isWorking = core::isWorking,
    ) { listener ->
        val calls = Calls(application, HEARD, listener)
        object : CallModule {
            override fun give(order: Order) = calls.give(order)
            override fun hangUp(call: io.cortexkit.alfonso.call.CallNumber) = calls.hangUp(call)
            override fun choose(way: SoundWay) = calls.choose(way)
            override fun ownPicture(context: Context) = calls.ownPicture(context)
        }
    }
    its.follow(core.callOrders)
    its.tellsOfVoices(core.pages.calls.map { it?.facts?.call?.takeIf { call -> call.state is State.Running }?.call })
    return its
}

/** The name and the picture that the Fonso has in its row. Without a row or a picture Android draws a sign of its own. */
private fun whoIsCalled(context: Context, core: Core, order: CallOrder.Prepare): Who {
    val face = core.pages.home.value?.rows?.find { it.fonso == order.fonso }?.face
    val open = Intent(context, MainActivity::class.java).setAction(SHOW_CALL).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    return Who(
        name = textsOf(context.resources).write(fonsoName(order.name)),
        picture = face?.file?.let { readFace(core.picturesFolder, it) }?.let(Icon::createWithBitmap),
        open = PendingIntent.getActivity(context, 0, open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT),
    )
}
