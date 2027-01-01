@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import org.junit.Assert.assertEquals
import org.junit.Test

/** One page of samples for each group of parts, with invented names. */
class PartsTest : ScreenTest() {
    private val displays = listOf(Display.Light, Display.Dark, Display.Large)
    private val juniper = Named.Fonso(name("Juniper"), FaceOf("juniper.png"))

    private fun name(text: String) = Sentence(R.string.name_alone, null, listOf(io.cortexkit.alfonso.words.Filling.Time(text)))

    @Test
    fun rows() = looks("rows", displays) {
        Page(own("Permissions"), {}, say(R.string.page_back)) {
            section(own("Fonsos"), 3)
            item("fonsos") {
                RowsCard {
                    Row(juniper, own("4 permissions"), End.Arrow, {})
                    Row(Named.Fonso(name("Tally"), FaceOf("tally.png", 0xff7f8fb5.toInt()), "f_8a31c2"), end = End.Arrow, onTap = {})
                    Row(own("Any Fonso"), own("2 permissions"), Start.ASign(Sign.People, Tone.Soft, isAsWideAsFace = true), End.Value(own("1")) + End.Arrow, {})
                    Row(own("Delete account"), start = Start.ASign(Sign.Bin, Tone.Brick, isAsWideAsFace = true), onTap = {}, tone = Tone.Brick)
                }
            }
            item("services") {
                RowsCard {
                    Row(own("Claude"), own("home-pc, studio · mila@example.com"), Start.ATile(OnTile.ALetter(own("Claude")), Stands.Well), End.Value(own("Max 20x")) + End.Arrow, {})
                    Row(own("ChatGPT"), own("studio · mila@example.com"), Start.ATile(OnTile.ASign(Sign.Spark), Stands.Waits), End.Arrow, {}, note = own("Needs a new sign-in"))
                    Row(own("Succeeded"), exact("pull_request"), end = End.Value(own("4m ago"), Tone.Faint), tone = Tone.Moss, secondLetters = Letters.Code)
                }
            }
            item("actions") {
                RowsCard {
                    ActionRow(own("Juniper and its workers"), Action.Button(own("Revoke"), look = ButtonLook.DangerPlain) {}, own("Until revoked"), Start.AFace(FaceOf("juniper.png")))
                    ActionRow(own("Alerts from studio"), Action.Switch(true) {}, own("Asks, approvals and notices of its Fonsos"), Start.ASign(Sign.Bell))
                    ActionRow(own("tide-table"), Action.Switch(false, Press.UnderWay) {}, own("Sent only to tides.example/v2"))
                }
            }
        }
    }

    @Test
    fun lines() = looks("lines", displays) {
        Page(own("Claude"), {}, say(R.string.page_back), actions = { RoundButton(Sign.Plus, own("Add"), {}) }) {
            item("facts") {
                RowsCard {
                    Line(own("Signed in as"), own("mila@example.com"))
                    Line(own("Plan"), own("Max 20x, found by the vault"), {})
                    Line(own("Cost"), own("Covered by a plan · Default"), {})
                    Line(own("Folder"), exact("/Users/mila/harbour-walk/printed-handouts/2026-12-23"))
                }
            }
            note(own("It doesn’t change your plan with the provider."))
            section(own("Mandatory"), 3, SectionAction(own("How tools work")) {})
            item("checks") {
                RowsCard {
                    Row(own("Code search"), own("Finds code by text, pattern or meaning."), Start.ACheck(true), End.Value(own("Direct")) + End.Arrow, {})
                    Row(own("Browser"), own("Opens pages, reads them and acts on them."), Start.ACheck(false), onTap = {})
                    Row(own("Service Connections"), start = Start.AChoice(true), onTap = {})
                    Row(own("Browser and Computer Use"), start = Start.AChoice(false), onTap = {})
                    Row(own("Juniper"), start = Start.AFace(FaceOf("juniper.png")), end = End.Tick(true), onTap = {})
                    Row(own("Every 6 hours"), start = Start.ADot(Stands.Well), end = End.Dot(Stands.Off), onTap = {}, press = Press.Not(own("Update CortexKit on studio")))
                    Row(own("Model Runner"), over = own("Runs on"), end = End.Out, onTap = {})
                }
            }
        }
    }

    @Test
    fun threads() = looks("threads", displays) {
        FrameOfFonso(
            own("Juniper"), 0xff4f9c8a.toInt(),
            { RoundButton(Sign.Menu, own("Menu"), {}, dot = Dotted(own("Something new"))) }, { RoundButton(Sign.Filter, own("Filter"), {}) }, null, 0.dp,
        ) { room ->
          ListOfFonso(room) {
            item("low") { StandsRow(FaceOf("juniper.png"), "juniper", Standing(Stands.Well, own("Working")), own("Harbour walk · studio")) }
            item("says") {
                Says(FaceOf("juniper.png"), "juniper", Told(own("The map is drawn. I’m checking the walking times now.")), false, {}, Standing(Stands.Idle, own("Idle"))) {
                    SaysNote(own("Do not disturb"), Sign.BellOff)
                }
            }
            item("folded") {
                FoldingCard("folded", false) {
                    ThreadHead(
                        own("Handout for the harbour walk"), false, {}, own("3 open"), { Age(now - 240_000, AgeForm.Short) },
                        Beads(3, listOf(Bead.Done, Bead.Done, Bead.Active, Bead.Yours, Bead.Late, Bead.Waits, Bead.Open, Bead.Unknown), 2),
                        listOf(Marked(own("Your answer"), Tone.Amber), Marked(own("1 overdue"), Tone.Brick)), Told(own("The map is drawn. Now I’m checking the walking times."), listOf(ToldPart(4, 7, PartLook.Link))),
                    )
                }
            }
            item("open") {
                FoldingCard("open", true) {
                    ThreadHead(own("Signs at the east entrance"), true, {}, own("4 open"), { Age(now - 7_200_000, AgeForm.Short) }, status = Told(own("The Arabic line needs a wider sign.")))
                    FinishedSteps(own("2 finished"), false, false) {}
                    Step(Bead.Active, own("In progress"), Told(own("Check the walking times against the tide table")), false) { StepNote(own("due in 3h"), tone = Tone.Faint) }
                    Step(Bead.Yours, own("Waits for you"), Told(own("Choose what the first page shows")), false, onTap = {}) { AnswerPill(own("Your answer · 12m")) }
                    Step(Bead.Waits, own("Waiting"), Told(own("Print the sign")), false, onTap = {}) {
                        StepNote(own("Waiting on Moss · 2h"), face = FaceOf("moss.png"))
                        AnswerPill(own("Parked for later · 1h"), isParked = true, isBehind = true)
                    }
                    Step(Bead.Open, own("Not started"), Told(own("Send the handout to the printer")), true)
                }
            }
            item("note") { SignedNote(Sign.People, own("2 workers running")) }
          }
        }
    }

