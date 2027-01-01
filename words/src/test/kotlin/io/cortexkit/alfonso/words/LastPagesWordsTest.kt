package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.CardNow
import io.cortexkit.alfonso.bridge.features.CardPage
import io.cortexkit.alfonso.bridge.features.ComputerOfPlaces
import io.cortexkit.alfonso.bridge.hiring.CannotHire
import io.cortexkit.alfonso.bridge.hiring.Exists
import io.cortexkit.alfonso.bridge.hiring.HirePage
import io.cortexkit.alfonso.bridge.hiring.InWorkspace
import io.cortexkit.alfonso.bridge.hiring.MadeOf
import io.cortexkit.alfonso.bridge.hiring.Mark
import io.cortexkit.alfonso.bridge.hiring.Named
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.Place
import io.cortexkit.alfonso.bridge.hiring.PlaceKind
import io.cortexkit.alfonso.bridge.hiring.Reason
import io.cortexkit.alfonso.bridge.hiring.Said
import io.cortexkit.alfonso.bridge.recovery.End
import io.cortexkit.alfonso.bridge.recovery.NotOpened
import io.cortexkit.alfonso.bridge.recovery.OpeningPage
import io.cortexkit.alfonso.bridge.recovery.Stage
import io.cortexkit.alfonso.bridge.recovery.Touch
import io.cortexkit.alfonso.bridge.recovery.Trouble as OpeningTrouble
import io.cortexkit.alfonso.bridge.setup.ApplyButton
import io.cortexkit.alfonso.bridge.setup.Begins
import io.cortexkit.alfonso.bridge.setup.Harness
import io.cortexkit.alfonso.bridge.setup.History
import io.cortexkit.alfonso.bridge.setup.Model
import io.cortexkit.alfonso.bridge.setup.MoveQuestion
import io.cortexkit.alfonso.bridge.setup.Plan
import io.cortexkit.alfonso.bridge.setup.Quiet
import io.cortexkit.alfonso.bridge.setup.QuietKind
import io.cortexkit.alfonso.bridge.setup.Step
import io.cortexkit.alfonso.bridge.setup.StepName
import io.cortexkit.alfonso.bridge.setup.StepState
import io.cortexkit.alfonso.bridge.setup.Until
import io.cortexkit.alfonso.bridge.setup.WayBack
import io.cortexkit.alfonso.bridge.setup.WhyNot
import java.io.File
import java.time.Instant
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Element
import org.w3c.dom.Node

/** The words of hiring from the phone, the page behind a chat, and vault recovery, plus the recordings named before leaving. */
class LastPagesWordsTest : RowChecks(seed = 9) {
    private val now = Instant.parse("2026-12-23T14:06:00Z").toEpochMilli()
    private val studio = ComputerName("studio", null)
    private val saidKeys = HashSet<String>()
    private val samples = LinkedHashMap<String, String>()

    override fun said(sentence: Sentence) {
        val key = Finished.keyOf(sentence)
        saidKeys += key
        if (key !in samples) samples[key] = Finished.write(sentence)
    }

    private val sink = object : LastPageSamples.Sink {
        override fun sentence(s: Sentence?) = ours(s)
        override fun line(l: Line?) = ours(l)
        override fun heading(h: Heading?) = ours(h)
        override fun timedFn(f: (Long) -> Timed?) = ours(f)
    }

    private fun txt(s: Sentence?): String = s?.let(Finished::text).orEmpty()
    private fun txt(h: Heading?): String = Finished.text(h).orEmpty()
    private fun txt(l: Line?): String = Finished.text(l).orEmpty()
    private fun txt(t: Timed?): String = Finished.text(t).orEmpty()

    private val labels = setOf(
        "hire_runner_label", "model_label", "reports_to_label", "hire_new_title", "hire_another_look", "hire_change_look", "hire_look",
        "hire_project_label", "hire_workspace_label", "hire_kind", "hire_back", "setup_purpose", "setup_reports", "setup_workspace_memory_label", "setup_in_project",
        "setup_hire_fonso", "setup_harness", "setup_new_plan", "setup_plan_notices", "setup_stop_move", "recovery_title", "recovery_use_passkey",
    )

    private val blockKeys: Set<String> by lazy {
        val doc = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(File(System.getProperty("alfonso.sentences")!!))
        val root = doc.documentElement
        val keys = HashSet<String>()
        var inside = false
        val nodes = root.childNodes
        for (i in 0 until nodes.length) {
            val node = nodes.item(i)
            if (node.nodeType == Node.COMMENT_NODE) {
                val text = node.nodeValue.orEmpty()
                if ("Fourth round, part A:" in text) inside = true
                if ("End of fourth round part A words" in text) inside = false
            } else if (inside && node is Element && (node.tagName == "string" || node.tagName == "plurals")) {
                keys += node.getAttribute("name")
            }
        }
        keys
    }

    @Test
    fun `every code of these pages has a clean sentence and every new string is accounted for`() {
        LastPageSamples.hiringAll(sink)
        LastPageSamples.setupAll(sink)
        LastPageSamples.recoveryAll(sink)
        val unnamed = LastPageSamples.hireTemplate().copy(runner = Named("some-new-program", null), steps = List(4) { Mark.Waits })
        val named = unnamed.copy(runner = Named("broca", "Model Runner"))
        for (step in HiringWords.steps(unnamed) + HiringWords.steps(named)) sink.sentence(step.text)
        for (n in listOf(0L, 1L, 2L, 7L)) sink.sentence(AppWords.lostRecordings(n))
        assertEquals("", wrong.values.joinToString("\n"))
        assertTrue("the block of strings wasn't found", blockKeys.size > 250)
        assertEquals("new sentences that no test said", emptySet<String>(), blockKeys - labels - saidKeys)
        assertEquals("static labels that a function says too", emptySet<String>(), labels intersect saidKeys)
        assertEquals("labels of another block", emptySet<String>(), labels - blockKeys)
        for (key in labels) {
            val text = Finished.all.getValue(key to null)
            assertFalse("a static label has a place for something: $key", "%" in text)
        }

        val files = mapOf(
            "hiring" to setOf("hire_"),
            "setup" to setOf("setup_", "model_label", "reports_to_label"),
            "recovery" to setOf("recovery_"),
        )
        for ((name, prefixes) in files) {
            val lines = blockKeys.filter { k -> prefixes.any(k::startsWith) }.sorted().map { k ->
                if ((k to null) in Finished.all) {
                    val text = Finished.all.getValue(k to null)
                    val example = samples[k]?.takeIf { it != text }?.let { "\n      $it" }.orEmpty()
                    "$k\n      $text$example"
                } else {
                    val one = Finished.all.getValue(k to "one")
                    val other = Finished.all.getValue(k to "other")
                    "$k (one)\n      $one\n$k (other)\n      $other"
                }
            }
            Written.file("every-$name-all-codes", listOf("All new sentences of $name: the string from strings.xml, and an example filled in.", "") + lines)
        }
    }

