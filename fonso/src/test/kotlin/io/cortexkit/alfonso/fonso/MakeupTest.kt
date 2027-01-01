@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.fonso

import androidx.activity.compose.LocalOnBackPressedDispatcherOwner
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.isToggleable
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.PersonaSource
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.automations.AutomationKey
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.LastRun
import io.cortexkit.alfonso.bridge.automations.Name
import io.cortexkit.alfonso.bridge.automations.NamePart
import io.cortexkit.alfonso.bridge.automations.Offer
import io.cortexkit.alfonso.bridge.automations.Outcome
import io.cortexkit.alfonso.bridge.automations.Reaches
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.TheirWords
import io.cortexkit.alfonso.bridge.features.MadeOn
import io.cortexkit.alfonso.bridge.features.MakeupPage
import io.cortexkit.alfonso.bridge.features.OnMakeup
import io.cortexkit.alfonso.bridge.features.OpenTool
import io.cortexkit.alfonso.bridge.features.Whom
import io.cortexkit.alfonso.bridge.features.MakeupPreviewPage
import io.cortexkit.alfonso.bridge.features.OnMakeupPreview
import io.cortexkit.alfonso.bridge.features.PreviewState
import io.cortexkit.alfonso.bridge.makeup.AbilityNote
import io.cortexkit.alfonso.bridge.makeup.AbilityRow
import io.cortexkit.alfonso.bridge.makeup.Bar
import io.cortexkit.alfonso.bridge.makeup.CantSave
import io.cortexkit.alfonso.bridge.makeup.ChoiceRow
import io.cortexkit.alfonso.bridge.makeup.Clash
import io.cortexkit.alfonso.bridge.makeup.Confirm
import io.cortexkit.alfonso.bridge.makeup.FlowRow
import io.cortexkit.alfonso.bridge.makeup.Frame
import io.cortexkit.alfonso.bridge.makeup.Group
import io.cortexkit.alfonso.bridge.makeup.Hold
import io.cortexkit.alfonso.bridge.makeup.Job
import io.cortexkit.alfonso.bridge.makeup.Key
import io.cortexkit.alfonso.bridge.makeup.Line
import io.cortexkit.alfonso.bridge.makeup.Memory
import io.cortexkit.alfonso.bridge.makeup.Missing
import io.cortexkit.alfonso.bridge.makeup.Need
import io.cortexkit.alfonso.bridge.makeup.NotSaved
import io.cortexkit.alfonso.bridge.makeup.Page
import io.cortexkit.alfonso.bridge.makeup.Place
import io.cortexkit.alfonso.bridge.makeup.PluginNote
import io.cortexkit.alfonso.bridge.makeup.PluginProblem
import io.cortexkit.alfonso.bridge.makeup.PluginRow
import io.cortexkit.alfonso.bridge.makeup.PreviewTab
import io.cortexkit.alfonso.bridge.makeup.Remark
import io.cortexkit.alfonso.bridge.makeup.Role
import io.cortexkit.alfonso.bridge.makeup.RoleFrom
import io.cortexkit.alfonso.bridge.makeup.Row
import io.cortexkit.alfonso.bridge.makeup.RunningFlow
import io.cortexkit.alfonso.bridge.makeup.Said
import io.cortexkit.alfonso.bridge.makeup.SectionRow
import io.cortexkit.alfonso.bridge.makeup.Shortcut
import io.cortexkit.alfonso.bridge.makeup.SignSheet
import io.cortexkit.alfonso.bridge.makeup.Silent
import io.cortexkit.alfonso.bridge.makeup.SilentSource
import io.cortexkit.alfonso.bridge.makeup.SkillRow
import io.cortexkit.alfonso.bridge.makeup.SkillWish
import io.cortexkit.alfonso.bridge.makeup.Source
import io.cortexkit.alfonso.bridge.makeup.Starts
import io.cortexkit.alfonso.bridge.makeup.State
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.makeup.Tap
import io.cortexkit.alfonso.bridge.makeup.ToolPage
import io.cortexkit.alfonso.bridge.makeup.ToolRow
import io.cortexkit.alfonso.bridge.makeup.Use
import io.cortexkit.alfonso.bridge.makeup.Way
import io.cortexkit.alfonso.bridge.makeup.WhyNotSaved
import io.cortexkit.alfonso.bridge.permissions.ComputerName as SheetComputer
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.NotSigned
import io.cortexkit.alfonso.bridge.permissions.QuestionId as SheetId
import io.cortexkit.alfonso.bridge.permissions.Sheet
import io.cortexkit.alfonso.bridge.permissions.SheetPart
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.bridge.permissions.SignedChange
import io.cortexkit.alfonso.bridge.signed.Computer
import io.cortexkit.alfonso.bridge.signed.PermissionLine
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