    /** A page on which something can be changed and saved, with the tabs that stay below its bar. */
    @Test
    fun changing() = looks("changing", displays) {
        Page(
            own("What Juniper is made of"), {}, say(R.string.page_back),
            above = { Tabs(listOf("Tools", "Automations", "Skills", "Workers", "Plugins").map(::own), 0, {}) },
            foot = { SaveButtons(own("2 changes"), own("Cancel"), {}, own("Save"), {}) },
        ) {
            item("rows") {
                RowsCard {
                    CheckRow(own("Code search"), true, {}, {}, own("Finds code by text, pattern or meaning."), End.Value(own("Direct")) + End.Arrow)
                    CheckRow(own("Browser"), false, {}, {}, own("Opens pages, reads them and acts on them."), more = listOf(Marked(own("Not saved yet"), Tone.Amber)))
                    CheckRow(own("Printer"), true, null, {}, more = listOf(Marked(own("Not available on studio."), Tone.Soft)))
                    Row(own("Automatic"), own("CortexKit sets these up for Juniper."), end = End.Unfolds(true), onTap = {})
                    Row(own("On demand"), end = End.Unfolds(false), onTap = {})
                    Row(own("Sleep"), end = End.Arrow, onTap = {}, press = Press.UnderWay)
                    Row(own("Wren"), start = Start.AFace(FaceOf("wren.png")), end = End.ASign(Sign.Quiet, own("Asleep")) + End.Arrow, onTap = {})
                }
            }
            item("some") {
                Card {
                    Steps3(listOf("Off", "Search", "Pinned").map(::own), 1, {}, can = setOf(0, 1))
                    Steps3(listOf("Off", "Search", "Pinned").map(::own), -1, {})
                }
            }
        }
    }

    @Test
    fun saving() {
        looks("saving-check") { Page(null, {}, say(R.string.page_back), foot = { SaveButtons(own("1 change"), own("Cancel"), {}, own("Verify it’s you to save"), {}) }) {} }
        looks("saving-why") {
            Page(null, {}, say(R.string.page_back), foot = { SaveButtons(own("1 change"), own("Cancel"), {}, own("Save"), {}, Press.Not(own("Choose at least one calendar first."))) }) {}
        }
        looks("saving-under-way") {
            Page(null, {}, say(R.string.page_back), foot = { SaveButtons(own("1 change"), own("Cancel"), {}, own("Saving…"), {}, Press.UnderWay) }) {}
        }
    }

    /** What something is made of in numbers, and what has happened. */
    @Test
    fun numbers() = looks("numbers", displays) {
        val prompt = Share(0.25f, Tone.Ink, 0.78f)
        val memory = Share(0.1f, Tone.Amber)
        val messages = Share(0.3f, Tone.Moss, 0.55f)
        Page(own("Details"), {}, say(R.string.page_back)) {
            item("shares") {
                Card {
                    Total(own("130k"), own("of 200k usable tokens"), own("65%"))
                    SharesBar(listOf(prompt, memory, messages))
                    ShareLine(prompt, own("System prompt"), own("50k"))
                    ShareLine(memory, own("Memory · 31"), own("≈20k"))
                    ShareLine(messages, own("Recent messages"), own("≈60k"))
                }
            }
            item("figures") { Figures(listOf(Figure(own("94%"), own("Read from cache")), Figure(own("1"), own("Bust"), Tone.Brick), Figure(own("212"), own("Steps")))) }
            item("said") { Happening(Bead.Said, own("The map is drawn. I’m checking the walking times now."), own("13:58"), false, isVoice = true) }
            item("done") { Happening(Bead.Done, own("Draw the map for the handout"), own("Done · 13:57"), false) }
            item("thread") { Happening(Bead.Thread, own("Signs at the east entrance"), own("New thread with 3 items · 12:38"), false) }
            item("gone") { Happening(Bead.Waits, own("Ask for a second price"), own("Removed · 10:02"), true, isGone = true) }
        }
    }

    @Test
    fun meters() = looks("meters", displays) {
        Page(own("Quotas"), {}, say(R.string.page_back)) {
            item("strip") {
                MeterStrip {
                    item("claude") { MeterTile(own("Claude"), own("Weekly limit left"), own("12%"), 0.12, Tone.Amber, {}) }
                    item("chatgpt") { MeterTile(own("ChatGPT"), own("5-hour limit left"), own("63%"), 0.63, Tone.Moss, {}) }
                    item("gemini") { MeterTile(own("Gemini"), own("Daily limit left"), own("88%"), 0.88, Tone.Moss, {}) }
                    item("unknown") { MeterTile(own("Another provider"), own("No reading"), own("—"), null, Tone.Soft, {}) }
                }
            }
            item("together") {
                Card {
                    Paragraph(own("Week together · 0.9 of 2 left"))
                    Meter(listOf(0.88, 0.22), Tone.Moss)
                }
            }
        }
    }

