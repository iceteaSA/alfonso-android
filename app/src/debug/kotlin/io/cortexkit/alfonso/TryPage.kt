package io.cortexkit.alfonso

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.graphics.BitmapFactory
import android.net.Uri
import android.os.Bundle
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import android.provider.MediaStore
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.Button
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import io.cortexkit.alfonso.files.KeepResult
import io.cortexkit.alfonso.files.KeptFile
import io.cortexkit.alfonso.files.OutgoingFiles
import io.cortexkit.alfonso.files.PhotoResult
import io.cortexkit.alfonso.scan.CameraPermission
import io.cortexkit.alfonso.scan.Scanner
import io.cortexkit.alfonso.scan.ScannerState
import io.cortexkit.alfonso.viewer.pdf.PdfPlace
import io.cortexkit.alfonso.viewer.pdf.PdfState
import io.cortexkit.alfonso.viewer.pdf.PdfView
import io.cortexkit.alfonso.viewer.video.VideoBytes
import io.cortexkit.alfonso.viewer.video.VideoPlace
import io.cortexkit.alfonso.viewer.video.VideoView
import java.io.File
import java.io.RandomAccessFile
import kotlin.concurrent.thread

private const val PHOTO = 1
private const val CAMERA = 2
private const val FILE = 3
private const val ADDRESS = "address"
private const val SHOWN = "shown"
private const val PLACE = "place"

/** The most that is sent of a file or of a photo that was made anew. */
private const val MOST_BYTES = 20L * 1024 * 1024

/** A photo as it comes from the camera may be larger, because it gets smaller when it's made anew. */
private const val MOST_BYTES_BEFORE = 100L * 1024 * 1024

/**
 * For trying out the scanner, the way of a photo, PDFs and videos on a real phone, with the times they take. It's only in the debug
 * app and isn't meant to look good.
 */
@SuppressLint("SetTextI18n") // Nobody translates what only its builders read.
class TryPage : Activity(), Scanner.Listener {
    private val files by lazy { OutgoingFiles(this) }
    private lateinit var scanner: Scanner
    private lateinit var out: TryGivingOut
    private lateinit var picture: LinearLayout
    private lateinit var text: TextView
    private var address: Uri? = null
    private var scanning = false
    private var light = false

    /** The name of the PDF or video that is open, for when the phone is turned. */
    private var shown: String? = null
    private var pdf: PdfView? = null
    private var video: VideoView? = null

