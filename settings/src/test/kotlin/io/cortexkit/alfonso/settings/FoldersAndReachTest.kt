@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.PagesInWords
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.approval.PathStep
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.causes.Trouble as Cause
import io.cortexkit.alfonso.bridge.features.FolderRowTrouble
import io.cortexkit.alfonso.bridge.features.FolderTappedTrouble
import io.cortexkit.alfonso.bridge.features.FoldersPage
import io.cortexkit.alfonso.bridge.features.OnFolders
import io.cortexkit.alfonso.bridge.features.OnReach
import io.cortexkit.alfonso.bridge.features.ReachAt
import io.cortexkit.alfonso.bridge.features.ReachPage
import io.cortexkit.alfonso.bridge.folders.Kind
import io.cortexkit.alfonso.bridge.folders.NotNow
import io.cortexkit.alfonso.bridge.folders.Page as Folders
import io.cortexkit.alfonso.bridge.folders.Row
import io.cortexkit.alfonso.bridge.folders.RowKey
import io.cortexkit.alfonso.bridge.folders.Sheet
import io.cortexkit.alfonso.bridge.folders.SheetId
import io.cortexkit.alfonso.bridge.folders.SheetState
import io.cortexkit.alfonso.bridge.folders.State
import io.cortexkit.alfonso.bridge.folders.Tapped
import io.cortexkit.alfonso.bridge.folders.TappedState
import io.cortexkit.alfonso.bridge.folders.Trouble
import io.cortexkit.alfonso.bridge.folders.Why
import io.cortexkit.alfonso.bridge.reach.Because
import io.cortexkit.alfonso.bridge.reach.GroupPage
import io.cortexkit.alfonso.bridge.reach.GroupRow
import io.cortexkit.alfonso.bridge.reach.Is
import io.cortexkit.alfonso.bridge.reach.Page as Reached
import io.cortexkit.alfonso.bridge.reach.Reading
import io.cortexkit.alfonso.bridge.reach.ServicePage
import io.cortexkit.alfonso.bridge.reach.ServiceRow
import io.cortexkit.alfonso.bridge.reach.Stands
import io.cortexkit.alfonso.bridge.reach.Thing
import io.cortexkit.alfonso.bridge.reach.Title
import io.cortexkit.alfonso.bridge.reach.Trouble as NoReach
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.TroubleActions
import org.junit.Assert.assertEquals
import org.junit.Test

/** The folders of a computer, and what this phone may use there. */
class FoldersAndReachTest : ScreenTest() {
    private fun path(path: String) = path.split(Regex("(?<=/)")).map { PathStep(listOf(Part.Words(it))) }
    private fun row(name: String, path: String, state: State, why: Why? = null) = Row(madeByCore<RowKey, String>("$name $path"), listOf(Part.Words(name)), path(path), state, why)

    private val garden = row("Garden", "/Users/mila/garden", State.ToApprove)
    private val its = Folders(
        studioKey, listOf(row("Harbour", "/Users/mila/harbour", State.Approved)),
        listOf(row("Harbour walk", "/Users/mila/harbour/walk", State.Approved), garden, row("Old maps", "/Volumes/Backup/maps", State.CannotVerify)),
        nothing = false, isReading = false, trouble = null, unreadable = 0, tapped = emptyList(), wasChanged = false, sheet = null,
    )
    private val none = its.copy(workspaces = emptyList(), projects = emptyList())
    private fun plain(its: Folders, isStarting: Boolean = false) = PagesInWords().folders(its, studioName, isStarting)

    /** The page with the sentences that the core has for what stands on it by now, in the language of the phone. */
    @Composable
    private fun Shown(page: FoldersPage, does: (OnFolders) -> Unit = {}, back: () -> Unit = {}, actions: TroubleActions? = null) {
        val language = LocalConfiguration.current.locales[0].toLanguageTag()
        val worded = remember(page, language) { page.run { copy(words = PagesInWords(language).folders(its, on, isStarting, isExplained = trouble != null).words) } }
        FoldersScreen(worded, does, back, actions)
    }

    private fun folders(its: Folders, isStarting: Boolean = false): @Composable () -> Unit = { Shown(plain(its, isStarting), {}, {}) }

