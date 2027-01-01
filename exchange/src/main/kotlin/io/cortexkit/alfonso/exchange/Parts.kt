package io.cortexkit.alfonso.exchange

import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.files.KeepResult
import io.cortexkit.alfonso.files.KeptFile
import io.cortexkit.alfonso.files.PhotoResult
import io.cortexkit.alfonso.files.Trouble

// What this module needs of others, as small as a test can play it. Whatever keeps a state here runs on the main thread alone and
// never waits there: all of these return at once, and every answer comes on the main thread, too.

/** The core. */
internal fun interface Commands {
    /** The end never comes when the phone leaves its account meanwhile. */
    fun give(kind: Kind, computer: ComputerKey?, then: (End) -> Unit)
}

/** The folder for everything that goes to a computer, see [io.cortexkit.alfonso.files.OutgoingFiles]. */
internal interface Outgoing {
    /** For a file that the person has chosen. */
    fun keep(address: Address, then: (KeepResult) -> Unit): Cancel

    /**
     * For a file of an app that may never answer.
     *
     * @param onPiece the only one that is called on another thread.
     */
    fun keepAside(address: Address, onPiece: () -> Unit, then: (KeepResult) -> Unit): Cancel

    /** For a picture that the app has drawn and that lies in the folder already. */
    fun keepDrawn(name: String, shownName: String?, then: (KeepResult) -> Unit)

    /** @param types those that may stay as they are when the picture moves. */
    fun makeAnew(photo: KeptFile, longestSide: Int, mostBytes: Long, types: Set<String>, then: (PhotoResult) -> Unit)

    fun delete(name: String)
}

/** Ends something that is under way. After it, nothing more should come, but something may be on its way already. */
internal fun interface Cancel {
    fun cancel()
}

internal interface Clock {
    /** In milliseconds. It stands still while Android has stopped the app, and may be asked on any thread. */
    fun now(): Long
    fun later(milliseconds: Long, then: () -> Unit): Cancel
}

/** An address that another app has given, as Android has taken it apart. Nobody else does that, so that nobody reads it in another way. */
internal data class Address(val text: String, val scheme: String?, val authority: String?) {
    /**
     * Whether it leads to a file of another app. One that leads into our own folders could make us give away what no other app can
     * read, because we may read all of it. Every provider of ours has a name that begins with that of the app.
     */
    fun isFromOutside(ourPackage: String): Boolean {
        // For another user of the phone, their number and an @ stand in front.
        val owner = authority.orEmpty().substringAfterLast('@')
        return scheme == "content" && owner.isNotEmpty() && owner != ourPackage && !owner.startsWith("$ourPackage.")
    }
}

/** Why a file that somebody has given isn't there. */
@Immutable
sealed interface NotThere {
    /** Whether it can be there with another try. The same file is as large as before, and says as before where it was taken. */
    val canPass get() = this !is Phone || why != Trouble.TooLarge && why != Trouble.SaysPlace

    /** It couldn't be read, or not made ready. */
    data class Phone(val why: Trouble) : NotThere

    /** The core or the limits that it names don't allow it. `TapWords.end` has the words, for an [End.Refused] with this. */
    data class Core(val why: Refused) : NotThere

    /** Its app hasn't answered for ten seconds. */
    data object TooSlow : NotThere
}

/** A photo is made smaller, so its file may be larger than what is sent. Large cameras write 50 MB. */
internal const val MOST_OF_A_PHOTO = 100L * 1024 * 1024

/** The most that any computer takes of one file, by the rule of the shared crate `chat-files`. A chat can take less. */
internal const val MOST_OF_A_FILE = 20L * 1024 * 1024

/** The pictures that a model can read. */
internal val PICTURES = setOf("image/jpeg", "image/png", "image/gif", "image/webp")

internal val KeptFile.isPicture get() = isPicture(type)

internal fun isPicture(type: String) = type.startsWith("image/")

/** A file as it can go to a computer, or why there's none. */
internal sealed interface Ready {
    /** It can be [from] itself or a new one that was made of it. */
    data class Is(val file: KeptFile, val onlyFirstPicture: Boolean) : Ready

    data class Not(val why: NotThere) : Ready
}

/**
 * Makes a kept file ready to be sent. **Every picture goes through here,** also one that was picked as a file: only so nobody learns
 * where it was taken.
 */
internal fun Outgoing.makeReady(from: KeptFile, longestSide: Int, mostBytes: Long, then: (Ready) -> Unit) {
    if (!from.isPicture) return then(Ready.Is(from, onlyFirstPicture = false))
    makeAnew(from, longestSide, mostBytes, PICTURES) { result ->
        then(
            when (result) {
                is PhotoResult.MadeAnew -> Ready.Is(result.photo.file, result.onlyFirstPicture)
                is PhotoResult.AsItIs -> Ready.Is(result.picture.file, onlyFirstPicture = false)
                is PhotoResult.NotAsPhoto -> Ready.Is(result.file.file, onlyFirstPicture = false)
                is PhotoResult.NotMade -> Ready.Not(NotThere.Phone(result.why))
            },
        )
    }
}

internal fun KeptFile.forCore(id: FileId, name: String = shownName): File {
    val sides = listOfNotNull(width, height)
    return File(id, storedAs = this.name, name, type, size, sha256, longSide = sides.maxOrNull()?.toLong())
}