    @Test
    fun `plurals are right for zero one and two`() {
        assertNull(AppWords.lostRecordings(0))
        assertEquals("1 voice message that isn’t text yet", txt(AppWords.lostRecordings(1)))
        assertEquals("2 voice messages that aren’t text yet", txt(AppWords.lostRecordings(2)))
        assertEquals("0 capabilities, 0 automations, 0 skills", txt(HiringWords.madeOf(MadeOf(0, 0, 0))))
        assertEquals("1 capability, 1 automation, 1 skill", txt(HiringWords.madeOf(MadeOf(1, 1, 1))))
        assertEquals("2 capabilities, 2 automations, 2 skills", txt(HiringWords.madeOf(MadeOf(2, 2, 2))))
        assertEquals("The name can have at most 0 characters.", txt(HiringWords.cannotYet(NotYet.NameTooLong, 0)))
        assertEquals("The name can have at most 1 character.", txt(HiringWords.cannotYet(NotYet.NameTooLong, 1)))
        assertEquals("The name can have at most 2 characters.", txt(HiringWords.cannotYet(NotYet.NameTooLong, 2)))

        fun notReady(services: List<String>) = SetupWords.targetNote(
            io.cortexkit.alfonso.bridge.setup.Target(
                Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode), "m",
                io.cortexkit.alfonso.bridge.setup.Offered.No(WhyNot.NotReady(services)),
            ),
            "Juniper", studio,
        )!!.let(Finished::text)
        assertEquals("Not available on studio right now.", notReady(emptyList()))
        assertEquals("Not available on studio right now. Browser and Computer Use isn’t ready for it.", notReady(listOf("cerebellum")))
        assertEquals(
            "Not available on studio right now. Browser and Computer Use and Model Runner aren’t ready for it.",
            notReady(listOf("cerebellum", "broca")),
        )
        // Ids of services this app doesn't know are never shown as names.
        assertEquals("Not available on studio right now.", notReady(listOf("some-unknown-module-id")))