    @Test
    fun cards() = looks("cards", displays) {
        Page(null, {}, say(R.string.page_close), juniper, isOver = true) {
            item("wash") {
                Wash(own("Lasts until you revoke it"), Sign.Clock) { Paragraph(own("Juniper can use printer-site until you revoke it. You can revoke it under Permissions."), Letters.Second, Tone.Ink) }
            }
            item("card") {
                Card {
                    InLine {
                        Paragraph(own("printer-api"), Letters.Large)
                        Badge(own("API key"))
                        Badge(own("Broad"), Tone.Amber)
                    }
                    Paragraph(own("Used on api.harbour-print.example, under /v1"))
                    Box(Modifier.padding(vertical = 10.dp)) { CodeBox("apt-get install ghostscript --no-install-recommends --yes", say(R.string.copy)) {} }
                    Paragraph(own("The printer’s driver needs it to read PDF files."), Letters.Voice)
                    Box(Modifier.padding(vertical = 10.dp)) { Meter(0.62f) }
                    Age(now - 12 * 60_000)
                    Name(Named.Computer(name("home-pc")))
                    Name(juniper, FaceSize.Small)
                    Name(Named.Plugin(name("Tidy the board"), "@cortexkit/flow-board-tidy"))
                    InLine {
                        SmallButton(own("Try again"), {}, sign = Sign.Again)
                        SmallButton(own("Revoke"), {}, look = ButtonLook.DangerPlain)
                        SmallButton(own("Automation"), {}, Press.UnderWay)
                    }
                    TextLink(own("cortexkit.io/install"), {}, isAddress = true)
                }
            }
            cards(listOf("The key for the printer’s website", "GitHub: harbour-walk"), { it }) {
                Card {
                    Beside({ SmallButton(own("Revoke"), {}, look = ButtonLook.DangerPlain, about = own(it)) }) {
                        Paragraph(own(it), Letters.Title)
                        Paragraph(own("home-pc, studio"), Letters.Meta, Tone.Soft)
                    }
                    Beside({ TextLink(own("Confirm…"), {}, about = own(it)) }) { Paragraph(own("Needs your confirmation on studio"), Letters.Small, Tone.Amber) }
                    if (it.startsWith("GitHub")) Problem(own("studio: The key for GitHub has ended, so nothing can be read there."), listOf(Mark(own("studio"))))
                }
            }
            rowsCard(listOf("One", "Two", "Three"), { it }) { Row(own(it), end = End.Arrow, onTap = {}) }
        }
    }

    @Test
    fun asking() = looks("asking", displays) {
        Page(null, {}, say(R.string.page_close), asks = Asking(own("One of Juniper’s workers asks"), own("On studio"), FaceOf("juniper.png"), "agent_5a3e000000000001", own("A worker asked: ‹Print the handout›."))) {
            item("wash") { Wash(own("Juniper wants to use a secret")) { Paragraph(own("Expires in 9 min"), Letters.Small, Tone.Amber) } }
        }
    }

    @Test
    fun askingShort() = looks("asking-short") {
        Page(null, {}, say(R.string.page_close), asks = Asking(own("Tally asks"), own("On home-pc"), FaceOf("tally.png"))) {
            item("wash") { Wash(own("Tally wants to use a secret")) { Paragraph(own("Expires in 9 min"), Letters.Small, Tone.Amber) } }
        }
    }

    @Test
    fun codes() = looks("codes", displays) {
        fun line(vararg parts: String) = Revealed(parts.map { Revealed.Part(it, isCode = it.startsWith("\\u")) })
        Page(own("Email"), {}, say(R.string.page_back)) {
            item("text") {
                Card {
                    Paragraph(line("To: office@harbour-print.example"))
                    Paragraph(line())
                    Paragraph(line("Please pay the invoice ", "\\u202e", "fdp.exe", "\\u200b", " by Tuesday, so that we can send the first copy to the harbour office."))
                    Paragraph(line("\tCopies:  400"))
                }
            }
            item("words") { Card { Paragraph(line("On", "\\u200b"), Letters.Second, Tone.Soft) } }
        }
    }

    @Test
    fun allowing() = looks("allowing", displays) {
        Page(
            null, {}, say(R.string.page_close), asks = Asking(own("Juniper asks"), own("On home-pc"), FaceOf("juniper.png")),
            foot = {
                MainButton(own("Scroll down to allow"), {}, look = ButtonLook.Quiet)
                MainButton(own("Send it once"), {}, below = listOf(own("Verify it’s you to approve")), check = Means.Fingerprint)
                MainButton(own("Always allow"), {}, look = ButtonLook.Plain, below = listOf(own("Juniper may send email with Gmail to anna@harbour-print.example."), own("On studio and home-pc")), check = Means.Fingerprint)
            },
            last = { MainButton(own("Don’t send"), {}, look = ButtonLook.Plain) },
        ) {
            item("command") {
                Card {
                    CodeBox("apt-get install ghostscript --no-install-recommends --yes\n\nprintf '%s\\n' done", isWhole = true)
                    Fact(Sign.Folder, exact("/home/mila/print"))
                    Fact(Sign.Undo, own("Tally says it can be undone"))
                    Fact(Sign.Clock, own("Expires in 9 min"), Tone.Amber)
                }
            }
            item("code") { DigitsField(own("Code"), 12, "407193852", {}) }
            item("armed") { MainButton(own("Always allow these programs for this project"), {}, look = ButtonLook.Armed, check = Means.Fingerprint) }
        }
    }

    @Test
    fun `a program that asks, many words with their numbers, and something that has failed`() = looks("asked-by-program", displays) {
        Page(null, {}, say(R.string.page_close), asks = Asking(own("Credential Vault"), own("studio"), tile = OnTile.ASign(Sign.Key))) {
            item("failed") {
                Card(Tone.Brick) {
                    Paragraph(own("studio didn’t answer. Try again."), Letters.Title)
                    TwoButtonsInCard({ Button44(own("Try again"), {}, look = ButtonLook.Dark) }, { Button44(own("Start over"), {}) })
                    Paragraph(exact("/v1/api.harbour-print.example/keys/of/mila"), Letters.Small)
                }
            }
            item("words") { NumberedWords("maple wren thimble harbour pebble willow lantern moth acorn cinder clover dune".split(" ").map(::own), isInTwo = true) }
        }
    }

