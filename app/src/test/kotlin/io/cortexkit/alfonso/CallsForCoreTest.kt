package io.cortexkit.alfonso

import android.content.Context
import android.view.View
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallOrder
import io.cortexkit.alfonso.bridge.CallReport
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.call.CameraId
import io.cortexkit.alfonso.bridge.call.CameraTrouble
import io.cortexkit.alfonso.bridge.call.CloseId
import io.cortexkit.alfonso.bridge.call.Hindrance
import io.cortexkit.alfonso.bridge.call.Kind
import io.cortexkit.alfonso.bridge.call.Lens
import io.cortexkit.alfonso.bridge.call.Message
import io.cortexkit.alfonso.bridge.call.SayId
import io.cortexkit.alfonso.bridge.call.Sdp
import io.cortexkit.alfonso.bridge.call.Side
import io.cortexkit.alfonso.call.Calls
import io.cortexkit.alfonso.call.Order
import io.cortexkit.alfonso.call.Report
import io.cortexkit.alfonso.call.SoundWay
import io.cortexkit.alfonso.call.SoundWays
import io.cortexkit.alfonso.call.Who
import java.io.File
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicLong
import kotlin.concurrent.thread
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.launch
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import io.cortexkit.alfonso.call.CallNumber as CallNumberOfCalls
import io.cortexkit.alfonso.call.CameraTrouble as CameraTroubleOfCalls
import io.cortexkit.alfonso.call.Hindrance as HindranceOfCalls
import io.cortexkit.alfonso.call.Kind as KindOfCalls
import io.cortexkit.alfonso.call.Lens as LensOfCalls
import io.cortexkit.alfonso.call.Sdp as SdpOfCalls
import io.cortexkit.alfonso.call.Side as SideOfCalls

/** An order or a report as something that can be compared. Some have no equality of their own, because they hold words. */
private fun Order.plain(): Any = when (this) {
    is Order.Prepare -> listOf("Prepare", call, who.name)
    is Order.Say -> listOf("Say", call, say, message.toList())
    is Order.Connect -> listOf("Connect", call, answer.text)
    else -> this
}

/** The core and the module `:call` are played. The bridge gives its orders through such a channel, too. */
class CallsForCoreTest : CallModule, CallsForCore.Page {
    private val orders = Channel<CallOrder>(Channel.UNLIMITED)
    private val given = ConcurrentLinkedQueue<Any>()
    private val heard = ConcurrentLinkedQueue<CallReport>()
    private val commands = ArrayList<Pair<CallNumber, OnCall>>()
    private var questions = 0
    private var works = 0
    private lateinit var listener: Calls.Listener

    private val its = CallsForCore(
        who = { Who(it.name ?: "Fonso", picture = null, open = null) },
        says = heard::add,
        command = { call, what -> commands += call to what },
        isWorking = {
            works += if (it) 1 else -1
            assertTrue("an end without a beginning", works >= 0)
        },
    ) { listener ->
        this.listener = listener
        this
    }.also { it.follow(orders.receiveAsFlow()) }

    private val a = CallNumber(1, 2)
    private val b = CallNumber(3, 4)
    private val prepareA = CallOrder.Prepare(a, FonsoId("quill"), "Quill")
    private val prepareB = CallOrder.Prepare(b, FonsoId("ada"), null)

    override fun give(order: Order) {
        given += order.plain()
    }

    override fun hangUp(call: CallNumberOfCalls) {
        given += "hang up" to call
        assertTrue("the core hears of it only afterwards", commands.isEmpty())
    }

    override fun choose(way: SoundWay) {
        given += way
    }

    override fun ownPicture(context: Context): View = error("there's no screen here")

    override fun askForMicrophone() {
        questions++
    }

    override fun askForCamera() {
        questions++
    }

    private fun CallNumber.there() = CallNumberOfCalls(high, low)
    private fun give(vararg all: CallOrder) = all.forEach { orders.trySend(it) }

    /** Returns what has come since the last time. */
    private fun <T : Any> ConcurrentLinkedQueue<T>.news(): List<T> = generateSequence(::poll).toList()

    @Test
    fun `a voice that is ready is told once`() {
        its.followsReadiness(flowOf(null, a, a, null))
        assertEquals(listOf(Order.VoiceReady(a.there())), given.news())
    }

