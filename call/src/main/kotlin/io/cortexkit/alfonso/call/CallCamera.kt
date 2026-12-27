package io.cortexkit.alfonso.call

import android.content.Context
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference
import org.webrtc.Camera2Enumerator
import org.webrtc.CameraVideoCapturer
import org.webrtc.CapturerObserver
import org.webrtc.EglBase
import org.webrtc.SurfaceTextureHelper
import org.webrtc.VideoFrame

/** What is asked of the camera. A phone that hasn't got it gives the nearest that it has. */
private const val WIDTH = 640
private const val HEIGHT = 480
private const val PICTURES_A_SECOND = 15

/**
 * The camera of one call. It has a thread of its own, because closing a camera waits until it has opened, and the camera of a
 * cheap phone takes a second for that, or never answers. The end of a call must not wait for it.
 */
internal class CallCamera(
    private val context: Context,
    private val call: CallNumber,
    private val gate: HeldGate,
    private val own: OwnPicture,
) {
    private val thread = HandlerThread("call-camera").apply { start() }
    private val work = Handler(thread.looper)

    /** Another object with each [stop], so that a lens that still waits for its turn finds that nobody wants it any more. Null after [close]. */
    private val opening = AtomicReference<Any?>(Any())

    // These belong to the thread of the camera.
    private var graphics: EglBase? = null
    private var session: Session? = null

    /** Whether the main thread has said that no view uses [graphics] any more. */
    private var isUnseen = true

    /** Opens the camera in place of the one that is on. [on] and [off] come on other threads, [off] perhaps more than once. */
    fun start(lens: Lens, into: CapturerObserver, on: () -> Unit, off: () -> Unit) {
        val wanted = opening.get() ?: return
        work.post {
            if (opening.get() !== wanted) return@post
            stopNow()
            if (opening.get() !== wanted) return@post
            try {
                val graphics = graphics ?: EglBase.create().also { graphics = it }
                // Known before it opens: what it has opened by the time something fails has to be closed, too.
                Session(into, on, off, wanted).also { session = it }.open(graphics.eglBaseContext, lens)
            } catch (_: RuntimeException) {
                stopNow()
                off()
            }
        }
    }

    fun stop() {
        opening.updateAndGet { if (it == null) null else Any() }
        work.post(::stopNow)
    }

    /** Lets go of everything, and then calls [then], on the thread of the camera. */
    fun close(then: () -> Unit) {
        opening.set(null)
        work.post {
            stopNow()
            if (isUnseen) quietly { graphics?.release() }
            graphics = null
            then()
            thread.quitSafely()
        }
    }

    private fun stopNow() {
        val session = session ?: return
        this.session = null
        // The camera first, because its light is on. The views may have to wait for the main thread.
        session.close()
        isUnseen = own.end()
    }

    private inner class Session(
        private val into: CapturerObserver,
        private val on: () -> Unit,
        private val off: () -> Unit,
        private val wanted: Any,
    ) : CameraVideoCapturer.CameraEventsHandler {
        private var textures: SurfaceTextureHelper? = null
        private var capturer: CameraVideoCapturer? = null

        fun open(graphics: EglBase.Context, lens: Lens) {
            val cameras = Camera2Enumerator(context)
            val names = cameras.deviceNames
            // A tablet can have only one camera. It's better than none, on whatever side it is.
            val name = names.firstOrNull { if (lens == Lens.Back) cameras.isBackFacing(it) else cameras.isFrontFacing(it) }
                ?: names.firstOrNull()
                ?: throw IllegalStateException("no camera")
            val textures = checkNotNull(SurfaceTextureHelper.create("call-pictures", graphics)) { "no place for pictures" }
            this.textures = textures
            val capturer = cameras.createCapturer(name, this)
            this.capturer = capturer
            own.begin(OwnPicture.Source(graphics, isMirrored = cameras.isFrontFacing(name)))
            capturer.initialize(textures, context, CameraOutlet(call, gate, SystemClock::elapsedRealtime, on, own::frame, ::send))
            if (opening.get() === wanted) capturer.startCapture(WIDTH, HEIGHT, PICTURES_A_SECOND)
        }

        /** A picture that can't be brought into its shape is left out. The next one comes in a second. */
        private fun send(frame: VideoFrame) = quietly {
            shaped(frame)?.let {
                into.onFrameCaptured(it)
                it.release()
            }
        }

        fun close() {
            quietly { capturer?.stopCapture() }
            quietly { capturer?.dispose() }
            val textures = textures ?: return
            // The camera is closed by a message on the thread of the pictures. Ending that thread at once would lose the
            // message, and the camera would stay open.
            val isClosed = CountDownLatch(1)
            textures.handler.post { isClosed.countDown() }
            isClosed.await(5, TimeUnit.SECONDS)
            quietly { textures.dispose() }
        }

        override fun onCameraError(error: String?) = off()

        override fun onCameraDisconnected() = off()

        /** For four seconds there was no picture. */
        override fun onCameraFreezed(error: String?) = off()

        override fun onCameraOpening(name: String?) = Unit

        override fun onFirstFrameAvailable() = Unit

        override fun onCameraClosed() = Unit
    }
}