    @Test
    fun `a path never breaks behind its first slash, and only behind the others`() {
        assertEquals("/\u2060Users/\u200Bmila", exact("/Users/mila").shown)
        assertEquals("docs/\u200Ba.\u200Bmd", exact("docs/a.md").shown)
        assertEquals("cat /\u2060etc/\u200Bhosts", exact("cat /etc/hosts").shown)
        assertEquals("nothing of it is read aloud", "/Users/mila", exact("/Users/mila").said)
        assertEquals("one space between two sentences", "One. Two.", (own("One.") + own("Two.")).shown)
    }

    @Test
    fun buttons() = looks("buttons", displays) {
        Page(
            own("Buttons"), {}, say(R.string.page_back), actions = { RoundButton(Sign.Bell, own("Bell"), {}, count = 3) },
            foot = {
                TwoButtons({ Button44(own("Cancel"), {}) }, { Button44(own("Save"), {}, look = ButtonLook.Dark) })
            },
        ) {
            item("main") {
                Column {
                    MainButton(own("Allow"), {}, check = Means.Fingerprint)
                    MainButton(own("Sign in with Google"), {}, look = ButtonLook.Plain, logo = Logo.Google)
                    TwoButtons({ Button44(own("Cancel"), {}) }, { Button44(own("Hire Harbour-letters"), {}, look = ButtonLook.Dark) })
                    MainButton(own("Remove from this phone"), {}, look = ButtonLook.Danger)
                    MainButton(own("Discard"), {}, look = ButtonLook.DangerPlain)
                    MainButton(own("Installing"), {}, Press.UnderWay, sign = Sign.Save)
                    MainButton(own("Allow"), {}, Press.Not(own("Scroll down to allow")))
                    MainButton(own("Revoke"), {}, Press.Unsure(own("Checking…")), ButtonLook.Plain)
                }
            }
        }
    }

    /** TalkBack puts together what the parts of a button say. A description of the whole button would silence the small lines, and with them what is allowed. */
    @Test
    fun `TalkBack hears the check and the small lines of a button`() = screen({
        MainButton(own("Always allow"), {}, below = listOf(own("On studio and home-pc")), check = Means.Fingerprint)
    }) {
        val button = onNode(hasClickAction()).fetchSemanticsNode()
        val nodes = (button.root as ViewRootForTest).view.accessibilityNodeProvider
        fun heard(id: Int) = checkNotNull(nodes.createAccessibilityNodeInfo(id)).let { it.contentDescription ?: it.text }?.toString()
        fun part(words: String) = heard(onNodeWithText(words, useUnmergedTree = true).fetchSemanticsNode().id)
        assertEquals("the button says nothing in place of its parts", null, heard(button.id))
        assertEquals("Always allow, with your fingerprint", part("Always allow"))
        assertEquals("On studio and home-pc", part("On studio and home-pc"))
    }

    @Test
    fun `the sign of each check, and none before it is known`() = looks("checks", Display.all) {
        Page(own("Checks"), {}, say(R.string.page_back)) {
            item("main") {
                Column {
                    MainButton(own("Allow once"), {}, check = Means.Fingerprint)
                    MainButton(own("Allow once"), {}, check = Means.Face)
                    MainButton(own("Allow once"), {}, look = ButtonLook.Plain, check = Means.ScreenLock)
                    MainButton(own("Allow once, then verify it’s you"), {}, check = null)
                    MainButton(own("Waiting for you to verify it’s you…"), {}, Press.UnderWay, check = Means.Face)
                }
            }
        }
    }

    @Test
    fun `somebody who can't see the sign hears the check behind the words`() {
        for ((means, said) in listOf(
            Means.Fingerprint to "Allow once, with your fingerprint", Means.Face to "Allow once, with your face", Means.ScreenLock to "Allow once, with your screen lock", null to null,
        )) screen({ MainButton(own("Allow once"), {}, below = listOf(own("On studio")), check = means) }) {
            onNode(hasText("Allow once") and hasText("On studio") and hasClickAction()).assertExists()
            if (said == null) onNode(hasContentDescription("with your", substring = true)).assertDoesNotExist()
            else onNode(hasContentDescription(said) and hasClickAction()).assertExists()
        }
    }

    @Test
    fun `a value before and after`() = looks("before-and-after", Display.all) {
        val (before, after) = own("Before") to own("After")
        Page(own("Changes"), {}, say(R.string.page_back)) {
            item("short") { Card { BeforeAndAfter(before, own("Off"), after, own("On")) } }
            item("two lines") { Card { BeforeAndAfter(before, own("30 minutes"), after, own("Every hour, on the hour")) } }
            item("a long word") { Card { BeforeAndAfter(before, own("Off"), after, own("Harbourmasternotifications")) } }
            item("long") { Card { BeforeAndAfter(before, exact("~/Work/orchard"), after, own("~/Work/orchard, ~/Library/Application Support")) } }
        }
    }

    @Test
    fun `a value before and after is said as one thing`() = screen({ BeforeAndAfter(own("Before"), own("Off"), own("After"), own("On")) }) {
        onNodeWithContentDescription("Before: Off. After: On.").assertExists()
        onNode(hasText("Off")).assertDoesNotExist()
    }

    @Test
    fun holds() = looks("holds", displays) {
        Page(own("Shells"), {}, say(R.string.page_back)) {
            item("main") {
                Column {
                    HoldButton(own("Hold to delete account"), {})
                    HoldButton(own("Hold to stop"), {}, look = ButtonLook.Plain, sign = Sign.Pause)
                    HoldButton(own("Hold to delete account"), {}, Press.UnderWay)
                    HoldButton(own("Hold to stop"), {}, Press.Not(own("studio isn’t answering.")), ButtonLook.Plain)
                }
            }
        }
    }