    @Test
    fun `each order becomes the one of the same name, with everything in it`() {
        give(
            prepareA,
            CallOrder.Gate(a, sound = true, picture = false, until = 5),
            CallOrder.Gate(null, sound = false, picture = true, until = 6),
            CallOrder.MakeOffer(a, Kind.OpenAi),
            CallOrder.MakeOffer(a, Kind.Google),
            CallOrder.Close(a, CloseId(7)),
            CallOrder.Say(a, SayId(8), Message(Bytes(byteArrayOf(1, 2)))),
            CallOrder.Connect(a, Sdp("an answer")),
            CallOrder.Activate(a),
            CallOrder.StartCamera(a, CameraId(9), Lens.Back),
            CallOrder.StartCamera(a, CameraId(10), Lens.Front),
            CallOrder.StopCamera(a),
            CallOrder.Farewell(a),
            CallOrder.HangUp(a),
        )
        val call = a.there()
        assertEquals(
            listOf(
                listOf("Prepare", call, "Quill"),
                Order.Gate(call, sound = true, picture = false, until = 5),
                Order.Gate(null, sound = false, picture = true, until = 6),
                Order.MakeOffer(call, KindOfCalls.OpenAi),
                Order.MakeOffer(call, KindOfCalls.Google),
                Order.Close(call, 7),
                listOf("Say", call, 8L, listOf<Byte>(1, 2)),
                listOf("Connect", call, "an answer"),
                Order.Activate(call),
                Order.StartCamera(call, 9, LensOfCalls.Back),
                Order.StartCamera(call, 10, LensOfCalls.Front),
                Order.StopCamera(call),
                Order.Farewell(call),
                Order.HangUp(call),
            ),
            given.news(),
        )
    }

    @Test
    fun `each report becomes the one of the same name, in its order`() {
        give(prepareA)
        val call = a.there()
        listOf(
            Report.Ready(call),
            Report.NotReady(call, HindranceOfCalls.Microphone),
            Report.NotReady(call, HindranceOfCalls.System),
            Report.Offer(call, SdpOfCalls("an offer")),
            Report.Offer(call, null),
            Report.Active(call),
            Report.OnHold(call),
            Report.Lost(call),
            Report.Closed(1),
            Report.Told(2),
            Report.SoundFailed(call),
            Report.Provider(call, byteArrayOf(3)),
            Report.Heard(call, SideOfCalls.Person),
            Report.Heard(call, SideOfCalls.Fonso),
            Report.CameraOn(4),
            Report.CameraOff(5, CameraTroubleOfCalls.Denied),
            Report.CameraOff(6, CameraTroubleOfCalls.Failed),
            Report.Mute(call, isMuted = true),
            Report.Mute(call, isMuted = false),
            Report.HangUp(call),
        ).forEach(listener::onReport)
        assertEquals(
            listOf(
                CallReport.Ready(a),
                CallReport.NotReady(a, Hindrance.Microphone),
                CallReport.NotReady(a, Hindrance.System),
                CallReport.Offer(a, Sdp("an offer")),
                CallReport.Offer(a, null),
                CallReport.Active(a),
                CallReport.OnHold(a),
                CallReport.Lost(a),
                CallReport.Closed(CloseId(1)),
                CallReport.Told(SayId(2)),
                CallReport.SoundFailed(a),
                CallReport.Provider(a, Message(Bytes(byteArrayOf(3)))),
                CallReport.Heard(a, Side.Person),
                CallReport.Heard(a, Side.Fonso),
                CallReport.CameraOn(CameraId(4)),
                CallReport.CameraOff(CameraId(5), CameraTrouble.Denied),
                CallReport.CameraOff(CameraId(6), CameraTrouble.Failed),
                CallReport.Mute(a, on = true),
                CallReport.Mute(a, on = false),
                CallReport.HangUp(a),
            ),
            heard.news(),
        )
    }

    @Test
    fun `a hundred in a rush, in both directions, each once and in its order`() {
        give(prepareA)
        given.clear()
        val sizes = ArrayList<Int>()
        val core = thread {
            repeat(100) {
                give(CallOrder.Close(a, CloseId(it.toLong())))
                sizes += given.size
            }
        }
        val android = thread { repeat(100) { listener.onReport(Report.Told(it.toLong())) } }
        core.join()
        android.join()
        assertEquals("each is done before the core goes on", List(100) { it + 1 }, sizes)
        assertEquals(List(100) { Order.Close(a.there(), it.toLong()) }, given.news())
        assertEquals(List(100) { CallReport.Told(SayId(it.toLong())) }, heard.news())
    }

    @Test
    fun `hanging up everything means the last call, and nothing when there was none`() {
        give(CallOrder.HangUpAll)
        assertEquals("the first word of the first core", emptyList<Any>(), given.news())
        give(prepareA, CallOrder.HangUp(a), prepareB)
        given.clear()
        // One from the bridge, because the core has ended in the middle, and one from the next core.
        give(CallOrder.HangUpAll, CallOrder.HangUpAll)
        assertEquals(listOf(Order.HangUp(b.there())), given.news())
        give(prepareA)
        assertEquals("the next core calls with the same module", listOf(listOf("Prepare", a.there(), "Quill")), given.news())
        listener.onReport(Report.Ready(a.there()))
        assertEquals(listOf(CallReport.Ready(a)), heard.news())
    }

