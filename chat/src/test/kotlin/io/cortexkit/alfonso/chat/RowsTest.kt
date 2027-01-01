package io.cortexkit.alfonso.chat

import androidx.activity.ComponentActivity
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.OnMessage
import io.cortexkit.alfonso.bridge.PictureShows
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.chat.Above
import io.cortexkit.alfonso.bridge.chat.Answer
import io.cortexkit.alfonso.bridge.chat.ArrivalOpens
import io.cortexkit.alfonso.bridge.chat.Call
import io.cortexkit.alfonso.bridge.chat.CallState
import io.cortexkit.alfonso.bridge.chat.ChangedFile
import io.cortexkit.alfonso.bridge.chat.Changes
import io.cortexkit.alfonso.bridge.chat.File
import io.cortexkit.alfonso.bridge.chat.FileKey
import io.cortexkit.alfonso.bridge.chat.FileOpens
import io.cortexkit.alfonso.bridge.chat.Letter
import io.cortexkit.alfonso.bridge.chat.Note
import io.cortexkit.alfonso.bridge.chat.OnRefused
import io.cortexkit.alfonso.bridge.chat.PeerThread
import io.cortexkit.alfonso.bridge.chat.Picture
import io.cortexkit.alfonso.bridge.chat.Question
import io.cortexkit.alfonso.bridge.chat.Remark
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.chat.Sign
import io.cortexkit.alfonso.bridge.chat.Stands
import io.cortexkit.alfonso.bridge.chat.Stays
import io.cortexkit.alfonso.bridge.chat.Stretch
import io.cortexkit.alfonso.bridge.chat.Tone
import io.cortexkit.alfonso.bridge.chat.VoiceCall
import io.cortexkit.alfonso.bridge.chat.Who
import io.cortexkit.alfonso.bridge.display.Below
import io.cortexkit.alfonso.bridge.display.Font
import io.cortexkit.alfonso.bridge.display.Form
import io.cortexkit.alfonso.bridge.display.Part
import io.cortexkit.alfonso.bridge.display.RowCard
import io.cortexkit.alfonso.bridge.display.RowEnd
import io.cortexkit.alfonso.bridge.display.Shows
import io.cortexkit.alfonso.bridge.display.Size
import io.cortexkit.alfonso.bridge.display.Source
import io.cortexkit.alfonso.bridge.display.SourceKind
import io.cortexkit.alfonso.bridge.display.ToolSign
import io.cortexkit.alfonso.bridge.display.Width
import io.cortexkit.alfonso.bridge.documents.Opening
import io.cortexkit.alfonso.bridge.documents.Shape
import io.cortexkit.alfonso.bridge.documents.Small
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.documents.Within
import io.cortexkit.alfonso.bridge.causes.MessageLook
import io.cortexkit.alfonso.bridge.causes.MessageStanding
import io.cortexkit.alfonso.bridge.outbox.Command
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.outbox.TakingBack
import io.cortexkit.alfonso.bridge.outboxwords.Help
import io.cortexkit.alfonso.bridge.outboxwords.Step
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.things.OutboxActions
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import io.cortexkit.alfonso.bridge.display.Tone as MakersTone
import io.cortexkit.alfonso.bridge.documents.Shows as InPlace
import io.cortexkit.alfonso.bridge.display.Text as MakersText
import io.cortexkit.alfonso.bridge.documents.Source as From

/** Each kind of row, in each state that its type knows, and what a tap on it does. */
@OptIn(ExperimentalTestApi::class)
class RowsTest : ScreenTest() {
    @Before
    fun beginsAnew() = LastChat.forget()

    private fun looks(
        name: String, rows: List<Row>, on: List<Display> = listOf(Display.Light), works: Boolean = false, pictures: Map<String, List<PictureShows>> = emptyMap(), faces: Map<FonsoId, Face> = emptyMap(),
        before: AndroidComposeUiTest<ComponentActivity>.() -> Unit = {},
    ) = looks(name, on, before) { Chat(Shown(rows, facts.copy(works = works), pictures = pictures, faces = faces)) }

    // ---- Work ----

    private fun call(
        key: String, title: String, detail: String = "", sign: Sign = Sign.Terminal, state: CallState = CallState.Over, took: String = "", failed: Boolean = false, dropped: Boolean = false, body: String? = null,
        form: Form = Form(if (body == null) Below.Nothing else Below.Lines(1)), card: RowCard? = null, above: Above = Above.SameBlock, code: Boolean = false, under: String? = null, began: Long = 0,
    ) = row(key, Says.Call(Call(sign, title, detail, code, cutMiddle = false, state, failed, unanswered = false, dropped, body?.let { written(it) }, took, began, form, card, "call_$key")), above, under)