    @Test
    fun folders() {
        looks("178-folders", Display.all, content = folders(its))
        looks("178-folders-coming", content = folders(none.copy(isReading = true)))
        looks("178-folders-starting", content = folders(none.copy(trouble = Trouble.NotOffered), isStarting = true))
        looks("178-folders-none", content = folders(none.copy(nothing = true)))
        for (trouble in Trouble.entries) looks("178-folders-${trouble.name.lowercase()}", content = folders((if (trouble == Trouble.NoAnswer) its else none).copy(trouble = trouble)))
        val every = listOf(
            row("Waits", "/Users/mila/waits", State.Waiting), row("Is read", "/Users/mila/is-read", State.Reading), row("Computer away", "/Users/mila/away", State.NotNow(NotNow.Away)),
            row("Too old", "/Users/mila/old", State.NotNow(NotNow.NotOffered)), row("Not read", "/Users/mila/not-read", State.NotNow(NotNow.NotRead), Why.NotConfirmed),
            row("Declined", "/Users/mila/declined", State.ToApprove, Why.Declined),
            Row(madeByCore<RowKey, String>("no name"), emptyList(), listOf(PathStep(listOf(Part.Words("/Users/mila/print"), Part.Code("\\u200b"), Part.Words("ed")))), State.ToApprove, null),
        )
        val gone = listOf(
            Tapped(Kind.Project, listOf(Part.Words("Kites")), path("/Users/mila/kites"), TappedState.Ended(Why.Changed)),
            Tapped(Kind.Workspace, listOf(Part.Words("Shore")), path("/Users/mila/shore"), TappedState.Waiting),
        )
        looks("178-folders-every-state", content = folders(none.copy(projects = every, tapped = gone, unreadable = 2, wasChanged = true)))
    }

    private fun line(words: String) = Sentence(Language.English, listOf(Piece.Words(words)))
    private val full = Cause(
        says = line("The disk is full, so Fonsos and Projects can’t save anything."), short = line("The disk is full"), help = line("Free up some space, then try again."),
        doubt = null, reason = null, command = null, link = null, quotes = emptyList(), step = null, canTryAgain = true, code = null, details = null, computer = studioKey.text,
    )
    private val unknown = full.copy(
        says = line("Fonsos and Projects is missing a permission."), short = null, help = null, doubt = line("It may have gone through. Look before you try again."),
        step = Leads.Permissions, code = "folders_on_hold", details = "entorhinal: folders_on_hold\nComputer: studio",
    )
    private val refused = plain(its.copy(trouble = Trouble.Refused)).copy(trouble = full)

    @Test
    fun `why a computer refused`() {
        val quiet = TroubleActions({ _, _ -> }, {}, { false })
        looks("178-folders-refused-reason", listOf(Display.Light, Display.Dark, Display.Large)) { Shown(refused, {}, {}, quiet) }
        looks("178-folders-refused-unknown") { Shown(plain(none.copy(trouble = Trouble.Refused)).copy(trouble = unknown), {}, {}, quiet) }
        val rows = listOf(
            row("Garden", "/Users/mila/garden", State.ToApprove, Why.Refused), row("Shore", "/Users/mila/shore", State.NotNow(NotNow.NotRead), Why.Refused),
            row("Kites", "/Users/mila/kites", State.ToApprove, Why.Refused), row("Declined", "/Users/mila/declined", State.ToApprove, Why.Declined),
        )
        fun gone(name: String) = Tapped(Kind.Project, listOf(Part.Words(name)), path("/Users/mila/${name.lowercase()}"), TappedState.Ended(Why.Refused))
        val page = plain(none.copy(projects = rows, tapped = listOf(gone("Maps"), gone("Boats"))))
        val reasons = page.copy(
            rowTroubles = listOf(FolderRowTrouble(rows[0].key, full), FolderRowTrouble(rows[1].key, unknown)), tappedTroubles = listOf(FolderTappedTrouble(1, full)),
        )
        looks("178-folders-reasons-of-rows", listOf(Display.Light, Display.Large)) { Shown(reasons, {}, {}, quiet) }
    }