        val step = Step(StepName.Summarize, StepState.Running, 0L to 5L)
        assertEquals(listOf("0 of 5"), SetupWords.moveStepDetail(step, now, utc).map { txt(it.words) })
        val stepTwo = step.copy(count = 2L to 5L)
        assertEquals(listOf("2 of 5"), SetupWords.moveStepDetail(stepTwo, now, utc).map { txt(it.words) })
    }

    /** The buttons, tabs and status words for which the pictures have a single line, on a phone 360 wide. */
    @Test
    fun `short words fit on one line`() {
        val most = mapOf(
            "setup_tab_team" to 8, "setup_tab_setup" to 8, "ask_context" to 10,
            "hire_runner_label" to 10, "model_label" to 10, "reports_to_label" to 14, "hire_new_title" to 14, "hire_another_look" to 12,
            "hire_project_label" to 12, "hire_workspace_label" to 12, "hire_kind" to 12, "hire_in_charge" to 16, "hire_name" to 10, "hire_persona" to 12, "hire_made_of" to 12, "hire_runs_on" to 12,
            "setup_harness" to 12, "setup_new_plan" to 12, "quiet_do_not_disturb" to 18, "setup_sleep" to 10, "setup_purpose" to 12,
            "setup_plan_row_internal" to 18, "setup_apply_now" to 14, "setup_apply_reduction" to 32, "setup_apply_message" to 32,
            "setup_stop_move" to 16, "recovery_title" to 32, "recovery_another_manager" to 32, "recovery_make" to 32,
            "entry_added" to 10, "entry_changed" to 10, "entry_removed" to 10, "done" to 8, "details_running" to 10, "bead_waits" to 10,
            "room_not_begun" to 16, "step_said_failed" to 10,
        )
        for ((key, letters) in most) {
            val text = Finished.all.getValue(key to null)
            assertTrue("$key: “$text” has ${text.length} letters, room is $letters", text.length <= letters)
        }
        assertTrue(txt(SetupWords.moveYes(MoveQuestion(
            io.cortexkit.alfonso.bridge.setup.QuestionId(1), Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode),
            Model("anthropic", "m", null, null), History.StaysBehind, null, false, true,
        ))).length <= 32)
        // The sample has any name, and a long one ends in "…" on the button.
        val form = LastPageSamples.formTemplate()
        assertTrue(formText(form.copy(name = form.name.copy(text = io.cortexkit.alfonso.bridge.hiring.Words("Juniper of the harbour")))).length <= 32)
        for (touch in Touch.entries) assertTrue(Finished.text(RecoveryWords.button(touch)).length <= 32)
        for (stage in listOf(Stage.Passkey, Stage.Approval, Stage.Sealing)) {
            for (step in RecoveryWords.steps(stage, studio)) assertTrue(Finished.text(step.text).length <= 32)
        }
    }

    private fun formText(form: io.cortexkit.alfonso.bridge.hiring.FormPage) = txt(HiringWords.hireButton(form))
    private fun at(iso: String) = Instant.parse(iso).toEpochMilli()

    @Test
    fun `what the approved pictures show`() {
        // The approved hiring picture sheets: the form with its place, and what became of a hire.
        val project = LastPageSamples.projectPlaceTemplate()
        val projectKind = project.kind as PlaceKind.Project
        val namedPlace = project.copy(
            kind = PlaceKind.Project(projectKind.id, checkNotNull(projectKind.head).copy(name = "Juniper")),
            name = "Harbour walk",
        )
        val baseForm = LastPageSamples.formTemplate()
        val form = baseForm.copy(
            place = namedPlace, computer = studio, folders = listOf("~/harbour-walk"),
            name = baseForm.name.copy(text = io.cortexkit.alfonso.bridge.hiring.Words("Harbour-letters")),
            madeOf = MadeOf(24, 3, 2),
            runners = listOf(io.cortexkit.alfonso.bridge.hiring.RunnerRow(io.cortexkit.alfonso.bridge.hiring.Runner("broca", "Model Runner"), true)),
            model = "Claude Opus 5.6",
        )
        val ws = namedPlace.copy(kind = PlaceKind.Workspace("w", emptyList()), name = "Harbour")
        assertEquals("Harbour walk", txt(HiringWords.projectNow(form)))
        assertEquals("All of Harbour", txt(HiringWords.projectNow(form.copy(place = ws))))
        assertEquals("Pick a project", txt(HiringWords.projectNow(form.copy(place = null))))
        assertEquals("Pick a workspace", txt(HiringWords.workspaceNow(null)))
        assertEquals("No workspace", txt(HiringWords.workspaceNow(InWorkspace.Nowhere)))
        assertEquals("Harbour", txt(HiringWords.workspaceNow(InWorkspace.In("w", "Harbour"))))
        assertNull(HiringWords.workspaceNow(InWorkspace.Unknown))
        assertEquals("It works in ~/harbour-walk on studio.", txt(HiringWords.worksIn(form)))
        assertEquals("It works in ~/harbour-walk and ~/maps on studio.", txt(HiringWords.worksIn(form.copy(folders = listOf("~/harbour-walk", "~/maps")))))
        val rootless = namedPlace.copy(kind = PlaceKind.Project("p", null), hasOwnFolder = true)
        assertEquals("It gets a private folder of its own on studio.", txt(HiringWords.worksIn(form.copy(place = rootless, folders = emptyList()))))
        assertNull(HiringWords.worksIn(form.copy(place = namedPlace.copy(hasOwnFolder = false), folders = emptyList())))
        assertEquals("Juniper", txt(HiringWords.reportsToNow(form)))
        assertEquals("You", txt(HiringWords.reportsToNow(form.copy(place = rootless))))
        assertEquals("What is it in charge of?", txt(HiringWords.field(io.cortexkit.alfonso.bridge.hiring.Field.Purpose)))
        assertEquals("Nothing matches “boat”.", txt(HiringWords.nothingThere("boat")))
        assertEquals("Built in.", txt(HiringWords.personaFrom(io.cortexkit.alfonso.bridge.hiring.From.BuiltIn)))
        assertEquals("24 capabilities, 3 automations, 2 skills", txt(HiringWords.madeOf(form.madeOf)))
        assertEquals("Model Runner", txt(HiringWords.chosenRunner(form)))
        assertEquals("Claude Opus 5.6", txt(HiringWords.chosenModel(form)))
        assertEquals("Only models Model Runner can run are listed.", txt(HiringWords.runnerNote(form)))
        assertEquals("Hire Harbour-letters", formText(form))
        assertEquals("Hire", formText(form.copy(name = form.name.copy(text = io.cortexkit.alfonso.bridge.hiring.Words(" ")))))

        val hireBase = LastPageSamples.hireTemplate().copy(
            name = "Harbour-letters",
            runner = Named("broca", "Model Runner"),
            model = Named("m", "Claude Opus 5.6"),
        )
        val running = hireBase.copy(
            steps = listOf(Mark.Runs, Mark.Waits, Mark.Waits, Mark.Waits),
            said = Said.ClosingIsFine,
        )
        assertEquals("Hiring Harbour-letters", txt(HiringWords.hireTitle(running)))
        assertEquals(
            listOf("Make Harbour-letters", "Give it its persona and purpose", "Start its first chat on Model Runner", "Tell it who hired it and who it reports to"),
            HiringWords.steps(running).map { txt(it.text) },
        )
        assertEquals("Closing this doesn’t stop the hire.", txt(HiringWords.said(running, studio)))
        val failed = running.copy(
            steps = listOf(Mark.Done, Mark.Done, Mark.Failed, Mark.Waits),
            said = Said.Reason(Reason("runner_unsupported", false)),
            exists = Exists.WithoutAChat,
        )
        assertEquals("Model Runner can’t run Claude Opus 5.6 for this account right now.", txt(HiringWords.said(failed, studio)))
        assertEquals("Harbour-letters exists, with no chat yet.", txt(HiringWords.stillThere(failed)))
        assertEquals("The phone lost the answer. Try again; it won’t hire twice.", txt(HiringWords.said(running.copy(said = Said.Lost), studio)))
        assertEquals("Not sent. This phone’s storage is full.", txt(HiringWords.said(running.copy(said = Said.NotStored(true)), studio)))
        assertEquals(
            "Not sent. This phone couldn’t write it down first, and without that a second Fonso could be hired by mistake.",
            txt(HiringWords.said(running.copy(said = Said.NotStored(false)), studio)),
        )
        assertEquals(
            "Another Fonso in this workspace already has that name.",
            txt(HiringWords.said(running.copy(said = Said.Reason(Reason("identity_refused", true))), studio)),
        )
        assertEquals(
            "Harbour-letters couldn’t be made under that name.",
            txt(HiringWords.said(running.copy(said = Said.Reason(Reason("identity_refused", false))), studio)),
        )

        // The approved page-behind-a-chat picture sheet: team cards, setup rows, plan, and move.
        assertEquals("Change it on studio.", txt(SetupWords.changeReportsTo(studio)))
        assertEquals("Change it on its computer.", txt(SetupWords.changeReportsTo(null)))
        assertEquals("Head", txt(SetupWords.role(io.cortexkit.alfonso.bridge.setup.Role.Head)))
        assertEquals("Workspace head", txt(SetupWords.role(io.cortexkit.alfonso.bridge.setup.Role.WorkspaceHead)))
        assertEquals(
            "Context and Memory Manager keeps it for the Harbour workspace",
            txt(SetupWords.workspaceMemory("Harbour")),
        )
        val until3 = at("2026-12-23T15:00:00Z")
        assertEquals("On until 15:00", txt(SetupWords.quietDetail(QuietKind.DoNotDisturb, Quiet.ByPerson(until3), "Juniper", utc)))
        assertEquals("On until you turn it off", txt(SetupWords.quietDetail(QuietKind.DoNotDisturb, Quiet.ByPerson(null), "Juniper", utc)))
        assertEquals("Asleep until you wake it", txt(SetupWords.quietDetail(QuietKind.Sleep, Quiet.ByPerson(null), "Juniper", utc)))
        assertEquals("Sleep for…", txt(SetupWords.quietSheetTitle(QuietKind.Sleep)))
        assertEquals("Do not disturb for…", txt(SetupWords.quietSheetTitle(QuietKind.DoNotDisturb)))
        assertEquals("For 1 hour", txt(SetupWords.until(Until.OneHour, QuietKind.Sleep, utc)))
        assertEquals("Until 08:00", txt(SetupWords.until(Until.Morning, QuietKind.Sleep, utc)))
        val twelveHours = Clock(java.time.ZoneOffset.UTC, java.util.Locale.US) { "h:mm a" }
        assertEquals("Until 8:00 AM", txt(SetupWords.until(Until.Morning, QuietKind.Sleep, twelveHours)))
        assertEquals("Until I wake it", txt(SetupWords.until(Until.IEndIt, QuietKind.Sleep, utc)))
        assertEquals("Until I turn it off", txt(SetupWords.until(Until.IEndIt, QuietKind.DoNotDisturb, utc)))
        assertEquals("Wake Juniper", txt(SetupWords.endQuiet(QuietKind.Sleep, "Juniper")))
        assertEquals("Turn off Do not disturb", txt(SetupWords.endQuiet(QuietKind.DoNotDisturb, "Juniper")))

        assertEquals("Juniper’s next plan", txt(SetupWords.planSheetTitle("Juniper")))
        val modelNames = listOf(io.cortexkit.alfonso.bridge.features.NameOfModel("anthropic/claude-opus-5-6", "Claude Opus 5.6"))
        val plan = planFixture(begins = Begins.AtRebuild(io.cortexkit.alfonso.bridge.setup.Also(at("2026-12-23T16:45:00Z"), true)))
        assertEquals(
            listOf("Juniper will use the new plan at the next cache rebuild.", "After 16:45, it can also start at a context reduction."),
            SetupWords.planIntro(plan, "Juniper", now, utc).map { txt(it.words) },
        )
        assertEquals(
            "Applying now can rebuild the prompt cache and cost more. Waiting lets Juniper reuse the cache.",
            txt(SetupWords.planCost(plan, "Juniper")),
        )
        assertEquals("Apply on next context reduction", txt(SetupWords.applyButton(ApplyButton.AtReduction)))
        assertEquals("Apply now", txt(SetupWords.applyButton(ApplyButton.Now)))

        val moveQ = MoveQuestion(
            io.cortexkit.alfonso.bridge.setup.QuestionId(1), Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode),
            Model("anthropic", "claude-opus-5-6", null, null), History.Copied(WayBack.ComesBack), null, false, true,
        )
        assertEquals("Move Juniper to Claude Code?", txt(SetupWords.moveQuestionTitle(moveQ, "Juniper")))
        assertEquals(
            "Juniper pauses while its whole history moves to a new chat on Claude Code with Claude Opus 5.6. Its memory goes with it. Then it carries on there. Messages you send meanwhile wait and arrive afterwards. A second move brings it back.",
            txt(SetupWords.moveQuestionBody(moveQ, "Juniper", modelNames)),
        )
        assertEquals("Move to Claude Code", txt(SetupWords.moveYes(moveQ)))
        val oneWay = moveQ.copy(history = History.Copied(WayBack.OneWay), to = Harness("broca", "Model Runner", io.cortexkit.alfonso.bridge.programs.Program.ModelRunner))
        assertTrue(txt(SetupWords.moveQuestionBody(oneWay, "Juniper", modelNames)).endsWith("It can’t move off Model Runner yet."))
        val unknownWay = moveQ.copy(history = History.Copied(WayBack.Unknown))
        assertFalse("claims nothing about a way back it doesn't know", "second move" in txt(SetupWords.moveQuestionBody(unknownWay, "Juniper", modelNames)))

        // The approved vault-recovery picture sheet: the card, saving, passkey limits, opening, and the words.
        val card = LastPageSamples.cardTemplate()
        val making = (card.now as CardNow.Is).making
        val studioCard = card.copy(name = studio)
        assertEquals(
            "studio asks this phone to make a file that holds its recovery key, locked with a passkey on this phone. You keep the file where you like, for example in Google Drive.",
            txt(RecoveryWords.askedText(studioCard)),
        )
        assertEquals("The file holds your recovery key, not your vault. If you lose every computer, you’ll also need a vault backup.", txt(RecoveryWords.notVault()))
        val p180 = making.copy(page = making.page.copy(stage = Stage.Asked, endsAt = 1_000_000L + 9 * 60_000L))
        assertEquals("Expires in 9 min", txt(RecoveryWords.expiry(p180, 1_000_000L)))
        assertEquals("Sealing the file on studio", txt(RecoveryWords.steps(Stage.Sealing, studio)[2].text))
        assertEquals("Not saved yet. The file is only on this screen until you save it.", txt(RecoveryWords.unsavedNote(Stage.Unsaved("f.ckrec", true))))
        assertEquals("Not saved yet. The file is only in this app until you save it.", txt(RecoveryWords.notSavedOutside()))
        assertEquals(
            "An unfinished copy may be left | The app was closed while it saved backup.ckrec. That copy doesn’t open anything. Delete it, then save the file again.",
            txt(RecoveryWords.leftBehind("backup.ckrec")),
        )
        assertEquals(
            "An unfinished copy may be left | The app was closed while it saved “my backup.ckrec”. That copy doesn’t open anything. Delete it, then save the file again.",
            txt(RecoveryWords.leftBehind("my backup.ckrec")),
        )
        assertEquals(
            "An unfinished copy may be left | The app was closed while it saved the recovery file. That copy doesn’t open anything. Delete it, then save the file again.",
            txt(RecoveryWords.leftBehind(null)),
        )

        val savedPage = making.page.copy(stage = Stage.Saved("cortexkit-recovery-3f9ca1d2-8e07b51c.ckrec"))
        val savedCard = studioCard.copy(now = CardNow.Is(making.copy(page = savedPage, passkey = "CortexKit recovery 3f9ca1d2")))
        assertEquals(
            listOf(
                "Saved. Keep it with your important files.",
                "[cortexkit-recovery-3f9ca1d2-8e07b51c.ckrec]",
                "To open it you need this file and the passkey “CortexKit recovery 3f9ca1d2” in your password manager.",
                "The file holds your recovery key, not your vault. If you lose every computer, you’ll also need a vault backup.",
            ),
            RecoveryWords.savedLines(savedCard).map { txt(it) },
        )
        assertEquals(
            "This passkey can’t lock a recovery file | Some password managers can’t do it. Try another one, or make a password file on studio instead.",
            txt(RecoveryWords.cannotLock(studioCard)),
        )
        val leftPage = making.page.copy(mayExist = false, passkeyIsLeft = true)
        assertEquals(
            "No file was made. The passkey “CortexKit recovery 3f9ca1d2” may still be in your password manager. You can delete it there.",
            txt(RecoveryWords.passkeyNote(studioCard.copy(now = CardNow.Is(making.copy(page = leftPage, passkey = "CortexKit recovery 3f9ca1d2"))))),
        )
        val leaveCard = studioCard.copy(now = CardNow.Is(making.copy(page = making.page.copy(asksToLeave = true))))
        assertEquals("Leave without saving? | studio has to ask again.", txt(RecoveryWords.leaveQuestion(leaveCard)))
        assertEquals("Make it", txt(RecoveryWords.button(Touch.Make)))
        assertEquals("Try another password manager", txt(RecoveryWords.button(Touch.AnotherManager)))
        assertEquals("Save the file", txt(RecoveryWords.button(Touch.Save)))
        assertEquals("Done", txt(RecoveryWords.button(Touch.Close)))
        assertEquals("Android asks more than once: for the passkey, and to approve.", txt(RecoveryWords.verifyNote(io.cortexkit.alfonso.bridge.recovery.Make.Works)))
        assertNull(RecoveryWords.verifyNote(io.cortexkit.alfonso.bridge.recovery.Make.Past))
        assertNull(RecoveryWords.verifyNote(io.cortexkit.alfonso.bridge.recovery.Make.Not(io.cortexkit.alfonso.bridge.recovery.NoMake.NoPasskeys)))

        val start = OpeningPage.Start(null, false)
        assertEquals("Vault recovery", txt(RecoveryWords.openingTitle(start)))
        assertEquals("Open a recovery file", txt(RecoveryWords.openButton(start)))
        assertEquals("Open another file", txt(RecoveryWords.openButton(OpeningPage.Start(OpeningTrouble.NotAFile, false))))
        assertEquals(
            listOf(
                "Your recovery file holds your recovery key, not your vault. Open it here to see your 24 recovery words.",
                "If you lose every computer, you’ll also need a vault backup.",
            ),
            RecoveryWords.openingIntro().map(::txt),
        )
        assertEquals("This isn’t a recovery file.", txt(RecoveryWords.openTrouble(OpeningTrouble.NotAFile).title))
        val notOpened = txt(RecoveryWords.openTrouble(OpeningTrouble.NotOpened(NotOpened.WrongValue)))
        assertEquals("No passkey on this phone opens this file | If you made it on another phone or a computer, open it there, or type the 24 words.", notOpened)
        assertFalse("no other system's name on this screen", "iPhone" in notOpened || "Mac" in notOpened)

        val wordsPage = LastPageSamples.openingWordsTemplate().copy(shortKey = "3f9c a1d2")
        assertEquals("Your recovery words", txt(RecoveryWords.openingTitle(wordsPage)))
        assertEquals("For studio’s vault · recovery key 3f9c a1d2", txt(RecoveryWords.wordsKeyLine(wordsPage, studio)))
        assertEquals("Recovery key 3f9c a1d2", txt(RecoveryWords.wordsKeyLine(wordsPage, null)))
        assertEquals("Done", txt(RecoveryWords.wordsDoneButton()))
        assertEquals(
            listOf(
                "To restore your vault on a new computer, you need these words and a vault backup.",
                "Anyone with these words can open your vault.",
            ),
            RecoveryWords.wordsLines(wordsPage).map { txt(it) },
        )

        val keyCard = studioCard.copy(now = CardNow.Is(making.copy(page = making.page.copy(facts = io.cortexkit.alfonso.bridge.recovery.Facts("a".repeat(32), at("2026-12-23T14:02:00Z"))))))
        assertEquals("Asked today at 14:02", txt(RecoveryWords.askedAt((keyCard.now as CardNow.Is).making, now, utc)))

        assertEquals("This request expired. Ask again on studio.", txt(RecoveryWords.end(End.Expired, studioCard)))
        assertEquals("studio didn’t answer in time. Ask again there.", txt(RecoveryWords.end(End.NoAnswer, studioCard)))
        assertEquals("Ask again on studio.", txt(RecoveryWords.askAgainOn(studioCard.name)))
        assertNull(RecoveryWords.end(End.Left, studioCard))
        assertEquals("studio’s vault is kept on home-pc. Ask there.", txt(RecoveryWords.refusal(io.cortexkit.alfonso.bridge.recovery.Refusal(io.cortexkit.alfonso.bridge.recovery.Code.HomeElsewhere, null), ComputerName("home-pc", null), studio)))
        assertEquals("studio’s recovery key has changed. Ask again on studio.", txt(RecoveryWords.refusal(io.cortexkit.alfonso.bridge.recovery.Refusal(io.cortexkit.alfonso.bridge.recovery.Code.KeyChanged, null), null, studio)))
    }

    @Test
    fun `open codes get a general sentence and never show the code`() {
        val hire = LastPageSamples.hireTemplate().copy(said = Said.Reason(Reason("brand_new_hire_reason", true)))
        val hireText = txt(HiringWords.said(hire, studio))
        assertEquals("The hire couldn’t be made.", hireText)
        assertFalse(hireText.contains("brand_new_hire_reason"))

        for (where in listOf("plan", "start", "stop", "quiet")) {
            val s: Sentence? = when (where) {
                "plan" -> SetupWords.planNews(io.cortexkit.alfonso.bridge.setup.PlanNews.Trouble(io.cortexkit.alfonso.bridge.setup.Trouble.Refused(io.cortexkit.alfonso.bridge.setup.Refusal.Code("x_unknown_7"))), "Juniper", studio)
                "start" -> SetupWords.startLine(io.cortexkit.alfonso.bridge.setup.Start(Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode), io.cortexkit.alfonso.bridge.setup.StartState.Trouble(io.cortexkit.alfonso.bridge.setup.Trouble.Refused(io.cortexkit.alfonso.bridge.setup.Refusal.Code("x_unknown_7")))), "Juniper", studio)
                "stop" -> {
                    val card = io.cortexkit.alfonso.bridge.setup.MoveCard("s", Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode), io.cortexkit.alfonso.bridge.setup.MoveState.Moves, emptyList(), true, null, io.cortexkit.alfonso.bridge.setup.StopNews.Trouble(io.cortexkit.alfonso.bridge.setup.Trouble.Refused(io.cortexkit.alfonso.bridge.setup.Refusal.Code("x_unknown_7"))), false)
                    SetupWords.moveStopNews(card, "Juniper", studio)
                }
                else -> {
                    val row = io.cortexkit.alfonso.bridge.setup.QuietRow(QuietKind.DoNotDisturb, null, emptyList(), false, false, io.cortexkit.alfonso.bridge.setup.Trouble.Refused(io.cortexkit.alfonso.bridge.setup.Refusal.Code("x_unknown_7")))
                    SetupWords.quietNews(row, "Juniper", studio)
                }
            }
            val text = txt(s)
            assertFalse("open code shown in $where: $text", "x_unknown_7" in text)
        }

        val other = io.cortexkit.alfonso.bridge.recovery.Refusal(io.cortexkit.alfonso.bridge.recovery.Code.Other("vault_secret_code"), null)
        val recText = txt(RecoveryWords.refusal(other, null, studio))
        assertEquals("Couldn’t make the file. Ask again on studio.", recText)
        assertFalse(recText.contains("vault_secret_code"))
    }

    private fun planFixture(begins: Begins): Plan = Plan(
        generation = 7, begins = begins,
        changes = io.cortexkit.alfonso.bridge.setup.PlanChanges(null, emptyList(), emptyList(), false),
        isInternal = false, seesNow = null, buttons = listOf(ApplyButton.AtReduction, ApplyButton.Now),
        canTap = true, cannotWait = false, mayLoseThinking = false, isWorking = false, tap = null, news = null,
    )

    // ---- Readable stories for a person ----

    private class Told {
        val lines = ArrayList<String>()

        fun part(name: String) {
            lines += listOf("", "== $name ==")
        }

        fun add(label: String, value: String?) {
            lines += "$label: ${value.orEmpty()}"
        }

        fun s(label: String, sentence: Sentence?) = add(label, sentence?.let(Finished::text))
        fun h(label: String, heading: Heading?) = add(label, heading?.let(Finished::text))
        fun l(label: String, line: Line?) = add(label, line?.let(Finished::text))

        fun sl(label: String, sentences: List<Sentence>) = add(label, sentences.joinToString(" | ", transform = Finished::text))
        fun ll(label: String, lines: List<Line>) = add(label, lines.joinToString(" | ") { Finished.text(it).orEmpty() })
    }

    private fun story(name: String, title: String, block: Told.() -> Unit) {
        val told = Told().apply(block)
        Written.file(name, listOf(title, "Square brackets mark somebody else's own words, shown on the page as they are, not said by the app.", "") + told.lines)
    }

    @Test
    fun `stories for a person to read`() {
        val tForm = LastPageSamples.formTemplate()
        val tPlace = LastPageSamples.projectPlaceTemplate()
        val pKind = tPlace.kind as PlaceKind.Project
        val place = tPlace.copy(kind = PlaceKind.Project(pKind.id, checkNotNull(pKind.head).copy(name = "Juniper")), name = "Harbour walk")
        val form = tForm.copy(
            place = place, computer = studio, folders = listOf("~/harbour-walk"), madeOf = MadeOf(24, 3, 2), model = "Claude Opus 5.6",
            name = tForm.name.copy(text = io.cortexkit.alfonso.bridge.hiring.Words("Harbour-letters")),
            runners = listOf(io.cortexkit.alfonso.bridge.hiring.RunnerRow(io.cortexkit.alfonso.bridge.hiring.Runner("broca", "Model Runner"), true)),
            persona = io.cortexkit.alfonso.bridge.hiring.PersonaNow("SWE head", io.cortexkit.alfonso.bridge.hiring.From.BuiltIn, false),
        )
        story("hiring-from-phone", "Hiring a Fonso from the phone") {
            part("The form")
            s("Project", HiringWords.projectNow(form))
            s("Workspace", HiringWords.workspaceNow(InWorkspace.In("w", "Harbour")))
            s("Computer", HiringWords.computerName(studio))
            s("Where it works", HiringWords.worksIn(form))
            s("Reports to", HiringWords.reportsToNow(form))
            for (its in io.cortexkit.alfonso.bridge.features.ReadNow.entries) {
                s("A computer below the list, $its", HiringWords.computerPlaceNote(ComputerOfPlaces(ComputerKey("k"), studio, its, false)))
            }
            s("Nothing found", HiringWords.nothingThere("boat"))
            for (r in io.cortexkit.alfonso.bridge.features.ReadNow.entries) {
                s("Model list state $r", HiringWords.modelsNote(r, studio))
            }
            s("In charge of", HiringWords.field(io.cortexkit.alfonso.bridge.hiring.Field.Purpose))
            s("Name label", HiringWords.field(io.cortexkit.alfonso.bridge.hiring.Field.Name))
            s("Persona", HiringWords.personaTitle(form.persona))
            s("Persona from", HiringWords.personaFrom(form.persona.from))
            s("Made of", HiringWords.madeOf(form.madeOf))
            s("Runner", HiringWords.chosenRunner(form))
            s("Model", HiringWords.chosenModel(form))
            s("Runner note", HiringWords.runnerNote(form))
            s("Button", HiringWords.hireButton(form))
            part("Why Hire is off")
            for (why in NotYet.entries) s(why.name, HiringWords.cannotYet(why, 24))
            part("While it is made and how it ends")
            val h0 = LastPageSamples.hireTemplate().copy(name = "Harbour-letters", runner = Named("broca", "Model Runner"), model = Named("m", "Claude Opus 5.6"))
            val h1 = h0.copy(steps = listOf(Mark.Runs, Mark.Waits, Mark.Waits, Mark.Waits), said = Said.ClosingIsFine)
            s("Title", HiringWords.hireTitle(h1))
            HiringWords.steps(h1).forEachIndexed { i, st -> s("Step ${i + 1} (${st.mark})", st.text) }
            s("Line below", HiringWords.said(h1, studio))
            val h2 = h1.copy(steps = listOf(Mark.Done, Mark.Done, Mark.Failed, Mark.Waits), said = Said.Reason(Reason("runner_unsupported", false)), exists = Exists.WithoutAChat)
            s("Failed reason", HiringWords.said(h2, studio))
            s("Still there", HiringWords.stillThere(h2))
            s("Lost answer", HiringWords.said(h1.copy(said = Said.Lost), studio))
            s("Storage full", HiringWords.said(h1.copy(said = Said.NotStored(true)), studio))
            s("Not written down", HiringWords.said(h1.copy(said = Said.NotStored(false)), studio))
            s("Waiting for computer", HiringWords.waitsForComputer(h1.copy(waitsForComputer = true), studio))
            s("Open button", HiringWords.openButton(h1.copy(offers = h1.offers.copy(open = FonsoId("invented-fonso")))))
            part("Before Change first opens a form")
            for (why in CannotHire.entries) s(why.name, HiringWords.proposalNow(io.cortexkit.alfonso.bridge.features.ProposalNow.Cannot(why), studio))
            s("Not a hire", HiringWords.proposalNow(io.cortexkit.alfonso.bridge.features.ProposalNow.NotAHire))
            s("Reading away", HiringWords.proposalNow(io.cortexkit.alfonso.bridge.features.ProposalNow.Reading(io.cortexkit.alfonso.bridge.features.ReadNow.Away)))
        }

        storySetup()
        storyRecovery()
    }

    private fun storySetup() = story("behind-the-chat-team-and-setup", "A Fonso's team and setup behind its chat") {
        part("Team")
        s("Role of head", SetupWords.role(io.cortexkit.alfonso.bridge.setup.Role.Head))
        val member = io.cortexkit.alfonso.bridge.setup.Member(FonsoId("f1"), "Tally", io.cortexkit.alfonso.bridge.setup.Role.WorkspaceHead, null, null)
        s("Reports to name", SetupWords.reportsTo(io.cortexkit.alfonso.bridge.setup.ReportsTo.Fonso(member)))
        s("Role", SetupWords.role(member.role!!))
        s("Change it", SetupWords.changeReportsTo(studio))
        l("Purpose", SetupWords.purpose(io.cortexkit.alfonso.bridge.setup.Team(null, null, "Makes the handout", null, emptyList(), null, emptyList())))
        s("Workspace memory", SetupWords.workspaceMemory("Harbour"))
        s("Hire under", SetupWords.hireUnder("Tally"))
        part("Setup")
        s("Harness", SetupWords.harness(Harness("opencode2", "OpenCode", io.cortexkit.alfonso.bridge.programs.Program.OpenCode)))
        s("Model", SetupWords.model(Model("anthropic", "claude-opus-5-6", null, null), listOf(io.cortexkit.alfonso.bridge.features.NameOfModel("anthropic/claude-opus-5-6", "Claude Opus 5.6"))))
        s("Plan row", SetupWords.planRow(io.cortexkit.alfonso.bridge.setup.PlanRow.Waits))
        s("Plan internal", SetupWords.planRow(io.cortexkit.alfonso.bridge.setup.PlanRow.Internal))
        s("Do not disturb", SetupWords.quietDetail(QuietKind.DoNotDisturb, Quiet.ByPerson(now + HOUR), "Juniper", utc))
        s("Quiet by itself", SetupWords.quietDetail(QuietKind.DoNotDisturb, Quiet.ByItself(now + HOUR), "Juniper", utc))
        s("All quiet", SetupWords.quietDetail(QuietKind.DoNotDisturb, Quiet.ForAll(now + HOUR), "Juniper", utc))
        part("The plan that waits")
        val modelNames = listOf(io.cortexkit.alfonso.bridge.features.NameOfModel("anthropic/claude-opus-5-6", "Claude Opus 5.6"))
        val plan = planFixture(Begins.AtRebuild(io.cortexkit.alfonso.bridge.setup.Also(now + 2 * HOUR, true))).copy(
            changes = io.cortexkit.alfonso.bridge.setup.PlanChanges(
                null,
                listOf(io.cortexkit.alfonso.bridge.setup.ToolChange("Read a file", "cerebellum", io.cortexkit.alfonso.bridge.setup.Change.Changed, null)),
                listOf(io.cortexkit.alfonso.bridge.setup.TextChange(io.cortexkit.alfonso.bridge.setup.TextPart.Titled("Project instructions"), "prefrontal", io.cortexkit.alfonso.bridge.setup.Change.Changed, listOf(io.cortexkit.alfonso.bridge.setup.Line.Before("Check the walking times."), io.cortexkit.alfonso.bridge.setup.Line.After("Check the walking times against the tide table.")), false)),
                false,
            ),
        )
        s("Sheet title", SetupWords.planSheetTitle("Juniper"))
        sl("Intro", SetupWords.planIntro(plan, "Juniper", now, utc).map { it.words })
        sl("Cost", listOfNotNull(SetupWords.planCost(plan, "Juniper")))
        sl("Buttons", plan.buttons.map { SetupWords.applyButton(it) })
        s("Still using", SetupWords.stillUsing(plan.copy(changes = plan.changes.copy(instructions = plan.changes.instructions)), "Juniper"))
        sl("Tool 1 change", listOf(SetupWords.change(plan.changes.tools[0].change)))
        ll("Tool 1 words", listOf(SetupWords.planToolTitle(plan.changes.tools[0])))
        ll("Instruction title", listOf(SetupWords.textPart(plan.changes.instructions[0].part)))
        ll("Instruction lines", SetupWords.textChangeLines(plan.changes.instructions[0]))
        part("Before a move")
        val mq = MoveQuestion(io.cortexkit.alfonso.bridge.setup.QuestionId(1), Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode), Model("anthropic", "claude-opus-5-6", null, null), History.Copied(WayBack.ComesBack), "Target notice from the computer", false, true)
        s("Question", SetupWords.moveQuestionTitle(mq, "Juniper"))
        s("Body", SetupWords.moveQuestionBody(mq, "Juniper", modelNames))
        l("Notice", SetupWords.moveQuestionNotice(mq))
        s("Yes", SetupWords.moveYes(mq))
        part("While it moves")
        val card = io.cortexkit.alfonso.bridge.setup.MoveCard("sw", Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode), io.cortexkit.alfonso.bridge.setup.MoveState.Moves, listOf(Step(StepName.Pause, StepState.Done, null), Step(StepName.Summarize, StepState.Running, 340L to 880L)), true, null, null, false)
        l("Card title", SetupWords.moveTitle(card, "Juniper"))
        for (st in card.steps) {
            s("Step", SetupWords.moveStepName(st.name, card.to, "Juniper"))
            s("Step state", SetupWords.moveStepState(st.state))
            val detail = SetupWords.moveStepDetail(st, now, utc)
            if (detail.isNotEmpty()) sl("Step detail", detail.map { it.words })
        }
        s("Stop too late", SetupWords.moveStopNews(card.copy(stopNews = io.cortexkit.alfonso.bridge.setup.StopNews.TooLate), "Juniper", studio))
        part("Sleep")
        s("Sheet", SetupWords.quietSheetTitle(QuietKind.Sleep))
        for (u in listOf(Until.OneHour, Until.Morning, Until.IEndIt)) s("Choice", SetupWords.until(u, QuietKind.Sleep, utc))
        s("End", SetupWords.endQuiet(QuietKind.Sleep, "Juniper"))
        part("If a tap doesn't work")
        s("Plan not known", SetupWords.planNews(io.cortexkit.alfonso.bridge.setup.PlanNews.Trouble(io.cortexkit.alfonso.bridge.setup.Trouble.NotKnown), "Juniper", studio))
        s("Move start not known", SetupWords.startLine(io.cortexkit.alfonso.bridge.setup.Start(Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode), io.cortexkit.alfonso.bridge.setup.StartState.Trouble(io.cortexkit.alfonso.bridge.setup.Trouble.NotKnown)), "Juniper", studio))
        s("Stop not known", SetupWords.moveStopNews(card.copy(stopNews = io.cortexkit.alfonso.bridge.setup.StopNews.Trouble(io.cortexkit.alfonso.bridge.setup.Trouble.NotKnown)), "Juniper", studio))
        s("Quiet refused", SetupWords.quietNews(io.cortexkit.alfonso.bridge.setup.QuietRow(QuietKind.Sleep, null, emptyList(), false, false, io.cortexkit.alfonso.bridge.setup.Trouble.Refused(io.cortexkit.alfonso.bridge.setup.Refusal.Code("person_route_required"))), "Juniper", studio))
    }

    private fun storyRecovery() = story("vault-recovery-stories", "The vault's recovery file and the 24 words") {
        val card = LastPageSamples.cardTemplate()
        val making = (card.now as CardNow.Is).making.copy(shortKey = "3f9c a1d2")
        val c = card.copy(name = studio)
        part("The vault asks")
        s("Sender", RecoveryWords.sender())
        s("Title", say(R.string.recovery_title))
        s("Text", RecoveryWords.askedText(c))
        s("Key", RecoveryWords.keyFact(making))
        s("Verify note", RecoveryWords.verifyNote(io.cortexkit.alfonso.bridge.recovery.Make.Works))
        s("Not vault", RecoveryWords.notVault())
        s("Button", RecoveryWords.button(Touch.Make))
        part("Making")
        for (st in RecoveryWords.steps(Stage.Sealing, studio)) s("Step (${st.mark})", st.text)
        part("Not saved yet")
        s("Note", RecoveryWords.unsavedNote(Stage.Unsaved("f.ckrec", true)))
        s("Button", RecoveryWords.button(Touch.Save))
        part("Saved")
        val saved = c.copy(now = CardNow.Is(making.copy(page = making.page.copy(stage = Stage.Saved("cortexkit-recovery-3f9ca1d2-8e07b51c.ckrec")), passkey = "CortexKit recovery 3f9ca1d2")))
        RecoveryWords.savedLines(saved).forEachIndexed { i, line -> l("Line ${i + 1}", line) }
        part("The passkey can't do it")
        h("Warning", RecoveryWords.cannotLock(c))
        val leftPage = making.page.copy(mayExist = false, passkeyIsLeft = true)
        s("Passkey left", RecoveryWords.passkeyNote(c.copy(now = CardNow.Is(making.copy(page = leftPage, passkey = "CortexKit recovery 3f9ca1d2")))))
        s("Try another", RecoveryWords.button(Touch.AnotherManager))
        s("Done on saved", RecoveryWords.button(Touch.Close))
        part("Opening a file")
        val start = OpeningPage.Start(null, false)
        s("Title", RecoveryWords.openingTitle(start))
        for (words in RecoveryWords.openingIntro()) s("Intro", words)
        s("Button", RecoveryWords.openButton(start))
        part("The 24 words")
        val w = LastPageSamples.openingWordsTemplate().copy(shortKey = "3f9c a1d2")
        s("Title", RecoveryWords.openingTitle(w))
        s("Key line above the words", RecoveryWords.wordsKeyLine(w, studio))
        sl("Lines below the words", RecoveryWords.wordsLines(w))
        s("Done", RecoveryWords.wordsDoneButton())
        part("It doesn't open")
        h("Not opened", RecoveryWords.openTrouble(OpeningTrouble.NotOpened(NotOpened.NoPasskey)))
        h("Not a file", RecoveryWords.openTrouble(OpeningTrouble.NotAFile))
        s("Another button", RecoveryWords.openButton(OpeningPage.Start(OpeningTrouble.NotAFile, false)))
        part("Ends and troubles")
        for (end in listOf(End.Expired, End.WasApproved, End.NoAnswer, End.WrongFile)) s(end.toString(), RecoveryWords.end(end, c))
        s("askAgainOn", RecoveryWords.askAgainOn(c.name))
        for (line in listOf(io.cortexkit.alfonso.bridge.recovery.Line.PasskeyFailed, io.cortexkit.alfonso.bridge.recovery.Line.NotStored, io.cortexkit.alfonso.bridge.recovery.Line.NotDeclined)) {
            s("Line", RecoveryWords.line(line, studio))
        }
    }
}
