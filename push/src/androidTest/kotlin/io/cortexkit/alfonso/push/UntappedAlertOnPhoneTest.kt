package io.cortexkit.alfonso.push

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.cortexkit.alfonso.bridge.alerts.Target
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

/**
 * The other half of `aTapSurvivesTheEndOfTheProcessBeforeItsPageOpens`: the same end of the process, but nobody has tapped before it. Only
 * when this one opens its page is it the tap that was lost, and not the ticket.
 */
@RunWith(AndroidJUnit4::class)
class UntappedAlertOnPhoneTest {
    @Test
    fun anAlertThatNobodyTappedStillOpensAfterTheEndOfTheProcess() {
        val saved = File(app.cacheDir, "untapped-alert")
        allow()
        seeEverything()
        when (InstrumentationRegistry.getArguments().getString("alfonsoTapPhase")) {
            "before" -> {
                openPage()
                waitUntil("the core") { app.core.pages.home.value != null }
                leavePage()
                clearAll()
                prepareAlerts()
                openPage()
                app.alerts.arrived(question("untapped", at = System.currentTimeMillis()))
                saved.writeText(checkNotNull(one("untapped").notification.extras.getString(TICKET)))
                clearAll()
            }
            "after" -> {
                assertTrue("the first phase has left a ticket", saved.exists())
                openPage("--es $TICKET ${saved.readText()}")
                waitUntil("the page of the alert that nobody had tapped") {
                    StartPage.opened.any { (it as? Target.Question)?.id?.text == "untapped" }
                }
                leavePage()
            }
            else -> assumeTrue("run the before and after phases separately", false)
        }
    }

    private companion object {
        const val TICKET = "io.cortexkit.alfonso.ticket"
    }
}
