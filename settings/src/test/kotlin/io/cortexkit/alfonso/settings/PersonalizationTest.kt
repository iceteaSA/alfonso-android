@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertContentDescriptionContains
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelected
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.features.OnProfile
import io.cortexkit.alfonso.bridge.features.ProfilePage
import io.cortexkit.alfonso.bridge.profile.Change
import io.cortexkit.alfonso.bridge.profile.Known
import io.cortexkit.alfonso.bridge.profile.LineOfReplyLength
import io.cortexkit.alfonso.bridge.profile.LineOfTechnical
import io.cortexkit.alfonso.bridge.profile.LineOfText
import io.cortexkit.alfonso.bridge.profile.Lines
import io.cortexkit.alfonso.bridge.profile.Locked
import io.cortexkit.alfonso.bridge.profile.Page
import io.cortexkit.alfonso.bridge.profile.Place
import io.cortexkit.alfonso.bridge.profile.Problem
import io.cortexkit.alfonso.bridge.profile.ReplyLength
import io.cortexkit.alfonso.bridge.profile.SaveId
import io.cortexkit.alfonso.bridge.profile.Saved
import io.cortexkit.alfonso.bridge.profile.SavedEnd
import io.cortexkit.alfonso.bridge.profile.Scope
import io.cortexkit.alfonso.bridge.profile.ScopeKind
import io.cortexkit.alfonso.bridge.profile.Technical
import io.cortexkit.alfonso.bridge.profile.ValueOfReplyLength
import io.cortexkit.alfonso.bridge.profile.ValueOfTechnical
import io.cortexkit.alfonso.bridge.profile.ValueOfText
import io.cortexkit.alfonso.bridge.profile.What
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.ProfileWords
import org.junit.Assert.assertEquals
import org.junit.Test

/** What every Fonso knows about the person, and saving it. */
class PersonalizationTest : ScreenTest() {
    private fun text(value: String?) = LineOfText(if (value == null) ValueOfText.NotSet else ValueOfText.Is(value), false)

    private val lines = Lines(
        text("Mila Brandt"), text("Mila"), text("she/her"), LineOfTechnical(ValueOfTechnical.Is(Technical.Everyday), false),
        LineOfReplyLength(ValueOfReplyLength.Is(ReplyLength.Concise), false), text("Europe/Madrid"), 2,
    )
    private val its = Page(lines, null, null, null, emptyList())
    private val harbour = Scope(ScopeKind.Workspace, "ws_harbour")
    private val known = Known(
        listOf(
            Place(harbour, "Harbour", text("I know every path along the shore."), null), Place(Scope(ScopeKind.Project, "p_walk"), "Harbour walk", text("I’m new to printing."), null),
            Place(Scope(ScopeKind.Project, "p_garden"), "Garden", text(null), Locked.NoneOfItsComputers),
            Place(Scope(ScopeKind.Project, "0f3d9a77-old-maps"), null, text("Maps before 1950."), null),
        ),
        isReading = false, notRead = emptyList(), away = emptyList(),
    )
    private val words = ProfileWords { if (it == studioKey) studioName else ComputerName("home-pc", null) }
    private val zones = Zones("Europe/Madrid", listOf("Africa/Cairo", "America/New_York", "Asia/Tokyo", "Europe/Berlin", "Europe/Madrid"))

    private fun profile(its: Page = this.its, known: Known? = null, zones: Zones? = this.zones): @Composable () -> Unit =
        { ProfileScreen(ProfilePage(its, known), 1, words, zones, {}, {}) }

    @Test
    fun personalization() {
        looks("177-personalization", Display.all, content = profile())
        looks("177-personalization-coming") { ProfileScreen(null, 1, words, null, {}, {}) }
        looks("177-personalization-no-computer", content = profile(its.copy(locked = Locked.NoComputer)))
        looks("177-personalization-not-read", content = profile(its.copy(lines = null, notRead = listOf(studioKey))))
        looks("177-personalization-maybe-old", content = profile(its.copy(notRead = listOf(studioKey, homeKey))))
        val saving = lines.copy(name = text("Mila Brandt").copy(isSaving = true), called = text(null), technical = LineOfTechnical(ValueOfTechnical.NotKnown, false))
        looks("177-personalization-saving", content = profile(its.copy(lines = saving, locked = Locked.Saving, saving = SaveId(4))))
    }

