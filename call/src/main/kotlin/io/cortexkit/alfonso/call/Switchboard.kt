package io.cortexkit.alfonso.call

/**
 * The core ends a farewell after three seconds. If it doesn't, because it has died, the connection goes after this time. An open one
 * costs money.
 */
private const val LONGEST_FAREWELL = 10_000L

/**
 * Does what the core orders, for one call at a time, and answers.
 *
 * It decides nothing about a call. What it takes care of itself:
 *
 * - Each order gets exactly one answer, and one that comes after its call has ended is thrown away.
 * - Whatever ends a call, all of its parts are ended at once and exactly once. It doesn't wait for the core's
 *   [Order.HangUp] for that: the core may hang, and then a call that the person has ended would go on.
 * - A lost connection to Google ends nothing. The core makes another one, and there are never two at the same time.
 * - After a call with Google's voices, the silent connection may stay for a moment, because Google says only at the end what the
 *   call has cost in all. It goes by itself when the core forgets it.
 *
 * It belongs to the thread of the calls.
 */
internal class Switchboard(
    private val parts: Parts,
    private val gate: HeldGate,
    private val tell: (Report) -> Unit,
    private val tellWays: (SoundWays) -> Unit,
) {
    private enum class Step { Microphone, Service, System, Ready }

    private enum class Sound { NotYet, Ours, OnHold }

    private class Camera(val number: Long) {
        var isAnswered = false
    }

    private class Call(val number: CallNumber) {
        var step = Step.Microphone
        var service: RunningService? = null
        var system: SystemCall? = null
        var connection: Connection? = null

        /** The connection before that, until it's really gone, and the numbers of the orders that wait for it. */
        var closing: Connection? = null
        val closes = mutableListOf<Long>()
        var camera: Camera? = null
        var kind = Kind.OpenAi
        var sound = Sound.NotYet
        var waitsForSound = false
        var voiceIsReady = false
        var runs = false
        var way: SoundWay? = null
        var isDarkAtEar = false
    }

    /** A call that is over, with its connection. */
    private class Leaving(val number: CallNumber, val connection: Connection)

    private var present: Call? = null
    private var leaving: Leaving? = null

    fun handle(order: Order) {
        when (order) {
            is Order.Gate -> gate.set(order)
            is Order.Prepare -> prepare(order)
            is Order.MakeOffer -> inCall(order.call) { makeOffer(it, order.kind) }
            is Order.Close -> inCall(order.call) { closeConnection(it, order.close) }
            is Order.Say -> say(order)
            is Order.Connect -> inCall(order.call) { it.connection?.connect(order.answer) }
            is Order.Activate -> inCall(order.call) {
                it.voiceIsReady = true
                it.waitsForSound = true
                it.system?.activate()
            }
            is Order.VoiceReady -> inCall(order.call) {
                it.voiceIsReady = true
                startsRunning(it)
                lookAtEar(it)
            }
            is Order.StartCamera -> inCall(order.call) { startCamera(it, order) }
            is Order.StopCamera -> inCall(order.call) { stopCamera(it) }
            is Order.Farewell -> inCall(order.call) { leave(it) }
            is Order.HangUp -> {
                if (leaving?.number == order.call) hasLeft()
                inCall(order.call) { close(it) }
            }
        }
    }

    /** "End call" on a page of the app. */
    fun hangUp(number: CallNumber) = inCall(number) { end(it, Report.HangUp(number)) }

    fun choose(way: SoundWay) {
        present?.system?.choose(way)
    }

    private fun inCall(number: CallNumber, then: (Call) -> Unit) {
        present?.takeIf { it.number == number }?.let(then)
    }

    /** Runs [then] if this call is still there. Every answer from outside goes through here. */
    private fun ifThere(call: Call, then: () -> Unit) {
        if (present === call) then()
    }

    // ---- Getting ready: the microphone, the service, and the call as Android knows it, one after the other ----

    private fun prepare(order: Order.Prepare) {
        // Two answers for one call would be one too many.
        if (present?.number == order.call) return
        // A core that has died left it behind. The new one doesn't know it, so it isn't told.
        present?.let(::close)
        hasLeft()
        val call = Call(order.call)
        present = call
        parts.askForMicrophone { isAllowed ->
            ifThere(call) {
                if (call.step == Step.Microphone) {
                    if (isAllowed) beginService(call, order.who) else end(call, Report.NotReady(call.number, Hindrance.Microphone))
                }
            }
        }
    }

    /** It comes before the call itself: Android gives an app no microphone behind another app unless the service began in front. */
    private fun beginService(call: Call, who: Who) {
        call.step = Step.Service
        call.service = parts.beginService(call.number, who, object : ServiceEvents {
            override fun began() = ifThere(call) { if (call.step == Step.Service) beginSystemCall(call, who) }

            override fun refused() = ifThere(call) { end(call, refusal(call)) }

            override fun hangUp() = ifThere(call) { end(call, Report.HangUp(call.number)) }

            override fun gone() = ifThere(call) { end(call, refusal(call)) }
        })
    }

    private fun beginSystemCall(call: Call, who: Who) {
        call.step = Step.System
        call.system = parts.beginSystemCall(who, object : SystemCallEvents {
            override fun began() = ifThere(call) {
                if (call.step == Step.System) {
                    call.step = Step.Ready
                    tell(Report.Ready(call.number))
                }
            }

            override fun refused() = ifThere(call) { end(call, refusal(call)) }

            override fun active() = ifThere(call) { isActive(call) }

            override fun onHold() = ifThere(call) { isOnHold(call) }

            override fun muted(isMuted: Boolean) = ifThere(call) { tell(Report.Mute(call.number, isMuted)) }

            override fun ways(ways: SoundWays) = ifThere(call) {
                call.way = ways.present
                lookAtEar(call)
                tellWays(ways)
            }

            override fun ended() = ifThere(call) { end(call, refusal(call)) }
        })
    }

    /** Android doesn't want the call, or not any more. Before the call was ready, that is the answer to [Order.Prepare]. */
    private fun refusal(call: Call) =
        if (call.step == Step.Ready) Report.HangUp(call.number) else Report.NotReady(call.number, Hindrance.System)

    // ---- The connection ----

    private fun makeOffer(call: Call, kind: Kind) {
        if (call.step != Step.Ready || call.connection != null || call.closing != null) return
        val events = OfConnection(call, kind)
        val connection = parts.openConnection(call.number, kind, events)
        events.itsOwn = connection
        call.connection = connection
        call.kind = kind
        // A car can give the sound to the call before there's anything to hear. And the next connection takes what the call has.
        if (call.sound == Sound.Ours) connection.sound(true)
    }

    /** What one connection says. */
    private inner class OfConnection(private val call: Call, private val kind: Kind) : ConnectionEvents {
        /** The one that says this. It says nothing before [Parts.openConnection] has returned. */
        lateinit var itsOwn: Connection
        private var isAnswered = false
        private var isLost = false

        /** Runs [then] if this is the connection of the call. One that is being closed isn't any more. */
        private fun ifUsed(then: () -> Unit) = ifThere(call) { if (call.connection === itsOwn) then() }

        override fun offer(offer: Sdp?) = ifUsed {
            if (!isAnswered) {
                isAnswered = true
                isLost = offer == null
                val report = Report.Offer(call.number, offer)
                if (offer == null && kind == Kind.OpenAi) end(call, report) else tell(report)
            }
        }

        override fun lost() {
            if (leaving?.connection === itsOwn) {
                tell(Report.Lost(call.number))
                return hasLeft()
            }
            if (!isAnswered) return offer(null)
            ifUsed {
                if (!isLost) {
                    isLost = true
                    val report = Report.Lost(call.number)
                    if (kind == Kind.OpenAi) end(call, report) else tell(report)
                }
            }
        }

        override fun soundFailed() = ifUsed { end(call, Report.SoundFailed(call.number)) }

        override fun message(message: ByteArray) {
            val isThere = present === call && (call.connection === itsOwn || call.closing === itsOwn)
            if (isThere || leaving?.connection === itsOwn) tell(Report.Provider(call.number, message))
        }

        override fun heard(side: Side) = ifUsed { tell(Report.Heard(call.number, side)) }
    }

    private fun closeConnection(call: Call, close: Long) {
        val connection = call.connection
        if (connection == null && call.closing == null) return tell(Report.Closed(close))
        call.closes += close
        if (connection == null) return
        stopCamera(call)
        call.connection = null
        call.closing = connection
        connection.close {
            ifThere(call) {
                if (call.closing === connection) {
                    call.closing = null
                    val closes = call.closes.toList().also { call.closes.clear() }
                    closes.forEach { tell(Report.Closed(it)) }
                }
            }
        }
    }

    private fun say(order: Order.Say) {
        val connection = leaving?.takeIf { it.number == order.call }?.connection
            ?: present?.takeIf { it.number == order.call }?.connection
            ?: return
        connection.say(order.message) {
            if (present?.closing === connection || present?.connection === connection || leaving?.connection === connection) {
                tell(Report.Told(order.say))
            }
        }
    }

    // ---- The sound ----

    private fun isActive(call: Call) {
        val isAnswer = call.waitsForSound
        if (call.sound == Sound.Ours && !isAnswer) return
        call.waitsForSound = false
        if (call.sound != Sound.Ours) {
            call.sound = Sound.Ours
            call.connection?.sound(true)
            gate.give(call.number)
        }
        startsRunning(call)
        lookAtEar(call)
        tell(Report.Active(call.number))
    }

    private fun startsRunning(call: Call) {
        if (call.voiceIsReady && call.sound == Sound.Ours && !call.runs) {
            call.runs = true
            call.service?.runs()
        }
    }

    private fun isOnHold(call: Call) {
        val isAnswer = call.waitsForSound
        if (call.sound == Sound.OnHold && !isAnswer) return
        call.waitsForSound = false
        if (call.sound != Sound.OnHold) {
            call.sound = Sound.OnHold
            gate.take()
            // Android wants the microphone back before it gives it to the other call.
            call.connection?.sound(false)
        }
        lookAtEar(call)
        tell(Report.OnHold(call.number))
    }

    // ---- The camera ----

    private fun startCamera(call: Call, order: Order.StartCamera) {
        call.camera?.let(::isReplaced)
        val camera = Camera(order.camera)
        call.camera = camera
        lookAtEar(call)
        val connection = call.connection ?: return cameraIsOff(call, camera, CameraTrouble.Failed)
        if (!parts.mayUseCamera()) return cameraIsOff(call, camera, CameraTrouble.Denied)
        connection.startCamera(
            order.lens,
            on = { ifThere(call) { if (call.camera === camera) cameraIsOn(camera) } },
            off = { ifThere(call) { if (call.camera === camera) cameraIsOff(call, camera, CameraTrouble.Failed) } },
        )
    }

    private fun cameraIsOn(camera: Camera) {
        if (camera.isAnswered) return
        camera.isAnswered = true
        tell(Report.CameraOn(camera.number))
    }

    private fun cameraIsOff(call: Call, camera: Camera, trouble: CameraTrouble) {
        letGoOfCamera(call)
        tell(Report.CameraOff(camera.number, trouble))
    }

    private fun stopCamera(call: Call) {
        val camera = call.camera ?: return
        letGoOfCamera(call)
        isReplaced(camera)
    }

    /** Nobody waits for this one any more. Its order still gets the one answer that every order gets. */
    private fun isReplaced(camera: Camera) {
        if (!camera.isAnswered) {
            camera.isAnswered = true
            tell(Report.CameraOff(camera.number, CameraTrouble.Failed))
        }
    }

    private fun letGoOfCamera(call: Call) {
        call.camera = null
        call.connection?.stopCamera()
        lookAtEar(call)
    }

    // ---- The ear ----

    private fun lookAtEar(call: Call) {
        val isWanted = isAtEar(call.runs && call.sound == Sound.Ours, call.way, call.camera != null)
        if (isWanted == call.isDarkAtEar) return
        call.isDarkAtEar = isWanted
        parts.darkAtEar(isWanted)
    }

    // ---- The end ----

    private fun end(call: Call, report: Report) {
        // Without this, the last count of Google would be lost whenever somebody hangs up in the notification or in a car.
        if (report is Report.HangUp || report is Report.SoundFailed) leave(call) else close(call)
        tell(report)
    }

    /** Ends the call. A connection to Google stays without a sound, until the core or the time ends it. */
    private fun leave(call: Call) {
        val connection = call.connection.takeIf { call.kind == Kind.Google } ?: return close(call)
        gate.shut(call.number)
        call.connection = null
        quietly { connection.hush() }
        close(call)
        val leaving = Leaving(call.number, connection).also { leaving = it }
        parts.later(LONGEST_FAREWELL) { if (this.leaving === leaving) hasLeft() }
    }

    private fun hasLeft() {
        val connection = leaving?.connection ?: return
        leaving = null
        quietly { connection.close {} }
    }

    /** One part that fails must not leave another one open. */
    private fun close(call: Call) {
        present = null
        gate.shut(call.number)
        if (call.isDarkAtEar) quietly { parts.darkAtEar(false) }
        quietly { call.connection?.close {} }
        quietly { call.system?.end() }
        quietly { call.service?.end() }
        tellWays(SoundWays.None)
    }
}

/**
 * Whether the person may be holding the phone to the head: they can hear the call only there, and look at nothing. Then the
 * screen goes dark close to the head. Otherwise a cheek could end the call.
 */
internal fun isAtEar(hasSound: Boolean, way: SoundWay?, isCameraUsed: Boolean) =
    hasSound && way?.kind == SoundWay.Kind.Earpiece && !isCameraUsed

/** For the steps of an end. None of them may keep the next one from happening, and what they say could hold an address. */
internal inline fun quietly(step: () -> Unit) {
    try {
        step()
    } catch (_: RuntimeException) {
        // The next step comes all the same.
    }
}
