@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.catalog

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToKeyAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.connections.Access
import io.cortexkit.alfonso.bridge.connections.ByRule
import io.cortexkit.alfonso.bridge.connections.ChangeKind
import io.cortexkit.alfonso.bridge.connections.ChangeShown
import io.cortexkit.alfonso.bridge.connections.ChangeState
import io.cortexkit.alfonso.bridge.connections.Edit
import io.cortexkit.alfonso.bridge.connections.Effect
import io.cortexkit.alfonso.bridge.connections.Ending
import io.cortexkit.alfonso.bridge.connections.HistoryItem
import io.cortexkit.alfonso.bridge.connections.LacksAccess
import io.cortexkit.alfonso.bridge.connections.ListPage
import io.cortexkit.alfonso.bridge.connections.Listing
import io.cortexkit.alfonso.bridge.connections.Missing
import io.cortexkit.alfonso.bridge.connections.MoreState
import io.cortexkit.alfonso.bridge.connections.NeedsAccess
import io.cortexkit.alfonso.bridge.connections.PartOfPolicies
import io.cortexkit.alfonso.bridge.connections.PartOfSandbox
import io.cortexkit.alfonso.bridge.connections.PartOfTools
import io.cortexkit.alfonso.bridge.connections.Refused
import io.cortexkit.alfonso.bridge.connections.RuleEffect
import io.cortexkit.alfonso.bridge.connections.Sandbox
import io.cortexkit.alfonso.bridge.connections.ServerState
import io.cortexkit.alfonso.bridge.connections.Stamp
import io.cortexkit.alfonso.bridge.connections.Standing
import io.cortexkit.alfonso.bridge.connections.StartError
import io.cortexkit.alfonso.bridge.connections.State
import io.cortexkit.alfonso.bridge.connections.TargetKind
import io.cortexkit.alfonso.bridge.connections.ToolKey
import io.cortexkit.alfonso.bridge.connections.ToolStanding
import io.cortexkit.alfonso.bridge.connections.UseId
import io.cortexkit.alfonso.bridge.connections.UsePage
import io.cortexkit.alfonso.bridge.connections.UseTarget
import io.cortexkit.alfonso.bridge.connections.WaitsBecause
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.features.ConnectionsPage
import io.cortexkit.alfonso.bridge.features.OnConnections
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

/** The connections of plugins: the list, one of them, its tools, and what was done in the person's name. */
class ConnectionsTest : ScreenTest() {
    private fun area(page: ConnectionsPage?, heard: MutableList<Any> = ArrayList(), at: ConnectionsAt = page?.at ?: ConnectionsAt.List): @Composable () -> Unit =
        { ConnectionsArea(at, page, Around(true, 1, Means.Fingerprint, emptyList(), false), { heard += it }, { heard += it }) }

