@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.catalog

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasAnyDescendant
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.hasScrollToKeyAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performSemanticsAction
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
import io.cortexkit.alfonso.bridge.connections.OnlyHere
import io.cortexkit.alfonso.bridge.connections.PartOfPolicies
import io.cortexkit.alfonso.bridge.connections.PartOfSandbox
import io.cortexkit.alfonso.bridge.connections.PartOfTools
import io.cortexkit.alfonso.bridge.connections.Refused
import io.cortexkit.alfonso.bridge.connections.RuleEffect
import io.cortexkit.alfonso.bridge.connections.RuleSharing
import io.cortexkit.alfonso.bridge.connections.RuleSheet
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
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.connections.Note
import io.cortexkit.alfonso.bridge.permissions.NotSigned
import io.cortexkit.alfonso.bridge.permissions.QuestionId
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

/** The connections of plugins: the list, one of them, its tools, and what was done in the person's name. */
class ConnectionsTest : ScreenTest() {
    private fun area(page: ConnectionsPage?, heard: MutableList<Any> = ArrayList(), at: ConnectionsAt = page?.at ?: ConnectionsAt.List, actions: TroubleActions? = null): @Composable () -> Unit =
        { ConnectionsArea(at, page, Around(true, 1, Means.Fingerprint, emptyList(), false), { heard += it }, actions) { heard += it } }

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

    private val german = System.getProperty("alfonso.language") == "de"
    private val quiet = TroubleActions({ _, _ -> }, {}, { false })
    private fun cause(says: String, help: String, details: String): Trouble {
        fun line(words: String) = Sentence(if (german) Language.German else Language.English, listOf(Piece.Words(words)))
        return Trouble(says = line(says), short = null, help = line(help), doubt = null, reason = null, command = null, link = null,
            quotes = emptyList(), step = null, canTryAgain = false, code = null, details = details, computer = "studio")
    }

    @Test fun `the proxy explanation replaces the problem prose`() {
        val original = "dial: the proxy did not answer"
        val page = connections(gmail.copy(facts = gmailFacts.copy(state = State.NotWorking, problem = words(original))))
        val problem = cause(
            if (german) "Der Proxy deines Netzwerks antwortet nicht, deshalb gibt es keine Verbindung." else "Your network’s proxy doesn’t answer, so there’s no connection.",
            if (german) "Prüfe seine Adresse in den Netzwerkeinstellungen von studio oder frag die Person, die dein Netzwerk verwaltet."
                else "Check its address in the network settings of studio, or ask whoever runs your network.",
            "plexus: proxy_unreachable\n$original",
        )
        looks("173-cause-proxy", listOf(Display.Light, Display.Large), content = area(page.copy(problemExplanation = problem), actions = quiet))
    }

    @Test fun `a rule that says no keeps the rule refusal heading`() {
        val original = "A rule already forbids this target."
        val page = connections(webreader).copy(draft = draft.copy(state = ChangeState.Refused(Refused.StoppedByRule(words(original), "rule-9"))))
        looks("174-cause-denied", before = {
            onNode(hasScrollAction() and hasAnyDescendant(hasSetTextAction()))
                .performSemanticsAction(SemanticsActions.ScrollBy) { scroll -> scroll(0f, 10_000f) }
        }, content = area(page.copy(draftExplanation = cause(
            "You have forbidden harbour-tickets.example.", "Take that back first.", "plexus: forbidden_here\n$original",
        )), actions = quiet))
    }

    // ---- States without a picture ----