/** The page about what a Fonso is made of: its tools, what isn't saved yet, and the way out. */
class MakeupTest : ScreenTest() {
    private fun heading(group: Group, count: Long?, on: Long? = null) = Line(Key.Group(group), Row.Group(count, on))
    private fun tool(tag: String, name: String, summary: String, isOn: Boolean?, way: Way? = null, isLocked: Boolean = false, isChanged: Boolean = false, state: State = State.Fine) =
        Line(Key.Tool(tag), Row.Tool(ToolRow(name, summary, isOn, isLocked, !isLocked && state == State.Fine, isChanged, way, null, state, "cingulate")))

    private val tools = Page(
        Tab.Tools,
        listOf(
            heading(Group.Tools(Need.Mandatory), 3),
            tool("basics", "Agent basics", "Talks to you, asks you, keeps its board.", true, Way.Direct, isLocked = true),
            tool("notes", "Notes and memory", "Remembers what matters for the project.", true, Way.Direct, isLocked = true),
            tool("files", "Files", "Reads and changes files in the project.", true, Way.Direct, isLocked = true),
            heading(Group.Tools(Need.Recommended), 6),
            tool("code", "Code search", "Finds code by text, pattern or meaning.", true, Way.Direct),
            tool("web", "Web search", "Looks something up on the web.", true, Way.Pinned, isChanged = true),
            tool("browser", "Browser", "Opens pages, reads them and acts on them.", false, isChanged = true),
            tool("programs", "Programs", "Runs short programs that call its tools.", true, Way.Search),
            tool("printer", "Printer", "Prints what lies in the project.", true, Way.Search, state = State.ProviderDown),
            tool("newer", "Tide gauge", "Reads the gauge at the harbour.", null, state = State.Other("resting")),
        ),
    )
    private val frame = Frame(Tab.entries, Place.Here, null, null, isOpen = true)
    private val bar = Bar(2, null, emptyList(), canSave = true, cantSave = emptyList(), endsElsewhere = 0, isSaving = false, needsCheck = false, canLeave = true)
    private val page = MakeupPage(
        Whom(FonsoId("juniper"), "Juniper", Face("juniper.png", Rgb(0x4f9c8a))), PersonaInfo("SWE head", PersonaSource.BuiltIn), null, MadeOn(ComputerName("studio", null), Reach.Answering), null, frame, tools, null, bar, null, null,
        emptyList(), emptyList(), refused = emptyList(), draft = null,
    )

