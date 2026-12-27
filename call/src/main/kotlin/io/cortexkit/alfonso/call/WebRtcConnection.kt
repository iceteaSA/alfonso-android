package io.cortexkit.alfonso.call

import android.content.Context
import android.os.Handler
import java.nio.ByteBuffer
import org.webrtc.DataChannel
import org.webrtc.DefaultVideoEncoderFactory
import org.webrtc.IceCandidate
import org.webrtc.Logging
import org.webrtc.MediaConstraints
import org.webrtc.MediaStream
import org.webrtc.MediaStreamTrack
import org.webrtc.PeerConnection
import org.webrtc.PeerConnectionFactory
import org.webrtc.RtpTransceiver
import org.webrtc.SdpObserver
import org.webrtc.SessionDescription
import org.webrtc.SoftwareVideoDecoderFactory
import org.webrtc.VideoSource
import org.webrtc.VideoTrack
import org.webrtc.audio.JavaAudioDeviceModule

/** The addresses of the phone are there after a moment. An offer that waits longer goes with those that were found. */
private const val GATHERING = 5_000L

/** How often it's asked how loud both sides are. */
private const val LISTENING = 1_000L

/** For the tests: what differs from a connection of the app. */
internal class Trial(
    val record: ((ByteBuffer) -> Unit)? = null,
    /** Makes the choice of networks, so that two connections in one phone find each other without any network. */
    val options: (() -> PeerConnectionFactory.Options)? = null,
)

/** What a connection needs of the app. [loud] is the level from which on somebody counts as heard. */
internal class ConnectionPlace(
    val context: Context,
    val thread: Handler,
    val gate: HeldGate,
    val own: OwnPicture,
    val loud: Float,
    val trial: Trial,
)

/**
 * The connection to a provider, made of WebRTC. Sound goes both ways, pictures only out, and [Messages] says over which channel the
 * messages go.
 *
 * It belongs to the thread of the calls, and so do its answers. WebRTC calls back on threads of its own, so everything it
 * says goes through [later].
 */
