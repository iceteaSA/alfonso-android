package io.cortexkit.alfonso.files

import android.annotation.SuppressLint
import android.app.ActivityManager
import android.content.ContentResolver
import android.content.Context
import android.content.Intent
import android.graphics.ImageDecoder
import android.net.Uri
import android.os.CancellationSignal
import android.os.OperationCanceledException
import android.os.storage.StorageManager
import android.provider.MediaStore
import android.system.ErrnoException
import android.system.OsConstants
import android.webkit.MimeTypeMap
import java.io.File
import java.io.FileNotFoundException
import java.io.FileOutputStream
import java.io.IOException
import java.io.OutputStream
import java.util.UUID
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/** The longest side of a little picture, in points. */
private const val LITTLE = 512

/** So much stays free on the phone's storage. Without any room, the app couldn't even write down what it has. */
private const val SPARE = 16L * 1024 * 1024

/**
 * Takes in photos and files that a person has picked, and makes them ready to be sent. It has no screen: the page
 * opens Android's pickers and hands over what comes back.
 *
 * All work happens on two threads of its own, one that copies files and one that makes photos, each doing one thing
 * after the other. So never more than one photo is in the memory. Every call answers through its `then`, exactly
 * once, on one of these threads. As long as `then` runs, the next work waits. Make one of these for the whole app.
 */
class OutgoingFiles(context: Context) {
    private val application = context.applicationContext
    private val resolver: ContentResolver = application.contentResolver
    // Asked for only on the two threads, because Android looks into the storage for each answer.
    private val folder by lazy { File(application.filesDir, "outgoing") }
    private val littleFolder by lazy { File(application.cacheDir, "little").also(::deleteOrphans) }
    private val copying = oneThread("files-copy")
    private val photos = oneThread("files-photos")

    /**
     * For apps that nobody has chosen. One that never answers holds its thread for as long as it likes, because Android can't take a
     * question back that another app is just answering. So there are several, and none of them is the one for the person's own files.
     */
    private val strangers = threads("files-strangers", STRANGERS)

    /** Copying that can be ended, for a person who removes a file while it still comes. */
    class Keeping internal constructor(private val signal: CancellationSignal) {
        /** What isn't kept yet will not be, and nothing more is said about it. */
        fun cancel() = signal.cancel()
    }

    /**
     * Copies each file into the app's own folder. Do it as soon as the picker gives them, because Android takes
     * back the right to read them when the page ends.
     *
     * @param mostBytes a file with more bytes isn't kept. For files, it's what the chat takes. Photos get smaller
     *   afterwards, so for them it should be about 100 MB: large cameras write files of 50.
     * @param mostBytesOfOthers the same for everything that isn't a picture.
     * @param then hears of each file as soon as it's ready, with its place in the list.
     */
    fun keep(uris: List<Uri>, mostBytes: Long, mostBytesOfOthers: Long = mostBytes, then: (index: Int, KeepResult) -> Unit): Keeping {
        val signal = CancellationSignal()
        uris.forEachIndexed { index, uri ->
            copying.execute {
                val result = if (signal.isCanceled) null else keepOne(uri, Most(mostBytes, mostBytesOfOthers), signal) {}
                if (result != null) then(index, result)
            }
        }
        return Keeping(signal)
    }

    /**
     * The same for one file of an app that may never answer. It holds up nobody else, and whoever has asked decides how long to wait:
     * after [Keeping.cancel] they need not wait for anything.
     *
     * @param onPiece is called with each piece that has come.
     */
    fun keepAside(uri: Uri, mostBytes: Long, mostBytesOfOthers: Long, onPiece: () -> Unit, then: (KeepResult) -> Unit): Keeping {
        val signal = CancellationSignal()
        strangers.execute {
            val result = if (signal.isCanceled) null else keepOne(uri, Most(mostBytes, mostBytesOfOthers), signal, onPiece)
            if (result != null) then(result)
        }
        return Keeping(signal)
    }

