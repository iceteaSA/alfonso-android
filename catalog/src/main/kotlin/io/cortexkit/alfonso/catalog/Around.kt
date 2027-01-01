package io.cortexkit.alfonso.catalog

import android.graphics.BitmapFactory
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.catalog.Kind
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.features.PackagePicture
import io.cortexkit.alfonso.bridge.install.PackageKind
import io.cortexkit.alfonso.bridge.packagewords.By
import io.cortexkit.alfonso.bridge.packagewords.Line
import io.cortexkit.alfonso.bridge.sentences.Sentence as SharedSentence
import io.cortexkit.alfonso.ui.ChipOf
import io.cortexkit.alfonso.ui.Named
import io.cortexkit.alfonso.ui.PackageSign
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Publisher
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.below
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.fonso
import io.cortexkit.alfonso.ui.things.say as shared
import io.cortexkit.alfonso.words.applicationSentence
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

// What several pages of the catalog need besides what the core says on each of them.

/** A Fonso of the home page. The pages here only get ids of Fonsos, or are about to choose one. */
@Immutable
data class KnownFonso(val id: FonsoId, val of: Named.Fonso)

/** The way from a page of the catalog to somewhere else. */
sealed interface ToCatalog {
    data object Back : ToCatalog

    /** One package, on a page over the list. */
    data class Package(val id: PackageId) : ToCatalog
    data class Fonso(val id: FonsoId) : ToCatalog

    /** To what this Fonso is made of, where a package is turned on for it. */
    data class MadeOf(val id: FonsoId) : ToCatalog

    /** To Android's page on which a screen lock is set up. Without one this phone can't sign anything. */
    data object LockSettings : ToCatalog
}

/** The pictures of packages, by their digests. */
@Stable
class Pictures {
    private val all = HashMap<String, Picture>()

    /** Null when there's none for this package. While it's still being made into pixels the state is empty. */
    fun of(digest: String?): State<ImageBitmap?>? = all[digest]?.pixels

    private class Picture {
        val pixels: MutableState<ImageBitmap?> = mutableStateOf(null)

        /** Also true for one that can't be made into pixels, so that nobody tries it again. */
        var wasRead = false
    }

    /**
     * Each new one gets its place at once, and [makes] gives it its pixels later.
     *
     * @return those that have none yet. Not only the new ones: [makes] is stopped when others come while it's at work, and what it hasn't
     *  reached by then has to be made the next time.
     */
    internal fun takes(now: List<PackagePicture>): List<PackagePicture> {
        for (one in now) all.getOrPut(one.digest) { Picture() }
        all.keys.retainAll(now.mapTo(HashSet()) { it.digest })
        return now.filter { !all.getValue(it.digest).wasRead }
    }

    internal suspend fun makes(waiting: List<PackagePicture>, away: CoroutineDispatcher = Dispatchers.Default) {
        for (one in waiting) {
            val pixels = withContext(away) { pixels(one) }
            val its = all[one.digest] ?: continue
            its.pixels.value = pixels
            its.wasRead = true
        }
    }
}

/** Makes pixels of the files that the core has brought, away from the main thread. What can't be read keeps the sign of its kind. */
@Composable
fun rememberPictures(now: List<PackagePicture>): Pictures {
    val pictures = remember { Pictures() }
    // A digest says which picture it is. Comparing the lists themselves would go through every byte of every file, on the main thread.
    val digests = now.map { it.digest }
    val waiting = remember(digests) { pictures.takes(now) }
    LaunchedEffect(digests) { pictures.makes(waiting) }
    return pictures
}

/** A publisher can send any size, and the largest place for it is some twenty dp wide, so a large one is made smaller while it's read. */
private fun pixels(picture: PackagePicture): ImageBitmap? {
    val bytes = picture.bytes.array
    val size = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(bytes, 0, bytes.size, size)
    if (size.outWidth <= 0 || size.outHeight <= 0) return null
    val options = BitmapFactory.Options().apply {
        inSampleSize = 1
        while (minOf(size.outWidth, size.outHeight) / (inSampleSize * 2) >= ENOUGH) inSampleSize *= 2
    }
    return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options)?.asImageBitmap()
}

/** Pixels for the sharpest display. */
private const val ENOUGH = 96

internal fun signOf(kind: Kind) = when (kind) {
    Kind.Plugin -> Sign.Plug
    Kind.Skill -> Sign.Book
    Kind.Flow -> Sign.Flow
    Kind.Persona -> Sign.Person
    Kind.MemoryPack -> Sign.Brain
    Kind.Ability -> Sign.Spark
    Kind.Other -> Sign.Box
}

internal fun signOf(kind: PackageKind) = when (kind) {
    PackageKind.Plugin -> Sign.Plug
    PackageKind.Skill -> Sign.Book
    PackageKind.Flow -> Sign.Flow
    PackageKind.Persona -> Sign.Person
    PackageKind.MemoryPack -> Sign.Brain
    PackageKind.Ability -> Sign.Spark
    is PackageKind.Other -> Sign.Box
}

internal fun Pictures.sign(kind: Kind, digest: String?) = PackageSign(signOf(kind), of(digest))

/** The Fonsos of a chip each. One whose name nobody knows has its id below it, so that two of them aren't the same. */
internal fun chipOf(id: String, name: String?, face: Face?) = ChipOf(id, fonso(name, face ?: Face(null, null), if (name == null) id else null))

internal fun List<Pair<FonsoId, Face>>.faceOf(id: String) = find { it.first.text == id }?.second

/** So many of them at first. The others come with a tap on the last chip. */
internal const val CHIPS_AT_FIRST = 12

/** Several sentences below each other in the small line of a row. Null when there are none. */
internal fun lines(words: List<Words>): Words? = if (words.isEmpty()) null else words.reduce { all, next -> all.below(next) }

/** Names and publishers' paragraphs are portable text, never links or Markdown. */
@Composable
internal fun said(line: Line): Words = when (line) {
    is Line.Ours -> shared(line.sentence)
    is Line.Own -> own(line.text)
    is Line.Prose -> exact(line.prose.shown())
}

@Composable
internal fun publisher(by: By): Publisher = Publisher(said(by.name), by.certified?.let { shared(it) })

/** Headings have no times; use the live sentence renderer for the lines below them. */
internal fun PageScope.heading(sentence: SharedSentence) = section(say(sentence.applicationSentence()))