    private fun badge(text: String, tone: MakersTone) = RowEnd(Width.Own, listOf(Part(null, Width.Own, Shows.Badge(text, tone))))
    private fun code(text: String) = listOf(Part(null, Width.Whole, Shows.Text(MakersText(Source(text, written = null, SourceKind.Plain, folds = false, leftOut = 0), Font.Mono, Size.Small, MakersTone.Quiet, null))))
    private fun card(sign: ToolSign, title: String, detail: String, end: RowEnd?, below: String? = null, failed: Boolean = false) = RowCard(sign, title, detail, cutMiddle = false, failed, end, below?.let(::code))

    private val change = changed("−The walk takes an hour.\n+The upper path takes 35 minutes.")

    private fun changed(lines: String) = call(
        "c3", "handout.md", "harbour", Sign.Pencil, CallState.Changed(1, 1), form = Form(Below.Code(2)),
        card = card(ToolSign.Edit, "handout.md", "harbour", null, lines), above = Above.Apart,
    )

    @Test
    fun `everything that it does, live`() {
        live("06-everything", change, listOf(Display.Light, Display.Dark))
        // Here a line of code that is too long is cut off, as everywhere in a row. Its page has all of it. This one fits.
        live("06-everything", changed("−It takes an hour.\n+It takes 35 minutes."), listOf(Display.Small))
    }

    private fun live(name: String, change: Row, on: List<Display>) = looks(
        name,
        listOf(
            put, row("t1", Says.Thinking(written("The first page has room for one map and three lines. The ramp should be one of them."), dropped = false, still)),
            call("c1", "handout.md", "harbour", Sign.FileText, took = "0.4 s"), said("w1", "The first page has room for three lines. I’ll shorten the old text.", bubble = false), change,
            call("c4", "Check the page size", state = CallState.Runs), now(),
        ),
        on = on, works = true,
    )

    @Test
    fun `rows by the makers of the tools`() = looks(
        "201-tools",
        listOf(
            me("q", "Does the first page fit on A5?"), said("w1", "I’ll measure it.", bubble = false),
            call("c1", "x", form = Form(Below.Lines(2)), card = card(ToolSign.Terminal, "Check the page size", "pdfinfo", badge("Exit 1", MakersTone.Bad), "Page size: 595 x 842 pts (A4)\nError: expected 420 x 595", failed = true), above = Above.Apart),
            call("c2", "x", card = card(ToolSign.Search, "“@page”", "in print", badge("3 matches", MakersTone.Quiet))),
            call("c3", "x", form = Form(Below.Lines(2)), card = card(ToolSign.Edit, "handout.css", "print", badge("+4 −1", MakersTone.Good), "+ size: A5;\n+ margin: 9mm;")),
            call("c4", "x", form = Form(Below.Lines(1)), card = card(ToolSign.Terminal, "Check the page size", "pdfinfo", badge("Done", MakersTone.Good), "Page size: 420 x 595 pts (A5)")),
            said("w2", "Now it does. The page was set to **A4**; I’ve changed it to A5.", bubble = false),
        ),
    )

    @Test
    fun `how a step can stand`() = looks(
        "06-steps",
        listOf(
            call("c1", "pdfinfo -box", "in print", took = "1.2 s", code = true, above = Above.Apart), call("c2", "Watch the tide table", state = CallState.RunsBehind),
            call("c3", "Print the handout", state = CallState.Ended(Remark("Exit 1", Tone.Bad)), failed = true), call("c4", "Asked about the ramp", sign = Sign.Question, body = "Is 8 m right for the ramp?"),
            call("c5", "tides.csv", "data", Sign.FileText, took = "0.1 s", dropped = true), call("c6", "Both tables", state = CallState.Ended(Remark("Stopped", Tone.Careful))),
            row("n1", Says.Note(Note("Tide tables", "The table for Friday is new.", Tone.Quiet, null, null, "14:02")), Above.SameBlock),
            row("t1", Says.Thinking(written("The table is older than the walk."), dropped = true, still), Above.SameBlock),
            row("a1", Says.Aside(written("Now I’ll write both times below the map."), still)),
        ),
    )

    @Test
    fun `how long a step runs`() = looks(
        "06-running",
        listOf(
            call("c1", "handout.md", "harbour", Sign.FileText, took = "0.4 s", above = Above.Apart), call("c2", "Check the page size", state = CallState.Runs, began = now - 2_000),
            call("c3", "Print the handout", state = CallState.Runs, began = now - 12_300), call("c4", "Watch the tide table", state = CallState.RunsBehind, began = now - 3_900_000),
            call("c5", "Wait", "Check the times", Sign.Timer, CallState.Runs, began = now - 60_000), call("c6", "Nobody knows since when", state = CallState.Runs),
        ),
        on = Display.all, works = true,
    )