    /**
     * Takes a picture that the app itself has drawn, and that is whole in the folder already, under a name that says nothing. [keep] never
     * takes a file of our own, because another app could name one there.
     *
     * @param shownName what the person calls it. Null gives it the name that a photo without one gets.
     * @param then when it can't be kept, nothing of it is left.
     */
    fun keepDrawn(name: String, shownName: String?, then: (KeepResult) -> Unit) = copying.execute {
        val file = kept(name)
        val result = try {
            KeepResult.Kept(lookAt(file, shownName))
        } catch (e: Throwable) {
            KeepResult.NotKept(troubleOf(e))
        }
        if (result !is KeepResult.Kept && OURS.matches(name)) file.delete()
        then(result)
    }

    private fun lookAt(file: File, given: String?): KeptFile {
        if (!OURS.matches(file.name)) throw FileNotFoundException()
        val read = file.inputStream().use { copy(it, Nowhere, Long.MAX_VALUE) {} }
        val type = typeOf(read.first, null, null)
        val sides = headerOf(file)?.sides
        val ending = endingFor(type)
        val called = if (isName(given) && ending != null) withEnding(given!!, ending) else given
        return KeptFile(file.name, shownName(called, type, ending), type, read.size, read.sha256, sides?.width, sides?.height, isName(given))
    }

    /**
     * Makes a new photo from a kept one: turned the right way, as JPEG or PNG, and with nothing of what the old file
     * says beside the picture.
     *
     * **The old file stays, and it may still say where the photo was taken. Only the new name may ever be given to an
     * upload.** That is why the result has a [ReadyFile] and [keep] has none. The old one stays because the computer
     * can ask for a smaller photo later. [delete] it as soon as nobody needs it any more.
     *
     * @param longestSide the most that the chat takes, in points. A phone with little memory may make it smaller.
     * @param types the types that the chat takes.
     */
    fun makeAnew(photo: KeptFile, longestSide: Int, mostBytes: Long, types: Set<String>, then: (PhotoResult) -> Unit) =
        photos.execute {
            then(
                try {
                    makeOne(photo, longestSide, mostBytes, types)
                } catch (e: Throwable) {
                    PhotoResult.NotMade(troubleOf(e))
                },
            )
        }

    /**
     * A little picture of a kept file, for a tile. It's made once and then found again, until Android needs the
     * room. Null when the file isn't a picture that Android can read.
     */
    fun littlePicture(name: String, then: (File?) -> Unit) = photos.execute {
        then(
            try {
                littleOne(name)
            } catch (_: Throwable) {
                null
            },
        )
    }

    /** Deletes a kept file and its little picture. */
    fun delete(name: String) = photos.execute {
        kept(name).delete()
        File(littleFolder, name).delete()
    }

    /**
     * Prepares an empty file for the phone's own camera app. Start the intent for a result and write down the
     * address, because Android may end this app meanwhile. When the person has taken the photo, [keep] the address.
     * When not, nothing is left to do.
     *
     * Android opens the camera app only if this app has the permission for the camera itself, because it asks for
     * it to scan codes. On a phone without any camera app, starting the intent throws ActivityNotFoundException.
     *
     * @param notMade the empty file couldn't be made. It's called in the place of [then].
     */
    fun prepareCamera(notMade: () -> Unit, then: (address: Uri, camera: Intent) -> Unit) = copying.execute {
        val address = try {
            CameraFiles.next(application)
        } catch (_: IOException) {
            return@execute notMade()
        }
        // Android gives the camera app the right to this one file by itself, because it stands in this place.
        then(address, Intent(MediaStore.ACTION_IMAGE_CAPTURE).putExtra(MediaStore.EXTRA_OUTPUT, address))
    }

    private fun kept(name: String) = File(folder, name)

    private class Most(val ofPictures: Long, val ofOthers: Long)

