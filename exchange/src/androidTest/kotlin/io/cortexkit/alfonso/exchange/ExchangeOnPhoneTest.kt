package io.cortexkit.alfonso.exchange

import android.app.Application
import android.content.ComponentName
import android.content.ContentProvider
import android.content.ContentValues
import android.content.Intent
import android.database.Cursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.cortexkit.alfonso.bridge.NoNotifications
import io.cortexkit.alfonso.bridge.Sizes
import io.cortexkit.alfonso.bridge.startCore
import java.io.File
import java.io.FileNotFoundException
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

class WaitingDocument : ContentProvider() {
    override fun onCreate() = true
    override fun getType(uri: Uri) = "application/octet-stream"
    override fun query(uri: Uri, projection: Array<out String>?, selection: String?, args: Array<out String>?, sort: String?): Cursor? = null
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<out String>?) = 0
    override fun delete(uri: Uri, selection: String?, args: Array<out String>?) = 0

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor {
        entered.countDown()
        release.await(20, TimeUnit.SECONDS)
        throw FileNotFoundException("the provider did not open the document")
    }

    companion object {
        val entered = CountDownLatch(1)
        val release = CountDownLatch(1)
    }
}

@RunWith(AndroidJUnit4::class)
class ExchangeOnPhoneTest {
    @Test
    fun aWaitingDocumentDoesNotBlockSharingText() {
        val phone = InstrumentationRegistry.getInstrumentation()
        val app = phone.targetContext.applicationContext as Application
        val source = File.createTempFile("export", ".txt", app.cacheDir).apply { writeText("a file") }
        val done = CountDownLatch(1)
        try {
            lateinit var exchange: Exchange
            phone.runOnMainSync {
                val core = checkNotNull(startCore(app, "test", NoNotifications, Sizes(96, 72, 48, 250, 148)))
                val component = ComponentName(app.packageName, "UnusedShare")
                exchange = Exchange(app, core, component, false, { component }, { Intent() })
                exchange.saving.at(Uri.parse("content://saves.regression.documents/letter"), source) { done.countDown() }
            }
            assertTrue("the save must be waiting for the document provider", WaitingDocument.entered.await(5, TimeUnit.SECONDS))

            val chooser = CountDownLatch(1)
            phone.runOnMainSync { exchange.givingOut.share("a note", "note.txt") { if (it is GivingOut.Result.Opens) chooser.countDown() } }
            assertTrue("the Share chooser must open while Save still waits", chooser.await(5, TimeUnit.SECONDS))
        } finally {
            WaitingDocument.release.countDown()
            done.await(5, TimeUnit.SECONDS)
            source.delete()
        }
    }
}