    @Test
    fun `stretches of work, open and closed`() = looks(
        "06-stretches",
        listOf(
            put, row("s1", Says.Stretch(Stretch(listOf("Read 3 files", "Ran 2 commands"), 0, "2m 14s", null, null, open = false))), said("w1", "The first page has room for three lines.", bubble = false),
            row("s2", Says.Stretch(Stretch(listOf("Changed handout.md", "Checked the page size"), 1, "12s", null, 1_200, open = true))),
            call("c1", "handout.md", "harbour", Sign.Pencil, CallState.Changed(4, 1), above = Above.UnderLine, under = "s2"), call("c2", "Check the page size", state = CallState.Ended(Remark("Exit 1", Tone.Bad)), failed = true, under = "s2"),
        ),
    )

    @Test
    fun `a stopped answer`() = looks(
        "04-stopped", listOf(which, said("m2", written(paragraph("The **upper path**. It’s level apart from"), bullets("**Length:** 1.9 km")), bubble = false, isStopped = true)), listOf(Display.Light, Display.Dark),
    )

    // ---- What came, and what the app says ----

    private fun letter(from: Who, text: String, subject: String? = null, lead: String? = null, to: Who? = null, urgent: Boolean = false, ended: Remark? = null, opens: ArrivalOpens = ArrivalOpens.Words, peer: PeerThread? = null) =
        Letter("l${text.length}", from, to, subject, lead, written(text), "14:02", urgent, ended, null, opens, peer)

    private val moss = Who.Fonso("Moss", "moss")

    @Test
    fun newMail() = looks(
        "04-new-mail",
        listOf(
            row("m1", Says.Arrivals("Woken" to "14:02", listOf(letter(Who.Mail, "3 new mails to \u2066billing@example.com\u2069")))),
            row("m2", Says.Arrivals(null, listOf(letter(Who.Mail, "New mail")))),
        ),
        Display.all,
    )
    private val between = row("b1", Says.BetweenFonsos(letter(Who.Fonso("Juniper", "juniper"), "The ramp is 8 m long. Can you check whether that fits on the wide sign?", to = moss, peer = PeerThread("moss", "msg_1"))))

    @Test
    fun `what reached the Fonso`() = looks(
        "04-arrivals",
        listOf(
            row(
                "a1",
                Says.Arrivals(
                    "Woken" to "14:02",
                    listOf(
                        letter(Who.Other("Rooms", "Harbour walk"), "The printer needs the sizes by four.", lead = "Moss:", opens = ArrivalOpens.Room("rm_1", 4), urgent = true),
                        letter(Who.Worker("Worker"), "All times agree with the survey.", subject = "Reviewing the walking times", ended = Remark("Delivered", Tone.Good), opens = ArrivalOpens.Work("w1", null)),
                    ),
                ),
            ),
            between, row("a2", Says.Arrivals(null, listOf(letter(Who.Other("Notice", null), "The price for the wider sign has arrived.")))),
        ),
        listOf(Display.Light, Display.Dark),
        faces = listOf("juniper", "moss").associate { FonsoId(it) to Face("$it.png", null) },
    )

    @Test
    fun `lines of the app`() = looks(
        "04-notes",
        listOf(
            which, row("n1", Says.Note(Note(null, "The Fonso’s account is at its limit.", Tone.Careful, "It goes on at 15:00.", "Harbour Models" to "Rate limit reached for this hour.", ""))),
            row("n2", Says.Note(Note(null, "Another model answered.", Tone.Model, null, null, ""))), row("n3", Says.Note(Note(null, "This reply couldn’t be finished.", Tone.Bad, null, null, ""))),
            row("n4", Says.Note(Note(null, "The chat was shortened here.", Tone.Quiet, null, null, ""))),
        ),
        before = { onNodeWithText("Details").performTouchInput { click() } },
    )

    private val asks = row("q1", Says.Question(Question("ask_1", "Asks you", "What should the first page of the handout show?", isEarlier = false, count = null, answers = emptyList(), waits = true, stands = "Waiting for your answer")))

