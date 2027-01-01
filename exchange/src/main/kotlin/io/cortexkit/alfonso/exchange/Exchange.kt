package io.cortexkit.alfonso.exchange

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.ClipData
import android.content.ClipDescription
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.PersistableBundle
import androidx.core.net.toUri
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.files.OutgoingFiles
import io.cortexkit.alfonso.ui.WaysOut
import java.io.File
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit
import kotlin.random.Random
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

/** What has become of a tap on a link. */
enum class Followed {
    Opened,

    /** It leads neither to the web nor to a mail address. It should never have looked like a link. */
    NotALink,

    /** No app on this phone can open it. */
    NoApp,

    /** Nothing opens another app now, and the person reads why, see [WaysOut]. */
    StaysInside,
}

/**
 * Everything that comes into the app from others and goes out to them. There is one for the life of the app. A page says what the person
 * wants, and shows what comes of it.
 *
 * All of it is for the main thread, and nothing waits there.
 *
 * @param shareWindow the window that opens when another app shares something.
 * @param isShareOffered whether Android offers that window to other apps in this build.
 * @param entry the name under which the start screen knows the app now. It isn't asked on the main thread.
 * @param opens what a tap on a Fonso on the start screen opens.
 */
class Exchange(
    context: Context,
    private val core: Core,
    shareWindow: ComponentName,
    isShareOffered: Boolean,
    entry: () -> ComponentName,
    opens: (FonsoId) -> Intent,
) {
    private val application = context.applicationContext
    private val main = application.mainExecutor
    private val files = OutgoingFiles(application)
    private val outgoing = AndroidOutgoing(files, main)
    private val commands = Commands { kind, computer, then -> core.command(kind, computer, null, then) }
    private val clock = AndroidClock()

    // Three, so that neither "Share" nor a list of shortcuts needs to wait until a file is saved.
    private val saves = oneThread("exchange-saves")
    private val shares = oneThread("exchange-files")
    private val small = oneThread("exchange-small")

    /** Photos and files that the person picks. */
    val intoFields = IntoFields(commands, outgoing, application.packageName)

    val shortcuts = FonsoShortcuts(AndroidShortcuts(application, core.picturesFolder, entry, opens), isShareOffered, small)
    val givingOut = GivingOut(application, shareWindow, handedOut(application), shares, main)
    val saving = Saving(AndroidPlaces(application), Writes.ofApp, saves, main)

    private val sheets = ShareSheets { number, hasClosed ->
        ShareSheet(number, commands, outgoing, clock, application.packageName, hasClosed)
    }

    init {
        core.photoMaker = SmallerPhotos(outgoing)
        givingOut.clear(all = false)
        // For as long as the app lives.
        CoroutineScope(main.asCoroutineDispatcher()).apply {
            launch { shortcutsOutside(core.pages.shortcuts.filterNotNull().map { it.shortcuts }, core.isDemo).collect { shortcuts.show(it) } }
            launch { stageOutside(core.pages.app.filterNotNull().map { it.facts.stage }, core.isDemo).collect { sheets.appIs(it) } }
            launch {
                var last = 0
                core.pages.share.filterNotNull().collect {
                    if (it.core != last) sheets.coreIsNew()
                    last = it.core
                }
            }
            launch { core.leftAccounts.drop(1).collect { hasLeft() } }
        }
    }

    private fun hasLeft() {
        intoFields.left()
        sheets.left()
        shortcuts.clear()
        givingOut.clear(all = true)
    }

    /**
     * Another app shares something, and its window opens or comes back.
     *
     * @param intent the one that the window was opened with. Android gives the same one again when it makes the window anew.
     * @param number the number of the share from the window's saved state, if it has one.
     */
    fun share(intent: Intent, number: Long?): ShareSheet {
        number?.let(sheets::find)?.let { return it }
        val sheet = sheets.begin(number ?: generateSequence { Random.nextLong() }.first { it != 0L })
        small.execute {
            // The whole of it is only unpacked with the first look into it, and it can be long.
            val given = intent.given()
            main.execute { sheet.begin(given, cameBack = number != null) }
        }
        return sheet
    }

    /**
     * Prepares a file for the phone's own camera app. The page writes the address into its saved state, starts the intent for a result, and
     * gives the address to [IntoFields.addFromCamera] when the photo is taken. The permission for the camera comes first
     * (`scan.CameraPermission`).
     */
    fun prepareCamera(notMade: () -> Unit, then: (address: Uri, camera: Intent) -> Unit) =
        files.prepareCamera({ main.execute { notMade() } }) { address, camera -> main.execute { then(address, camera) } }

    /** A small picture of a file that is there, for its tile. Null when it isn't a picture. */
    fun littlePicture(storedAs: String, then: (File?) -> Unit) = files.littlePicture(storedAs) { little -> main.execute { then(little) } }

    /**
     * "Copy".
     *
     * @param isSecret Android then doesn't show it in its small preview, and keyboards shouldn't remember it.
     * While nothing may leave the app nothing is copied, and the person reads why. Whoever says "Copied" asks [WaysOut.leads] first.
     *
     * @return false when it's too long. The page says so and offers "Share" (`copy_too_large` in `words/`).
     */
    fun copy(text: String, isSecret: Boolean = false): Boolean {
        if (!isShort(text, LONGEST_COPY)) return false
        val clip = ClipData.newPlainText(null, text)
        // The older versions of Android don't know the word, but their keyboards may.
        val word = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) ClipDescription.EXTRA_IS_SENSITIVE else "android.content.extra.IS_SENSITIVE"
        if (isSecret) clip.description.extras = PersistableBundle().apply { putBoolean(word, true) }
        WaysOut.copies(application, clip)
        return true
    }

    /**
     * Opens a link that the person has just tapped, and never one that nobody has tapped.
     *
     * @param page the page that they have tapped on.
     */
    fun follow(page: Context, link: String): Followed {
        if (!WaysOut.leads()) return Followed.StaysInside
        val address = addressToOpen(link) ?: return Followed.NotALink
        return try {
            val opens = Intent(Intent.ACTION_VIEW, address.toUri()).addCategory(Intent.CATEGORY_BROWSABLE)
            // Android wants a task of its own for a page that no other page opens.
            page.startActivity(if (page is Activity) opens else opens.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            Followed.Opened
        } catch (_: ActivityNotFoundException) {
            Followed.NoApp
        }
    }

    private companion object {
        /** Android ends an app that puts more than about a megabyte there. */
        const val LONGEST_COPY = 256 * 1024
    }
}

private fun oneThread(name: String) =
    ThreadPoolExecutor(1, 1, 10, TimeUnit.SECONDS, LinkedBlockingQueue()) { work -> Thread(work, name) }.apply { allowCoreThreadTimeOut(true) }
