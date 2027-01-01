package io.cortexkit.alfonso

import android.app.job.JobInfo
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class WaitsJobTest {
    @Test
    @Suppress("DEPRECATION") // This getter reads the network type that JobScheduler uses on older Android versions too.
    fun aDepartureOnlyJobRequiresANetwork() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val job = waitsJob(context, Content(emptyMap(), departure = true)).build()
        assertEquals(JobInfo.NETWORK_TYPE_ANY, job.networkType)
    }
}