    @Test
    fun choices() = looks("choices", displays) {
        Page(own("What Juniper is made of"), {}, say(R.string.page_back)) {
            item("tabs") { Tabs(listOf(own("Sign-ins & keys"), own("Secrets")), 0, {}) }
            item("more") { Tabs(listOf("Tools", "Automations", "Skills", "Workers", "Plugins", "Abilities").map(::own), 4, {}) }
            item("chips") { Chips(listOf("Once", "For an hour", "For a day", "Until you revoke it").map(::own), setOf(1), {}) }
            item("filters") { Chips(listOf("All", "Plugins", "Skills", "Automations", "Personas", "Models").map(::own), setOf(0), {}, isFilter = true) }
            item("steps") {
                Card {
                    Paragraph(own("Release notes"), Letters.Title)
                    Steps3(listOf("Off", "Search", "Pinned").map(::own), 2, {})
                    Steps3(listOf("Off", "Search", "Pinned").map(::own), 0, {}, Press.Not(own("Required by SWE head")))
                }
            }
            item("one") { Option(own("On all computers"), true, {}, own("home-pc and studio")) }
            item("two") { Option(own("Only on home-pc"), false, {}, own("studio keeps this permission.")) }
        }
    }

    @Test
    fun pictures() = looks("pictures", displays) {
        Page(own("Look & Feel"), {}, say(R.string.page_back)) {
            item("icons") {
                Card { PictureChoices(listOf("Cream", "Sand", "Butter", "Yellow", "Sunrise", "Night").map { PictureChoice(own(it), android.R.mipmap.sym_def_app_icon) }, 2, {}) }
            }
        }
    }

    @Test
    fun fields() = looks("fields", displays) {
        Page(own("Add a secret"), {}, say(R.string.page_back)) {
            item("search") { SearchField(own("Search permissions"), "", {}) }
            item("name") { Field(own("Name"), "printer-api", {}, own("Fonsos ask for it by this name."), typed = Typed.Exact) }
            item("host") { Field(own("Where it’s used"), "harbour print", {}, wrong = own("The host must be a plain lowercase host name, such as api.example.com.")) }
            item("hint") { Field(own("Note"), "", {}, hint = own("Why you changed it"), isLong = true) }
            item("key") { SecretField(own("Key"), {}, own("Sealed on this phone. Only your computers can open it, and Fonsos never see it.")) }
            item("digits") { DigitsField(own("Code"), 8, "407319", {}) }
        }
    }

    @Test
    fun providers() = looks("providers", displays) {
        fun provider(id: String?, name: String) = OnTile.AProvider(id, own(name))
        Page(null, {}, say(R.string.page_back)) {
            item("head") { Crown(provider("anthropic", "Claude"), own("Claude"), own("mila@example.com · on home-pc"), Stands.Well, own("Works")) }
            item("letter") { Crown(provider(null, "Mail for Mila"), own("Mail for Mila"), dot = Stands.Off) }
            item("rows") {
                RowsCard {
                    Row(own("ChatGPT"), own("studio"), Start.ATile(provider("openai", "ChatGPT"), Stands.Waits), End.Arrow, {}, note = own("Needs a new sign-in"))
                    Row(own("Google Gemini"), own("home-pc"), Start.ATile(provider("google", "Google Gemini"), Stands.Well, own("Works")), End.Value(own("Free")) + End.Arrow, {})
                    Row(own("Exa"), own("home-pc"), Start.ATile(provider("../exa", "Exa")))
                }
            }
        }
    }

    @Test
    fun boxes() = looks("field-boxes", displays) {
        fun line(name: String, text: String, hint: String? = null) = FieldLine(own(name), text, {}, hint?.let(::own), Typed.Address)
        Page(own("Add a secret"), {}, say(R.string.page_back)) {
            item("two") {
                FieldBox(own("Where it’s used"), listOf(line("Host", "api.harbour-print.example"), line("Path", "", "Path (optional), such as “/v1”")), own("Leave the path empty to allow every path."))
            }
            item("wrong") {
                FieldBox(
                    null, listOf(line("Host", "harbour print"), line("Path", "v1")), wrong = listOf(own("There’s a space in the address."), own("A path starts with /.")),
                    action = SectionAction(own("Remove")) {},
                )
            }
            item("one") { FieldBox(null, listOf(line("Header name", "", "Header name, such as “X-Api-Key”"))) }
            item("pale") { FieldBox(own("Site"), listOf(line("Site", "https://town.example")), press = Press.UnderWay) }
            item("name") { SecretField(own("Username"), {}, isShown = true) }
        }
    }

    @Test
    fun empty() = looks("empty", displays) {
        Page(own("Automations"), {}, say(R.string.page_back)) {
            item("empty") {
                Empty(own("No automations yet"), Sign.Flow, own("An automation does something again and again, or when something happens."), { SmallButton(own("Look at the templates"), {}) })
            }
        }
    }

    @Test
    fun sheet() = looks("sheet", displays) {
        Page(own("studio"), {}, say(R.string.page_back)) {
            item("card") { RowsCard { Row(own("Connected"), own("2 Fonsos: Moss and Tally"), Start.ADot(Stands.Well)) } }
        }
        Sheet(
            {}, own("Remove studio from this phone?"), own("Its Fonsos, asks, approval cards and rooms leave this phone until you pair it again."),
            foot = {
                MainButton(own("Remove from this phone"), {}, look = ButtonLook.Danger)
                MainButton(own("Keep it"), {}, look = ButtonLook.Plain)
            },
        ) {
            Wash(own("Not sent yet")) { Paragraph(own("The wider sign is fine. Please order it."), tone = Tone.Ink) }
        }
    }

    @Test
    fun fullSheet() = looks("full-sheet", displays) {
        Page(own("Sign-ins & keys"), {}, say(R.string.page_back)) {}
        FullSheet({}, own("Add a secret"), say(R.string.cancel), { Button44(own("Save"), {}, look = ButtonLook.Dark) }) {
            Chips(listOf("API key", "Site login", "Password for sudo").map(::own), setOf(0), {})
            Field(own("Name"), "", {})
        }
    }