    @Test
    fun `a reason on the page can be copied and followed and is tried again with one button`() {
        val heard = ArrayList<Any>()
        val actions = TroubleActions({ step, computer -> heard += step to computer }, {}, { heard += it; true })
        fun page(page: FoldersPage): @Composable () -> Unit = { Shown(page, { heard += it }, {}, actions) }
        val unread = plain(none.copy(trouble = Trouble.Refused)).copy(trouble = unknown)
        screen(page(unread)) {
            onNodeWithText("Copy details").performTouchInput { click() }
            onNodeWithText("Copied").assertExists()
            onNodeWithText("Open Permissions").performTouchInput { click() }
            onNodeWithContentDescription("folders_on_hold").assertExists()
            onNodeWithText("refused to show", substring = true).assertDoesNotExist()
            assertEquals(listOf<Any>("entorhinal: folders_on_hold\nComputer: studio", Leads.Permissions to studioKey.text), heard)
        }
        heard.clear()
        screen(page(refused)) {
            // Exactly one, although the reason says that it can be tried again.
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf<Any>(OnFolders.Look), heard)
        }
        // A list that was empty before is refused now, and the reason isn't lost.
        screen(page(refused.copy(its = none.copy(nothing = true, trouble = Trouble.Refused)))) {
            onNodeWithContentDescription("The disk is full", substring = true).assertExists()
            onNodeWithText("No folders.").assertExists()
        }
    }

    @Test
    fun `a reason on a row has no button and never stands on the sheet`() {
        val row = garden.copy(why = Why.Refused)
        val quiet = TroubleActions({ _, _ -> }, {}, { false })
        val page = plain(none.copy(projects = listOf(row))).copy(rowTroubles = listOf(FolderRowTrouble(row.key, unknown)))
        screen({ Shown(page, {}, {}, quiet) }) {
            onNodeWithText("It may have gone through.", substring = true).assertExists()
            onNodeWithContentDescription("folders_on_hold", substring = true).assertDoesNotExist()
            for (button in listOf("Open Permissions", "Copy details", "Try again")) onNodeWithText(button).assertDoesNotExist()
        }
        looks("178a-approve-after-reason") { Shown(page.copy(its = page.its.copy(sheet = sheet(SheetState.Ready))), {}, {}, quiet) }
    }

    private fun sheet(state: SheetState) = Sheet(madeByCore<SheetId, Long>(3L), Kind.Project, listOf(Part.Words("Garden")), path("/Users/mila/garden/2026/drawings-and-photos"), state)

    @Test
    fun `approving a folder`() {
        looks("178a-approve", Display.all, content = folders(its.copy(sheet = sheet(SheetState.Ready))))
        for (state in SheetState.entries - SheetState.Ready) looks("178a-approve-${state.name.lowercase()}", content = folders(its.copy(sheet = sheet(state))))
        val hidden = sheet(SheetState.Ready).copy(path = listOf(PathStep(listOf(Part.Words("/Users/"))), PathStep(listOf(Part.Words("mi"), Part.Code("\\u200b"), Part.Words("la/gar"), Part.Code("\\u200b"), Part.Words("den")))))
        looks("178a-approve-unseen-characters", content = folders(its.copy(sheet = hidden)))
    }

    private fun service(id: String, title: String, stands: Stands?) = ServiceRow(id, Title.Words(title), stands)
    private val sure = Reading(false, now, null, 0)
    private val services = Reached(
        studioKey,
        listOf(
            service("prefrontal", "Agent Coordination", Stands.AllOn), service("occipital", "Chat Views", Stands.AllOn), service("cingulate", "Approvals", Stands.AllOn),
            service("claustrum", "Credential Vault", Stands.SomeOn), service("thalamus", "Service Connections", Stands.AllOn), service("aft", "Agent Foundational Toolkit", Stands.ViewOnly),
            service("tide-notes", "Tide notes", Stands.Off), ServiceRow("x-relay", Title.Code("x-relay"), null),
        ),
        sure,
    )
    private val reach = ReachPage(studioName, false, ReachAt.Services, services, null, null)
    private val things = listOf(
        Thing("a", Title.Words("Read the board"), "The lanes of a Fonso and what is in them.", Is.On), Thing("b", Title.Words("Create a Fonso"), null, Is.Off),
        Thing("c", Title.Words("Speak a reply"), "Out loud.", Is.NotThere(Because.Needs(Title.Words("Voice and Media"), 2))),
        Thing("d", Title.Words("Write a note"), "On the tide.", Is.NotThere(Because.NotRunning(Title.Words("Tide notes")))),
        Thing("e", Title.Code("board.export_v2"), null, Is.NotThere(Because.OnlyInRelease)), Thing("f", Title.Words("Something new"), null, Is.NotThere(Because.NotSaid)),
        Thing("g", Title.Words("A word from tomorrow"), "Nobody here knows how it stands.", Is.NotKnown),
    )
    private val atService = reach.copy(
        at = ReachAt.Service("prefrontal"),
        service = ServicePage(Title.Words("Agent Coordination"), false, listOf(GroupRow("boards", Title.Words("Boards"), "What Fonsos work on.", Stands.SomeOn)), things.take(2), sure),
    )
    private val atGroup = atService.copy(at = ReachAt.Group("prefrontal", "boards"), group = GroupPage(Title.Words("Boards"), false, things, sure))
    private fun reached(page: ReachPage?): @Composable () -> Unit = { ReachScreen(page, {}, {}) }

    @Test
    fun reach() {
        looks("179-reach", Display.all, content = reached(reach))
        looks("179-reach-coming", content = reached(null))
        looks("179-reach-old", content = reached(reach.copy(its = services.copy(reading = Reading(false, now - HOUR, NoReach.NoAnswer, 3)))))
        for (trouble in NoReach.entries) looks("179-reach-${trouble.name.lowercase()}", content = reached(reach.copy(its = Reached(studioKey, null, Reading(false, null, trouble, 0)))))
        looks("179-reach-starting", content = reached(reach.copy(isStarting = true, its = Reached(studioKey, null, Reading(false, null, NoReach.NotOffered, 0)))))
        looks("179-reach-nothing", content = reached(reach.copy(its = services.copy(services = emptyList()))))
        looks("179a-service", Display.all, content = reached(atService))
        looks("179a-service-gone", content = reached(atService.copy(service = atService.service!!.copy(isGone = true, groups = emptyList(), things = emptyList()))))
        looks("179b-group", Display.all, content = reached(atGroup))
    }

    @Test
    fun `each thing to press`() {
        val heard = ArrayList<Any>()
        fun page(its: Folders): @Composable () -> Unit = { Shown(plain(its), { heard += it }, { heard += "back" }) }
        screen(page(its)) {
            onNodeWithText("Garden").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf(OnFolders.Press(garden.key), "back"), heard)
        }
        heard.clear()
        screen(page(none.copy(trouble = Trouble.NoAnswer))) {
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf<Any>(OnFolders.Look), heard)
        }
        for ((words, expected) in listOf("Approve" to OnFolders.Approve(madeByCore<SheetId, Long>(3L)), "Cancel" to OnFolders.Dismiss)) {
            heard.clear()
            screen(page(its.copy(sheet = sheet(SheetState.Ready)))) {
                mainClock.advanceTimeBy(1_000)
                onNodeWithText(words).performTouchInput { click() }
                assertEquals(listOf<Any>(expected), heard)
            }
        }
        // Only what the list said after the tap can be approved.
        heard.clear()
        screen(page(its.copy(sheet = sheet(SheetState.Reading)))) {
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Approve").performTouchInput { click() }
            assertEquals(emptyList<Any>(), heard)
        }
    }

    @Test
    fun `from a service to a group and back`() {
        fun taps(page: ReachPage, words: String?, expected: Any) {
            val heard = ArrayList<Any>()
            screen({ ReachScreen(page, { heard += it }, { heard += "back" }) }) {
                if (words == null) onNodeWithContentDescription("Back").performTouchInput { click() } else onNodeWithText(words).performTouchInput { click() }
                assertEquals(listOf(expected), heard)
            }
        }
        taps(reach, "Agent Coordination", OnReach.GoTo(ReachAt.Service("prefrontal")))
        taps(atService, "Boards", OnReach.GoTo(ReachAt.Group("prefrontal", "boards")))
        taps(atGroup, null, OnReach.GoTo(ReachAt.Service("prefrontal")))
        taps(atService, null, OnReach.GoTo(ReachAt.Services))
        taps(reach, null, "back")
        taps(reach.copy(its = Reached(studioKey, null, Reading(false, null, NoReach.Unreadable, 0))), "Try again", OnReach.Look)
    }
}