internal class WebRtcConnection(
    private val place: ConnectionPlace,
    private val call: CallNumber,
    private val kind: Kind,
    private val events: ConnectionEvents,
) : Connection {
    private val thread get() = place.thread
    private var isClosed = false

    /** Nothing is said about it any more, not even what had arrived before it was closed. */
    private var isGone = false
    private var isOffered = false

    private var sounds: JavaAudioDeviceModule? = null
    private var factory: PeerConnectionFactory? = null
    private var peer: PeerConnection? = null
    private val messages = Messages(kind, post = ::later, hear = { lastWords { events.message(it) } }, lost = ::isLost)
    private var pictures: RtpTransceiver? = null
    private var takesPictures = false

    private var camera: CallCamera? = null
    private var cameraSource: VideoSource? = null
    private var cameraTrack: VideoTrack? = null

    /** The sound's own objects. WebRTC wants them back after the connection. */
    private val leftovers = mutableListOf<() -> Unit>()

    private val listen = Runnable(::listenOnce)

    init {
        try {
            begin()
        } catch (_: RuntimeException) {
            later { events.offer(null) }
        } catch (_: LinkageError) {
            // The library doesn't fit the phone.
            later { events.offer(null) }
        }
    }

    /** Runs [work] on the thread of the calls, unless the connection is closed by then. */
    private fun later(work: () -> Unit) {
        thread.post { if (!isClosed) work() }
    }

    /**
     * The same for what must not get lost: a message of Google's can say what the call costs, and one that arrives while the
     * connection is being closed still counts.
     */
    private fun lastWords(work: () -> Unit) {
        thread.post { if (!isGone) work() }
    }

    private fun begin() {
        loadLibrary(place.context)
        val sounds = JavaAudioDeviceModule.builder(place.context)
            .setAudioBufferCallback(Microphone(call, place.gate, place.trial.record))
            .setAudioRecordErrorCallback(RecordErrors())
            .setAudioTrackErrorCallback(TrackErrors())
            .createAudioDeviceModule()
            .also { this.sounds = it }
        val factory = PeerConnectionFactory.builder()
            .apply { place.trial.options?.let { setOptions(it()) } }
            .setAudioDeviceModule(sounds)
            // All kinds of pictures that the phone can make are offered: a provider that finds none it knows gets no picture.
            .setVideoEncoderFactory(DefaultVideoEncoderFactory(null, true, true))
            // No picture ever comes in. WebRTC wants to know anyway what could be read.
            .setVideoDecoderFactory(SoftwareVideoDecoderFactory())
            .createPeerConnectionFactory()
            .also { this.factory = it }

        val configuration = PeerConnection.RTCConfiguration(emptyList()).apply {
            sdpSemantics = PeerConnection.SdpSemantics.UNIFIED_PLAN
            // The offer goes out once and whole, so all addresses have to be known at one moment.
            continualGatheringPolicy = PeerConnection.ContinualGatheringPolicy.GATHER_ONCE
        }
        val peer = checkNotNull(factory.createPeerConnection(configuration, PeerEvents())) { "no connection" }
        this.peer = peer
        // Without these two, WebRTC would open the microphone as soon as it's connected, before Android has given the sound.
        peer.setAudioRecording(false)
        peer.setAudioPlayout(false)

        val source = factory.createAudioSource(MediaConstraints()).also { leftovers += it::dispose }
        val track = factory.createAudioTrack("call-microphone", source).also { leftovers.add(0, it::dispose) }
        peer.addTrack(track, listOf("call"))
        pictures = peer.addTransceiver(
            MediaStreamTrack.MediaType.MEDIA_TYPE_VIDEO,
            RtpTransceiver.RtpTransceiverInit(RtpTransceiver.RtpTransceiverDirection.SEND_ONLY),
        )
        messages.made(WebRtcChannel(checkNotNull(peer.createDataChannel(kind.channel, DataChannel.Init())) { "no channel" }))

        peer.createOffer(
            Answers(
                onMade = { offer ->
                    peer.setLocalDescription(Answers(onFailed = { events.offer(null) }), offer)
                    thread.postDelayed(::offerIsThere, GATHERING)
                },
                onFailed = { events.offer(null) },
            ),
            MediaConstraints(),
        )
    }

    private fun offerIsThere() {
        if (isClosed || isOffered) return
        isOffered = true
        // Without an address of the phone, no provider could find it.
        val offer = peer?.localDescription?.description?.takeIf { "a=candidate:" in it }
        events.offer(offer?.let(::Sdp))
    }

    override fun connect(answer: Sdp) {
        val peer = peer ?: return
        val whenSet = {
            takesPictures = when (pictures?.currentDirection) {
                RtpTransceiver.RtpTransceiverDirection.SEND_ONLY, RtpTransceiver.RtpTransceiverDirection.SEND_RECV -> true
                else -> false
            }
        }
        peer.setRemoteDescription(
            Answers(onSet = whenSet, onFailed = events::lost),
            SessionDescription(SessionDescription.Type.ANSWER, answer.text),
        )
    }

    // ---- The sound ----

    override fun sound(isOn: Boolean) {
        val peer = peer ?: return
        peer.setAudioPlayout(isOn)
        peer.setAudioRecording(isOn)
        thread.removeCallbacks(listen)
        if (isOn) thread.postDelayed(listen, LISTENING)
    }

    private fun listenOnce() {
        if (isClosed) return
        peer?.getStats { report ->
            val levels = levelsOf(report)
            later {
                if (levels.person > place.loud) events.heard(Side.Person)
                if (levels.fonso > place.loud) events.heard(Side.Fonso)
            }
        }
        thread.postDelayed(listen, LISTENING)
    }

    // ---- The camera ----

    override fun startCamera(lens: Lens, on: () -> Unit, off: () -> Unit) {
        val factory = factory
        val pictures = pictures
        if (!takesPictures || factory == null || pictures == null) return later(off)
        val source = cameraSource ?: factory.createVideoSource(false).also {
            it.capturerObserver.onCapturerStarted(true)
            cameraSource = it
        }
        val track = cameraTrack ?: factory.createVideoTrack("call-camera", source).also { cameraTrack = it }
        pictures.sender.setTrack(track, false)
        val camera = camera ?: CallCamera(place.context, call, place.gate, place.own).also { camera = it }
        camera.start(lens, source.capturerObserver, on = { later(on) }, off = { later(off) })
    }

    override fun stopCamera() {
        val camera = camera ?: return
        pictures?.sender?.setTrack(null, false)
        camera.stop()
    }

    // ---- The messages ----

    override fun say(message: ByteArray, taken: () -> Unit) {
        if (!isClosed) messages.say(message) { lastWords(taken) }
    }

    // ---- The end ----

    override fun hush() {
        sound(false)
        stopCamera()
    }

    override fun close(gone: () -> Unit) {
        if (!isClosed) letGo()
        // Whatever WebRTC has handed over until now is in the queue of this thread already, in front of this.
        lastWords {
            isGone = true
            gone()
        }
    }

    private fun letGo() {
        isClosed = true
        thread.removeCallbacks(listen)
        // The microphone goes first: whatever takes long afterwards, nobody listens any more.
        quietly { peer?.setAudioRecording(false) }
        quietly { peer?.setAudioPlayout(false) }
        // It takes no time: a lens that waits for its turn is called off, and the rest happens on the thread of the camera.
        camera?.stop()
        messages.letGo()
        quietly { peer?.dispose() }
        for (leftover in leftovers) quietly(leftover)
        quietly { cameraTrack?.dispose() }
        // What the camera writes into may go only after the camera, and the factory only after everything that it has made.
        val rest = {
            quietly { cameraSource?.dispose() }
            quietly { factory?.dispose() }
            quietly { sounds?.release() }
        }
        camera?.close(rest) ?: rest()
    }

    // ---- What WebRTC says, on its own threads ----

    private fun isLost() = later { events.lost() }

    private fun soundFailed() = later { events.soundFailed() }

    private inner class PeerEvents : PeerConnection.Observer {
        override fun onIceGatheringChange(state: PeerConnection.IceGatheringState) {
            if (state == PeerConnection.IceGatheringState.COMPLETE) later(::offerIsThere)
        }

        override fun onConnectionChange(state: PeerConnection.PeerConnectionState) {
            // "Disconnected" can still recover, for example in a lift.
            if (state == PeerConnection.PeerConnectionState.FAILED) isLost()
        }

        override fun onSignalingChange(state: PeerConnection.SignalingState) = Unit
        override fun onIceConnectionChange(state: PeerConnection.IceConnectionState) = Unit
        override fun onIceConnectionReceivingChange(isReceiving: Boolean) = Unit
        override fun onIceCandidate(candidate: IceCandidate) = Unit
        override fun onIceCandidatesRemoved(candidates: Array<out IceCandidate>) = Unit
        override fun onAddStream(stream: MediaStream) = Unit
        override fun onRemoveStream(stream: MediaStream) = Unit
        // At once and on this thread: later, the first messages could have come already.
        override fun onDataChannel(channel: DataChannel) = messages.opened(WebRtcChannel(channel))
        override fun onRenegotiationNeeded() = Unit
    }

    /** The reason of a failure isn't passed on: it can hold a line of the offer or the answer. */
    private inner class Answers(
        private val onMade: (SessionDescription) -> Unit = {},
        private val onSet: () -> Unit = {},
        private val onFailed: () -> Unit,
    ) : SdpObserver {
        override fun onCreateSuccess(description: SessionDescription) = later { onMade(description) }
        override fun onSetSuccess() = later(onSet)
        override fun onCreateFailure(reason: String?) = later(onFailed)
        override fun onSetFailure(reason: String?) = later(onFailed)
    }

    private inner class RecordErrors : JavaAudioDeviceModule.AudioRecordErrorCallback {
        override fun onWebRtcAudioRecordInitError(reason: String?) = soundFailed()
        override fun onWebRtcAudioRecordStartError(code: JavaAudioDeviceModule.AudioRecordStartErrorCode?, reason: String?) = soundFailed()
        override fun onWebRtcAudioRecordError(reason: String?) = soundFailed()
    }

    private inner class TrackErrors : JavaAudioDeviceModule.AudioTrackErrorCallback {
        override fun onWebRtcAudioTrackInitError(reason: String?) = soundFailed()
        override fun onWebRtcAudioTrackStartError(code: JavaAudioDeviceModule.AudioTrackStartErrorCode?, reason: String?) = soundFailed()
        override fun onWebRtcAudioTrackError(reason: String?) = soundFailed()
    }

    companion object {
        private var isLoaded = false

        /** Twelve megabytes of native code. It isn't touched before the first call begins. */
        @Synchronized
        fun loadLibrary(context: Context) {
            if (isLoaded) return
            val options = PeerConnectionFactory.InitializationOptions.builder(context.applicationContext)
                // WebRTC writes offers, answers and addresses into Android's log unless it's given somebody else to tell.
                .setInjectableLogger({ _, _, _ -> }, Logging.Severity.LS_NONE)
                .createInitializationOptions()
            PeerConnectionFactory.initialize(options)
            isLoaded = true
        }
    }
}

private class WebRtcChannel(private val channel: DataChannel) : Channel {
    /** Asked while it's surely there. */
    override val name: String = channel.label()

    override val isOver get() = channel.state().let { it == DataChannel.State.CLOSING || it == DataChannel.State.CLOSED }

    override fun listen(listener: Channel.Listener) = channel.registerObserver(object : DataChannel.Observer {
        override fun onStateChange() = listener.changed()

        override fun onMessage(buffer: DataChannel.Buffer) {
            // WebRTC takes the memory back as soon as this returns.
            val message = ByteArray(buffer.data.remaining())
            buffer.data.get(message)
            listener.message(message)
        }

        override fun onBufferedAmountChange(before: Long) = listener.changed()
    })

    override fun send(message: ByteArray) = channel.send(DataChannel.Buffer(ByteBuffer.wrap(message), false))

    override fun letGo() {
        quietly { channel.unregisterObserver() }
        channel.dispose()
    }
}