    @Test
    fun `the buttons of a sheet stay in one line when words stand below one of them`() {
        val save = @Composable { Button44(own("Save"), {}, Press.Not(own("Something is still missing.")), ButtonLook.Dark, isAtEnd = true) }
        for (sheet in listOf<@Composable () -> Unit>(
            { FullSheet({}, own("Add a secret"), own("Cancel"), save) {} },
            { Sheet({}, own("Add a secret"), top = { SheetTop(own("Add a secret"), { Button44(own("Cancel"), {}) }, save) }) {} },
        )) screen(sheet) {
            onNodeWithText("Something is still missing.").assertExists()
            val (start, end) = listOf("Cancel", "Save").map { onNode(hasText(it) and hasClickAction()).fetchSemanticsNode().boundsInRoot.center.y }
            assertEquals(start, end, 1f)
        }
    }

    @Test
    fun stepSheet() = looks("step-sheet", displays) {
        Page(own("Sign-ins & keys"), {}, say(R.string.page_back)) {}
        StepSheet(
            {}, own("Send to"), own("Send to"), say(R.string.cancel), { Button44(own("Send"), {}, Press.Not(own("Nobody is chosen"), isSaidElsewhere = true)) },
            above = { Note(own("At most 8 at once.")) },
        ) {
            item("note") { Field(own("Note"), "", {}, hint = own("Add a note"), isLong = true, isKept = true, showsLabel = false) }
            item("one") { RowsCard { Row(juniper, own("home-pc"), End.Tick(true), {}) } }
            item("two") { RowsCard { Row(juniper, own("studio"), End.Tick(false), {}, Press.Not(own("At most 8 at once."), isSaidElsewhere = true)) } }
            item("later") { ComesLater() }
        }
    }

    @Test
    fun cameOf() {
        @Composable
        fun sheet(short: @Composable ColumnScope.() -> Unit) = StepSheet({}, own("Send to"), null, null, { Button44(say(R.string.done), {}) }, short = short) {}
        looks("came-of", displays) {
            Page(own("Sign-ins & keys"), {}, say(R.string.page_back)) {}
            sheet { CameOf(FaceOf("juniper.png"), Sign.Person, Came.Not, own("Couldn’t send to Juniper"), own("Juniper isn’t running anymore."), own("It’s in the chat.")) }
        }
        looks("came-of-room") {
            Page(own("Sign-ins & keys"), {}, say(R.string.page_back)) {}
            sheet { CameOf(null, Sign.Room, Came.There, own("Sent to Harbour walk")) }
        }
        looks("came-of-several", displays) {
            Page(own("Sign-ins & keys"), {}, say(R.string.page_back)) {}
            sheet { for (one in Came.entries) RowsCard { Row(juniper, own(one.name), End.HowItCame(one)) } }
        }
    }

    @Test
    fun menu() = looks("menu", displays) {
        val at = rememberMenuPlace()
        Page(own("Fonsos"), {}, say(R.string.page_back), actions = { RoundButton(Sign.More, own("More"), {}, at = at) }) {
            item("card") { RowsCard { Row(juniper, own("Drawing the map"), End.Arrow, {}) } }
        }
        Menu(
            listOf(
                MenuItem(own("Fonsos"), Sign.People, isOn = true) {}, MenuItem(own("Computers"), Sign.Computer) {},
                MenuItem(own("Delete"), Sign.Bin, tone = Tone.Brick, press = Press.Not(own("studio isn’t answering"))) {}, MenuItem(own("Settings"), Sign.Gear, isApart = true) {},
            ),
            at, {},
        )
    }

    @Test
    fun said() = looks("said", listOf(Display.Light)) {
        FullPage(own("Set up your computer"), foot = { MainButton(own("Share the link"), {}) }) {
            FullWords(own("On that computer, go to cortexkit.io/install and install CortexKit."), listOf(Mark(own("cortexkit.io/install"))))
        }
        Said(own("Copied"), {})
    }

    @Test
    fun reading() = looks("reading", displays) {
        ReadingPage(
            Showing(Sign.File, own("handout.md"), own("home-pc · 637 bytes")), {}, own("Close"), actions = { RoundButton(Sign.Share, own("Share"), {}) },
            strip = { Strip(listOf(InStrip(own("Now"), true), InStrip(own("Your notes · 13:20"), false), InStrip(own("Your notes · 22 Dec"), false, isKept = false))) {} },
            floats = { FloatingBar(Sign.Quote, own("1 note not sent · 3 open"), {}, own("Notes"), own("It wasn’t sent. Try again."), end = { SmallButton(own("Send to Juniper"), {}, look = ButtonLook.Amber) }) },
        ) {
            Column(Modifier.padding(vertical = 16.dp)) {
                Row(Modifier.padding(horizontal = 16.dp, vertical = 14.dp), androidx.compose.foundation.layout.Arrangement.spacedBy(40.dp)) {
                    NoteNumber(1, true, own("Note 1"), {})
                    NoteNumber(12, false, own("Note 12"), {}, own("New"))
                }
                NoteCard(3, false, own("Comment"), own("Is the rail on the right side?"), own("The rail is on the harbour side"), own("Open · 1 new answer"), Tone.Amber, {}, isNew = true, place = own("Lines 8–10"))
                NoteCard(4, true, own("Suggest change"), null, own("The stone lookout"), own("Not sent"), Tone.Soft, {})
            }
        }
    }

    @Test
    fun talkAboutANote() = looks("note", displays) {
        Page(own("Notes"), {}, say(R.string.page_back)) {}
        Sheet({}, own("Comment"), top = { SheetTop(own("Comment"), { Button44(own("Close"), {}) }, { Button44(own("Mark done"), {}, look = ButtonLook.Dark) }) }) {
            Quoted(own("The rail is on the harbour side"))
            MarkedLine(own("Done · not sent"), Tone.Soft) { TextLink(own("Undo"), {}) }
            SaidCard(true, own("You · 13:20")) { Paragraph(own("Is the rail on the right side?"), Letters.Body) }
            SaidCard(false, own("Juniper · 13:26")) { Paragraph(own("It is on your left."), Letters.Body) }
            AnswerField(own("Answer"), FromCore(1, 0, "Thanks"), { _, _ -> }, own("Add answer"), {})
        }
    }