    private fun keepOne(uri: Uri, most: Most, signal: CancellationSignal, onPiece: () -> Unit): KeepResult? {
        folder.mkdirs()
        val file = kept(newName())
        val result = try {
            KeepResult.Kept(copyInto(file, uri, most, signal, onPiece))
        } catch (_: OperationCanceledException) {
            null
        } catch (e: Throwable) {
            KeepResult.NotKept(troubleOf(e))
        }
        if (result !is KeepResult.Kept) file.delete()
        // The camera's own file has done its work, whatever came of it, and it can say where the photo was taken.
        CameraFiles.fileOf(application, uri)?.let {
            application.revokeUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
            it.delete()
        }
        return result
    }

    private fun copyInto(file: File, uri: Uri, most: Most, signal: CancellationSignal, onPiece: () -> Unit): KeptFile {
        val source = PickedFile(resolver, uri)
        val fromCamera = CameraFiles.fileOf(application, uri) != null
        // The name of the camera's file is one of ours and says nothing to anybody.
        val given = source.name.takeUnless { fromCamera }
        val byName = given?.let { MimeTypeMap.getSingleton().getMimeTypeFromExtension(endingOf(it).drop(1).lowercase()) }
        val calledPicture = listOf(source.type, byName).any { it?.startsWith("image/") == true }
        val mostBytes = if (calledPicture || fromCamera) most.ofPictures else most.ofOthers
        if (source.size != null && source.size > mostBytes) throw TooLargeException()
        makeRoomFor(source.size ?: 0)
        var begun = false
        val copied = source.open(signal).use { input ->
            FileOutputStream(file).use { output ->
                val beforeEach = {
                    if (begun) onPiece()
                    begun = true
                    input.waitForMore(signal)
                }
                copy(input, output, mostBytes, beforeEach).also {
                    input.checkComplete(it.size)
                    // Otherwise a phone that loses its power could have the digest and not the file.
                    output.fd.sync()
                }
            }
        }
        // Some camera apps come back as if all was well, but have written nothing.
        if (fromCamera && copied.size == 0L) throw FileNotFoundException()
        val type = typeOf(copied.first, source.type, byName)
        // It had only called itself a picture.
        if (!type.startsWith("image/") && copied.size > most.ofOthers) throw TooLargeException()
        val sides = if (type.startsWith("image/")) headerOf(file)?.sides else null
        return KeptFile(
            name = file.name,
            shownName = shownName(given, type, endingFor(type)),
            type = type,
            size = copied.size,
            sha256 = copied.sha256,
            width = sides?.width,
            height = sides?.height,
            isNamed = isName(given),
        )
    }

    private fun makeOne(photo: KeptFile, asked: Int, mostBytes: Long, types: Set<String>): PhotoResult {
        val old = kept(photo.name)
        if (!old.exists()) return PhotoResult.NotMade(Trouble.Gone)
        val header = headerOf(old) ?: return notAsPhoto(photo, old)
        // One that moves can say where it was taken like any other. Then its first picture is made anew.
        if (header.moves && photo.type in types && photo.size <= mostBytes && !saysPlace(old)) return PhotoResult.AsItIs(photo.asItIs())
        if (JPEG !in types && PNG !in types) return notAsPhoto(photo, old)
        makeRoomFor(minOf(mostBytes, photo.size))

        val longest = minOf(header.sides.longest, longestSide(asked, memoryOfThePhone()))
        var last: PaintedBitmap? = null
        try {
            val made = makePhoto(longest, mostBytes, types) { side -> PaintedBitmap(decode(old, side), folder).also { last = it } }
            val file = last!!.take(made.type)
            val new = KeptFile(
                name = file.file.name,
                shownName = withEnding(photo.shownName, if (made.type == PNG) "png" else "jpg"),
                type = made.type,
                size = file.size,
                sha256 = file.sha256,
                width = made.sides.width,
                height = made.sides.height,
                isNamed = photo.isNamed,
            )
            return PhotoResult.MadeAnew(ReadyFile(new), onlyFirstPicture = header.moves)
        } catch (_: ImageDecoder.DecodeException) {
            // Its start could be read, but the rest is damaged.
            return notAsPhoto(photo, old)
        } finally {
            last?.deleteTheRest()
        }
    }