    @Test fun `a GitHub account that moved is not a failed read`() {
        val text = "acme is connected to another CortexKit account now."
        val ended = Note.GithubEnded(null, Sentence(Language.English, listOf(Piece.Words(text))))
        val list = ListPage(emptyList(), listOf(ended), false, false)
        screen(area(connections(list = list))) {
            onNodeWithText(text).assertExists()
            onNodeWithText("Try again").assertDoesNotExist()
        }
        screen(area(connections(list = list.copy(notes = list.notes + allConnections.notes)))) {
            onNodeWithText(text).assertExists()
            onNodeWithText("Try again").assertExists()
        }
    }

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
            taps("Add the rule")
            assertEquals(listOf<Any>(OnConnections.Draft(Edit.WholeDomain(false)), OnConnections.Draft(Edit.Effect(RuleEffect.Deny)), OnConnections.AddRule(Stamp(3))), heard)
        }
    }

    // ---- A rule for all computers ----

    private fun asking(asked: RuleSheet, cannotSign: NotHere? = null) = connections(webreader).copy(draft = anyPage, ruleSheet = asked, cannotSign = cannotSign)

    /** A sheet has come up, stands and was drawn. Only then its end can have been in sight. */
    private fun AndroidComposeUiTest<ComponentActivity>.stands() {
        mainClock.advanceTimeBy(1_000)
        draw()
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.has(words: String) = onAllNodesWithText(words).fetchSemanticsNodes().size

    /** What TalkBack hears. The words alone would also be found on the choice in the draft below. */
    private fun AndroidComposeUiTest<ComponentActivity>.says(words: String) = onAllNodes(hasContentDescription(words)).fetchSemanticsNodes().size

    /** On the sheet at the top, because the draft below it has some of the same words. */
    private fun AndroidComposeUiTest<ComponentActivity>.tapsOnTop(words: String) {
        onAllNodesWithText(words).onLast().performTouchInput { click() }
        waitForIdle()
        mainClock.advanceTimeBy(1_000)
    }

    @Test
    fun `a rule is signed for all computers`() {
        looks("174-sign", Display.all, { stands() }, area(asking(asks())))
        looks("174-sign-tap", before = { stands() }, content = area(asking(asks(takesATap = true))))
        looks("174-sign-changed", before = { stands() }, content = area(asking(asks(hasChanged = true, needsId = true))))
        looks("174-sign-long", before = { stands() }, content = area(asking(asks(lines = 12))))
        looks("174-signing", before = { stands() }, content = area(asking(asks(state = SheetState.Signing))))
        looks("174-signing-tap", before = { stands() }, content = area(asking(asks(takesATap = true, state = SheetState.Signing))))
        looks("174-not-signed", before = { stands() }, content = area(asking(asks(state = SheetState.NotSigned(NotSigned.NotVerified)))))
        looks("174-cannot-sign", before = { stands() }, content = area(asking(asks(), NotHere.NoScreenLock)))
    }

    @Test
    fun `a rule that counts here only`() {
        val page = connections(webreader).copy(draft = anyPage)
        looks("174-only-here", Display.all, content = area(page.copy(onlyHere = OnlyHere(AT + 2 * DAY + 1, wasShared = false))))
        looks("174-only-here-now", content = area(page.copy(onlyHere = OnlyHere(null, wasShared = true))))
    }

    @Test
    fun `how a rule for all computers is on its way`() {
        val page = connections(webreader)
        looks("174-shared-not-known", content = area(page.copy(draft = anyPage.copy(state = ChangeState.NotKnown), sharing = RuleSharing.AddNotKnown)))
        looks("173-shared", before = { scrollsTo("Add a rule…") }, content = area(page.copy(sharing = RuleSharing.Published)))
        looks("173-sharing", before = { scrollsTo("Add a rule…") }, content = area(page.copy(sharing = RuleSharing.Publishing)))
    }

    @Test
    fun `a rule for all computers is signed only at the end of its sheet, and never by the draft below`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf(asking(asks(id = 5, lines = 30)))
        screen({ area(page, heard)() }) {
            stands()
            assertEquals(0, says("Allow, with your fingerprint"))
            var presses = 0
            while (has("Scroll down to allow") > 0 && presses++ < 20) {
                tapsOnTop("Scroll down to allow")
                stands()
            }
            assertEquals(1, says("Allow, with your fingerprint"))
            // Another sheet has come in its place, and nobody has read that one yet.
            page = asking(asks(id = 6, lines = 30))
            waitForIdle()
            stands()
            assertEquals(0, says("Allow, with your fingerprint"))
            assertEquals(1, has("Scroll down to allow"))
            // One that fits is read as soon as it stands.
            page = asking(asks(id = 7))
            waitForIdle()
            stands()
            tapsOnTop("Allow")
            assertEquals(listOf<Any>(OnConnections.Signs(QuestionId(7))), heard)
            heard.clear()
            tapsOnTop("Cancel")
            assertEquals(listOf<Any>(OnConnections.ClosesSheet(QuestionId(7))), heard)
        }
        heard.clear()
        // Whatever reaches the button of the covered draft does nothing.
        screen({ DraftSheet(anyPage, asking(asks()), Means.Fingerprint, { heard += it }, null) }) {
            mainClock.advanceTimeBy(1_000)
            tapsOnTop("Add the rule")
            tapsOnTop("Don’t allow")
            assertEquals(emptyList<Any>(), heard)
        }
    }

    @Test
    fun `the button of the sheet says what the core has decided`() {
        val heard = ArrayList<Any>()
        fun button(asked: RuleSheet, cannotSign: NotHere? = null, checks: AndroidComposeUiTest<ComponentActivity>.() -> Unit) {
            heard.clear()
            screen(area(asking(asked, cannotSign), heard)) {
                stands()
                assertEquals(1, has("Confirm this permission?"))
                checks()
            }
        }
        // The draft below has a choice with the same word, but nothing of a covered sheet is there to be read or pressed.
        button(asks(takesATap = true)) {
            assertEquals(1, has("Allow"))
            assertEquals("no check comes, so none is promised", 0, says("Allow, with your fingerprint"))
            tapsOnTop("Allow")
            assertEquals(listOf<Any>(OnConnections.Signs(QuestionId(5))), heard)
        }
        for (takesATap in listOf(true, false)) button(asks(takesATap = takesATap, state = SheetState.Signing)) {
            val pending = if (takesATap) "Allow" else "Waiting for you to verify it’s you…"
            assertEquals(if (takesATap) 0 else 1, has("Waiting for you to verify it’s you…"))
            tapsOnTop(pending)
            assertEquals(emptyList<Any>(), heard)
        }
        for (takesATap in listOf(true, false)) button(asks(takesATap = takesATap), NotHere.NotAccepted) {
            assertEquals(0, has("Allow"))
            assertEquals(0, says("Allow, with your fingerprint"))
            assertEquals(0, has("Scroll down to allow"))
        }
    }

    @Test
    fun `a rule that counts here only goes with the next press`() {
        val heard = ArrayList<Any>()
        val page = connections(webreader).copy(draft = anyPage, onlyHere = OnlyHere(AT + 1, wasShared = true))
        screen(area(page, heard)) {
            mainClock.advanceTimeBy(1_000)
            assertEquals(1, has("This rule has changed in the meantime."))
            // What stands between the time and "PM" depends on the version of Java.
            onNodeWithText("Counts on this computer only. From 2:07", substring = true).assertExists()
            onNodeWithText("you can allow it on all your computers.", substring = true).assertExists()
            assertEquals(emptyList<Any>(), heard)
            taps("Add the rule")
            assertEquals(listOf<Any>(OnConnections.AddRule(Stamp(3))), heard)
        }
    }

    @Test
    fun `what became of a rule for all computers is said once, where it belongs`() {
        val unknown = "It isn’t known whether this rule was added."
        val allowed = "Allowed on this computer. It will pass the permission on to your other computers."
        fun after(state: ChangeState) = webreader.copy(change = ChangeShown(ChangeKind.AddRule(RuleEffect.Allow), state))
        // Its own draft says it, and nothing else does.
        val tried = connections(after(ChangeState.NotKnown)).copy(draft = anyPage.copy(state = ChangeState.NotKnown), sharing = RuleSharing.AddNotKnown)
        screen({ DraftSheet(tried.draft!!, tried, Means.Fingerprint, {}, null) }) {
            assertEquals(1, has(unknown))
            onNodeWithText("Couldn’t confirm", substring = true).assertDoesNotExist()
        }
        screen(area(tried)) {
            assertEquals(1, onAllNodesWithText(unknown, useUnmergedTree = true).fetchSemanticsNodes().size)
            onNodeWithText("Couldn’t confirm", substring = true, useUnmergedTree = true).assertDoesNotExist()
        }
        val notAdded = tried.copy(one = after(ChangeState.Refused(Refused.Other(null))), draft = draft.copy(state = ChangeState.Refused(Refused.Other(null))))
        screen(area(notAdded)) {
            assertEquals(1, has(unknown))
            onNodeWithText("Not added", substring = true).assertDoesNotExist()
        }
        // A new or changed draft, also one whose action needs another kind of rule, has nothing to do with what became of the last one.
        for (state in listOf(null, ChangeState.Refused(Refused.NeedsMailRule))) {
            val page = connections(after(ChangeState.WasThere)).copy(draft = anyPage.copy(state = state, canAdd = false), sharing = RuleSharing.Published)
            screen({ DraftSheet(page.draft!!, page, Means.Fingerprint, {}, null) }) {
                assertEquals(0, has(allowed))
                assertEquals(if (state == null) 0 else 1, has("Not added. This action needs a rule that names the sending account."))
                // The rule is complete, so nobody is told to choose something.
                assertEquals(0, has("Choose an action"))
            }
            // The page lies below the draft, so its words can only be found there and not read out.
            screen(area(page)) {
                onAllNodes(hasScrollToKeyAction(), useUnmergedTree = true).onLast().performScrollToNode(hasText(allowed))
                assertEquals(1, onAllNodesWithText(allowed, useUnmergedTree = true).fetchSemanticsNodes().size)
                assertEquals(0, onAllNodesWithText("That rule is already there.", useUnmergedTree = true).fetchSemanticsNodes().size)
            }
        }
        // Without a draft it stands at the rules, also while those can't be read.
        for (policies in listOf(webreader.policies, PartOfPolicies.Reading, PartOfPolicies.CantRead)) {
            screen(area(connections(after(ChangeState.SavedNotShown).copy(policies = policies)).copy(sharing = RuleSharing.Published))) {
                scrollsTo("Allowed on this computer.")
                assertEquals(1, has(allowed))
                onNodeWithText("Saved.", substring = true).assertDoesNotExist()
            }
        }
        // Another change keeps its own words, and a rule without this way has them as before.
        screen(area(connections(webreader.copy(change = ChangeShown(ChangeKind.Set("open", Effect.Allow), ChangeState.NotVerified))).copy(sharing = RuleSharing.Published))) {
            assertEquals(1, has("Not changed. Verifying it’s you didn’t complete."))
        }
        screen(area(connections(after(ChangeState.NotSent)))) { assertEquals(1, has("Not added. The computer didn’t answer.")) }
    }

    @Test
    fun `cancel a connection rule asks only when the rule differs from what opened`() {
        val first = draft.copy(who = null, text = "", wholeDomain = false, effect = RuleEffect.Allow)
        var editing by mutableStateOf(first)
        var opened by mutableStateOf(true)
        var closes = 0
        screen({
            if (opened) DraftSheet(editing, connections(webreader), Means.Fingerprint, actions = null, does = { event ->
                when (event) {
                    OnConnections.EndRule -> { closes++; opened = false }
                    is OnConnections.Draft -> when (val edit = event.edit) {
                        is Edit.Text -> editing = editing.copy(text = edit.text)
                        is Edit.Effect -> editing = editing.copy(effect = edit.ruleEffect)
                        else -> Unit
                    }
                    else -> Unit
                }
            })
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
            taps("Approve 2")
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