    /** A sheet that goes through several things of one sort, with pieces of the three sorts of card. */
    @Test
    fun walk() = looks("walk", displays) {
        Page(own("Juniper"), {}, say(R.string.page_back)) {}
        ListSheet(
            {}, own("Check the page size"),
            top = { SheetTop(own("Check the page size"), { RoundButton(Sign.Close, own("Close"), {}) }, lines = 3) { Paragraph(own("14:06 · Running · 12 s"), Letters.Small) } },
            foot = { Walk(own("12 of 12"), own("The one before"), true, {}, own("The next one"), false) {} },
        ) {
            for ((at, ground) in Ground.entries.withIndex()) {
                item("heading $at") { Section(own(ground.name)) { Paragraph(own("9 lines"), Letters.Meta, Tone.Soft) } }
                for (piece in 0..2) item("$at $piece") {
                    CardPiece(piece == 0, piece == 2, ground) { Column(Modifier.padding(horizontal = 14.dp, vertical = 6.dp)) { Paragraph(own("Line $piece"), Letters.Code) } }
                }
            }
        }
    }

    @Test
    fun overPictures() = looks("over-pictures", displays) {
        BlackPage({ BlackButton(Sign.Close, own("Close"), {}) }, { BlackButton(Sign.Save, own("Save"), {}) }, {}) {
            WordsOnBlack(own("This video can’t be played."), second = own("84 of 231 MB"), button = { SmallButton(own("Open with…"), {}) })
            Box(Modifier.padding(top = 160.dp, start = 24.dp)) { OnPicture(own("1 of 2")) }
            Box(Modifier.padding(top = 220.dp, start = 24.dp)) { NameOnBlack(own("harbour-morning.mp4")) }
        }
    }

    @Test
    fun signs() = looks("signs", listOf(Display.Light)) {
        Page(own("Signs"), {}, say(R.string.page_back)) {
            for (row in Sign.entries.chunked(8)) item(row.first()) {
                Row(Modifier.padding(horizontal = 16.dp, vertical = 8.dp), androidx.compose.foundation.layout.Arrangement.spacedBy(18.dp)) { row.forEach { SignOf(it) } }
            }
        }
    }

    /** The panel that lies over that bar, and what a list in it is made of. */
    @Test
    fun footPanel() = looks("foot-panel", displays) {
        WithBar(
            bar = { Bar(isWriting = false, { FaceButton(FaceOf("juniper.png"), own("Juniper"), {}) }) { BarBox { BarWords(own("Below the panel")) } } },
            over = {
                FootPanel(own("Juniper")) {
                    FootPanelPage {
                        PanelHead(FaceOf("juniper.png"), own("Close"), {}, own("Claude Opus 5.6"), own("high · Fast"), {}) {
                            PanelNote(own("Answered by GPT-5.6 instead of Claude Opus 5.6"), Tone.Amber)
                            PanelNote(own("Applies from the next message"))
                        }
                        PanelRow(Sign.Timer, own("New plan"), own("Waiting")) {}
                        PanelTotal(own("124k"), own("of 200k usable tokens"), own("62%"), listOf(Share(0.3f, Tone.Ink), Share(0.32f, Tone.Moss)), null) {}
                    }
                }
            },
            isOverBar = true,
        ) {}
    }

    @Test
    fun footPanelList() = looks("foot-panel-list", displays) {
        WithBar(
            bar = {},
            over = {
                FootPanel(own("Model")) {
                    PanelTop(own("Model"), own("Back")) {}
                    ModelRow(
                        "anthropic", own("Claude Opus 5.6"), null, true, {},
                        listOf(listOf(SmallChoice(own("medium"), false, own("default")) {}, SmallChoice(own("high"), true) {}), listOf(SmallChoice(own("Standard"), true) {}, SmallChoice(own("Fast"), false) {})),
                    )
                    ModelRow("nobody-knows", own("Harbour 2"), own("Pay per token"), false, {}, emptyList())
                }
            },
            isOverBar = true,
        ) {}
    }

    /** The bar at the foot of a chat, with what can stand in it, above it and below it. */
    @Test
    fun bar() = looks("bar", displays) {
        val close = own("Take it away")
        WithBar(
            bar = {
                Bar(isWriting = false, { FaceButton(FaceOf("juniper.png"), own("Juniper"), {}, isThinking = true) }, { SwitchAboveField(Sign.Bell, own("Urgent"), own("Wakes them now."), true) {}; AboveField(own("The file couldn’t be read."), close, {}, tone = Tone.Brick) }, { BelowField(own("Too long by 13 KB.")) }) {
                    BarBox {
                        Tray(1) { FileTile(own("harbour-plan.pdf"), own("1.2 MB"), false, close) {} }
                        BarWords(own("The recording stopped.")) {
                            QuietButton(own("Discard")) {}
                            SmallButton(own("Use it"), {}, look = ButtonLook.Dark)
                        }
                    }
                }
            },
            over = {
                OverCard(own("Commands")) {
                    OverHeading(own("Summarize"), own("Context"))
                    ValueRow(own("Keep the newest N messages"), own("That isn’t a number.")) { NumberAtEnd { SmallField(own("Keep"), "x", {}, isNumber = true, isWrong = true) } }
                    Progress(own("Summarizing"), own("A few minutes in all."), count = own("340 of 1199"), part = 0.28f)
                    FactGrid(listOf(FactOf(own("Errors"), own("2"), Tone.Brick), FactOf(own("Files"), own("1284"))))
                    WaysToAdd(listOf(WayToAdd(Sign.Picture, own("Photo")) {}, WayToAdd(Sign.File, own("File")) {}))
                }
            },
        ) {}
    }