    /** Draws what stands there after some taps. */
    private fun after(name: String, vararg taps: String, displays: List<Display> = listOf(Display.Light), page: @Composable () -> Unit) =
        looks(name, displays, before = {
            for (words in taps) {
                onNode(hasScrollToNodeAction()).performScrollToNode(hasText(words))
                tap(words)
            }
        }, content = page)

    @Test
    fun `the sheets behind the rows`() {
        after("177a-name", "Your name", displays = Display.all, page = profile())
        after("177a-technical", "How technical you are", displays = Display.all, page = profile())
        after("177a-length", "Reply length", page = profile())
        after("177b-zone", "Time zone", displays = Display.all, page = profile())
        after("177b-zone-coming", "Time zone", page = profile(zones = null))
        after("177c-known", "What you know", displays = Display.all, page = profile(known = known))
        after("177c-known-coming", "What you know", page = profile(known = Known(emptyList(), true, emptyList(), emptyList())))
        after("177c-known-none", "What you know", page = profile(known = Known(emptyList(), false, emptyList(), emptyList())))
        after("177c-known-some-missing", "What you know", page = profile(known = known.copy(notRead = listOf(studioKey), away = listOf(homeKey))))
        after("177d-known-place", "What you know", "Harbour", page = profile(known = known))
    }

    @Test
    fun `only one time zone is marked as chosen`() = screen(profile()) {
        tap("Time zone")
        onAllNodes(isSelected()).assertCountEquals(1)
        onNode(isSelected()).assertTextContains("Use this phone’s time zone")
        onNodeWithContentDescription("Asia/Tokyo").performTouchInput { click() }
        waitForIdle()
        onNode(isSelected()).assertContentDescriptionContains("Asia/Tokyo")
    }

    /** A page with the core's part in it: what the person saves comes back with an end. */
    private inner class Played {
        var page by mutableStateOf(ProfilePage(its, known))
        var number by mutableLongStateOf(1)
        val heard = ArrayList<OnProfile>()

        fun saving() {
            page = page.copy(its = page.its.copy(saving = SaveId(9), locked = Locked.Saving))
        }

        fun ends(what: What, end: SavedEnd, id: Long = 9) {
            page = page.copy(its = page.its.copy(saving = null, locked = null, saved = Saved(SaveId(id), what, end)))
        }
    }

    private fun plays(does: suspend AndroidComposeUiTest<ComponentActivity>.(Played) -> Unit) {
        val played = Played()
        screen({ ProfileScreen(played.page, played.number, words, zones, { played.heard += it }, {}) }) { does(played) }
    }

    private fun AndroidComposeUiTest<ComponentActivity>.tap(words: String) {
        onNodeWithText(words).performTouchInput { click() }
        mainClock.advanceTimeBy(600)
        waitForIdle()
    }

    @Test
    fun `a text is saved, and its sheet closes when a computer has it`() = plays { played ->
        tap("Your name")
        onNode(hasSetTextAction()).performTextReplacement("Mila B.")
        tap("Save")
        played.saving()
        waitForIdle()
        onNodeWithText("Save").assertExists()
        played.ends(What.Name, SavedEnd.Done)
        mainClock.advanceTimeBy(600)
        waitForIdle()
        onNodeWithText("Save").assertDoesNotExist()
        assertEquals(listOf<OnProfile>(OnProfile.Save(Change.Name("Mila B."))), played.heard)
    }