    @Test
    fun `questions`() = looks(
        "04-questions",
        listOf(
            row("q0", Says.Question(Question("ask_1", "Asks you: What should the first page of the handout show?", "What should the first page of the handout show?", isEarlier = true, count = null, answers = emptyList(), waits = true, stands = ""))),
            row("q2", Says.Question(Question("ask_2", "Asked you", "May the ramp get its own picture?", isEarlier = false, count = null, answers = listOf(null to "You answered · Yes, a small one."), waits = false, stands = ""))),
            row("q3", Says.Question(Question(null, "Asked you", "Which paper should the sign be printed on?", isEarlier = false, count = null, answers = emptyList(), waits = false, stands = "Dismissed"))),
            // One that went to another Fonso, of which nothing more is known: its heading says all.
            row("q4", Says.Question(Question("ask_4", "Asked Tally", "Which printer is open on Monday?", isEarlier = false, count = null, answers = emptyList(), waits = false, stands = ""))),
            row("x1", Says.Answer(Answer("ask_1", written("The page has room for one picture only."), "What should the first page of the handout show?"))), asks,
        ),
        on = Display.all + Display.LargeDark,
    )

    @Test
    fun `a call that is over, and what was said on it`() = looks(
        "165-call",
        listOf(
            which, said("m2", upperPath), put, said("m5", written("I’ve added the walking time with a pram, thirty-five minutes, and the two benches to the first page."), about = "You said on the call: «Please add the walking time with a pram, and where the benches are.»"),
            row("v1", Says.VoiceCall(VoiceCall("Call · 6 min", "14:06 · Read the whole conversation", "call_v"))),
        ),
    )

    @Test
    fun `changes, and what a message answers`() = looks(
        "04-changes",
        listOf(
            me("m1", "Yes, but with the wide sign.", quote = "Shall I send the handout to the printer with the wide sign or the narrow one?"),
            said("m2", written("Then it goes out today."), quote = "Yes, but with the wide sign."),
            row(
                "d1",
                Says.Changes(Changes("harbour-walk", "Commit 5d20c8a", 24, 6, listOf(ChangedFile("M", "print/handout.md", 18, 5), ChangedFile("M", "print/handout.css", 6, 1)), "and 2 more files", "art_1")),
            ),
        ),
    )

    // ---- Files ----

    private fun image(name: String?, size: Pair<Long, Long>?, kind: String = "image", note: String? = null) =
        Picture(kind, name, null, 1_200_000, size, if (kind == "video") 42_000 else null, null, "art_$name", FileOpens(FileKey.Artifact("art_$name", null), name, null), note)

    private fun looks(shows: InPlace, shape: Shape = Shape.Square) = PictureShows(Small(shape, shows, null), Opening(From.Artifact(studio, "art"), null, null, null, Within.Elsewhere, null))

    @Test
    fun `pictures and files`() = looks(
        "49-pictures",
        listOf(
            me(
                "m1", "This is where the ramp begins.", files = listOf(File("ramp.jpg", "image/jpeg", 900_000, 1_600L to 1_200L, null, null, null, null), File("rules.pdf", "application/pdf", 1_200_000, null, null, null, null, null)),
            ),
            row("p1", Says.Pictures(listOf(image("The lookout", 1_500L to 1_000L)))),
            row("p2", Says.Pictures(listOf(image("The pier", 800L to 800L), image("The tide", 800L to 800L, "video"), image("The rail", 800L to 800L), image("The bridge", 800L to 800L)))),
            row("p3", Says.Pictures(listOf(Picture("link", "Tide tables", null, null, null, null, "https://tides.example/week", null, null, null), image("handout.pdf", null, "file")))),
        ),
        pictures = mapOf(
            "m1" to listOf(looks(InPlace.Nothing)), "p1" to listOf(looks(InPlace.Picture(Stored.Folder("a")), Shape.Of(1_500, 1_000))),
            "p2" to listOf(looks(InPlace.Picture(Stored.Folder("a"))), looks(InPlace.Picture(Stored.Folder("a"))), looks(InPlace.Large(4_200_000)), looks(InPlace.NotThere)),
        ),
    )

    // ---- Messages that haven't gone out ----

    private val waits = standing(MessageLook.Waiting, "Can’t reach studio", "This phone can’t connect to studio right now. It keeps trying, and the message sends when it gets through.")
    private val printer = "The printer called. They need the size of the back page."
    private val before208 = listOf(
        me("m1", "Which path do we recommend?"), said("m2", written("The **upper path**. It’s level apart from one short ramp, and it stays dry at every tide.", "I’ve drawn it on the map and put the times beside it."), bubble = false),
        me("m3", "Good. Is the handout ready?"), said("m4", "Yes, both pages are done. I’ve put it into the folder print.", bubble = false),
    )

    @Test
    fun `the computer is away`() = looks("208-away", before208 + mine("o1", printer, waits, retry), listOf(Display.Light, Display.Dark)) {
        onNodeWithContentDescription("Can’t reach studio").performTouchInput { click() }
    }