    /** A picture that nobody can make anew keeps all that stands in it. So it goes only when that is no place. */
    private fun notAsPhoto(photo: KeptFile, file: File) =
        if (photo.type.startsWith("image/") && saysPlace(file)) PhotoResult.NotMade(Trouble.SaysPlace) else PhotoResult.NotAsPhoto(photo.asItIs())

    private fun littleOne(name: String): File? {
        val little = File(littleFolder, name)
        if (little.exists()) return little
        val old = kept(name)
        if (headerOf(old) == null) return null
        littleFolder.mkdirs()
        val painted = PaintedBitmap(decode(old, LITTLE), littleFolder)
        painted.use {
            val type = if (it.seesThrough) PNG else JPEG
            it.write(type, Long.MAX_VALUE)
            // Only a whole file ever has this name, also when the app ends in the middle.
            it.take(type).file.renameTo(little)
        }
        return little
    }

    /** The Rust code deletes a kept file together with its message, and doesn't know of the little pictures. */
    private fun deleteOrphans(little: File) {
        little.listFiles()?.forEach { if (!kept(it.name).exists()) it.delete() }
    }

    /**
     * When there isn't enough room, Android deletes what apps have in their caches. It isn't asked before, because
     * it says no as soon as less than half a gigabyte is free, and cheap phones often have less.
     */
    @SuppressLint("UsableSpace")
    private fun makeRoomFor(size: Long) {
        if (folder.usableSpace >= size + SPARE) return
        val storage = application.getSystemService(StorageManager::class.java)
        try {
            storage.allocateBytes(storage.getUuidForPath(folder), size + SPARE)
        } catch (_: IOException) {
            throw NoSpaceException()
        }
    }

    private fun memoryOfThePhone(): Long {
        val info = ActivityManager.MemoryInfo()
        application.getSystemService(ActivityManager::class.java).getMemoryInfo(info)
        return info.totalMem
    }

    /** Without the dot. The usual ones by hand, because Android's own list says "jpeg" on some phones and "jpg" on others. */
    private fun endingFor(type: String): String? = when (type) {
        JPEG -> "jpg"
        else -> MimeTypeMap.getSingleton().getExtensionFromMimeType(type)
    }
}

/** Two shares with four files each. */
private const val STRANGERS = 8

/** The storage has less room than has to stay free. */
private class NoSpaceException : IOException()

private fun troubleOf(e: Throwable): Trouble = when {
    e is NoSpaceException || isStorageFull(e) -> Trouble.NoSpace
    e is TooLargeException || e is StillTooLargeException -> Trouble.TooLarge
    e is SecurityException -> Trouble.NotAllowed
    e is FileNotFoundException || e is VanishedException -> Trouble.Gone
    e is OutOfMemoryError -> Trouble.NoMemory
    else -> Trouble.Other(e.javaClass.name)
}

private fun isStorageFull(e: Throwable): Boolean =
    e !is VanishedException && generateSequence(e) { it.cause }.any { it is ErrnoException && it.errno in listOf(OsConstants.ENOSPC, OsConstants.EDQUOT) }

/** For a file that is only looked at. Android has one of its own only since version 13. */
private object Nowhere : OutputStream() {
    override fun write(one: Int) = Unit
    override fun write(piece: ByteArray, from: Int, count: Int) = Unit
}

/** What [newName] gives. */
private val OURS = Regex("[0-9a-f]{32}")

/** A name that nobody else has and that says nothing. */
internal fun newName() = UUID.randomUUID().toString().replace("-", "")

private fun oneThread(name: String) = threads(name, 1)

private fun threads(name: String, count: Int) =
    ThreadPoolExecutor(count, count, 10, TimeUnit.SECONDS, LinkedBlockingQueue()) { work -> Thread(work, name) }
        .apply { allowCoreThreadTimeOut(true) }
