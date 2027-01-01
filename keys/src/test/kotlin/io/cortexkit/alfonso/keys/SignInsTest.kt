@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.keys

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.connections.ComputerName as ServiceComputer
import io.cortexkit.alfonso.bridge.connections.ConnectionKey
import io.cortexkit.alfonso.bridge.connections.LinkedService
import io.cortexkit.alfonso.bridge.connections.LinkedStatus
import io.cortexkit.alfonso.bridge.connections.Seen as ServiceSeen
import io.cortexkit.alfonso.bridge.connections.State
import io.cortexkit.alfonso.bridge.connections.TheirWords
import io.cortexkit.alfonso.bridge.features.LinkedServices
import io.cortexkit.alfonso.bridge.features.OnSignIns
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.features.SignInsPage
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.signins.Access
import io.cortexkit.alfonso.bridge.signins.AccessPage
import io.cortexkit.alfonso.bridge.signins.Action
import io.cortexkit.alfonso.bridge.signins.Allowance
import io.cortexkit.alfonso.bridge.signins.ChangeKind
import io.cortexkit.alfonso.bridge.signins.ChangeState
import io.cortexkit.alfonso.bridge.signins.Changing
import io.cortexkit.alfonso.bridge.signins.ComputerName
import io.cortexkit.alfonso.bridge.signins.Cost
import io.cortexkit.alfonso.bridge.signins.CostChoice
import io.cortexkit.alfonso.bridge.signins.Details
import io.cortexkit.alfonso.bridge.signins.Fix
import io.cortexkit.alfonso.bridge.signins.Home
import io.cortexkit.alfonso.bridge.signins.HomeCheck
import io.cortexkit.alfonso.bridge.signins.KeptOn
import io.cortexkit.alfonso.bridge.signins.NotDone
import io.cortexkit.alfonso.bridge.signins.Note
import io.cortexkit.alfonso.bridge.signins.Page
import io.cortexkit.alfonso.bridge.signins.PlanChoice
import io.cortexkit.alfonso.bridge.signins.Price
import io.cortexkit.alfonso.bridge.signins.Sheet
import io.cortexkit.alfonso.bridge.signins.SheetOver
import io.cortexkit.alfonso.bridge.signins.SheetShows
import io.cortexkit.alfonso.bridge.signins.Shows
import io.cortexkit.alfonso.bridge.signins.SignInPage
import io.cortexkit.alfonso.bridge.signins.Standing
import io.cortexkit.alfonso.bridge.signins.VersionChoice
import io.cortexkit.alfonso.bridge.signins.What
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Assert.assertEquals
import org.junit.Test

/** The list of the sign-ins and keys, one of them, a permission to use it, and what can be chosen for it. */
class SignInsTest : ScreenTest() {
    private val all by lazy { SignIns(now) }
    private val nothing = Page(emptyList(), null, null, emptyList(), isReading = false, nothing = true)

    private fun list(name: String, list: Page, search: String = "", on: List<Display> = listOf(Display.Light)) = looks(name, on) { SignInsScreen(signIns(list, search = search), {}, {}) }

    @Test
    fun `the list`() {
        list("101-sign-ins", all.list, on = Display.all)
        looks("101-sign-ins-end", before = { onRoot().performTouchInput { swipeUp() } }) { SignInsScreen(signIns(all.list), {}, {}) }
    }

    @Test
    fun `a vault hold on the sign-ins page`() {
        val noList = signIns(nothing.copy(nothing = false))
        val page = noList.copy(vaultHolds = listOf(studioVaultHold()))
        looks("101-sign-ins-vault-hold", listOf(Display.Light, Display.Large, Display.Dark)) { SignInsScreen(page, {}, {}) }
        looksInLanguage("101-sign-ins-vault-hold", "tr") {
            SignInsScreen(noList.copy(vaultHolds = listOf(studioVaultHold(Language.Turkish))), {}, {})
        }
    }