    private fun shows(page: MakeupPage?, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit = { MakeupScreen(page, Means.Fingerprint, { heard += it }, { heard += it }) }

    @Test
    fun tools() {
        looks("124-tools", Display.all, content = shows(page))
        looks("124-tools-help", before = { onNodeWithText("How tools work").performTouchInput { click() } }, content = shows(page.copy(bar = bar.copy(changes = 0))))
        looks("124-tools-silent", content = shows(page.copy(frame = frame.copy(silent = Silent(now - 3_600_000), isOpen = false), bar = bar.copy(hold = Hold.Silent, canSave = false))))
        looks("124-tools-elsewhere", content = shows(page.copy(frame = frame.copy(place = Place.Elsewhere, isOpen = false), bar = bar.copy(changes = 0))))
        looks("124-tools-not-yet", content = shows(page.copy(frame = null, rows = null, bar = null)))
    }

    @Test
    fun saving() {
        looks("124-saving", content = shows(page.copy(frame = frame.copy(isOpen = false), bar = bar.copy(isSaving = true, canSave = false, canLeave = false))))
        looks("124-saved", content = shows(page.copy(bar = bar.copy(changes = 0, said = listOf(Said.Saved)))))
        looks("124-changed-meanwhile", content = shows(page.copy(bar = bar.copy(said = listOf(Said.Changed, Said.FellOut(listOf("Printer")))))))
    }

    @Test
    fun discard() = looks("132-discard", Display.all, before = { onNodeWithContentDescription("Back").performTouchInput { click() } }, content = shows(page))

    @Test
    fun `the box changes a tool, and the rest of the row opens it`() {
        val heard = ArrayList<Any>()
        screen(shows(page, heard)) {
            onNode(hasContentDescription("Browser") and isToggleable()).performTouchInput { click() }
            onNodeWithText("Code search").performTouchInput { click() }
            onNodeWithText("Files").performTouchInput { click() }
            onNodeWithText("Skills").performTouchInput { click() }
            onNodeWithText("Save").performTouchInput { click() }
            assertEquals(
                listOf<Any>(OnMakeup.Changes(Tap.Tool("browser", true)), OnMakeup.OpensTool("code"), OnMakeup.OpensTool("files"), OnMakeup.Shows(Tab.Skills), OnMakeup.Save), heard,
            )
        }
    }

    /** The back gesture of Android goes the same way as the button. */
    @Test
    fun `nobody leaves with something unsaved without being asked`() {
        val heard = ArrayList<Any>()
        var back = {}
        screen({
            val owner = LocalOnBackPressedDispatcherOwner.current
            back = { owner?.onBackPressedDispatcher?.onBackPressed() }
            shows(page, heard)()
        }) {
            runOnUiThread { back() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(emptyList<Any>(), heard)
            onNodeWithText("Keep editing").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(emptyList<Any>(), heard)
            onNodeWithContentDescription("Back").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Discard").performTouchInput { click() }
            assertEquals(listOf<Any>(OnMakeup.Discard, ToMakeup.Back), heard)
        }
    }

    @Test
    fun `cancel gives up the changes and stays`() {
        val heard = ArrayList<Any>()
        screen(shows(page, heard)) {
            onNodeWithText("Cancel").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Discard").performTouchInput { click() }
            assertEquals(listOf<Any>(OnMakeup.Discard), heard)
        }
    }

    @Test
    fun `without changes back leads away at once, and during a save not at all`() {
        val heard = ArrayList<Any>()
        screen(shows(page.copy(bar = bar.copy(changes = 0)), heard)) {
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf<Any>(ToMakeup.Back), heard)
        }
        heard.clear()
        screen(shows(page.copy(bar = bar.copy(isSaving = true, canLeave = false)), heard)) {
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(emptyList<Any>(), heard)
        }
    }

    // ---- The other tabs ----

    private fun on(tab: Tab, lines: List<Line>, changes: Long = 0) = page.copy(rows = Page(tab, lines), bar = bar.copy(changes = changes))

    private fun flow(id: String, name: String, isOn: Boolean, purpose: String? = null, isLocked: Boolean = false, isChanged: Boolean = false, active: Long? = null, notSaved: NotSaved? = null, comesWith: String? = null) =
        Line(Key.Flow(id), Row.Flow(FlowRow(name, null, purpose, isOn, isLocked, !isLocked, isChanged, null, false, State.Fine, null, comesWith, active, false, notSaved)))

    private val flows = listOf(
        heading(Group.Active, 2), Line(Key.Running("f1"), Row.Running(RunningFlow("f1", "Wake at 07:30", true, "juniper", null))),
        Line(Key.Running("f2"), Row.Running(RunningFlow("f2", "Tidy the board", true, "juniper", null))),
        heading(Group.ReadyToAdd, 1), flow("tide", "Tide warnings", false, "Wakes Juniper before a very high tide."),
        heading(Group.Available(Starts.Automatic), 2), flow("tidy", "Tidy the board", true, isLocked = true, active = 1), flow("docs", "Document proposals", true),
        heading(Group.Available(Starts.OnDemand), 3), flow("print", "Print a page", true, isChanged = true),
    )
    private fun running(id: String, name: List<NamePart>, last: Long) = Card(
        AutomationKey(ComputerKey("studio"), id), null, Name(name), null, null, emptyList(), Reaches.Fonso(FonsoId("juniper")), FonsoId("juniper"), null, null, Standing.Waiting, 1, LastRun(last, Outcome.Succeeded), null, null, Offer(false, false, false), null,
    )

    @Test
    fun flows() {
        val cards = listOf(
            running("f1", listOf(NamePart.Text(TheirWords("Wake at ")), NamePart.At(now + 62_640_000)), now - 21_600_000), running("f2", listOf(NamePart.Text(TheirWords("Tidy the board"))), now - 7_200_000),
        )
        looks("126-flows", Display.all, content = shows(on(Tab.Flows, flows, 1).copy(running = cards, owners = listOf(page.fonso))))
        val refused = listOf(
            heading(Group.ReadyToAdd, 1), flow("tide", "Tide warnings", true, isChanged = true, notSaved = NotSaved("flow_not_installed", null, null, true)), flow("calendar", "Read the calendar", true, isLocked = true, comesWith = "Calendar"),
            Line(Key.Remark(0), Row.Remark(Remark.FlowsAreOld)),
        )
        looks("126-flows-refused", content = shows(on(Tab.Flows, refused, 1)))
        looks("126-flows-reading", content = shows(on(Tab.Flows, listOf(Line(Key.Remark(0), Row.Remark(Remark.Reading))))))
    }

    @Test
    fun `flows that start on demand are folded, and say that something in them isn't saved`() {
        screen(shows(on(Tab.Flows, flows, 1))) {
            onNodeWithText("Print a page").assertDoesNotExist()
            onNodeWithText("On demand", substring = true).performTouchInput { click() }
            onNodeWithText("Print a page").assertExists()
        }
    }

    private fun skill(id: String, title: String, source: String, use: Use?, isLocked: Boolean = false, isChanged: Boolean = false, backTo: Use? = null, need: Need? = null, shortcut: Shortcut = Shortcut.Settled) = Line(
        Key.Skill(id), Row.Skill(SkillRow(title, Source("shared", source, null), use, if (isLocked) emptyList() else Use.entries, isLocked, false, isChanged, backTo, null, null, need, false, null, null, false, shortcut, "v7")),
    )

    private val skills = listOf(
        heading(Group.Skills, 4), skill("release", "Release notes", "Shared folder", Use.Pinned, isLocked = true, need = Need.Mandatory),
        skill("print", "Print layouts", "Project folder", Use.Pinned, isChanged = true, backTo = Use.Search, shortcut = Shortcut.WillBeAdded), skill("plain", "Plain language", "Package", Use.Search),
        skill("review", "Review a translation", "Project folder", Use.Off, backTo = Use.Search),
    )

    @Test
    fun skills() {
        looks("127-skills", Display.all, content = shows(on(Tab.Skills, skills, 1)))
        val row = (skills[3].row as Row.Skill).skillRow
        val odd = listOf(
            heading(Group.Skills, 3), Line(Key.Skill("a"), Row.Skill(row.copy(chosen = null, confirm = Confirm.Keep(Use.Search), reasonCode = "conflicting_choices", needsAReason = true, offered = listOf(Use.Off, Use.Search)))),
            Line(Key.Skill("b"), Row.Skill(row.copy(title = "Tide tables", isUnavailable = true, reason = "The folder isn’t there."))), Line(Key.Source(0), Row.Source(SilentSource("project", "source_unavailable", null))),
        )
        looks("127-skills-odd", content = shows(on(Tab.Skills, odd)))
    }

    @Test
    fun `a skill goes with the list that was on the screen`() {
        val heard = ArrayList<Any>()
        screen(shows(on(Tab.Skills, skills.take(1) + skills[3]), heard)) {
            onNodeWithText("Pinned").performTouchInput { click() }
            assertEquals(listOf<Any>(OnMakeup.Changes(Tap.Skill("plain", SkillWish.To(Use.Pinned), "v7"))), heard)
        }
    }

    @Test
    fun workersAndMemory() {
        val workers = listOf(
            heading(Group.Workers, 3), Line(Key.Role(Job.Masons), Row.Role(Role(Job.Masons, RoleFrom.BuiltIn, null, false))),
            Line(Key.Role(Job.Sidekicks), Row.Role(Role(Job.Sidekicks, RoleFrom.Computer, "@cortexkit/reader" to "1.4.0", false))), Line(Key.Role(Job.Panel), Row.Role(Role(Job.Panel, RoleFrom.Unknown, null, true))),
        )
        looks("128-workers", Display.all, content = shows(on(Tab.Workers, workers)))
        looks("128-memory", content = shows(on(Tab.Memory, listOf(heading(Group.Memory, null), Line(Key.Memory, Row.Memory(Memory.Pack("@cortexkit/memory-software", "2.1.0")))))))
        looks("128-memory-unresolved", content = shows(on(Tab.Memory, listOf(heading(Group.Memory, null), Line(Key.Memory, Row.Memory(Memory.Unresolved))))))
    }

    private fun plugin(id: String, name: String, isOn: Boolean?, isChanged: Boolean = false, isShared: Boolean = false, onlyHere: Boolean = false, note: PluginNote? = null, problem: PluginProblem? = null) =
        Line(Key.Plugin(id), Row.Plugin(PluginRow(id, name, isOn, problem == null && isOn != null, isChanged, isShared, onlyHere, problem, note)))

    private val plugins = listOf(
        heading(Group.Plugins, 3, 2), plugin("@cortexkit/plugin-drive", "Google Drive", true, isChanged = true), plugin("@cortexkit/plugin-notion", "Notion", true), plugin("@cortexkit/plugin-todoist", "Todoist", false),
    )

    @Test
    fun plugins() {
        looks("129-plugins", Display.all, content = shows(on(Tab.Plugins, plugins, 1)))
        val ends = listOf(heading(Group.Plugins, 3, 1), plugins[1], plugin("@cortexkit/plugin-notion", "Notion", false, isChanged = true, isShared = true), plugin("@cortexkit/plugin-todoist", "Todoist", true, onlyHere = true))
        looks("129-plugins-elsewhere", content = shows(on(Tab.Plugins, ends, 2).let { it.copy(bar = it.bar?.copy(endsElsewhere = 1)) }))
        val odd = listOf(
            heading(Group.Plugins, 4, 2), plugin("a", "Google Drive", true, isChanged = true, note = PluginNote.NotSaved(NotSaved("operator_confirmation_declined", null, null, true))), plugin("b", "Notion", false, note = PluginNote.TurningOff),
            plugin("c", "Todoist", true, problem = PluginProblem.Twice), plugin("d", "Tides", null),
        )
        looks("129-plugins-odd", content = shows(on(Tab.Plugins, odd, 1)))
    }

    @Test
    fun `that plugins end on other computers stands above save on every tab`() {
        for ((count, said) in listOf(1L to "This also turns off a plugin on your other computers.", 2L to "This also turns off 2 plugins on your other computers.")) {
            for (tab in listOf(on(Tab.Plugins, plugins, 1), on(Tab.Tools, tools.lines, 1), page.copy(tool = OpenTool("web", web)))) {
                screen(shows(tab.copy(bar = bar.copy(endsElsewhere = count)))) { onNodeWithText(said).assertExists() }
            }
        }
        screen(shows(page)) { onAllNodesWithText("on your other computers", substring = true).assertCountEquals(0) }
    }

    // ---- Changes that can't be saved ----

    private val stuck = bar.copy(hold = Hold.NotPossible, canSave = false)
    private val gone = CantSave(Tab.Tools, Key.Tool("browser"), "Browser", WhyNotSaved.NotOffered)
    private val down = CantSave(Tab.Tools, Key.Tool("printer"), "Printer", WhyNotSaved.ProviderDown("cingulate"))
    private val lost = CantSave(Tab.Plugins, Key.Plugin("@cortexkit/plugin-drive"), "Google Drive", WhyNotSaved.NotOffered)

    @Test
    fun `changes that can't be saved`() {
        val lines = tools.lines.map { line -> if (line.key == down.row) line.copy(row = Row.Tool((line.row as Row.Tool).toolRow.copy(isChanged = true))) else line }
        val held = page.copy(rows = tools.copy(lines = lines), bar = stuck.copy(changes = 3, cantSave = listOf(gone, down)))
        looks("124-cant-save", Display.all + Display.Long, content = shows(held))
        looks("124-cant-save-old-computer", content = shows(page.copy(bar = stuck.copy(cantSave = listOf("web" to "Web search", "browser" to "Browser").map { (tag, name) -> CantSave(Tab.Tools, Key.Tool(tag), name, WhyNotSaved.NoRevision) }))))
        looks("124-row-locked", content = shows(page.copy(bar = bar.copy(said = listOf(Said.Changed, Said.RowLocked)))))
    }

    @Test
    fun `each change that can't be saved is named at its row, and save names the one that the person looks at`() {
        val notOffered = "isn’t offered anymore. Take the change back, or choose something else."
        val held = stuck.copy(cantSave = listOf(gone, lost))
        screen(shows(page.copy(bar = held)), Display.Long) {
            onAllNodesWithText("Browser $notOffered", substring = true).assertCountEquals(2)
            onAllNodesWithText("“Google Drive” $notOffered", substring = true).assertCountEquals(0)
        }
        screen(shows(on(Tab.Plugins, plugins).copy(bar = held)), Display.Long) {
            onAllNodesWithText("“Google Drive” $notOffered", substring = true).assertCountEquals(2)
            onAllNodesWithText("Browser $notOffered", substring = true).assertCountEquals(0)
        }
        // From a tab on which nothing is wrong, too, the person has to find out what to take back.
        screen(shows(on(Tab.Skills, skills).copy(bar = held)), Display.Long) { onAllNodesWithText("Browser $notOffered", substring = true).assertCountEquals(1) }
    }

    private fun ability(id: String, title: String, isOn: Boolean, isChanged: Boolean = false, isOpen: Boolean = false, reads: List<String>? = null, note: AbilityNote? = null, unavailable: String? = null, canOpen: Boolean = true, savedChanges: Boolean = false, changes: Boolean? = null) =
        Line(Key.Ability("@cortexkit/$id"), Row.Ability(AbilityRow("@cortexkit/$id", title, "1.0.0", false, isOn, savedChanges, changes, changes != null, unavailable == null, isChanged, unavailable, reads, false, isOpen, canOpen, note)))

    private fun choice(id: String, label: String, detail: String, isPicked: Boolean) = Line(Key.Choice("@cortexkit/calendar", "calendars", id), Row.Choice(ChoiceRow(label, detail, isPicked, false)))
    private val contacts = ability("contacts", "Contacts", true, reads = listOf("All contacts"))
    private val reminders = ability("reminders", "Reminders", false, canOpen = false)
    private val picks = listOf(
        Line(Key.Section("@cortexkit/calendar", "calendars"), Row.Section(SectionRow("Calendars it may read", 1, 3, false, null))), choice("walk", "Harbour walk", "studio@harbour.example", true), choice("work", "Work", "mila@harbour.example", true),
        choice("family", "Family", "iCloud", false),
    )

    @Test
    fun abilities() {
        val open = listOf(heading(Group.Abilities, 3, 2), ability("calendar", "Calendar", true, isChanged = true, isOpen = true)) + picks + listOf(contacts, reminders)
        val asks = bar.copy(changes = 1, needsCheck = true)
        looks("130-abilities", Display.all, content = shows(on(Tab.Abilities, open).copy(bar = asks)))
        val failed = ability("calendar", "Calendar", true, isChanged = true, note = AbilityNote.NotSaved(NotSaved("operator_confirmation_declined", null, null, true)))
        looks("131-abilities-after", Display.all, content = shows(on(Tab.Abilities, listOf(heading(Group.Abilities, 3, 1), failed, contacts, reminders)).copy(bar = asks)))
        val nothing = open.map { line -> (line.row as? Row.Choice)?.let { line.copy(row = it.copy(choiceRow = it.choiceRow.copy(isPicked = false))) } ?: line }
        val searched = nothing.map { line -> (line.row as? Row.Section)?.let { line.copy(row = it.copy(sectionRow = it.sectionRow.copy(hasSearch = true))) } ?: line }
        looks("130-abilities-choose", content = shows(on(Tab.Abilities, searched).copy(bar = asks.copy(hold = Hold.Choose("Calendar", Missing(1, "calendar")), canSave = false))))
        looks("130-abilities-gone", content = shows(on(Tab.Abilities, listOf(heading(Group.Abilities, 1, 0), ability("tides", "Tides", false, unavailable = "ability_version_revoked", canOpen = false)))))
    }

    @Test
    fun `what an ability may reach is chosen below it`() {
        val heard = ArrayList<Any>()
        screen(shows(on(Tab.Abilities, listOf(heading(Group.Abilities, 1, 1), ability("calendar", "Calendar", true, isOpen = true)) + picks), heard)) {
            onNodeWithText("Family").performTouchInput { click() }
            onNodeWithText("Calendar").performTouchInput { click() }
            onNode(hasContentDescription("Calendar") and isToggleable()).performTouchInput { click() }
            assertEquals(
                listOf<Any>(
                    OnMakeup.Changes(Tap.Pick("@cortexkit/calendar", "calendars", "family")), OnMakeup.OpensAbility("@cortexkit/calendar", false), OnMakeup.Changes(Tap.Ability("@cortexkit/calendar", false)),
                ),
                heard,
            )
        }
    }

    private fun organizer(title: String, section: String, places: List<String>, saved: Boolean, draft: Boolean?, note: AbilityNote? = null): MakeupPage {
        val titles = listOf("Calendar", "Contacts", "Reminders")
        val id = "@cortexkit/ability-${title.lowercase()}"
        val list = section.lowercase()
        val chosen = places.take(2)
        val lines = listOf(heading(Group.Abilities, 3, 1)) + titles.flatMap { name ->
            val active = title == name
            val row = ability(
                "ability-${name.lowercase()}", name, active, isChanged = active && draft != null, isOpen = active,
                reads = chosen.takeIf { active }, note = note.takeIf { active }, canOpen = active,
                savedChanges = active && saved, changes = if (active) draft ?: saved else null,
            )
            if (!active) listOf(row) else listOf(row, Line(Key.Section(id, list), Row.Section(SectionRow(section, 1, 64, false, null)))) +
                places.mapIndexed { at, place -> Line(Key.Choice(id, list, place), Row.Choice(ChoiceRow(place, if (at < 2) "iCloud" else "Subscribed", at < 2, false))) }
        }
        return on(Tab.Abilities, lines).copy(fonso = page.fonso.copy(name = "Ada"), bar = bar.copy(changes = if (draft == null) 0 else 1, canSave = draft != null, needsCheck = draft == true))
    }

    @Test
    fun organizerChanges() {
        val calendars = listOf("Private", "Team", "Holidays")
        looks("133-calendar-read-only", content = shows(organizer("Calendar", "Calendars", calendars, saved = false, draft = null)))
        looks("133-calendar-changes-on", listOf(Display.Light, Display.Dark, Display.Large), content = shows(organizer("Calendar", "Calendars", calendars, saved = false, draft = true)))
        looks("133-calendar-changes-off", content = shows(organizer("Calendar", "Calendars", calendars, saved = true, draft = false)))
        looks("133-contacts-changes", content = shows(organizer("Contacts", "Groups", listOf("Family", "Team"), saved = true, draft = null)))
        looks("133-reminders-changes", content = shows(organizer("Reminders", "Lists", listOf("Groceries", "Work"), saved = true, draft = null)))
    }

    @Test
    fun organizerChangesHaveTheirOwnCheckbox() {
        val heard = ArrayList<Any>()
        val calendar = organizer("Calendar", "Calendars", listOf("Private", "Team"), saved = true, draft = false)
        screen(shows(calendar, heard)) {
            onAllNodesWithText("It can read and make changes.", substring = true).assertCountEquals(1)
            onAllNodesWithText("It can make changes").assertCountEquals(1)
            onNodeWithText("It can make changes").performTouchInput { click() }
            assertEquals(listOf(OnMakeup.Changes(Tap.AbilityChanges("@cortexkit/ability-calendar", true))), heard)
        }
        screen(shows(on(Tab.Abilities, listOf(heading(Group.Abilities, 1, 1), ability("ability-calendar", "Calendar", true))))) {
            onAllNodesWithText("It can make changes").assertCountEquals(0)
        }
    }

    // ---- One tool ----

    private val web = ToolPage(
        "web", (tools.lines[6].row as Row.Tool).toolRow, listOf(Way.Direct, Way.Pinned, Way.Search), Way.Pinned, listOf("plexus" to true, "cerebellum" to false),
        listOf("web_search" to true, "web_open" to true, "web_images" to false), true, null,
    )

    @Test
    fun oneTool() {
        looks("125-one-tool", Display.all, content = shows(page.copy(tool = OpenTool("web", web), bar = bar.copy(changes = 0))))
        val clash = Clash("grep", listOf("web", "code"), listOf("plexus", "aft"), listOf("Web search", "Code search"))
        looks("125-one-tool-clash", content = shows(page.copy(tool = OpenTool("web", web.copy(clash = clash)), bar = bar.copy(hold = Hold.Clash(clash), canSave = false))))
        looks("125-one-tool-locked", content = shows(page.copy(tool = OpenTool("files", ToolPage("files", (tools.lines[3].row as Row.Tool).toolRow, emptyList(), Way.Direct, emptyList(), emptyList(), false, null)), bar = bar.copy(changes = 0))))
        looks("125-one-tool-gone", content = shows(page.copy(tool = OpenTool("x", null), bar = bar.copy(changes = 0))))
    }

    @Test
    fun `each choice of a tool goes with its tag`() {
        val heard = ArrayList<Any>()
        screen(shows(page.copy(tool = OpenTool("web", web), bar = bar.copy(changes = 0)), heard)) {
            onNodeWithText("Direct").performTouchInput { click() }
            onNodeWithText("Browser and Computer Use").performTouchInput { click() }
            onNode(hasScrollToIndexAction()).performScrollToIndex(7)
            onNode(hasContentDescription("web_images", substring = true)).performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(
                listOf<Any>(OnMakeup.Changes(Tap.Way("web", Way.Direct)), OnMakeup.Changes(Tap.ServedBy("web", "cerebellum")), OnMakeup.Changes(Tap.Single("web", "web_images", true)), OnMakeup.OpensTool(null)), heard,
            )
        }
    }

    // ---- Turning plugins on for all computers ----

    private fun computer(name: String) = Computer(name.padEnd(32, '0'), name, name, "this phone", false)
    private fun lines(name: String, id: String) = SheetPart(listOf(PermissionLine("Juniper may read, and change things after asking you, with $name.", listOf(id))), listOf(computer("studio"), computer("home-pc")), null)
    private val signs = SignSheet(
        Sheet(
            SheetId(5), SignedChange.Confirm, SheetComputer(ComputerKey("studio"), "studio", null), HolderKey.Fonso(FonsoId("juniper")), "Juniper", false, listOf(lines("Notion", "@cortexkit/plugin-notion")), false, null, emptyList(), false,
            emptyList(), emptyList(), SheetState.Ready,
        ),
        false,
    )

    private fun asks(signs: SignSheet, heard: MutableList<Any> = ArrayList(), why: NotHere? = null) = shows(on(Tab.Plugins, plugins, 1).copy(sheet = signs, cannotSign = why), heard)

    @Test
    fun turningOnEverywhere() {
        looks("228-turn-on", Display.all, { draw() }, asks(signs))
        val many = signs.copy(sheet = signs.sheet.copy(parts = (1..6).map { lines("Notion $it", "@cortexkit/plugin-notion-$it") }), hasChanged = true)
        looks("228-turn-on-several", before = { draw() }, content = asks(many))
        looks("228-turn-on-signing", before = { draw() }, content = asks(signs.copy(sheet = signs.sheet.copy(state = SheetState.Signing))))
        looks("228-turn-on-not-verified", before = { draw() }, content = asks(signs.copy(sheet = signs.sheet.copy(state = SheetState.NotSigned(NotSigned.NotVerified)))))
        looks("228-turn-on-no-lock", before = { draw() }, content = asks(signs, why = NotHere.NoScreenLock))
    }

    @Test
    fun `nobody signs before the last line was in sight`() {
        val heard = ArrayList<Any>()
        val many = signs.copy(sheet = signs.sheet.copy(parts = (1..9).map { lines("Notion $it", "@cortexkit/plugin-notion-$it") }))
        screen(asks(many, heard)) {
            mainClock.advanceTimeBy(1_000)
            draw()
            onNodeWithText("Allow").assertDoesNotExist()
            var presses = 0
            while (onAllNodesWithText("Scroll down to allow").fetchSemanticsNodes().isNotEmpty() && presses++ < 12) {
                onNodeWithText("Scroll down to allow").performTouchInput { click() }
                mainClock.advanceTimeBy(1_000)
                draw()
            }
            onNodeWithText("Allow").performTouchInput { click() }
            assertEquals(listOf<Any>(OnMakeup.Signs(SheetId(5))), heard)
        }
    }

    // ---- A persona before anybody is hired ----

    private val persona = MakeupPreviewPage(
        ComputerName("studio", null), PersonaInfo("SWE head", PersonaSource.BuiltIn), PreviewTab.Tools, PreviewState.Ready,
        tools.copy(lines = tools.lines.map { line -> (line.row as? Row.Tool)?.let { line.copy(row = Row.Tool(it.toolRow.copy(canChange = false, isChanged = false))) } ?: line }),
    )

    private fun shows(page: MakeupPreviewPage?, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit = { PersonaScreen(page, { heard += it }, { heard += "back" }) }

    @Test
    fun persona() {
        looks("persona", Display.all, content = shows(persona))
        looks("persona-reading", content = shows(persona.copy(state = PreviewState.Reading, rows = null)))
        looks("persona-gone", content = shows(persona.copy(state = PreviewState.PersonaGone, rows = null)))
        looks("persona-not-offered", content = shows(persona.copy(state = PreviewState.NotOffered, rows = null)))
        looks("persona-not-read", content = shows(persona.copy(state = PreviewState.NotRead, rows = null)))
        looks("persona-not-yet", content = shows(null as MakeupPreviewPage?))
    }

    @Test
    fun `nothing of a persona can be changed or opened, only looked at`() {
        val heard = ArrayList<Any>()
        screen(shows(persona, heard)) {
            onNodeWithText("Code search").performTouchInput { click() }
            onNodeWithText("Files").performTouchInput { click() }
            onNodeWithText("Skills").performTouchInput { click() }
            assertEquals(listOf<Any>(OnMakeupPreview.Shows(PreviewTab.Skills)), heard)
        }
        heard.clear()
        screen(shows(persona.copy(state = PreviewState.NotRead, rows = null), heard)) {
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf<Any>(OnMakeupPreview.TryAgain), heard)
        }
    }
}