    @Test
    fun `leaving personalization asks about changed text and choices but does not save them`() = plays { played ->
        fun back() {
            waitForIdle()
            runOnUiThread { checkNotNull(activity).onBackPressedDispatcher.onBackPressed() }
            mainClock.advanceTimeBy(600)
        }
        tap("Your name")
        back()
        onNodeWithText("Save").assertDoesNotExist()
        tap("Your name")
        onNode(hasSetTextAction()).performTextReplacement("Mila B.")
        back()
        onNodeWithText("Discard your changes?").assertExists()
        tap("Keep editing")
        onNodeWithText("Mila B.").assertExists()
        onNode(hasSetTextAction()).performTextReplacement("Mila Brandt")
        back()
        onNodeWithText("Save").assertDoesNotExist()

        for ((row, choice) in listOf("Reply length" to "Detailed", "How technical you are" to "Computer-savvy")) {
            tap(row)
            back()
            onNodeWithText("Save").assertDoesNotExist()
            tap(row)
            tap(choice)
            back()
            tap("Keep editing")
            back()
            tap("Discard")
            onNodeWithText("Save").assertDoesNotExist()
        }

        tap("Time zone")
        back()
        onNodeWithText("Save").assertDoesNotExist()
        tap("Time zone")
        onNodeWithContentDescription("America/New York").performTouchInput { click() }
        back()
        tap("Keep editing")
        back()
        tap("Discard")
        onNodeWithText("Save").assertDoesNotExist()
        assertEquals(emptyList<OnProfile>(), played.heard)
    }

    @Test
    fun `what is wrong with a text stands there until it's another one`() = plays { played ->
        tap("Pronouns")
        tap("Save")
        played.ends(What.Pronouns, SavedEnd.Problem(Problem.TooLong(32)))
        waitForIdle()
        onNodeWithText("Use at most 32 characters.").assertExists()
        onNode(hasSetTextAction()).performTextInput("x")
        waitForIdle()
        onNodeWithText("Use at most 32 characters.").assertDoesNotExist()
        // The same end again, for another save.
        tap("Save")
        played.ends(What.Pronouns, SavedEnd.NotConfirmed, id = 10)
        waitForIdle()
        onNodeWithText("This change couldn’t be confirmed.").assertExists()
        assertEquals(2, played.heard.size)
    }

    @Test
    fun `the sheet closes when a new core knows nothing of the save`() = plays { played ->
        tap("Your name")
        tap("Save")
        played.number = 2
        mainClock.advanceTimeBy(600)
        waitForIdle()
        onNodeWithText("Save").assertDoesNotExist()
    }

    @Test
    fun `a choice, a zone and what somebody knows`() = plays { played ->
        tap("Reply length")
        tap("Detailed")
        tap("Save")
        played.ends(What.ReplyLength, SavedEnd.Done, id = 1)
        mainClock.advanceTimeBy(600)
        waitForIdle()
        tap("Time zone")
        onNode(hasSetTextAction()).performTextInput("new y")
        waitForIdle()
        // TalkBack gets the name without the signs at which it can be broken.
        onNodeWithContentDescription("Asia/Tokyo").assertDoesNotExist()
        onNodeWithContentDescription("America/New York").performTouchInput { click() }
        tap("Save")
        played.ends(What.TimeZone, SavedEnd.Done, id = 2)
        mainClock.advanceTimeBy(600)
        waitForIdle()
        tap("What you know")
        tap("Harbour")
        onNode(hasSetTextAction()).performTextReplacement("Every path.")
        tap("Save")
        played.ends(What.Knows(harbour), SavedEnd.Done, id = 3)
        mainClock.advanceTimeBy(600)
        waitForIdle()
        onNodeWithContentDescription("Back").performTouchInput { click() }
        waitForIdle()
        assertEquals(
            listOf(
                OnProfile.Save(Change.ReplyLength(ReplyLength.Detailed)), OnProfile.Save(Change.TimeZone("America/New_York")), OnProfile.ShowsKnown(true),
                OnProfile.Save(Change.Knows(harbour, "Every path.")), OnProfile.ShowsKnown(false),
            ),
            played.heard,
        )
    }
}
