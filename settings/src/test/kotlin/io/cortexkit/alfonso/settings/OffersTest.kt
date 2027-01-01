@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.LocalOffers
import io.cortexkit.alfonso.ui.things.Offers
import org.junit.Assert.assertEquals
import org.junit.Test

/** The rows that lead to a part of the app which not every computer offers. */
class OffersTest : ScreenTest() {
    private val facts = SettingsFacts(AccountCard("mila@harbour.example", "Pixel 8", null, null), Appearance.Light, true, null, canDelete = true, version = "1.0 (12)")

    /** A computer that hasn't said anything lacks nothing, and neither does one that has said its whole list. */
    private fun offers(vararg lacks: AppPart) = Offers(listOf(studioKey), if (lacks.isEmpty()) emptyList() else listOf(Lacks(studioKey, lacks.toList())))

    /** Whether these words are on the page, for a computer that lacks [part], for one that only lacks something else, and for one of which nobody knows anything. */
    private fun isThere(words: String, part: AppPart, other: AppPart, page: @Composable () -> Unit): List<Boolean> = listOf(offers(part), offers(other), offers()).map { offers ->
        var found = false
        screen({ CompositionLocalProvider(LocalOffers provides offers, page) }, Display.Long) { found = onAllNodesWithText(words).fetchSemanticsNodes().isNotEmpty() }
        found
    }
    private val onlyWhereOffered = listOf(false, true, true)

    @Test
    fun `the way to the folders`() = assertEquals(
        onlyWhereOffered, isThere("Folder approvals", AppPart.Folders, AppPart.Personalization) { ComputerScreen(studio, BesideComputer(emptyList(), null, null), {}, {}) },
    )

    @Test
    fun `the page of one computer asks only that one`() {
        val another = Offers(listOf(studioKey, homeKey), listOf(Lacks(homeKey, listOf(AppPart.Folders))))
        screen({ CompositionLocalProvider(LocalOffers provides another) { ComputerScreen(studio, BesideComputer(emptyList(), null, null), {}, {}) } }, Display.Long) {
            onNodeWithText("Folder approvals").assertExists()
        }
    }

    @Test
    fun `the way to what the Fonsos know of the person`() =
        assertEquals(onlyWhereOffered, isThere("Personalization", AppPart.Personalization, AppPart.Folders) { SettingsScreen(facts, {}, {}) })

    @Test
    fun `no row goes away while the page is open`() {
        var offered by mutableStateOf(offers())
        screen({ CompositionLocalProvider(LocalOffers provides offered) { SettingsScreen(facts, {}, {}) } }) {
            offered = offers(AppPart.Personalization)
            waitForIdle()
            onNodeWithText("Personalization").assertExists()
        }
    }
}
