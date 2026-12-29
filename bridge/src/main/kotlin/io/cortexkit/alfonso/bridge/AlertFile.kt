package io.cortexkit.alfonso.bridge

import android.content.Context
import android.util.Log
import io.cortexkit.alfonso.bridge.alerts.Target
import io.cortexkit.alfonso.bridge.alerts.Ticket
import io.cortexkit.alfonso.bridge.bytes.Reader
import io.cortexkit.alfonso.bridge.bytes.write
import java.io.File

/**
 * What an alert needs when it arrives and the app isn't running: the file with the keys, the times and what a tap opens. **No core has to
 * run for it, and none begins by it.** One that does run in this process uses the same file through the same Rust object, so neither of
 * them ever waits for the other's lock.
 *
 * Every function waits for the storage, and for up to two seconds for an old process that still has the file. So none belongs on the main
 * thread. None of them throws: an alert has to show whatever goes wrong.
 */
interface AlertFile {
    /** The key of the file, encrypted with a key that never leaves Android's key store. Null as long as no core has put one there. */
    fun key(): ByteArray?

    /**
     * Says what to do about something that Google has brought.
     *
     * @param onScreen the tags of the app's notifications that are on the screen.
     * @param key what Android has made of [key]. It's only read. Without it a fixed text shows.
     * @param timeOfDay in Unix milliseconds.
     * @return null when the Rust library can't be used at all. Then nobody knows more than that something has come.
     */
    fun arrived(came: Came, onScreen: List<String>, key: ByteArray?, timeOfDay: Long, language: String = "en"): AlertSays?

    /** Remembers what was done with an alert. **Only after it's on the screen or gone:** see [AlertSays.receipt]. */
    fun done(receipt: Long)

    /** Gives what a tap opens without using up the ticket. Null for a ticket that nobody knows, or that was used. */
    fun tap(ticket: Ticket): Target?

    /** Forgets the ticket after its page has opened or is no longer wanted. */
    fun wasOpened(ticket: Ticket)
}

/** The one of this app. It opens nothing yet. [appVersion] is the one that [startCore] gets, too. */
fun alertFile(context: Context, appVersion: String): AlertFile =
    RustAlertFile({ NativeLibrary }, alertsFolder(coreFolder(context)).path, appVersion) { Log.i("alfonso-core", it) }

/** Not in the backup: its files belong to this phone, and their key never leaves it. */
internal fun coreFolder(context: Context) = File(context.noBackupFilesDir, "core")

internal fun alertsFolder(coreFolder: File) = File(coreFolder, "alerts")

internal class RustAlertFile(
    private val library: () -> Library,
    private val folder: String,
    private val appVersion: String,
    private val record: Record,
) : AlertFile {
    override fun key(): ByteArray? = calmly("alertKey") { alertKey(folder, appVersion) }

    override fun arrived(came: Came, onScreen: List<String>, key: ByteArray?, timeOfDay: Long, language: String): AlertSays? = calmly("alert") {
        Reader().alertSays(alert(folder, appVersion, Arrived(came, onScreen, language).write(), key, timeOfDay))
    }

    override fun done(receipt: Long) {
        calmly("alertDone") { alertDone(folder, appVersion, receipt) }
    }

    override fun tap(ticket: Ticket): Target? = calmly("tap") { tap(folder, appVersion, ticket.text.toByteArray())?.let(Reader()::target) }

    override fun wasOpened(ticket: Ticket) {
        calmly("wasOpened") { wasOpened(folder, appVersion, ticket.text.toByteArray()) }
    }

    // Errors, too: the library may not load, or no memory may be left. An alert that ends the process would show nothing.
    private inline fun <T> calmly(name: String, call: Library.() -> T): T? = try {
        library().call()
    } catch (e: Throwable) {
        record.line("$name: ${e.javaClass.name}")
        null
    }
}
