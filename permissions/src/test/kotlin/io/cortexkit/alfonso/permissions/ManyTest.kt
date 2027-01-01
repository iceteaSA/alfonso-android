@file:OptIn(ExperimentalTestApi::class, InternalComposeTracingApi::class)

package io.cortexkit.alfonso.permissions

import androidx.compose.runtime.Composer
import androidx.compose.runtime.CompositionTracer
import androidx.compose.runtime.InternalComposeTracingApi
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.neverEqualPolicy
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.bridge.AboutPermission
import io.cortexkit.alfonso.bridge.PermissionTrouble
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** 2,000 permissions of one holder. What counts is the work and not the time, because that's the same on every computer. */
class ManyTest : ScreenTest() {
    /** How many cards were composed. The compiler puts a mark at the beginning of each function that isn't skipped. */
    private var made = 0

    @After
    fun stops() = Composer.setTracer(null)

    private fun counts() = Composer.setTracer(object : CompositionTracer {
        override fun isTraceInProgress() = true
        override fun traceEventStart(key: Int, dirty1: Int, dirty2: Int, info: String) {
            if (info.startsWith("io.cortexkit.alfonso.permissions.PermissionCard ")) made++
        }

        override fun traceEventEnd() {}
    })

    /** Anew each time, as every page of the core is. */
    private fun page(changed: Int? = null) = of(
        // The changed one is as high as before, so that no other card comes into sight for it.
        List(MANY) { permission("p$it", "Permission $it", if (it == changed) "Use it to buy prints" else "Use it to order prints", place(home), place(studio)) },
    )

    @Test
    fun `only the cards that come into sight are made, and a new page makes only what has changed`() {
        counts()
        var shown by mutableStateOf(page(), neverEqualPolicy())
        screen({ HolderScreen(shown, faces[juniper], null, {}, {}) }) {
            val first = made
            assertTrue("the first screen: $first", first in 5..12)
            repeat(10) { onRoot().performTouchInput { swipeUp(startY = height * 0.8f, endY = height * 0.2f, durationMillis = 100) } }
            waitForIdle()
            val place = (0 until MANY).first { at -> runCatching { onNodeWithText("Permission $at").assertExists() }.isSuccess }
            assertTrue("it was scrolled: $place", place > 20)
            // One screen more than what has gone by: the list makes the next ones ready before they are seen.
            assertTrue("$made cards for $place that went by", made <= place + 2 * first)

            made = 0
            shown = page()
            waitForIdle()
            assertEquals("the same page again", 0, made)
            shown = page(changed = place + 1)
            waitForIdle()
            assertEquals("one is another one", 1, made)
            shown = page(changed = MANY - 1)
            waitForIdle()
            assertEquals("the one from before is itself again, and the other is out of sight", 2, made)
        }
    }

    @Test
    fun `a reason on one card makes no other one anew`() {
        counts()
        var reasons by mutableStateOf(Reasons(emptyList(), null), neverEqualPolicy())
        // The list ends with the page, so a card that grows moves none into sight.
        val shown = of(List(4) { permission("p$it", "Permission $it", null, place(home)) })
        screen({ HolderScreen(shown, faces[juniper], null, {}, {}, reasons) }) {
            fun one() = Reasons(listOf(PermissionTrouble(AboutPermission.Place(RowKey("p2"), home.key), ReasonsTest.damaged)), null)
            made = 0
            reasons = one()
            waitForIdle()
            assertEquals("the one that it's about", 1, made)
            reasons = one()
            waitForIdle()
            assertEquals("the same reason again", 1, made)
        }
    }

    private companion object {
        const val MANY = 2_000
    }
}