    @Test
    fun `a vault hold can be copied and retried on the sign-ins page`() {
        val card = studioVaultHold()
        val page = signIns(nothing.copy(nothing = false)).copy(vaultHolds = listOf(card))
        val went = ArrayList<ToKeys>()
        val heard = ArrayList<OnSignIns>()
        screen({ SignInsScreen(page, { heard += it }, { went += it }) }) {
            onNodeWithText("Confirm this phone on", substring = true).assertExists()
            onNodeWithText("Copy").performTouchInput { click() }
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf(ToKeys.Copy(card.words.command)), went)
            assertEquals(listOf(OnSignIns.RetryVault(studio.key)), heard)
        }
    }

    @Test
    fun `a focused provider brings its sign-in into view without opening it`() {
        val last = all.mail
        val groups = all.list.groups
        val rows = List(12) { at -> row("Claude $at", "anthropic", line(home, "other-$at", account)) }
        val list = all.list.copy(groups = listOf(groups.first().copy(rows = rows), groups.last()))
        val went = ArrayList<ToKeys>()
        screen({ SignInsScreen(signIns(list).copy(focus = last.place), {}, { went += it }) }, display = Display.Small) {
            onNodeWithText("Mail for Mila").assertIsDisplayed()
            assertEquals(emptyList<ToKeys>(), went)
        }
    }

    @Test
    fun `the list without an answer of all`() {
        list(
            "101-sign-ins-away",
            all.list.copy(checkedAt = steady - 6 * MINUTE, notes = listOf(Note.Silent(studio, now - 2 * HOUR), Note.PhoneAccessOff(ComputerName(io.cortexkit.alfonso.bridge.ComputerKey("laptop"), "mila-laptop", null)))),
        )
        list("101-sign-ins-reading", nothing.copy(nothing = false, isReading = true, notes = listOf(Note.NotYetRead(home), Note.NotYetRead(studio))))
        list("101-sign-ins-no-answer", nothing.copy(nothing = false, notes = listOf(Note.CantRead(home, null), Note.NotOffered(studio), Note.RowsUnreadable(home, 2))))
        list("101-sign-ins-none", nothing)
        list("101-sign-ins-no-match", nothing.copy(nothing = false), search = "tides")
        looks("101-sign-ins-not-yet") { SignInsScreen(null, {}, {}) }
    }

    private val claudeOnTwo get() = signIns(all.list, SignInsAt.Computers(claudeAtHome), row = all.claude)

    @Test
    fun `its computers`() {
        looks("101b-computers", Display.all) { ComputersScreen(claudeOnTwo, {}) }
        val other = all.gemini.lines[1].copy(standing = Standing.KeyRefused, fix = Fix.ReplaceKey)
        looks("101b-computers-trouble") { ComputersScreen(signIns(all.list, SignInsAt.Computers(geminiAtStudio), row = all.gemini.copy(lines = listOf(all.gemini.lines[0], other), standing = Standing.KeyRefused)), {}) }
        looks("101b-computers-gone") { ComputersScreen(signIns(all.list, SignInsAt.Computers(claudeAtHome)), {}) }
    }

    private fun page(one: SignInPage, sheet: Sheet? = null) = signIns(all.list, SignInsAt.One(one.place), row = all.claude, one = one, sheet = sheet)
    private fun one(name: String, one: SignInPage, on: List<Display> = listOf(Display.Light)) = looks(name, on) { SignInScreen(page(one), {}, {}) }

    @Test
    fun `a sign-in change refused for switched-off sharing shows the sentence without try again`() {
        val text = "Turn on key sharing on Studio first."
        val off = one(claude, change = Changing(ChangeKind.Delete, ChangeState.NotDone(NotDone.SyncDisabled(text))))
        screen({ SignInScreen(page(off), {}, {}) }) {
            onNodeWithText(text).assertExists()
            onNodeWithText("Try again").assertDoesNotExist()
        }
        val noMessage = one(claude, change = Changing(ChangeKind.Delete, ChangeState.NotDone(NotDone.SyncDisabled(null))))
        screen({ SignInScreen(page(noMessage), {}, {}) }) {
            onNodeWithText("The vault refused this.").assertExists()
            onNodeWithText("Try again").assertDoesNotExist()
        }
    }

    @Test
    fun `one of them`() {
        one("102-one", one(claude), Display.all)
        one("103-held", one(held, studio), Display.all)
        one("102-one-signed-out", one(claude.copy(standing = Standing.SignedOut, actions = listOf(Action.TurnBackOn, Action.Delete), access = emptyList())))
        one("102-one-key", one(claude.copy(name = "Exa", provider = "exa", what = key(now - 12 * DAY, "work"), account = null, signedInAs = null, plan = null, planOpens = false, onlyHere = true, actions = listOf(Action.Delete))))
        one("102-one-versions", one(claude.copy(name = "Exa", provider = "exa", what = key(now - 12 * DAY), signedInAs = null, versions = 2, versionsOpen = true, plan = null, accessUnnamed = 2, actions = listOf(Action.Delete))))
        one(
            "102-one-copy",
            one(claude.copy(what = What.Copy(Home(home, claudeAtHome), HomeCheck.NotYet), signedInAs = null, plan = null, planOpens = false, cost = null, actions = emptyList(), access = emptyList()), studio),
        )
        val ownKey = claude.copy(name = "Tides", provider = null, what = key(now - 12 * DAY, "work"), signedInAs = null, plan = null, planOpens = false)
        one("111-one-keep", one(ownKey.copy(actions = listOf(Action.KeepOnlyHere, Action.Delete)), studio))
        one("111-one-share", one(ownKey.copy(onlyHere = true, actions = listOf(Action.ShareAgain, Action.Delete)), studio))
        one("111-one-kept-elsewhere", one(ownKey.copy(actions = emptyList(), keptOn = KeptOn(studio, true))))
        one("102-one-read-only", one(claude.copy(planOpens = false, costOpens = false, actions = emptyList(), readOnly = true, pricesWithdrawn = true)))
    }

    @Test
    fun `what becomes of a change`() {
        val waits = claude.copy(canChange = false)
        one("102-one-under-way", one(waits, change = Changing(ChangeKind.SignOut, ChangeState.UnderWay(waitsForPerson = false))))
        one("102-one-not-done", one(claude, change = Changing(ChangeKind.SignOut, ChangeState.NotDone(NotDone.RowChanged))))
        one("102-one-plan-under-way", one(waits, change = Changing(ChangeKind.SetPlan, ChangeState.CheckingPrices)))
        one("102-one-away", one(waits, notes = listOf(Note.Silent(home, now - 2 * HOUR))))
        val gone = SignInPage(claudeAtHome, home, Shows.Gone, Changing(ChangeKind.Delete, ChangeState.Done), emptyList(), false)
        one("102-one-deleted", gone)
        one("102-one-not-known", gone.copy(shows = Shows.NotKnown, change = null, notes = listOf(Note.CantRead(home, null))))
        one("102-one-reading", gone.copy(shows = Shows.NotKnown, change = null, isReading = true))
    }

    @Test
    fun `a wheel turns only at what is under way`() {
        val turns = SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo)
        val waits = claude.copy(canChange = false)
        screen({ SignInScreen(page(one(waits, change = Changing(ChangeKind.SetPlan, ChangeState.CheckingPrices))), {}, {}) }) {
            for (words in listOf("Sign out", "Delete Claude…")) onNodeWithText(words).assertIsNotEnabled().assert(!turns)
        }
        screen({ SignInScreen(page(one(waits, change = Changing(ChangeKind.SignOut, ChangeState.UnderWay(waitsForPerson = false)))), {}, {}) }) {
            onNodeWithText("Sign out").assertIsNotEnabled().assert(turns)
            onNodeWithText("Delete Claude…").assertIsNotEnabled().assert(!turns)
        }
    }

    private fun access(access: Access?, isGone: Boolean = false, change: Changing? = null) =
        signIns(all.list, SignInsAt.Access(claudeAtHome, "2"), row = all.claude, one = one(claude), access = AccessPage(access, isGone, change))

    @Test
    fun `a permission`() {
        looks("102b-access", Display.all) { AccessScreen(access(claude.access[1]), {}, {}) }
        val removing = Changing(ChangeKind.RemoveAccess, ChangeState.UnderWay(waitsForPerson = true))
        looks("102b-access-under-way") { AccessScreen(access(claude.access[1].copy(canRemove = false, change = removing), change = removing), {}, {}) }
        looks("102b-access-gone") { AccessScreen(access(null, isGone = true, Changing(ChangeKind.RemoveAccess, ChangeState.Done)), {}, {}) }
    }

    private fun sheet(shows: SheetShows, name: String = "Google Gemini", canChoose: Boolean = true) = Sheet(choosing(7), geminiAtStudio, name, null, shows, canChoose)
    private val cost = SheetShows.Cost(
        listOf(CostChoice(Cost.Default, true, true, null, false), CostChoice(Cost.PayPerUse, false, true, null, false), CostChoice(Cost.CoveredByPlan, false, true, Allowance("10", "usd"), true)),
    )
    private fun price(cents: Long) = Price("USD", 2, cents, "month")
    private val plans = SheetShows.Plans(
        listOf(PlanChoice("pro", "Pro", "Anthropic", price(2_000), false, false), PlanChoice("max-5x", "Max 5x", "Anthropic", price(10_000), false, false), PlanChoice("max-20x", "Max 20x", "Anthropic", price(20_000), true, true)),
        "Max 20x", false,
    )
    private val versions get() = SheetShows.Versions(listOf(VersionChoice("a", home, now - 12 * DAY, true), VersionChoice("b", null, now - 50 * DAY, false)))

    private fun over(details: Details, sheet: Sheet, does: (OnSignIns) -> Unit = {}): @androidx.compose.runtime.Composable () -> Unit {
        val page = signIns(all.list, SignInsAt.One(details.seen.place), one = one(details, studio), sheet = sheet)
        return { KeysPages(page, 1, null, false, Means.Fingerprint, does, {}, null) {} }
    }

    @Test
    fun `what can be chosen`() {
        looks("104-cost", Display.all, content = over(held, sheet(cost)))
        looks("104-cost-loses", before = { onNodeWithText("Covered by a plan").performTouchInput { click() } }, content = over(held, sheet(cost)))
        looks("104-plans", Display.all, content = over(claude, sheet(plans, "Claude")))
        looks("104-plans-set", content = over(claude, sheet(plans.copy(plans = plans.plans.map { it.copy(found = false) }, found = null, canFind = true), "Claude")))
        looks("104-versions", Display.all, content = over(claude, sheet(versions, "Exa")))
        looks("104-over", content = over(claude, sheet(SheetShows.Over(SheetOver.RowChanged))))
    }

    @Test
    fun `a row leads to its computer, or to the choice between them`() {
        val heard = ArrayList<ToKeys>()
        val list = signIns(all.list)
        screen({ SignInsScreen(list, {}, { heard += it }) }) {
            onNodeWithText("Claude").performTouchInput { click() }
            onNodeWithText("ChatGPT").performTouchInput { click() }
            onNodeWithText("Secrets").performTouchInput { click() }
            onRoot().performTouchInput { swipeUp() }
            waitForIdle()
            onNodeWithText("Connections").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(
                listOf(ToKeys.Further(SignInsAt.Computers(claudeAtHome)), ToKeys.Further(SignInsAt.One(all.chatGpt.place)), ToKeys.List(true), ToKeys.Connections, ToKeys.Back), heard,
            )
        }
    }

    @Test
    fun `each letter of a search goes to the core`() {
        val heard = ArrayList<OnSignIns>()
        val list = signIns(all.list)
        screen({ SignInsScreen(list, { heard += it }, {}) }) {
            onNode(hasSetTextAction()).performTextInput("ex")
            waitForIdle()
            assertEquals(OnSignIns.Search("ex"), heard.last())
        }
    }

    @Test
    fun `everything that is tapped on one goes with the row that was seen`() {
        val heard = ArrayList<Any>()
        val page = page(one(claude))
        screen({ SignInScreen(page, { heard += it }, { heard += it }) }) {
            for (words in listOf("Plan", "Cost", "Model Runner", "Sign out", "Delete Claude…")) onNode(hasText(words, substring = true)).performTouchInput { click() }
            val seen = claude.seen
            assertEquals(
                listOf(OnSignIns.OpenPlans(seen), OnSignIns.OpenCost(seen), ToKeys.Further(SignInsAt.Access(claudeAtHome, "2")), OnSignIns.Does(seen, Action.SignOut), OnSignIns.Does(seen, Action.Delete)), heard,
            )
        }
        heard.clear()
        val held = page(one(held, studio))
        screen({ SignInScreen(held, { heard += it }, { heard += it }) }) {
            onNodeWithText("Open Google’s page").performTouchInput { click() }
            onNodeWithText("I’ve confirmed it").performTouchInput { click() }
            assertEquals(listOf(ToKeys.Web("https://accounts.example/verify"), OnSignIns.Does(io.cortexkit.alfonso.keys.held.seen, Action.ClearCondition(true))), heard)
        }
        heard.clear()
        val access = access(claude.access[1])
        screen({ AccessScreen(access, { heard += it }, {}) }) {
            onNodeWithText("Revoke").performTouchInput { click() }
            assertEquals(listOf<Any>(OnSignIns.Does(claude.seen, Action.RemoveAccess("2"))), heard)
        }
    }

    @Test
    fun `an access that can't be removed from here says why`() {
        val heard = ArrayList<OnSignIns>()
        val fixed = claude.copy(planOpens = false, costOpens = false, actions = emptyList(), canChange = false, readOnly = true)
        val access = AccessPage(claude.access[1].copy(canRemove = false), false, null)
        val page = signIns(all.list, SignInsAt.Access(claudeAtHome, "2"), row = all.claude, one = one(fixed), access = access)
        screen({ AccessScreen(page, { heard += it }, {}) }) {
            onNodeWithText("Changes to these are made on", substring = true).assertExists()
            onNodeWithText("Revoke").performTouchInput { click() }
            assertEquals(emptyList<OnSignIns>(), heard)
        }
    }

    @Test
    fun `nothing can be tapped while a change is under way`() {
        val heard = ArrayList<OnSignIns>()
        val page = page(one(claude.copy(canChange = false), change = Changing(ChangeKind.SignOut, ChangeState.UnderWay(false))))
        screen({ SignInScreen(page, { heard += it }, {}) }) {
            for (words in listOf("Plan", "Cost", "Sign out", "Delete Claude…")) onNode(hasText(words, substring = true)).performTouchInput { click() }
            assertEquals(emptyList<OnSignIns>(), heard)
        }
    }

    @Test
    fun `a choice counts only with the button, for the sheet that was open`() {
        val heard = ArrayList<OnSignIns>()
        screen(over(held, sheet(cost)) { heard += it }) {
            onNodeWithText("Pay per use").performTouchInput { click() }
            assertEquals(emptyList<OnSignIns>(), heard)
            onNodeWithText("Save").performTouchInput { click() }
            onNodeWithText("Cancel").performTouchInput { click() }
            assertEquals(listOf(OnSignIns.ChooseCost(choosing(7), Cost.PayPerUse), OnSignIns.CloseSheet), heard)
        }
        heard.clear()
        screen(over(claude, sheet(plans.copy(canFind = true), "Claude")) { heard += it }) {
            onNodeWithText("Pro").performTouchInput { click() }
            onNodeWithText("Set this plan").performTouchInput { click() }
            onNodeWithText("Let the vault find it").performTouchInput { click() }
            assertEquals(listOf<OnSignIns>(OnSignIns.ChoosePlan(choosing(7), "pro"), OnSignIns.ChoosePlan(choosing(7), null)), heard)
        }
        heard.clear()
        screen(over(claude, sheet(versions, "Exa")) { heard += it }) {
            // Nobody has chosen for the person, so there's nothing to say yes to.
            onNodeWithText("Keep selected version").assertDoesNotExist()
            onNodeWithText("Another computer").performTouchInput { click() }
            onNodeWithText("Keep selected version").performTouchInput { click() }
            assertEquals(listOf<OnSignIns>(OnSignIns.ChooseVersion(choosing(7), "b")), heard)
        }
    }

    @Test
    fun `the way back leads through the places by which the person has come, also with a new core`() {
        var page by mutableStateOf(signIns(all.list))
        var number by mutableStateOf(1L)
        var left = 0
        fun core(does: OnSignIns) {
            if (does is OnSignIns.Goes) page = pageAt(does.signInsAt)
        }
        screen({ KeysPages(page, number, null, false, Means.Fingerprint, ::core, {}, null) { if (it == ToKeys.Back) left++ } }) {
            onNodeWithText("Claude").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("studio").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Model Runner").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Revoke").assertExists()
            // The core has ended, and the next one begins at the list.
            page = signIns(all.list)
            number = 2
            waitForIdle()
            assertEquals(SignInsAt.Access(place(studio.key, "claude"), "2"), page.at)
            fun back() {
                onNodeWithContentDescription("Back").performTouchInput { click() }
                waitForIdle()
            }
            back()
            assertEquals(SignInsAt.One(place(studio.key, "claude")), page.at)
            back()
            assertEquals(SignInsAt.Computers(claudeAtHome), page.at)
            back()
            assertEquals(SignInsAt.List, page.at)
            assertEquals(0, left)
            back()
            assertEquals(1, left)
        }
    }

    private fun service(name: String, on: ComputerName, state: State, account: String? = null) = LinkedService(
        ConnectionKey(on.key, name), ServiceSeen(Bytes(byteArrayOf(7))), TheirWords(name), ServiceComputer(on.key, on.name, on.mark), account?.let(::TheirWords), state,
    )

    private val linked = LinkedServices(
        listOf(service("Gmail", studio, State.Active, "mila@harbour-print.example"), service("Google Calendar", home, State.NeedsSignIn), service("Notion", studio, State.SwitchedOff)), LinkedStatus.Complete,
    )

    private fun with(linked: LinkedServices) = one(claude).let { signIns(all.list, SignInsAt.One(claude.seen.place), one = it, linked = linked) }

    @Test
    fun `the services that a sign-in serves`() {
        looks("102-services", Display.all) { SignInScreen(with(linked), {}, {}) }
        looks("102-services-incomplete") { SignInScreen(with(linked.copy(rows = linked.rows.take(1), status = LinkedStatus.Unavailable)), {}, {}) }
    }

    @Test
    fun `a service is opened as it was seen, and without any there's no heading`() {
        val heard = ArrayList<Any>()
        var page by mutableStateOf(with(linked))
        screen({ SignInScreen(page, { heard += it }, { heard += it }) }) {
            onNodeWithText("Google Calendar").performTouchInput { click() }
            assertEquals(listOf<Any>(OnSignIns.OpenService(linked.rows[1].key, linked.rows[1].seen)), heard)
            for (status in listOf(LinkedStatus.Complete, LinkedStatus.Reading)) {
                page = with(LinkedServices(emptyList(), status))
                waitForIdle()
                onNodeWithText("Linked services").assertDoesNotExist()
            }
        }
    }

    @Test
    fun `a sign-in that was asked for by its id is found once, and back leads out`() {
        val seeks = SignInsAt.Credential(studio.key, "claude")
        var page by mutableStateOf(signIns(all.list.copy(isReading = true)))
        var left = 0
        val heard = ArrayList<OnSignIns>()
        fun core(does: OnSignIns) {
            heard += does
            if (does is OnSignIns.Goes) page = pageAt(does.signInsAt)
        }
        screen({ KeysPages(page, 1, null, false, Means.Fingerprint, ::core, {}, seeks) { if (it == ToKeys.Back) left++ } }) {
            assertEquals("the core is asked nothing while it looks", emptyList<OnSignIns>(), heard)
            page = pageAt(SignInsAt.One(place(studio.key, "claude")))
            waitForIdle()
            onNodeWithText("Model Runner").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Revoke").assertExists()
            fun back() {
                onNodeWithContentDescription("Back").performTouchInput { click() }
                waitForIdle()
            }
            back()
            assertEquals(SignInsAt.One(place(studio.key, "claude")), page.at)
            assertEquals("each place once", 2, heard.size)
            back()
            assertEquals(1, left)
        }
    }

    @Test
    fun `without such a sign-in the list stands there`() {
        var page by mutableStateOf(signIns(all.list.copy(isReading = true)))
        val heard = ArrayList<OnSignIns>()
        screen({ KeysPages(page, 1, null, false, Means.Fingerprint, { heard += it }, {}, SignInsAt.Credential(studio.key, "gone")) {} }) {
            onNodeWithText("Claude").assertDoesNotExist()
            page = signIns(all.list)
            waitForIdle()
            onNodeWithText("Claude").assertExists()
            assertEquals(emptyList<OnSignIns>(), heard)
        }
    }

    private fun pageAt(at: SignInsAt): SignInsPage {
        val place = when (at) {
            SignInsAt.List -> return signIns(all.list)
            is SignInsAt.Computers -> return signIns(all.list, at, row = all.claude)
            is SignInsAt.One -> at.place
            is SignInsAt.Access -> at.place
            is SignInsAt.Credential, is SignInsAt.Provider -> error("the core never says this place")
        }
        return signIns(all.list, at, row = all.claude, one = one(claude.copy(seen = seen(place)), studio), access = if (at is SignInsAt.Access) AccessPage(claude.access[1], false, null) else null)
    }
}