    private fun AndroidComposeUiTest<ComponentActivity>.scrollsTo(words: String) {
        onAllNodes(hasScrollToKeyAction()).onLast().performScrollToNode(hasText(words, substring = true))
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.taps(words: String) {
        onNodeWithText(words, substring = true).performTouchInput { click() }
        waitForIdle()
        mainClock.advanceTimeBy(1_000)
    }

    // ---- The approved pictures ----

    @Test fun list() = looks("172-connections", Display.all, content = area(connections()))
    @Test fun one() = looks("173-connection", Display.all, content = area(connections(gmail)))
    @Test fun `the end of one`() = looks("173-connection-end", before = { scrollsTo("See all") }, content = area(connections(gmail)))
    @Test fun rule() = looks("174-rule", Display.all, content = area(connections(webreader).copy(draft = draft)))
    @Test fun history() = looks("175-history", Display.all, content = area(historyPage()))
    @Test fun tools() = looks("176-tools", Display.all, content = area(toolsPage()))

    // ---- States without a picture ----

    @Test
    fun `how the list stands`() {
        looks("172-nothing", content = area(connections(list = ListPage(emptyList(), emptyList(), true, false))))
        looks("172-reading", content = area(connections(list = ListPage(emptyList(), emptyList(), false, true))))
        val rows = listOf(
            connections[0].copy(state = State.SwitchedOff), connections[1].copy(state = State.NotWorking), connections[2].copy(state = State.BeingSetUp, needsAccess = true),
            connections[4].copy(state = State.NotWorking, startError = StartError.StartFailed, waitingTools = 0), connections[3].copy(state = State.Unknown, title = connections[3].title.copy(name = null, account = null)),
        )
        looks("172-states", content = area(connections(list = ListPage(rows, emptyList(), false, false))))
    }

    @Test
    fun `how a connection stands`() {
        val facts = gmailFacts
        looks("173-reading", content = area(connections(gmail.copy(standing = Standing.Reading, facts = null, policies = PartOfPolicies.Reading, uses = emptyList(), usesState = allIsRead.copy(reading = true)))))
        looks("173-not-answering", content = area(connections(gmail.copy(standing = Standing.NotAnswering, canChange = false, policies = PartOfPolicies.Reading))))
        looks("173-gone", content = area(connections(gmail.copy(standing = Standing.Gone, facts = null))))
        looks("173-cant-read", content = area(connections(gmail.copy(policies = PartOfPolicies.CantRead, uses = emptyList(), usesState = allIsRead.copy(cantRead = true)))))
        looks("173-needs-sign-in", content = area(connections(gmail.copy(facts = facts.copy(state = State.NeedsSignIn)))))
        looks("173-not-working", content = area(connections(gmail.copy(facts = facts.copy(state = State.NotWorking, problem = words("The proxy of this computer refuses the connection. Look at its settings."))))))
        looks("173-needs-access", content = area(connections(gmail.copy(facts = facts.copy(needsAccess = NeedsAccess(listOf(words("Change your calendar")), AT, "el_1"))))))
        looks("173-needs-access-there", content = area(connections(gmail.copy(facts = facts.copy(needsAccess = NeedsAccess(listOf(words("Change your calendar")), AT, null), askForAccess = false)))))
        looks("173-lacks-access", content = area(connections(gmail.copy(facts = facts.copy(lacksAccess = LacksAccess(listOf(words("Send mail"), words("Delete mail")), true), enabledFor = 3)))))
        looks("173-change", content = area(connections(gmail.copy(change = ChangeShown(ChangeKind.Set("read", Effect.Allow), ChangeState.NotVerified)))))
        looks("173-changing", content = area(connections(gmail.copy(canChange = false, change = ChangeShown(ChangeKind.Set("read", Effect.Allow), ChangeState.Saving(true))))))
    }

    @Test
    fun `a server on the computer itself`() {
        val sandbox = Sandbox(Access.Folders(internet = true), listOf(words("/Users/mila/harbour-walk")), words("/Users/mila/harbour-walk"), ServerState.Running)
        looks("173-sandbox", before = { scrollsTo("You can change the sandbox") }, content = area(connections(teamdocs.copy(sandbox = PartOfSandbox.Is(sandbox)))))
        looks("173-no-sandbox", before = { scrollsTo("You can change the sandbox") }, content = area(connections(teamdocs.copy(sandbox = PartOfSandbox.Is(sandbox.copy(access = Access.Full(true), folders = emptyList()))))))
    }

    @Test
    fun `small sheets of a connection`() {
        looks("173-setting", before = { taps("Write drafts") }, content = area(connections(gmail)))
        looks("173-rule", before = { taps("Juniper · Send mail") }, content = area(connections(gmail)))
        looks("173-rule-every-time", before = { taps("Juniper · Read mail") }, content = area(connections(readsEveryTime)))
        val use = UsePage(uses[0], listOf(UseTarget(TargetKind.Address, words("orders@harbour-print.example"), ByRule("rule-1", mayMail))), null, Ending.Completed, null)
        looks("173-use", content = area(connections(gmail).copy(oneUse = use)))
    }

    @Test
    fun `a rule that isn't finished`() {
        looks("174-empty", content = area(connections(webreader).copy(draft = emptyDraft.copy(missing = Missing.Who))))
        looks("174-wrong", content = area(connections(webreader).copy(draft = draft.copy(text = "harbour tickets", wholeDomain = false, rule = null, state = ChangeState.Refused(Refused.BadTarget)))))
        looks("174-stopped", content = area(connections(webreader).copy(draft = draft.copy(state = ChangeState.Refused(Refused.StoppedByRule(words("“No Fonso may open pages on harbour-tickets.example” always wins."), "rule-9"))))))
        looks("174-adding", content = area(connections(webreader).copy(draft = draft.copy(canAdd = false), isAdding = true)))
        looks("174-who", before = { mainClock.advanceTimeBy(1_000); onNodeWithText("Juniper").performTouchInput { click() } }, content = area(connections(webreader).copy(draft = draft)))
    }

    @Test
    fun `how the tools stand`() {
        looks("176-reading", content = area(toolsPage().copy(tools = toolsPage().tools!!.copy(tools = PartOfTools.Reading))))
        looks("176-cant-read", content = area(toolsPage().copy(tools = toolsPage().tools!!.copy(tools = PartOfTools.CantRead))))
        val keys = tools.waiting[0].copy(standing = ToolStanding.Waits(WaitsBecause.GivesOutKeys, canBeApproved = false, chosen = false, isNewHere = false))
        val other = tools.waiting[1].copy(standing = ToolStanding.Waits(WaitsBecause.Changed, canBeApproved = true, chosen = false, isNewHere = true))
        looks("176-some", content = area(toolsPage(tools.copy(listing = Listing.Failed, waiting = listOf(keys, other), unreadable = 2, approve = tools.approve.copy(chosen = 0, goes = 0)))))
        looks("176-only-there", content = area(toolsPage(tools.copy(approve = tools.approve.copy(onlyOnTheComputer = true)))))
        looks("176-tool", before = { taps("search_pages") }, content = area(toolsPage()))
        looks("176-tool-off", before = { taps("delete_page") }, content = area(toolsPage()))
    }

    @Test
    fun `how the history stands`() {
        looks("175-nothing", content = area(historyPage(emptyList(), allIsRead.copy(nothing = true))))
        looks("175-more", content = area(historyPage(uses.take(3).map { HistoryItem.Use(it) } + HistoryItem.More(UseId(7), MoreState.CantRead) + uses.drop(3).map { HistoryItem.Use(it) } + HistoryItem.More(UseId(4), MoreState.Reading))))
    }

    // ---- What a tap does ----

    @Test
    fun `taps in the list and on a connection`() {
        val heard = ArrayList<Any>()
        screen(area(connections(), heard)) {
            taps("Notion")
            taps("Try again")
            assertEquals(listOf<Any>(ToConnections.Deeper(ConnectionsAt.One(at(connections[2].key))), OnConnections.Pull), heard)
        }
        heard.clear()
        screen(area(connections(gmail.copy(facts = gmailFacts.copy(needsAccess = NeedsAccess(emptyList(), null, "el_1")))), heard)) {
            taps("Open the card")
            onNodeWithContentDescription("Ask me when a Fonso needs more access").performTouchInput { click() }
            scrollsTo("Write drafts")
            taps("Write drafts")
            taps("Block")
            scrollsTo("Add a rule…")
            taps("Add a rule…")
            scrollsTo("See all")
            taps("See all")
            val expected = listOf(
                OnConnections.OpenCard("el_1"), OnConnections.AskForAccess(false), OnConnections.Set("draft", Stamp(4), Effect.Block), OnConnections.StartRule,
                ToConnections.Deeper(ConnectionsAt.History(at(gmail.key))),
            )
            assertEquals(expected, heard)
        }
    }

    @Test
    fun `a rule is removed, and one is added`() {
        val heard = ArrayList<Any>()
        screen(area(connections(gmail), heard)) {
            taps("Juniper · Send mail")
            taps("Remove…")
            assertEquals(listOf<Any>(OnConnections.RemoveRule("rule-1", Stamp(6))), heard)
        }
        heard.clear()
        screen(area(connections(webreader).copy(draft = draft), heard)) {
            mainClock.advanceTimeBy(1_000)
            taps("This domain and its subdomains")
            onAllNodes(hasText("Site")).onLast().performTouchInput { click() }
            waitForIdle()
            mainClock.advanceTimeBy(1_000)
            taps("Don’t allow")
            taps("Add the rule with your fingerprint")
            assertEquals(listOf<Any>(OnConnections.Draft(Edit.WholeDomain(false)), OnConnections.Draft(Edit.Effect(RuleEffect.Deny)), OnConnections.AddRule(Stamp(3))), heard)
        }
    }

    @Test
    fun `cancel a connection rule asks only when the rule differs from what opened`() {
        val first = draft.copy(who = null, text = "", wholeDomain = false, effect = RuleEffect.Allow)
        var editing by mutableStateOf(first)
        var opened by mutableStateOf(true)
        var closes = 0
        screen({
            if (opened) DraftSheet(editing, connections(webreader), Means.Fingerprint) { event ->
                when (event) {
                    OnConnections.EndRule -> { closes++; opened = false }
                    is OnConnections.Draft -> when (val edit = event.edit) {
                        is Edit.Text -> editing = editing.copy(text = edit.text)
                        is Edit.Effect -> editing = editing.copy(effect = edit.ruleEffect)
                        else -> Unit
                    }
                    else -> Unit
                }
            }
        }) {
            taps("Cancel")
            assertEquals(1, closes)
            opened = true
            mainClock.advanceTimeBy(1_000)
            onNode(hasSetTextAction()).performTextInput("harbour.example")
            taps("Cancel")
            taps("Keep editing")
            assertEquals("harbour.example", editing.text)
            onNode(hasSetTextAction()).performTextReplacement("")
            taps("Cancel")
            assertEquals(2, closes)
            opened = true
            mainClock.advanceTimeBy(1_000)
            taps("Don’t allow")
            taps("Cancel")
            onNodeWithText("Discard your changes?").assertExists()
            assertEquals(2, closes)
            // The question above the button has the same word in it.
            onNodeWithText("Discard").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            assertEquals(3, closes)
        }
    }

    @Test
    fun `tools are chosen, approved and switched off`() {
        val heard = ArrayList<Any>()
        screen(area(toolsPage(), heard)) {
            taps("list_comments")
            taps("Approve 2 with your fingerprint")
            taps("search_pages")
            taps("Turn off")
            assertEquals(listOf<Any>(OnConnections.Choose(ToolKey("list_comments", "r1"), false), OnConnections.Approve(Stamp(8)), OnConnections.SwitchTool(ToolKey("search_pages", "r1"), false)), heard)
        }
    }

    @Test
    fun `older uses are asked for once, when they are near`() {
        val heard = ArrayList<Any>()
        val more = HistoryItem.More(UseId(4), MoreState.Waiting)
        screen(area(historyPage(uses.map { HistoryItem.Use(it) } + more), heard)) {
            waitForIdle()
            assertEquals(listOf<Any>(OnConnections.MoreUses(UseId(4))), heard)
            taps("Read mail")
            assertEquals(OnConnections.OpenUse(UseId(7)), heard.last())
        }
    }

    @Test
    fun `the page on top tells the core where the person is`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf(connections())
        val about = ConnectionsAt.One(at(gmail.key))
        screen({ area(page, heard, about)() }) {
            assertEquals(listOf<Any>(OnConnections.Goes(about)), heard)
            page = connections(gmail)
            waitForIdle()
            onNodeWithText("Write drafts", substring = true).assertExists()
            assertEquals(1, heard.size)
        }
    }
}