    @Test
    fun `nobody knows if it arrived`() = looks("209-maybe", before208 + mine("o1", printer, standing(MessageLook.Stopped, "May not have arrived", "studio may already have this message. It disappears from here when the computer shows it arrived.", "delivery_unknown"), listOf(Command.SendAgain, Command.Delete), warnTwoCopies = true)) {
        onNodeWithContentDescription("May not have arrived").performTouchInput { click() }
    }

    private fun stopped(reason: String) = standing(MessageLook.Stopped, "Couldn’t be sent", reason, "code")
    private val folder = stopped("This chat works in /home/ada/orchard, and that folder isn’t there any more. Put it back, then send again.")
    private val model = stopped("No key or sign-in for Claude is left on studio. Add one there or choose another model, then send again.")
    private val tooLong = stopped("Too long: 77 KB, and studio takes up to 64 KB. Put the text into a file and attach it.")

    @Test
    fun `why a message of this phone wasn't delivered`() {
        fun looks(name: String, standing: MessageStanding, on: List<Display> = listOf(Display.Light), offersModels: Boolean = false) =
            looks(name, before208 + mine("o1", printer, standing, resend, offersModels = offersModels, editFirst = standing == tooLong), on) { onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() } }
        looks("208-folder", folder)
        looks("208-model", model, Display.all + Display.LargeDark, offersModels = true)
        looks("208-too-long", tooLong)
    }

    /** The same message would only be refused again. */
    @Test
    fun `what helps stands before sending it again`() {
        for ((standing, helps) in listOf(
            tooLong to "Edit",
            model to "Choose a model…",
        )) {
            val row = mine("o1", printer, standing, resend, offersModels = standing == model, editFirst = standing == tooLong)
            screen({ Chat(Shown(before208 + row, facts)) }) {
                onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() }
                waitForIdle()
                val (first, second) = listOf(helps, "Send again").map { onNodeWithText(it).fetchSemanticsNode().boundsInRoot }
                assertTrue("$helps stands behind it", first.top < second.top || first.top == second.top && first.left < second.left)
            }
        }
    }

    private val allOffers = listOf(OnRefused.SendAgain, OnRefused.ChooseModel, OnRefused.Edit, OnRefused.Delete)
    private fun refused(offers: List<OnRefused> = allOffers) =
        me("p1", printer, stands = Stands.Failed, says = "Couldn’t be sent", why = "This Fonso’s model isn’t available any more.", offers = offers)

    @Test
    fun `a refused message of another device`() = looks("208-elsewhere", before208 + refused(), Display.all) { onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() } }

    @Test
    fun `how a message can stand`() = looks(
        "208-stands",
        listOf(
            mine("o1", "One.", sending), mine("o2", "Two.", standing(MessageLook.Taken, "The Fonso’s program is restarting. Your message waits for it.")), mine("o3", "Three.", taken),
            mine("o4", "Four.", taken, takingBack = TakingBack.Edit), me("p1", "Five.", stands = Stands.Waiting, says = "Waiting for the Fonso", showsStands = true), me("p2", "Six.", stands = Stands.Waiting, isTakenBack = true),
            me("p3", "Seven.", stands = Stands.Waiting, stays = Stays.HasArrived), me("p4", "Eight.", stands = Stands.Failed, says = "Couldn’t be sent"), me("p5", "Nine.", stands = Stands.Unknown),
        ),
    )

    @Test
    fun `both waiting rows draw the shared account line`() {
        val line = "Waiting for the Fonso’s account. Trying again at 14:30."
        looks("chat-wait-for-account", listOf(
            mine("o1", "Please check the logs.", taken, accountWait = line),
            me("p1", "And the hour before that?", stands = Stands.Waiting, says = line, showsStands = true),
        )) { onAllNodesWithText(line).assertCountEquals(2) }
    }

    @Test
    fun `a long wait has a compact strip and the same actions`() {
        val row = mine("o1", printer, waitsForVault, retry, showsWaitStrip = true)
        looks("chat-wait-for-vault", before208 + row, Display.all + Display.LargeDark)
        assertEquals(listOf(OnChatPage.Message(MessageId("o1"), OnMessage.TryNow)), taps(listOf(row)) {
            onNodeWithText("The Credential Vault on studio", substring = true).performTouchInput { click() }
            onNodeWithText("Edit").assertExists()
            onNodeWithText("Delete").assertExists()
            onNodeWithText("Try now").performTouchInput { click() }
        })
    }

    @Test
    fun `earlier identical waits keep their marks and their strips`() {
        for ((standing, strip, label) in listOf(
            Triple(waits, false, "Can’t reach studio"),
            Triple(waitsForVault, true, "The Credential Vault on studio"),
        )) {
            val rows = listOf(mine("o1", "First.", standing, showsState = false, showsWaitStrip = strip),
                mine("o2", "Second.", standing, showsWaitStrip = strip))
            screen({ Chat(Shown(rows)) }) {
                val marks = if (strip) onAllNodesWithText(label, substring = true) else onAllNodesWithContentDescription(label)
                marks.assertCountEquals(2)
                marks[0].performTouchInput { click() }
                onNodeWithText(if (strip) "Waiting for the Credential Vault" else label).assertExists()
            }
        }
    }

    private fun refusedKey(language: Language): Row {
        val german = language == Language.German
        val title = if (german) "studio ist nicht bereit" else "studio isn’t ready"
        val text = if (german) "Anthropic akzeptiert deinen Schlüssel nicht. Speichere einen neuen Schlüssel. Die Nachricht wird gesendet, sobald es geht."
            else "Anthropic doesn’t accept your key. Save a new key. The message sends as soon as it can."
        val buttons = listOf(
            Command.TryNow to sentence(if (german) "Jetzt versuchen" else "Try now", language),
            Command.Delete to sentence(if (german) "Löschen" else "Delete", language),
        )
        val standing = standing(MessageLook.Waiting, title, text, help = Help.Step(Step.OpenSignIns), language = language).copy(buttons = buttons)
        return mine("o1", printer, standing)
    }

    private fun stoppedWithDetails(language: Language): Row {
        val german = language == Language.German
        val title = if (german) "Konnte nicht gesendet werden" else "Couldn’t be sent"
        val text = if (german) "Für „Chatansichten“ fehlt eine Berechtigung." else "Chat Views is missing a permission."
        val diagnostics = "occipital: moon_is_full (permission)\nphase: \"full\""
        return mine("o1", printer, standing(MessageLook.Stopped, title, text, "room_refused", details = diagnostics, language = language))
    }

    @Test
    fun `a computer's reason has a distinct sign-ins link`() {
        val actions = mutableListOf<String>()
        val routes = OutboxActions({ help, on ->
            if (help == Help.Step(Step.OpenSignIns) && on == studio) ({ actions += "sign-ins" }) else null
        }, { false })
        val reason = hasContentDescription("studio isn’t ready") or hasContentDescription("studio ist nicht bereit")
        for (display in Display.all + Display.Large) looksAfterScroll("outbox-refused-key", display, scroll = { onNode(reason).performTouchInput { click() } }) {
            val language = if (LocalConfiguration.current.locales[0].language == "de") Language.German else Language.English
            Chat(Shown(before208 + refusedKey(language)), outboxActions = routes)
        }
        screen({ Chat(Shown(before208 + refusedKey(Language.English)), does = { if (it is OnChatPage.Message) actions += it.toString() }, outboxActions = routes) }) {
            onNode(reason).performTouchInput { click() }
            onNodeWithText("Try now").assertExists()
            onNodeWithText("Anthropic doesn’t accept your key", substring = true).performTouchInput { click() }
            assertEquals(emptyList<String>(), actions)
            onNodeWithText("Open sign-ins").performTouchInput { click() }
            assertEquals(listOf("sign-ins"), actions)
        }
    }

    @Test
    fun `copy details includes the computer code and the shared diagnostics`() {
        val copied = mutableListOf<String>()
        val routes = OutboxActions({ _, _ -> null }, { copied.add(it) })
        val reason = hasContentDescription("Couldn’t be sent") or hasContentDescription("Konnte nicht gesendet werden")
        for (display in Display.all + Display.Large) looksAfterScroll("outbox-stopped-details", display, scroll = {
            onNode(reason).performTouchInput { click() }
            onNodeWithText("Details").performTouchInput { click() }
        }) {
            val language = if (LocalConfiguration.current.locales[0].language == "de") Language.German else Language.English
            Chat(Shown(before208 + stoppedWithDetails(language)), outboxActions = routes)
        }
        screen({ Chat(Shown(before208 + stoppedWithDetails(Language.English)), outboxActions = routes) }) {
            onNode(reason).performTouchInput { click() }
            onNode(hasContentDescription("room_refused")).assertDoesNotExist()
            onNode(hasText("Copy details")).assertDoesNotExist()
            onNodeWithText("Details").performTouchInput { click() }
            onNode(hasContentDescription("room_refused")).assertExists()
            onNodeWithText("phase: \"full\"", substring = true).assertExists()
            onNode(hasText("Copy details")).performTouchInput { click() }
            assertEquals(listOf("room_refused\noccipital: moon_is_full (permission)\nphase: \"full\""), copied)
        }
    }

    @Test
    fun `a long press on a message`() = looks("87-menu", listOf(put, done, me("m9", "Use the trail map from yesterday’s walk.")), listOf(Display.Light, Display.Dark)) {
        onNodeWithText("Use the trail map from yesterday’s walk.").performTouchInput { longClick() }
    }

    // ---- Taps ----

    private fun taps(rows: List<Row>, does: AndroidComposeUiTest<ComponentActivity>.() -> Unit): List<Any> {
        val heard = ArrayList<Any>()
        screen({ Chat(Shown(rows), does = { if (it !is OnChatPage.Chat || it.what !is OnChat.Sees && it.what !is OnChat.Near) heard += it }, goes = { heard += it }) }) {
            does()
            waitForIdle()
        }
        return heard
    }

    @Test
    fun `only the heading stands on an earlier question, and ended questions still open`() {
        val earlier = row("q1", Says.Question(Question("ask_1", "Asked Cedar: Which map?", "An earlier version of the question", true, null, emptyList(), false, "")))
        val ended = row("q2", Says.Question(Question("ask_2", "Asked Cedar", "Which map shows the trail?", false, null, emptyList(), false, "")))
        assertEquals(listOf(ToChat.Question(QuestionId("ask_1")), ToChat.Question(QuestionId("ask_2"))), taps(listOf(earlier, ended)) {
            onNodeWithText("An earlier version of the question").assertDoesNotExist()
            onNodeWithText("Asked Cedar: Which map?").performTouchInput { click() }
            onNodeWithText("Which map shows the trail?").performTouchInput { click() }
        })
    }

    @Test
    fun `a tap on each thing leads where it should`() {
        val stretch = row("s1", Says.Stretch(Stretch(listOf("Read 3 files"), 0, "", null, null, open = false)))
        assertEquals(listOf(OnChatPage.Chat(OnChat.Folds("s1", true))), taps(listOf(stretch)) { onNodeWithText("Read 3 files").performTouchInput { click() } })
        assertEquals(listOf(ToChat.Step("call_c1")), taps(listOf(call("c1", "Check the page size", above = Above.Apart))) { onNodeWithText("Check the page size").performTouchInput { click() } })
        assertEquals(listOf(ToChat.Question(QuestionId("ask_1"))), taps(listOf(asks)) { onNodeWithText("What should", substring = true).performTouchInput { click() } })
        assertEquals(listOf(ToChat.Thread(PeerThread("moss", "msg_1"))), taps(listOf(between)) { onNodeWithText("The ramp is 8 m", substring = true).performTouchInput { click() } })
        assertEquals(listOf(ToChat.Step("call_v")), taps(listOf(row("v1", Says.VoiceCall(VoiceCall("Call · 6 min", "14:06", "call_v"))))) { onNodeWithText("Call · 6 min").performTouchInput { click() } })
        assertEquals(listOf(ToChat.File(FileOpens(FileKey.Artifact("art_x", null), "x", null))), taps(listOf(row("p", Says.Pictures(listOf(image("x", 10L to 10L)))))) { onNodeWithContentDescription("x").performTouchInput { click() } })
        assertEquals(listOf(ToChat.Search, ToChat.Bell, ToChat.Call), taps(conversation) {
            onNodeWithContentDescription("Search").performTouchInput { click() }
            onNodeWithContentDescription("Needs you").performTouchInput { click() }
            onNodeWithContentDescription("Juniper, Voice call").performTouchInput { click() }
        })
    }

    @Test
    fun `what a message offers`() {
        val own = mine("o1", printer, waits, retry)
        assertEquals(listOf(OnChatPage.Message(MessageId("o1"), OnMessage.TryNow)), taps(listOf(own)) {
            onNodeWithContentDescription("Can’t reach studio").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Try now").performTouchInput { click() }
        })
        for ((words, wanted) in listOf("Copy" to ToChat.Copy(printer), "Quote" to ToChat.Quote(printer), "Edit" to OnChatPage.Message(MessageId("o1"), OnMessage.Edit), "Delete" to OnChatPage.Message(MessageId("o1"), OnMessage.Delete))) {
            assertEquals(listOf(wanted), taps(listOf(own)) {
                onNodeWithText(printer).performTouchInput { longClick() }
                waitForIdle()
                onNodeWithText(words).performTouchInput { click() }
            })
        }
        // One that has reached its computer and waits there can be taken back from there.
        for ((words, wanted) in listOf("Edit" to OnMessage.Edit, "Delete" to OnMessage.Delete)) {
            assertEquals(listOf(OnChatPage.Message(MessageId("o2"), wanted)), taps(listOf(waitsThere)) {
                onNodeWithText(printer).performTouchInput { longClick() }
                waitForIdle()
                onNodeWithText(words).performTouchInput { click() }
            })
        }
        // The computer doesn't offer it, or the Fonso has the message meanwhile.
        taps(listOf(mine("o2", printer, taken))) {
            onNodeWithText(printer).performTouchInput { longClick() }
            waitForIdle()
            onNodeWithText("Copy").assertExists()
            onNodeWithText("Edit").assertDoesNotExist()
            onNodeWithText("Delete").assertDoesNotExist()
        }
    }

    private val waitsThere = mine("o2", printer, taken, listOf(Command.Edit, Command.Delete))

    @Test
    fun `a waiting message is held`() = looks("87-held", before208 + waitsThere, Display.all) {
        onNodeWithText(printer).performTouchInput { longClick() }
    }

    /** All pieces of a message come to the front together, whichever of them the finger is on. */
    @Test
    fun `a held message of several paragraphs is in front as a whole`() {
        val long = List(4) { "Paragraph ${it + 1}: use the trail map from yesterday’s walk, and put the times beside the path." }.joinToString("\n\n")
        looks("87-held-paragraphs", listOf(put, done, me("m9", long)), listOf(Display.Light, Display.Dark)) {
            onNodeWithText("Paragraph 2", substring = true).performTouchInput { longClick() }
        }
        val higherThanThePage = List(24) { "Paragraph ${it + 1}: use the trail map from yesterday’s walk." }.joinToString("\n\n")
        looks("87-held-high", listOf(me("m9", higherThanThePage)), listOf(Display.Light)) {
            onNodeWithText("Paragraph 22", substring = true).performTouchInput { longClick() }
        }
    }

    @Test
    fun `a long press on a step, a note and a card copies its words, and a tap still leads on`() {
        val note = row("n1", Says.Note(Note(null, "The chat was shortened here.", Tone.Quiet, null, null, "")))
        for ((row, text) in listOf(between to "The ramp is 8 m", note to "The chat was", call("c1", "Check the page size", above = Above.Apart) to "Check the")) {
            val heard = taps(listOf(row)) {
                onNodeWithText(text, substring = true).performTouchInput { longClick() }
                waitForIdle()
                onNodeWithText("Copy").performTouchInput { click() }
            }
            assertEquals(1, heard.size)
            assertTrue("$text: ${(heard[0] as ToChat.Copy).text}", (heard[0] as ToChat.Copy).text.startsWith(text))
        }
    }

    /** The same card and the same menu, and each button says what the core wants to hear for it. */
    @Test
    fun `what a refused message of another device offers`() {
        val wanted = listOf(
            "Send again" to OnChatPage.Message(MessageId("p1"), OnMessage.SendAgain), "Choose a model…" to ToChat.Models, "Edit" to OnChatPage.Message(MessageId("p1"), OnMessage.Edit),
            "Delete" to OnChatPage.Chat(OnChat.TakesBack("p1")),
        )
        for ((words, what) in wanted) for (inMenu in listOf(false, true)) assertEquals(words, listOf(what), taps(listOf(refused())) {
            if (inMenu) onNodeWithText(printer).performTouchInput { longClick() } else onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() }
            waitForIdle()
            onNodeWithText(words).performTouchInput { click() }
        })
        taps(listOf(refused(listOf(OnRefused.Delete)))) {
            onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() }
            waitForIdle()
            for ((words, _) in wanted.dropLast(1)) onNodeWithText(words).assertDoesNotExist()
            onNodeWithText("Delete").assertExists()
        }
        val own = mine("o1", printer, stopped("This Fonso’s model isn’t available any more."), listOf(Command.SendAgain), offersModels = true)
        assertEquals(listOf(ToChat.Models), taps(listOf(own)) {
            onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Choose a model…").performTouchInput { click() }
        })
    }

    @Test
    fun `a question that went to another Fonso opens its page`() {
        val question = row("q9", Says.Question(Question("ask_9", "Asked you", "Which lamp is broken?", isEarlier = false, count = null, answers = emptyList(), waits = null, stands = "Asked")))
        assertEquals(listOf(ToChat.Question(QuestionId("ask_9"))), taps(listOf(question)) {
            onNodeWithText("Asked", substring = true).assertExists()
            onNodeWithText("Waiting for your answer").assertDoesNotExist()
            onNodeWithText("Which lamp is broken?").performTouchInput { click() }
        })
    }

    @Test
    fun `a message of another device can be deleted when it has failed`() {
        assertEquals(listOf(OnChatPage.Chat(OnChat.TakesBack("p1"))), taps(listOf(me("p1", "Nine.", stands = Stands.Failed, says = "Couldn’t be sent"))) {
            onNodeWithContentDescription("Couldn’t be sent").performTouchInput { click() }
            waitForIdle()
            onNodeWithText("Delete").performTouchInput { click() }
        })
    }
}
