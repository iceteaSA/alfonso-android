package io.cortexkit.alfonso.files

import android.content.ContextWrapper
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.media.ExifInterface
import android.net.Uri
import android.os.Build
import android.os.Looper
import android.os.ParcelFileDescriptor
import android.os.StrictMode
import android.provider.MediaStore
import android.system.Os
import androidx.core.net.toUri
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.io.RandomAccessFile
import java.security.MessageDigest
import java.util.concurrent.ArrayBlockingQueue
import java.util.concurrent.CompletableFuture
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

private const val NO_LIMIT = Long.MAX_VALUE
private val BOTH = setOf("image/jpeg", "image/png")

@RunWith(AndroidJUnit4::class)
class OutgoingFilesOnPhoneTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val outgoing = File(context.filesDir, "outgoing")
    private val scratch = File(context.cacheDir, "scratch")
    private val files = OutgoingFiles(context)

    @Before
    @After
    fun tidyUp() {
        outgoing.deleteRecursively()
        scratch.deleteRecursively()
        scratch.mkdirs()
    }

    private fun scratch(name: String) = File(scratch, name)

    private fun <T : Any> answer(ask: ((T) -> Unit) -> Unit): T {
        val answer = CompletableFuture<T>()
        ask {
            assertFalse("answers come from a thread of the module", Looper.getMainLooper().isCurrentThread)
            assertTrue("one answer", answer.complete(it))
        }
        return answer.get(120, TimeUnit.SECONDS)
    }

    private fun keep(uri: Uri, mostBytes: Long = NO_LIMIT) = answer { then -> files.keep(listOf(uri), mostBytes) { _, it -> then(it) } }
    private fun kept(uri: Uri) = (keep(uri) as KeepResult.Kept).file
    private fun notKept(uri: Uri, mostBytes: Long = NO_LIMIT): Trouble {
        val result = keep(uri, mostBytes) as KeepResult.NotKept
        assertEquals("nothing stays behind", 0, outgoing.list()!!.size)
        return result.why
    }

    private fun makeAnew(photo: KeptFile, longestSide: Int = 2000, mostBytes: Long = NO_LIMIT, types: Set<String> = BOTH) =
        answer { files.makeAnew(photo, longestSide, mostBytes, types, it) }

    private fun madeAnew(photo: KeptFile, longestSide: Int = 2000, mostBytes: Long = NO_LIMIT, types: Set<String> = BOTH) =
        (makeAnew(photo, longestSide, mostBytes, types) as PhotoResult.MadeAnew).photo.file

    private fun open(file: KeptFile): Bitmap = BitmapFactory.decodeFile(File(outgoing, file.name).path)

    private fun assertSaysTheTruth(file: KeptFile) {
        val bytes = File(outgoing, file.name).readBytes()
        assertEquals(bytes.size.toLong(), file.size)
        assertEquals(MessageDigest.getInstance("SHA-256").digest(bytes).toHex(), file.sha256)
    }

    private fun assertDark(color: Int) = assertTrue("dark: ${Color.red(color)}", Color.red(color) < 60)
    private fun assertLight(color: Int) = assertTrue("light: ${Color.red(color)}", Color.red(color) > 190)

    @Test
    fun aPhotoWithAPlaceThatLiesOnItsSide() {
        val photo = scratch("IMG_1.jpeg").also { photoWithPlace(it, ExifInterface.ORIENTATION_ROTATE_90) }
        val kept = kept(OtherApp.give(photo, type = "image/*"))
        assertSaysTheTruth(kept)
        assertArrayEquals(photo.readBytes(), File(outgoing, kept.name).readBytes())
        assertEquals(listOf("IMG_1.jpeg", "image/jpeg", 300, 400), listOf(kept.shownName, kept.type, kept.width, kept.height))

        val new = madeAnew(kept)
        assertSaysTheTruth(new)
        assertEquals(listOf("IMG_1.jpg", "image/jpeg", 300, 400), listOf(new.shownName, new.type, new.width, new.height))
        assertNotEquals(kept.name, new.name)
        val picture = open(new)
        assertEquals(300 to 400, picture.width to picture.height)
        assertDark(picture.getPixel(150, 50))
        assertLight(picture.getPixel(150, 350))

        val old = File(outgoing, kept.name)
        assertTrue("the old one knows the place", ExifInterface(old.path).getLatLong(FloatArray(2)))
        assertTrue(MAKER in old.readBytes().toString(Charsets.ISO_8859_1))
        val file = File(outgoing, new.name)
        assertFalse(ExifInterface(file.path).getLatLong(FloatArray(2)))
        assertNull(ExifInterface(file.path).getAttribute(ExifInterface.TAG_MAKE))
        val bytes = file.readBytes().toString(Charsets.ISO_8859_1)
        for (trace in listOf("Exif", MAKER, "http://ns.adobe.com")) assertFalse(trace, trace in bytes)

        answer<Unit> { then ->
            files.delete(kept.name)
            files.littlePicture(new.name) { then(Unit) }
        }
        assertEquals(listOf(new.name), outgoing.list()!!.toList())
    }

    /** As pixels, this one has 200 MB. */
    @Test
    fun aPhotoOf50Megapixels() {
        val photo = scratch("huge.jpg").also { hugeJpeg(it, 8160, 6120) }
        writePlace(photo, ExifInterface.ORIENTATION_ROTATE_90)
        val kept = kept(OtherApp.give(photo))
        assertEquals(6120 to 8160, kept.width to kept.height)
        val new = madeAnew(kept, longestSide = 2000)
        assertSaysTheTruth(new)
        assertEquals(1500 to 2000, new.width to new.height)
        val largest = madeAnew(kept, longestSide = 100_000)
        assertTrue("${largest.height}", largest.height in listOf(2560, 4096))
    }

    @Test
    fun aScreenshotStaysAPngAndAPhotoDoesNot() {
        val screenshot = kept(OtherApp.give(scratch("screen.png").also { screenshot(it) }))
        assertEquals("image/png", madeAnew(screenshot).type)
        assertEquals("image/jpeg", madeAnew(screenshot, types = setOf("image/jpeg")).type)

        val grain = scratch("grain.png")
        val random = java.util.Random(1)
        val points = IntArray(600 * 400) { Color.rgb(random.nextInt(256), random.nextInt(256), random.nextInt(256)) }
        grain.outputStream().use { Bitmap.createBitmap(points, 600, 400, Bitmap.Config.ARGB_8888).compress(Bitmap.CompressFormat.PNG, 100, it) }
        val kept = kept(OtherApp.give(grain))
        assertEquals("image/jpeg", madeAnew(kept).type)
        assertEquals("only the old ones and the new ones", 5, outgoing.list()!!.size)
    }

    @Test
    fun whatIsTransparentIsWhiteInAJpeg() {
        val kept = kept(OtherApp.give(scratch("clear.png").also { screenshot(it, seesThrough = true) }))
        val png = open(madeAnew(kept))
        assertEquals(0, Color.alpha(png.getPixel(10, 10)))
        assertLight(open(madeAnew(kept, types = setOf("image/jpeg"))).getPixel(10, 10))
    }

    @Test
    fun aPictureThatMovesGoesAsItIsWhenTheChatTakesIt() {
        val kept = kept(OtherApp.give(scratch("wave.gif").also { it.writeBytes(MOVING_GIF) }))
        assertEquals("image/gif", kept.type)
        assertEquals(PhotoResult.AsItIs(kept.asItIs()), makeAnew(kept, types = BOTH + "image/gif"))

        val still = makeAnew(kept) as PhotoResult.MadeAnew
        assertTrue(still.onlyFirstPicture)
        assertTrue(still.photo.file.type in BOTH)
        val tooLarge = makeAnew(kept, mostBytes = kept.size - 1, types = BOTH + "image/gif")
        assertNotEquals(PhotoResult.AsItIs(kept.asItIs()), tooLarge)
    }

    /** It would have to go as it is, and nobody could take the place out. */
    @Test
    fun aDamagedPhotoWithAPlaceIsNotGivenAway() {
        val broken = scratch("broken.jpg").also { photoWithPlace(it, 1) }
        val whole = broken.readBytes()
        val cut = kept(OtherApp.give(scratch("cut.jpg").also { it.writeBytes(whole.copyOf(whole.size / 2)) }))
        assertEquals(PhotoResult.NotMade(Trouble.SaysPlace), makeAnew(cut))
        assertEquals("nothing half made stays", listOf(cut.name), outgoing.list()!!.toList())
    }

    @Test
    fun whatIsNoPictureGoesAsAFile() {
        val text = kept(OtherApp.give(scratch("notes.txt").also { it.writeText("Water the plants.") }))
        assertEquals("text/plain" to null, text.type to text.width)
        assertEquals(PhotoResult.NotAsPhoto(text.asItIs()), makeAnew(text))
        assertEquals("nothing half made stays", listOf(text.name), outgoing.list()!!.toList())
    }

    @Test
    fun aFileWithoutAName() {
        val photo = scratch("a.jpg").also { photoWithPlace(it, 1) }
        assertEquals("Photo.jpg", kept(OtherApp.give(photo, name = null)).shownName)
        val pdf = scratch("b").also { it.writeText("%PDF-1.7 nothing") }
        assertEquals("File.pdf", kept(OtherApp.give(pdf, name = null)).shownName)
    }

    @Test
    fun severalFilesAreToldInTheirOrder() {
        val names = List(5) { "file $it.txt" }
        val told = ArrayBlockingQueue<Pair<Int, KeepResult>>(5)
        files.keep(names.map { OtherApp.give(scratch(it).also { file -> file.writeText(it) }) }, NO_LIMIT) { index, result -> told += index to result }
        for (index in names.indices) {
            val (place, result) = told.poll(30, TimeUnit.SECONDS)!!
            assertEquals(index, place)
            assertEquals(names[index], (result as KeepResult.Kept).file.shownName)
        }
    }

    @Test
    fun aFileThatVanishesWhileItIsCopied() {
        val piece = ByteArray(300_000)
        fun half(to: ParcelFileDescriptor, end: (ParcelFileDescriptor) -> Unit) {
            // Not closed by the stream, because how it ends is what matters here.
            var at = 0
            while (at < piece.size) at += Os.write(to.fileDescriptor, piece, at, piece.size - at)
            end(to)
        }
        assertEquals(Trouble.Gone, notKept(OtherApp.send { to -> half(to) { it.closeWithError("gone") } }))
        assertEquals("an end that is too early", Trouble.Gone, notKept(OtherApp.send(size = 600_000) { to -> half(to) { it.close() } }))
        assertEquals(300_000L, kept(OtherApp.send(size = 300_000) { to -> half(to) { it.close() } }).size)
    }

    @Test
    fun whatCannotBeRead() {
        outgoing.mkdirs()
        assertEquals(Trouble.Gone, notKept(OtherApp.give(File(scratch, "never there"), type = "text/plain")))
        assertEquals(Trouble.NotAllowed, notKept(OtherApp.give(Given { throw SecurityException() })))
        assertEquals(Trouble.Gone, notKept("content://nobody.has.this/1".toUri()))
        val own = File(context.filesDir, "own").also { it.writeText("ours") }
        assertEquals(Trouble.NotAllowed, notKept(Uri.fromFile(own)))
        own.delete()
    }

    @Test
    fun aFileThatIsTooLarge() {
        val file = scratch("a.bin").also { it.writeBytes(ByteArray(200_000)) }
        assertEquals(Trouble.TooLarge, notKept(OtherApp.give(file), mostBytes = 199_999))
        val opened = CountDownLatch(1)
        assertEquals(Trouble.TooLarge, notKept(OtherApp.give(Given(size = 5_000) { opened.countDown(); throw AssertionError() }), mostBytes = 4_999))
        assertEquals("it isn't even opened", 1L, opened.count)
        // An app that says less than it gives, or nothing.
        for (said in listOf(null, 10L)) {
            assertEquals(Trouble.TooLarge, notKept(OtherApp.give(Given(size = said) { ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY) }), mostBytes = 199_999))
        }
        assertEquals(200_000L, (keep(OtherApp.give(file), mostBytes = 200_000) as KeepResult.Kept).file.size)
    }

    @Test
    fun aFileThatHangsCanBeCancelledAndTheNextOneComes() {
        val waiting = CountDownLatch(1)
        val done = CountDownLatch(1)
        val hanging = OtherApp.send(name = "from the cloud") { to ->
            Os.write(to.fileDescriptor, ByteArray(10), 0, 10)
            waiting.countDown()
            done.await()
            to.close()
        }
        val told = CopyOnWriteArrayList<KeepResult>()
        val keeping = files.keep(listOf(hanging, OtherApp.give(scratch("b").also { it.writeText("b") })), NO_LIMIT) { _, result -> told += result }
        assertTrue(waiting.await(30, TimeUnit.SECONDS))
        keeping.cancel()
        assertEquals("next", kept(OtherApp.give(scratch("next").also { it.writeText("c") })).shownName)
        done.countDown()
        assertEquals("nothing is told of what was cancelled", emptyList<KeepResult>(), told)
        assertEquals(1, outgoing.list()!!.size)
    }

    /** Fills the storage of the phone for a moment, without writing: the room is only reserved. */
    @Test
    fun aFullStorage() {
        outgoing.mkdirs()
        val filler = File(context.filesDir, "filler")
        try {
            RandomAccessFile(filler, "rw").use { file ->
                fun leave(bytes: Long) {
                    val more = context.filesDir.usableSpace - bytes
                    if (more > 0) Os.posix_fallocate(file.fd, file.length(), more)
                }
                leave(24L * 1024 * 1024)
                // Nobody knows how large this one will be, so it begins and then finds no room.
                val endless = OtherApp.send { to ->
                    try {
                        while (true) Os.write(to.fileDescriptor, ByteArray(PIECE), 0, PIECE)
                    } catch (_: Exception) {
                        to.close()
                    }
                }
                assertEquals(Trouble.NoSpace, notKept(endless))
                leave(8L * 1024 * 1024)
                assertEquals(Trouble.NoSpace, notKept(OtherApp.give(scratch.parentFile!!.let { File(it, "small") }.also { it.writeText("a") })))
            }
        } finally {
            filler.delete()
            File(context.cacheDir, "small").delete()
        }
    }

    @Test
    fun aPhotoOfTheCameraApp() {
        val (address, camera) = answer<Pair<Uri, android.content.Intent>> { then -> files.prepareCamera { address, camera -> then(address to camera) } }
        assertEquals(MediaStore.ACTION_IMAGE_CAPTURE, camera.action)
        val folder = File(context.filesDir, "camera")
        // What the camera app does with the address.
        val photo = scratch("camera.jpg").also { photoWithPlace(it, 1) }
        context.contentResolver.openOutputStream(address)!!.use { out -> photo.inputStream().use { it.copyTo(out) } }

        val kept = kept(address)
        assertEquals(listOf("Photo.jpg", "image/jpeg", 400), listOf(kept.shownName, kept.type, kept.width))
        assertEquals("the camera's file is gone", 0, folder.list()!!.size)

        repeat(2) { answer<Uri> { then -> files.prepareCamera { next, _ -> then(next) } } }
        assertEquals("one at a time", 1, folder.list()!!.size)
    }

    @Test
    fun aCameraThatWroteNothing() {
        outgoing.mkdirs()
        assertEquals(Trouble.Gone, notKept(answer { then -> files.prepareCamera { address, _ -> then(address) } }))
    }

    @Test
    fun theAppStaysOpenWhenItCannotCreateTheCameraOutput() {
        val isolated = object : ContextWrapper(context) {
            override fun getApplicationContext() = this
            override fun getFilesDir() = scratch
        }
        scratch("camera").writeText("a file where the camera folder should be")
        val local = OutgoingFiles(isolated)
        val cameraStarted = CompletableFuture<Uri>()
        val crash = CompletableFuture<Throwable>()
        val before = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { _, e -> crash.complete(e) }
        try {
            local.prepareCamera { address, _ -> cameraStarted.complete(address) }

            val next = answer<KeepResult> { then -> local.keepDrawn("missing", null, then) }
            assertTrue("the app must still answer after camera setup fails", next is KeepResult.NotKept)
            assertFalse("the camera must not start without a writable destination", cameraStarted.isDone)
            // The worker gets a new thread before Android hears of the end of the old one, so an answer alone doesn't show that the app lives.
            val why = try {
                crash.get(5, TimeUnit.SECONDS)
            } catch (_: TimeoutException) {
                null
            }
            assertNull("the app must not end when the camera folder cannot be made", why)
        } finally {
            Thread.setDefaultUncaughtExceptionHandler(before)
        }
    }

    @Test
    fun aLittlePictureIsMadeOnceAndGoesWithItsFile() {
        val kept = kept(OtherApp.give(scratch("huge.jpg").also { hugeJpeg(it, 4000, 3000) }))
        val little = answer<File> { then -> files.littlePicture(kept.name) { then(it!!) } }
        val sides = BitmapFactory.Options().apply { inJustDecodeBounds = true }.also { BitmapFactory.decodeFile(little.path, it) }
        assertEquals(512 to 384, sides.outWidth to sides.outHeight)
        assertTrue(little.startsWith(context.cacheDir))
        little.setLastModified(1_000_000)
        assertEquals("not made a second time", 1_000_000, answer<File> { then -> files.littlePicture(kept.name) { then(it!!) } }.lastModified())

        File(outgoing, kept.name).delete()
        val next = OutgoingFiles(context)
        answer<Unit> { then -> next.littlePicture("nobody") { assertNull(it); then(Unit) } }
        assertFalse("the core has deleted its file", little.exists())
    }

    @Test
    fun theMainThreadNeverTouchesTheStorage() {
        val seen = CopyOnWriteArrayList<Throwable>()
        InstrumentationRegistry.getInstrumentation().runOnMainSync {
            val before = StrictMode.getThreadPolicy()
            StrictMode.setThreadPolicy(StrictMode.ThreadPolicy.Builder().detectAll().penaltyListener({ it.run() }) { violation -> seen += violation }.build())
            try {
                val files = OutgoingFiles(context)
                val photo = KeptFile("none", "a.jpg", "image/jpeg", 1, "", 1, 1)
                files.keep(listOf("content://nobody.has.this/1".toUri()), 1) { _, _ -> }.cancel()
                files.makeAnew(photo, 1, 1, BOTH) {}
                files.littlePicture("none") {}
                files.prepareCamera { _, _ -> }
                files.delete("none")
            } finally {
                StrictMode.setThreadPolicy(before)
            }
        }
        assertEquals(emptyList<Throwable>(), seen)
    }

    @Test
    fun aNewerAndroidWritesNoSecondPictureForBrightScreens() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE) return
        val bitmap = Bitmap.createBitmap(64, 64, Bitmap.Config.ARGB_8888)
        bitmap.gainmap = android.graphics.Gainmap(Bitmap.createBitmap(16, 16, Bitmap.Config.ARGB_8888))
        val photo = scratch("bright.jpg")
        photo.outputStream().use { bitmap.compress(Bitmap.CompressFormat.JPEG, 95, it) }
        assertTrue("the test's own photo has one", BitmapFactory.decodeFile(photo.path).hasGainmap())
        assertFalse(open(madeAnew(kept(OtherApp.give(photo)), types = setOf("image/jpeg"))).hasGainmap())
    }
}