    /** The phone tells the core of its networks as in front until then, so each beginning needs its end. */
    @Test
    fun `a call works from its beginning to its hang-up, whatever has ended it`() {
        give(prepareA)
        assertEquals(1, works)
        listener.onReport(Report.NotReady(a.there(), HindranceOfCalls.Microphone))
        give(CallOrder.Farewell(a))
        assertEquals("what it has cost still comes", 1, works)
        give(CallOrder.HangUp(a), CallOrder.HangUp(a))
        assertEquals(0, works)
        // The core has ended in the middle of it.
        give(prepareA, CallOrder.HangUpAll, CallOrder.HangUpAll)
        assertEquals(0, works)
        // Lines of calls from an earlier core are hung up without a beginning.
        give(CallOrder.HangUp(b))
        assertEquals(0, works)
        // The next call begins before the last one is hung up.
        give(prepareA, prepareB, CallOrder.HangUp(a))
        assertEquals(1, works)
        give(CallOrder.HangUpAll)
        assertEquals(0, works)
    }

    /** The numbers of cameras and connections begin anew with each core, so the next one would take these for its own. */
    @Test
    fun `when a core ends in the middle of a call, nothing more is said about it`() {
        repeat(50) {
            give(prepareA)
            val isOver = AtomicBoolean()
            val said = AtomicLong()
            val android = thread { while (!isOver.get()) listener.onReport(Report.CameraOn(said.incrementAndGet())) }
            while (said.get() < 20) Thread.onSpinWait()
            give(CallOrder.HangUpAll)
            val before = heard.size
            val then = said.get()
            while (said.get() < then + 20) Thread.onSpinWait()
            isOver.set(true)
            android.join()
            assertTrue(before > 0)
            assertEquals(before, heard.size)
            heard.clear()
        }
    }

    @Test
    fun `the question for the microphone goes to the page, and without one the call ends`() {
        var ends = 0
        listener.askForMicrophone { ends++ }
        assertEquals("nobody can be asked", 1, ends)
        its.page = this
        listener.askForMicrophone { ends++ }
        assertEquals(1 to 1, questions to ends)
        // Android has made the page anew behind its question.
        its.page = null
        its.page = this
        its.microphoneIsAnswered()
        its.microphoneIsAnswered()
        assertEquals("once", 2, ends)
    }

    @Test
    fun `the camera is ordered after the question for it, whatever the person has said`() {
        its.page = this
        its.startCamera(a)
        assertEquals(1 to 0, questions to commands.size)
        its.cameraIsAnswered()
        its.cameraIsAnswered()
        assertEquals(listOf(a to OnCall.Camera(on = true)), commands)
    }

    /** The core may hang. Then nobody else would end the call. */
    @Test
    fun `End call ends everything on the phone before the core hears of it`() {
        its.hangUp(a)
        assertEquals(listOf<Any>("hang up" to a.there()), given.news())
        assertEquals(listOf(a to OnCall.HangUp), commands)
    }

    @Test
    fun `only the voice moves the creature`() {
        val speaks = ConcurrentLinkedQueue<Boolean>()
        val listens = CoroutineScope(Dispatchers.Unconfined).launch { its.speaks.collect(speaks::add) }
        listener.onReport(Report.Heard(a.there(), SideOfCalls.Person))
        assertEquals(emptyList<Boolean>(), speaks.news())
        listener.onReport(Report.Heard(a.there(), SideOfCalls.Fonso))
        listener.onReport(Report.Heard(a.there(), SideOfCalls.Fonso))
        assertEquals("said once", listOf(true), speaks.news())
        listens.cancel()
    }

    @Test
    fun `the page has the ways of the sound, and chooses one`() {
        val speaker = SoundWay("1", SoundWay.Kind.Speaker, "Speaker")
        assertEquals(SoundWays.None, its.soundWays.value)
        listener.onSoundWays(SoundWays(listOf(speaker), present = null))
        assertEquals(listOf(speaker), its.soundWays.value.ways)
        its.choose(speaker)
        assertEquals(listOf(speaker), given.news())
    }

    @Test
    fun `nothing that was said or that names an address is in the text of what goes through`() {
        val words = "secret".toByteArray()
        val all = listOf(
            Report.Provider(a.there(), words).forCore(), Report.Offer(a.there(), SdpOfCalls("secret")).forCore(), Sdp("secret").forCalls(),
            CallOrder.Say(a, SayId(1), Message(Bytes(words))), Order.Say(a.there(), 1, words), CallOrder.Prepare(a, FonsoId("secret"), "secret"),
        )
        for (one in all) assertTrue("$one", "secret" !in "$one" && words.joinToString() !in "$one")
    }

    @Test
    fun `somebody counts as heard from the same level on as in the core`() {
        val limits = File(checkNotNull(System.getProperty("alfonso.limits"))).readText()
        val number = checkNotNull(Regex("pub const HEARD: f32 = ([0-9.]+);").find(limits)).groupValues[1]
        assertEquals(number.toFloat(), HEARD, 0f)
    }
}