    private var state = ""
    private var read = ""
    private var pictures = 0
    private var slowest = 0L
    private var spent = 0L

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        address = savedInstanceState?.getString(ADDRESS)?.let(Uri::parse)
        scanner = Scanner(this, this)
        scanner.onPicture = {
            pictures++
            slowest = maxOf(slowest, it.milliseconds)
            spent += it.milliseconds
            if (pictures % 10 == 0) show("${it.width} × ${it.height}, $pictures pictures, ${spent / pictures} ms each, $slowest ms the slowest")
        }
        picture = LinearLayout(this)
        text = TextView(this).apply { setTextIsSelectable(true) }
        val buttons = LinearLayout(this)
        val more = LinearLayout(this)
        fun button(name: Int, row: LinearLayout = buttons, press: () -> Unit) =
            row.addView(Button(this).apply { setText(name); setOnClickListener { press() } }, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        button(R.string.try_scan, press = ::scan)
        button(R.string.try_light) { light = !light; scanner.light(light) }
        button(R.string.try_photo, press = ::pickPhoto)
        button(R.string.try_camera, press = ::takePhoto)
        button(R.string.try_file, press = ::pickFile)
        button(R.string.try_pdf, more) { choose { it.endsWith(".pdf") } }
        button(R.string.try_video, more) { choose { !it.endsWith(".pdf") } }
        out = TryGivingOut(this, savedInstanceState, ::say)
        setContentView(
            LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                fitsSystemWindows = true
                addView(buttons)
                addView(more)
                addView(out.buttons)
                addView(picture, LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f))
                addView(text)
            },
        )
        savedInstanceState?.getString(SHOWN)?.let { open(it, savedInstanceState.getString(PLACE)) }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString(SHOWN, shown)
        outState.putString(PLACE, pdf?.place?.written() ?: video?.place?.written())
        outState.putString(ADDRESS, address?.toString())
        out.save(outState)
    }

    private fun fill(view: android.view.View) {
        pdf?.close()
        video?.close()
        pdf = null
        video = null
        shown = null
        picture.removeAllViews()
        picture.addView(view, MATCH_PARENT, MATCH_PARENT)
    }

    private fun scan() {
        scanning = !scanning
        if (!scanning) return scanner.stop()
        pictures = 0
        slowest = 0
        spent = 0
        read = ""
        fill(scanner.view)
        withCamera(scanner::start)
    }

    private fun choose(which: (String) -> Boolean) {
        val names = assets.list("")!!.filter { File(it).extension in listOf("pdf", "mp4", "mov") && which(it) }.toTypedArray()
        AlertDialog.Builder(this).setItems(names) { _, index -> open(names[index], null) }.show()
    }

    /** Opens one of the files that viewer/samples/make.py has made. */
    private fun open(name: String, place: String?) {
        thread {
            val file = File(cacheDir, name)
            assets.open(name).use { input -> file.outputStream().use(input::copyTo) }
            runOnUiThread { if (name.endsWith(".pdf")) openPdf(file, PdfPlace.read(place)) else openVideo(file, VideoPlace.read(place)) }
        }
    }

    private fun openPdf(file: File, place: PdfPlace?) {
        val view = PdfView(this)
        fill(view)
        pdf = view
        shown = file.name
        pictures = 0
        slowest = 0
        spent = 0
        read = ""
        view.listener = object : PdfView.Listener {
            override fun onState(state: PdfState) {
                this@TryPage.state = state.toString()
                show("")
            }

            override fun onMoving(page: Int, pages: Int) = show("$page of $pages")
        }
        view.onPicture = {
            pictures++
            slowest = maxOf(slowest, it.milliseconds)
            spent += it.milliseconds
            show("page ${it.page + 1}, ${it.width} × ${it.height}, $pictures pictures, ${spent / pictures} ms each, $slowest ms the slowest")
        }
        view.open(ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY), place ?: PdfPlace())
    }

    private fun openVideo(file: File, place: VideoPlace?) {
        val view = VideoView(this)
        fill(view)
        video = view
        shown = file.name
        read = ""
        view.listener = VideoView.Listener {
            state = it.toString()
            show("")
        }
        val length = file.length()
        val bytes = VideoBytes { into, at -> RandomAccessFile(file, "r").use { it.seek(at); it.read(into) } }
        view.open(bytes, length, place ?: VideoPlace())
    }

    /** What is to happen once the permission is there. */
    private var then: (() -> Unit)? = null

    private fun withCamera(next: () -> Unit) = CameraPermission.look(this) {
        state = it.name
        show("")
        when (it) {
            CameraPermission.Given -> next()
            CameraPermission.RefusedForGood -> startActivity(CameraPermission.settings(this))
            else -> {
                then = next
                CameraPermission.ask(this)
            }
        }
    }

    override fun onRequestPermissionsResult(request: Int, permissions: Array<String>, results: IntArray) {
        if (request != CameraPermission.REQUEST) return
        CameraPermission.look(this) {
            state = it.name
            show("")
            if (it == CameraPermission.Given) then?.invoke()
            then = null
        }
    }

    override fun onState(state: ScannerState) {
        this.state = state.toString()
        show("")
    }

    override fun onText(text: String) {
        read = "${text.length} characters: $text\n$read".take(600)
        show("")
    }

    private fun show(more: String) {
        text.text = "$state\n$more\n$read"
    }

    // Android's own photo picker is there from version 13 on. Before, this opens what the phone has for photos. Without
    // the type, the picker offers films as well.
    private fun pickPhoto() {
        val picker = if (android.os.Build.VERSION.SDK_INT >= 33) Intent(MediaStore.ACTION_PICK_IMAGES).setType("image/*")
        else Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("image/*")
        startActivityForResult(picker, PHOTO)
    }

    private fun pickFile() =
        startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), FILE)

    private fun takePhoto() = withCamera {
        files.prepareCamera({ say(getString(io.cortexkit.alfonso.words.R.string.copy_not_made)) }) { address, camera ->
            runOnUiThread {
                this.address = address
                startActivityForResult(camera, CAMERA)
            }
        }
    }

    @Deprecated("The page has none of the libraries that bring the newer way.")
    override fun onActivityResult(request: Int, result: Int, data: Intent?) {
        if (result != RESULT_OK || out.hears(request, data)) return
        val uri = (if (request == CAMERA) address else data?.data) ?: return
        val start = SystemClock.elapsedRealtime()
        files.keep(listOf(uri), if (request == FILE) MOST_BYTES else MOST_BYTES_BEFORE) { _, it ->
            say("$it\n${SystemClock.elapsedRealtime() - start} ms")
            if (it is KeepResult.Kept && request != FILE) makeAnew(it.file)
        }
    }

    private fun makeAnew(kept: KeptFile) {
        val start = SystemClock.elapsedRealtime()
        files.makeAnew(kept, Int.MAX_VALUE, MOST_BYTES, setOf("image/jpeg", "image/png")) {
            say("Before: ${kept.type}, ${kept.width} × ${kept.height}, ${kept.size / 1000} kB\n\n$it\n${SystemClock.elapsedRealtime() - start} ms")
            files.delete(kept.name)
            if (it !is PhotoResult.MadeAnew) return@makeAnew
            files.littlePicture(it.photo.file.name) { little ->
                val shown = little?.let { file -> BitmapFactory.decodeFile(file.path) }
                runOnUiThread { fill(ImageView(this).apply { setImageBitmap(shown) }) }
                // Nobody sends it from here.
                files.delete(it.photo.file.name)
            }
        }
    }

    private fun say(what: String) = runOnUiThread {
        read = ""
        state = what
        show("")
    }
}