    /** With a picture of the camera, the creature is smaller and the words have less room. */
    @Test
    fun calling() = looks("calling", displays + Display.Small) {
        PageOfCall(
            own("Juniper"), own("Voice call · 3:41"), FaceOf("juniper.png", 0xff4f9c8a.toInt()), "juniper", { RoundButton(Sign.Down, own("Back"), {}) },
            foot = {
                CallKeys {
                    CallKey(Sign.MicrophoneOff, own("Unmute"), {}, isOn = true, 0xff4f9c8a.toInt(), says = own("Muted"))
                    CallKey(Sign.Loud, own("Speaker"), {}, isSwitch = true)
                    CallKey(Sign.Film, own("Camera"), {}, isSwitch = true, isStarting = true)
                    EndCallKey(own("End call")) {}
                }
            },
            picture = { OwnPicture(isComing = false, own("Turn to the front camera"), {}) { Box(Modifier.background(Color(0xff8fa79a))) } },
            said = SaidOnCall(own("Juniper"), own("I see the sign at the fork. The upper path is the one to the right.")),
        ) {
            CallStands(own("Looking it up"), 0xff4f9c8a.toInt())
            CallStands(own("Muted"), sign = Sign.MicrophoneOff)
        }
    }

    @Test
    fun `call-over`() = looks("call-over", displays) {
        PageOfCall(
            own("Juniper"), own("Voice call"), FaceOf("juniper.png", 0xff4f9c8a.toInt()), "juniper", { RoundButton(Sign.Down, own("Back"), {}) },
            foot = { MainButton(own("Close"), {}, look = ButtonLook.Plain) }, isOver = true,
        ) { CallIsOver(own("Couldn’t start the call: a spending limit was reached.")) }
    }

    @Test
    fun `call-talk`() = looks("call-talk", displays) {
        Page(null, {}, own("Back"), heads = Heading(own("Call with Juniper"), own("Today, 14:00 · 6 min · Camera on"), FaceOf("juniper.png"))) {
            item("aside") { Aside(own("The start of this call isn’t here.")) }
            item("1") { Spoken(isOwn = false, own("Juniper"), own("Hi Mila. The harbour walk is open here. What’s on your mind?")) }
            item("2") { Spoken(isOwn = true, own("You"), own("Which path is better with a pram?")) }
        }
    }

    @Test
    fun posts() = looks("posts", displays) {
        val moss = FaceOf("moss.png", 0xffd8b83a.toInt())
        val items = listOf(MenuItem(own("Copy"), Sign.Copy) {})
        WithBar({ Bar(isWriting = false) { BarBox { BarWords(own("You can’t post in this room.")) } } }) { covered ->
            TalkPage(own("Harbour walk"), {}, say(R.string.page_back), listOf("missing", "day", "came", "first", "second", "new", "own"), { it }, { it }, covered, rememberTalk(null)) { _, one ->
                when (one) {
                    "missing" -> MissingRows(own("Reading earlier posts…"), isComing = true) {}
                    "day" -> DayLine(own("Yesterday"))
                    "came" -> QuietLine(own("Moss agreed"), own("The wide one."))
                    "first" -> PostPlace(PostBy(own("Moss"), moss, own("13:20")), isOwn = false, isFirst = true) { PostCard(isOwn = false, items) { Paragraph(own("The printer needs the sizes by four."), Letters.Body) } }
                    "second" -> PostPlace(null, isOwn = false, isFirst = false) {
                        PostCard(isOwn = false, items, over = {
                            Answered(own("Moss"), moss, own("The printer needs the sizes by four.")) {}
                            OwnWords(own("You answered on the phone"), {}) { Paragraph(own("The wider one is fine."), Letters.Body) }
                        }) {
                            Paragraph(own("Then I order it now."), Letters.Body)
                            Agreed(own("Moss and Tally"))
                            Agreed(own("Sending your agreement…"), isUnderWay = true)
                        }
                    }
                    "new" -> NewLine(own("New"))
                    else -> PostPlace(null, isOwn = true, isFirst = true, below = { Paragraph(own("14:02"), Letters.Meta) }) { PostCard(isOwn = true, items) { Paragraph(own("Yes, 2 km."), Letters.Body) } }
                }
            }
        }
    }

    @Test
    fun `a talk of two others`() = looks("sides", displays) {
        WithBar({}) { covered ->
            TalkPage(
                own("Juniper ⇄ Moss"), {}, say(R.string.page_back), listOf("one", "two", "three"), { it }, { it }, covered, rememberTalk(null), second = own("Their conversation"),
                actions = { FaceButton(FaceOf("moss.png"), own("Open Moss"), {}) },
            ) { _, one ->
                when (one) {
                    "one" -> SidePost(isAtEnd = false, 0xff6d6f98.toInt(), isFirst = true, over = { Paragraph(own("Urgent"), Letters.Meta, Tone.Amber) }, below = { Paragraph(own("13:20"), Letters.Meta) }) { Paragraph(own("Do you have the sizes?"), Letters.Body) }
                    "two" -> SidePost(isAtEnd = true, 0xff4f8573.toInt(), isFirst = true, isMarked = true) { Paragraph(own("120 by 40 centimetres, and 90 by 30 for the other two."), Letters.Body) }
                    else -> SidePost(isAtEnd = true, null, isFirst = false, below = { Paragraph(own("13:22"), Letters.Meta) }) { Paragraph(own("Please order that."), Letters.Body) }
                }
            }
        }
    }

    @Test
    fun rooms() = looks("rooms", displays) {
        Page(own("Rooms"), {}, say(R.string.page_back)) {
            item("one") { RoomCard(RoomMark(0.35f), own("Harbour walk"), own("Channel"), null, own("@1"), own("4"), own("1 mention · 4 unread"), {}) }
            item("two") { RoomCard(RoomMark(0.05f), own("Signs and printing"), own("Channel · studio"), own("Not syncing with your other computers"), null, own("99+"), own("More than 99 unread"), {}) }
            item("three") { RoomCard(RoomMark(0.6f), own("Winter hours"), own("Creating…"), null, null, null, null, null, isUnderWay = true) }
            item("four") { RoomCard(RoomMark(0.6f, isOver = true), own("Which path for the winter?"), own("Meeting · Ended"), null, null, null, null, {}) }
        }
    }
}
