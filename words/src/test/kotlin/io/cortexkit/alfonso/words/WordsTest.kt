package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.approvals.legacy.ApprovalWords

import io.cortexkit.alfonso.bridge.Badge
import io.cortexkit.alfonso.bridge.BoardFacts
import io.cortexkit.alfonso.bridge.BoardState
import io.cortexkit.alfonso.bridge.BoardTrouble
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.DockFilter
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.FilterFacts
import io.cortexkit.alfonso.bridge.FilterRow
import io.cortexkit.alfonso.bridge.FilterValue
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeFacts
import io.cortexkit.alfonso.bridge.Meta
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.Parked
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.Running
import io.cortexkit.alfonso.bridge.SilentComputer
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.Target
import io.cortexkit.alfonso.bridge.WhichFonso
import io.cortexkit.alfonso.bridge.WorkKind
import io.cortexkit.alfonso.bridge.approval.By
import io.cortexkit.alfonso.bridge.approval.At as CardAt
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.approval.Check
import io.cortexkit.alfonso.bridge.approval.CheckAbout
import io.cortexkit.alfonso.bridge.approval.Choosing
import io.cortexkit.alfonso.bridge.approval.Ending
import io.cortexkit.alfonso.bridge.approval.Fonso
import io.cortexkit.alfonso.bridge.approval.Outcome
import io.cortexkit.alfonso.bridge.approval.Place
import io.cortexkit.alfonso.bridge.approval.Section
import io.cortexkit.alfonso.bridge.approval.Settled
import io.cortexkit.alfonso.bridge.approval.State as CardState
import io.cortexkit.alfonso.bridge.approval.Thing
import io.cortexkit.alfonso.bridge.approval.Who
import io.cortexkit.alfonso.bridge.artifacts.About
import io.cortexkit.alfonso.bridge.artifacts.Kind as ArtifactKind
import io.cortexkit.alfonso.bridge.artifacts.Opens
import io.cortexkit.alfonso.bridge.artifacts.Page as ArtifactsPage
import io.cortexkit.alfonso.bridge.artifacts.Phase
import io.cortexkit.alfonso.bridge.artifacts.Row as ArtifactRow
import io.cortexkit.alfonso.bridge.artifacts.ShortType
import io.cortexkit.alfonso.bridge.join.PairingEnd
import io.cortexkit.alfonso.bridge.join.PhoneClock
import io.cortexkit.alfonso.bridge.join.ProofReason
import io.cortexkit.alfonso.bridge.join.Refusal
import io.cortexkit.alfonso.bridge.join.Trouble
import io.cortexkit.alfonso.bridge.outbox.Awaits
import io.cortexkit.alfonso.bridge.outbox.ForNow
import io.cortexkit.alfonso.bridge.outbox.State
import io.cortexkit.alfonso.bridge.outbox.To
import io.cortexkit.alfonso.bridge.outbox.WaitsFor
import io.cortexkit.alfonso.bridge.outbox.Why
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.question.Problem
import io.cortexkit.alfonso.bridge.question.RecordedAnswer
import io.cortexkit.alfonso.bridge.question.Silence
import io.cortexkit.alfonso.bridge.question.Way
import io.cortexkit.alfonso.bridge.setup.Harness
import java.time.Instant
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Finished sentences. Those that the iPhone's own tests hold are here with the same values. */
class WordsTest {
    private val now = Instant.parse("2026-12-23T14:06:00Z").toEpochMilli()
    private val studio = ComputerName("studio", null)

    private fun standing(standing: Standing, on: ComputerName? = null) = Finished.text(HomeWords.standing(standing, on, now))

    @Test
    fun `where a Fonso stands`() {
        assertEquals("Location unknown", standing(Standing.Unknown))
        assertEquals("Stopped by an error · 5h", standing(Standing.Failed(now - 5 * HOUR)))
        assertEquals("Not running", standing(Standing.NotRunning(null)))
        assertEquals("Not running · ended 2d ago", standing(Standing.NotRunning(now - 2 * DAY)))
        assertEquals("Working", standing(Standing.Working))
        assertEquals("Blocked", standing(Standing.Blocked))
        assertEquals("Idle", standing(Standing.Idle(null)))
        assertEquals("Idle · active 28m ago", standing(Standing.Idle(now - 28 * MINUTE)))
        assertEquals("Idle · active 3h ago", standing(Standing.Idle(now - 3 * HOUR)))
        assertEquals("Not answering", standing(Standing.NotAnswering(now - MINUTE)))
        assertEquals("Not answering", standing(Standing.NotAnswering(null)))
        assertEquals("Not answering · last seen 5m ago", standing(Standing.NotAnswering(now - 5 * MINUTE)))
        assertEquals("On studio · status unknown", standing(Standing.Elsewhere("studio", notPaired = false)))
        assertEquals("Moved to another computer · 5m ago", standing(Standing.MovedAway(now - 5 * MINUTE)))
        assertEquals("Moving to another computer", standing(Standing.MovingTo(null, waiting = false)))
        assertEquals("Moving to Claude Code", standing(Standing.SwitchingTo(Program.ClaudeCode)))
        // Computers have two words for this one, and a page can have it before any computer has said its name.
        assertEquals("Moving to OpenCode 2", standing(Standing.SwitchingTo(Program.OpenCode)))
        assertEquals("OpenCode 2", Finished.text(SetupWords.harness(Harness("opencode", null, Program.OpenCode))!!))
        assertEquals("studio doesn’t know this phone anymore", standing(Standing.Refused(null), studio))
        assertEquals("The computer doesn’t know this phone anymore", standing(Standing.Refused(null)))
    }

    @Test
    fun `computer names keep their mark and use the same name when unnamed`() {
        assertEquals("studio · 4f1c", Finished.text(computerName(ComputerName("studio", "4f1c"))))
        assertEquals("\u2068استوديو\u2069 · 4f1c", Finished.text(computerName(ComputerName("استوديو", "4f1c"))))
        assertEquals("Unnamed computer", Finished.text(computerName(ComputerName(" \n", null))))
        assertEquals("The computer", Finished.text(computerName(null)))
        assertEquals("Waiting for Unnamed computer…", Finished.text(say(R.string.pairing_waiting, ComputerName(" \n", null).calledComputer())))
    }

    @Test
    fun `waiting during pairing does not assume the computer has a name yet`() {
        assertEquals("Waiting for studio…", Finished.text(JoinWords.waitingFor("studio")))
        assertEquals("Waiting for the computer…", Finished.text(JoinWords.waitingFor(null)))
        assertEquals("pairing_waiting_unknown", Finished.keyOf(JoinWords.waitingFor(null)))
    }

    @Test
    fun `an identified Fonso without a name uses the same name anywhere`() {
        assertEquals("Unnamed Fonso", Finished.text(fonsoName(" \n")))
        assertEquals("Paused by Unnamed Fonso", Finished.text(say(R.string.worker_paused_by_fonso, calledFonso(" \n"))))
    }

    @Test
    fun `name lists preserve their English and keep each right to left name apart`() {
        val names = listOf("a", "b", "c", "d", "e").map { Filling.Name(it) }
        fun text(items: List<Filling>, alternatives: Boolean = false) =
            Finished.text(say(R.string.name_alone, listed(items, alternatives)!!))
        assertEquals(null, listed(emptyList()))
        assertEquals("a", text(names.take(1)))
        assertEquals("a and b", text(names.take(2)))
        assertEquals("a, b and c", text(names.take(3)))
        assertEquals("a, b, c, d and e", text(names))
        assertEquals("a, b or c", text(names.take(3), alternatives = true))
        assertEquals("a or \u2068استوديو\u2069", text(listOf(names.first(), Filling.Name("استوديو")), alternatives = true))
    }

    @Test
    fun `the bell`() {
        val silent = SilentComputer(ComputerKey("k"), studio, now - 2 * HOUR, refused = false, tooOld = null)
        assertEquals("studio isn’t answering | Last seen 2h ago", Finished.text(BellWords.silent(silent, now)))
        assertEquals("studio isn’t answering | Its Fonsos show what it last sent.", Finished.text(BellWords.silent(silent.copy(lastAnswer = null), now)))
        assertEquals(
            "Update CortexKit on studio | Its Fonsos show what it last sent.", Finished.text(BellWords.silent(silent.copy(tooOld = Older.TheOther), now)),
        )
        assertNull(HomeWords.badge(Badge(0, 0, exact = true)))
        assertEquals("At least 2 waiting for you", Finished.text(HomeWords.badge(Badge(2, 0, exact = false))!!))
    }

    private fun meta(meta: Meta) = Finished.text(BoardWords.meta(meta, now))

    @Test
    fun `the line below a step`() {
        val since = now - 3 * HOUR
        val question = QuestionId("ask_1")
        assertEquals("Your answer · 3h", meta(Meta.Waits(Target.YourAnswer(question, null), since)))
        assertEquals("Your answer", meta(Meta.Waits(Target.YourAnswer(question, null), null)))
        assertEquals("Parked for later · 5d", meta(Meta.Waits(Target.YourAnswer(question, Parked(now - 5 * DAY)), since)))
        assertEquals("Waiting on CI · 3h", meta(Meta.Waits(Target.Ci, since)))
        assertEquals("Waiting on something outside · 3h", meta(Meta.Waits(Target.Outside, since)))
        assertEquals("Waiting on Moss · 3h", meta(Meta.Waits(Target.Fonso(WhichFonso(FonsoId("f"), "Moss")), since)))
        assertEquals("Waiting on another Fonso · 3h", meta(Meta.Waits(Target.Fonso(WhichFonso(FonsoId("f"), null)), since)))
        assertEquals("Waiting on “the printer’s price” · 3h", meta(Meta.Waits(Target.Described(OwnWords("the printer’s price")), since)))
        assertEquals("No longer waiting on you · 3h", meta(Meta.WaitEnded(Target.YourAnswer(question, null), since, removed = false)))
        assertEquals("Moss’s part is done", meta(Meta.WaitEnded(Target.Fonso(WhichFonso(null, "Moss")), null, removed = false)))
        assertEquals("Another Fonso’s part is done", meta(Meta.WaitEnded(Target.Fonso(WhichFonso(null, null)), null, removed = false)))
        assertEquals("CI finished · 3h", meta(Meta.WaitEnded(Target.Ci, since, removed = false)))
        assertEquals("due in 3h", meta(Meta.Due(now + 3 * HOUR, overdue = false)))
        assertEquals("overdue 2h", meta(Meta.Due(now - 2 * HOUR, overdue = true)))
        assertEquals("the core hasn’t said yet that it’s late", "due now", meta(Meta.Due(now - 1, overdue = false)))
        assertEquals("just now", meta(Meta.ChangedAt(now)))
        assertEquals("12m ago", meta(Meta.ChangedAt(now - 12 * MINUTE)))
    }

    @Test
    fun `the board as a whole`() {
        fun board(state: BoardState, trouble: BoardTrouble?) =
            BoardWords.state(BoardFacts(state, null, trouble, 0, emptyList()), hasLanes = false, "Juniper", null)?.let(Finished::text)
        assertEquals("Reading the board…", board(BoardState.NotReadYet, null))
        assertEquals("The board could not be read yet.", board(BoardState.NotReadYet, BoardTrouble.Fails))
        assertEquals("This Fonso has no board.", board(BoardState.NoBoard, null))
        assertEquals("Showing the last board read. The latest refresh failed.", board(BoardState.Board, BoardTrouble.Fails))
        assertEquals("No lanes yet. Each piece of work Juniper takes on shows here as a lane.", board(BoardState.Board, null))
        assertEquals("No delegated work running", Finished.text(BoardWords.running(emptyList())))
        val work = listOf(Running(WorkKind.Worker, 3), Running(WorkKind.Other("sweep_job"), 1), Running(WorkKind.Consult, 1), Running(WorkKind.Other("x"), 1))
        assertEquals("3 workers running · 1 consult · 2 other tasks running", Finished.text(BoardWords.running(work)))
        assertEquals("All done", Finished.text(BoardWords.open(0, 2)))
        assertEquals("No items", Finished.text(BoardWords.open(0, 0)))
    }

    @Test
    fun `a question`() {
        assertEquals("Write your answer, or pick an option.", Finished.text(QuestionWords.problem(Problem.OwnEmpty, null)))
        assertEquals("Keep it to 200 characters.", Finished.text(QuestionWords.problem(Problem.OwnTooLong(200), null)))
        assertEquals("The computer can’t take an answer of your own yet. Pick an option.", Finished.text(QuestionWords.problem(Problem.OwnNotTaken, null)))
        assertEquals("Studio can’t take an answer of your own yet. Pick an option.", Finished.text(QuestionWords.problem(Problem.OwnNotTaken, ComputerName("Studio", null))))
        assertEquals("Enter a number from 0.5 to 12.", Finished.text(QuestionWords.problem(Problem.OutOfRange(0.5, 12.0), null)))
        assertEquals(listOf("None"), QuestionWords.answer(RecordedAnswer.Options(emptyList(), null)).map(Finished::text))
        assertEquals(listOf("[Map, Photo]", "Your answer: “Both”"), QuestionWords.answer(RecordedAnswer.Options(listOf("Map", "Photo"), "Both")).map(Finished::text))
        assertEquals("Auto-proceeds 2 hours, 5 minutes from now", Finished.text(QuestionWords.silence(Silence.AheadAt(now + 2 * HOUR + 5 * MINUTE), now)))
        assertEquals("Reached Juniper at 14:04", Finished.text(QuestionWords.way(Way.Reached(now - 2 * MINUTE), "Juniper", now, utc)))
        assertEquals("Reached Juniper on 21 Dec at 14:06", Finished.text(QuestionWords.way(Way.Reached(now - 2 * DAY), "Juniper", now, utc)))
    }

    private fun settled(how: Ending, by: By, outcome: Outcome? = null) = Finished.text(
        ApprovalWords.state(card(CardState.Settled(Settled(how, by, null, emptyList(), outcome, null)))),
    )

    private fun card(state: CardState) = io.cortexkit.alfonso.bridge.approval.Page(
        id = "el_1", version = io.cortexkit.alfonso.bridge.approval.Version(1), choices = io.cortexkit.alfonso.bridge.approval.ChoicesVersion(1),
        state = state, place = Place.On("home-pc"), who = null, requestCallsItself = null, filedBy = null, what = null,
        end = io.cortexkit.alfonso.bridge.approval.End.Never, continueUntil = null, silence = io.cortexkit.alfonso.bridge.approval.Silence.NotSaid,
        sections = emptyList(), ticksAllow = null, text = null, programs = null, hasLookalikes = false, options = emptyList(), onlyDecline = null,
        signed = null, line = null,
    )

    @Test
    fun `new approval hints say why without changing the requester's name`() {
        val page = card(CardState.Open(null)).copy(hasLookalikes = true, requestCallsItself = CardText("Harbour", CardAt.Piece))
        assertEquals("it names no button that isn't there", "Underlined characters can look like other characters.", Finished.text(requireNotNull(ApprovalWords.lookalikes(page))))
        assertEquals("The request calls itself “Harbour”.", Finished.text(requireNotNull(ApprovalWords.requestName(page))))
        val needsConfirmation = io.cortexkit.alfonso.bridge.approval.Line.ConfirmationNowNeeded
        assertEquals("Nothing was approved. This request now needs your confirmation.", Finished.text(ApprovalWords.line(needsConfirmation, page)))
    }

    @Test
    fun `an approval`() {
        val once = CardText("Allow once", CardAt.Piece)
        assertEquals("You chose: “Allow once” | Done", settled(Ending.Allowed(once), By.ThisPhone, Outcome.Done))
        assertEquals("Answered on another device: “Allow once” | Waiting for the Fonso to act on it.", settled(Ending.Allowed(once), By.AnotherDevice))
        assertEquals("You allowed it | Approved, but it didn’t run.", settled(Ending.Allowed(null), By.ThisPhone, Outcome.NotDone("new_reason")))
        assertEquals("nobody can say that it was allowed", "Already answered: a choice this app cannot name", settled(Ending.Unclear(null), By.ThisPhone, Outcome.Done))
        assertEquals("Expired without an answer", settled(Ending.Expired, By.Nobody))
        val settings = io.cortexkit.alfonso.bridge.approval.What(
            io.cortexkit.alfonso.bridge.approval.Kind.Settings, media = null, spending = null, null, null, null, null, null, null, emptyList(),
            explanation = null, changes = null, warnings = emptyList(), comparison = null, capabilities = emptyList(), preview = null,
            source = null, dryRun = null, field = null, hasSignIn = false,
        )
        val over = card(CardState.Settled(Settled(Ending.Expired, By.Nobody, null, emptyList(), null, null))).copy(what = settings)
        assertEquals(
            "This request ended without an answer | The changes still wait, and a new request comes for them.",
            Finished.text(ApprovalWords.state(over)),
        )
        assertEquals("Can’t reach home-pc | This approval opens as soon as home-pc answers again.", Finished.text(ApprovalWords.state(card(CardState.Away))))
        val things = List(4) { CardText("Calendar $it", CardAt.Piece).let { name -> Thing("$it", name, name, detail = null, within = null, staysOut = false, more = null) } }
        fun section(min: Long, max: Long, noun: String? = "calendar") = Section("k", CardText("Your calendars", CardAt.Piece), noun, min, max, things, false)
        val limits = listOf(0L to 0L to "Choose none", 0L to 1L to "Choose up to 1", 2L to 2L to "Choose 2", 1L to 2L to "Choose 1 or 2", 1L to 4L to "Choose at least 1", 2L to 3L to "Choose 2 to 3")
        for ((limit, words) in limits) assertEquals(words, Finished.text(ApprovalWords.limit(section(limit.first, limit.second))))
        assertEquals("Choose at least one calendar first.", Finished.text(ApprovalWords.missing(Choosing(section(1, 4), emptyList(), emptyList(), false))!!))
        assertEquals("Choose in “Your calendars” first.", Finished.text(ApprovalWords.missing(Choosing(section(1, 1, noun = null), emptyList(), emptyList(), false))!!))
        val check = Check(CardText("Allow using the key?", CardAt.Piece), Who.Fonso(Fonso("f", "Tally", needsId = false)), Place.On("home-pc"), once, CheckAbout.TheCard)
        assertEquals("Tally · “Allow once” · on home-pc", Finished.text(ApprovalWords.checkLine(check)))
    }

    @Test
    fun `how a pairing ends`() {
        fun ended(why: PairingEnd, name: String? = "home-pc") = Finished.text(JoinWords.ended(why, name))
        assertEquals("home-pc didn’t accept this phone.", ended(PairingEnd.Declined))
        assertEquals("The computer didn’t confirm in time. Show a new code on it and scan again.", ended(PairingEnd.ExpiredAfterWords, null))
        assertEquals("It’s taking longer than usual. The computer appears under Computers when it’s done.", ended(PairingEnd.StillSaving, null))
        assertEquals("It’s taking longer than usual. home-pc appears under Computers when it’s done.", ended(PairingEnd.StillSaving))
        assertEquals("This code has expired. Show a new one on the computer you’re adding and scan again.", ended(PairingEnd.ExpiredBeforeWords(PhoneClock.Right)))
        assertEquals(
            "home-pc couldn’t accept this phone’s proof. Pair it once more. If the same message comes again, this phone can’t approve on home-pc.",
            Finished.text(JoinWords.why(ProofReason.Invalid, ComputerName("home-pc", null))),
        )
        assertEquals("Too many codes. Try again in 15 minutes.", Finished.text(JoinWords.trouble(Trouble.TooManyRequests(15))))
    }

    @Test
    fun `a refusal names the moment from which it goes on`() {
        fun refused(why: Refusal) = JoinWords.trouble(Trouble.Refused(why), now, utc)
        val asked = "The last request from this phone was cancelled. You can ask again"
        val later = Instant.parse("2026-12-26T16:05:00Z").toEpochMilli()
        assertEquals("$asked on Saturday at 16:05.", Finished.text(refused(Refusal.AskedBefore(later)).words))
        assertEquals("$asked at 16:05.", Finished.text(refused(Refusal.AskedBefore(later - 3 * DAY)).words))
        assertEquals("$asked a day later.", Finished.text(refused(Refusal.AskedBefore(null)).words))
        val tries = refused(Refusal.TooManyTries(Instant.parse("2026-12-23T21:56:00Z").toEpochMilli()))
        assertEquals("Too many tries just now. Try again at 21:56.", Finished.text(tries.words))
        assertEquals("the day isn't said today, and tomorrow it is", Instant.parse("2026-12-24T00:00:00Z").toEpochMilli(), tries.changesAt)
        assertEquals("Too many tries just now. Try again in a few minutes.", Finished.text(refused(Refusal.TooManyTries(null)).words))
        assertNull(refused(Refusal.TooManyWaiting).changesAt)
    }

    @Test
    fun `a message that doesn't go out`() {
        val room = To.Room(io.cortexkit.alfonso.bridge.outbox.Room(ComputerKey("k"), "r"), urgent = false, answers = null)
        fun post(state: State, to: To = room, isOffline: Boolean = false) = Finished.text(
            PostWords({ studio }, { "Juniper" }, isOffline, utc)
                .state(state, to, now),
        )
        fun waiting(what: WaitsFor, mayHaveArrived: Boolean = false) = State.Waiting(what, now, mayHaveArrived)
        val away = waiting(WaitsFor.Computer(ComputerKey("k")))
        assertEquals("Can’t reach studio | Your phone can’t connect to studio right now. It keeps trying, and the message sends when it gets through.", post(away))
        assertEquals("No internet connection | Your phone is offline. The message sends when you’re back online.", post(away, isOffline = true))
        assertEquals(
            "Connection dropped | The connection dropped while this post was sending. Your phone keeps trying, and the post won’t appear twice.",
            post(away.copy(mayHaveArrived = true)),
        )
        val limit = WaitsFor.Refusal(ForNow.AccountLimit, now + HOUR, now + 2 * HOUR)
        val fonso = To.Fonso(FonsoId("f"), null)
        val restore = waiting(WaitsFor.Restore(ComputerKey("k")))
        assertEquals("studio is being brought back from a backup | Your message goes out when that’s done.", post(restore, fonso))
        val service = waiting(WaitsFor.Service(ComputerKey("k")))
        assertEquals("studio isn’t ready | A service on studio is starting or busy. The message sends when it’s ready.", post(service, fonso))
        val missing = PostWords({ null }, { "Juniper" }, false, utc).state(restore, fonso, now)
        assertEquals("Unnamed computer is being brought back from a backup | Your message goes out when that’s done.", Finished.text(missing))
        assertEquals("Waiting for an account | The Fonso’s account is at its usage limit. This message sends by itself at 15:06.", post(waiting(limit), fonso))
        assertEquals(
            "Waiting for an account | The Fonso’s account is at its usage limit. The app keeps trying to send this message until 25 Dec 2026 at 14:06.",
            post(waiting(limit.copy(next = null, until = now + 2 * DAY)), fonso),
        )
        assertEquals("Didn’t reach Juniper | Juniper was restarting and didn’t come back in time.", post(State.Stopped(Why.NotDelivered("runner_unavailable"), null, 0), fonso))
        val chat = To.Chat(io.cortexkit.alfonso.bridge.outbox.Address(ComputerKey("k"), "broca", "s"), null)
        assertEquals(
            "Couldn’t be sent | This chat needs Claude Code, and it’s switched off on studio. Switch it on in Alfonso there, in the settings under Third-Party Harnesses, then send again. Your message stays here.",
            post(State.Stopped(Why.ProgramSwitchedOff(Program.ClaudeCode), "harness_broken", 0), chat),
        )
        assertEquals("Couldn’t be sent | This chat works in /tmp/project, and that folder isn’t there any more. Put it back, then send again.", post(State.Stopped(Why.NoFolder("/tmp/project"), null, 0), chat))
        val vault = Awaits("runner", "credential_vault_unavailable", now, now + 5 * MINUTE, null, null)
        assertEquals("The Credential Vault on studio can’t be reached right now. Your message will start when it’s back.", post(State.Taken(vault), chat))
        assertEquals(
            "This waits until Juniper wakes up.",
            post(State.Taken(vault.copy(withoutEnd = io.cortexkit.alfonso.bridge.outbox.WithoutEnd.Asleep)), fonso),
        )
        val restoring = ForNow.Restoring(io.cortexkit.alfonso.bridge.outbox.NotBack.NeedsFolder, "/work/handout")
        val held = vault.copy(withoutEnd = io.cortexkit.alfonso.bridge.outbox.WithoutEnd.Refusal(restoring))
        assertEquals(
            "Waiting for this chat to come back | This chat comes back once its folder is chosen on Unnamed computer. It was /work/handout. Your message goes out when the chat is back.",
            post(State.Taken(held), fonso),
        )
        assertEquals(
            "Didn’t reach the Fonso | The Credential Vault on studio couldn’t be reached in time. Nothing ran. Send again sends the same words as a new message.",
            post(State.Stopped(Why.NotDelivered("credential_vault_unavailable"), null, 0), chat),
        )
        assertEquals("Couldn’t be sent | Juniper is archived.", post(State.Stopped(Why.Archived, null, 0), fonso))
        assertEquals("Couldn’t be sent | studio refused this message.", post(State.Stopped(Why.Unknown, "some_new_code", 0)))
    }

    @Test
    fun `what came of a command, with the sentences for do not disturb`() {
        fun code(code: String) = Finished.text(TapWords.end(End.Refused(Refused.Code(code)), studio, "ALF")!!)
        assertEquals("Choose a time that hasn’t passed yet.", code("until_not_in_future"))
        assertEquals("The computer couldn’t find ALF.", code("unknown_head"))
        assertEquals("The computer couldn’t use this choice.", code("invalid_request"))
        assertEquals("This phone doesn’t have permission to change this.", code("operator_required"))
        assertNull(TapWords.end(End.Done, studio, null))
    }

    @Test
    fun `a tap and an answer while the computer is being brought back`() {
        val sentence = "Not sent: studio is being brought back from a backup. Try again when that’s done."
        assertEquals(sentence, Finished.text(TapWords.end(End.Restoring, studio, null)!!))
        for (what in io.cortexkit.alfonso.bridge.question.What.entries) {
            val notice = io.cortexkit.alfonso.bridge.question.Notice.NotDone(what, io.cortexkit.alfonso.bridge.question.Why.Restoring)
            assertEquals(sentence, Finished.text(QuestionWords.notice(notice, isForm = false, studio, "Juniper")))
        }
    }

    /** Each is a word that a computer may send tomorrow. */
    @Test
    fun `a new code never reaches the screen`() {
        val new = "some_new_code"
        val said = listOf(
            standing(Standing.SwitchingTo(Program.Other(new))), standing(Standing.SwitchStuck(Program.Other(new))),
            Finished.text(TapWords.end(End.Refused(Refused.Code(new)), null, null)!!), Finished.text(TapWords.end(End.MaybeArrived(false, new), null, null)!!),
            Finished.text(QuestionWords.problem(Problem.Refused(new), null)), settled(Ending.Allowed(null), By.Fonso, Outcome.Other(new)),
            settled(Ending.Allowed(null), By.Fonso, Outcome.NotDone(new)), Finished.text(BoardWords.running(listOf(Running(WorkKind.Other(new), 1)))),
            Finished.text(QuestionWords.answer(RecordedAnswer.Other("{\"$new\": 1}")).single()),
        )
        for (text in said) assertFalse(text, new in text!!)
    }

    @Test
    fun `only a plain name stands without quotation marks`() {
        fun name(text: String?) = Finished.write(say(R.string.secret_delete, plainOrMarked(text)))
        for (plain in listOf("printer-api", "api_key.v2", "X-Api-Key", "7")) assertEquals("Delete $plain", name(plain))
        assertEquals("Delete “everything now”", name("everything now"))
        assertEquals("a mark that turns the direction is taken out, and the name isn't plain", "Delete “printer-api”", name("printer\u202E-api"))
        assertEquals("a letter that only looks like one of ours", "Delete “\u0430pi”", name("\u0430pi"))
        assertEquals("Delete “printer-api”", name("printer-api\n"))
        assertEquals("Delete “a/b”", name("a/b"))
        for (nothing in listOf("", " ", "\u202E", null)) assertEquals("Delete “…”", name(nothing))
        assertEquals("Delete “...”", name("..."))

        fun address(text: String?) = Finished.write(say(R.string.secret_login_at, plainAddressOrMarked(text)))
        assertEquals("Signs in at https://town.example:8443/v1", address("https://town.example:8443/v1"))
        assertEquals("Signs in at “https://town.example/a b”", address("https://town.example/a b"))
        assertEquals("Signs in at “mila@town.example”", address("mila@town.example"))
        assertEquals("Signs in at “/”", address("/"))
    }

    @Test
    fun `a name can't tear a sentence apart or turn it around`() {
        assertEquals("Quill of the North asks", Finished.text(ApprovalWords.title(Who.Fonso(Fonso("f", " Quill\nof\tthe  North\u202e", needsId = false)))))
        assertEquals("A Fonso asks", Finished.text(ApprovalWords.title(Who.Fonso(Fonso("f", "\u200d\u202e\u0000", needsId = false)))))
        assertEquals("a sign that is made of several stays whole", "👩🏽‍🚀 asks", Finished.text(ApprovalWords.title(Who.Fonso(Fonso("f", "👩🏽‍🚀", needsId = false)))))
        assertEquals("\u2068שלום\u2069 asks", Finished.text(ApprovalWords.title(Who.Fonso(Fonso("f", "שלום", needsId = false)))))
        // The phone writes a date in its own language, which can be another one than the app's.
        assertEquals("\u206823 בדצמ׳\u2069", Finished.text(say(R.string.name_alone, Filling.Time("23 בדצמ׳"))))
    }

    @Test
    fun `the artifacts of a Fonso`() {
        fun row(about: About, opens: Opens = Opens.Nothing) = Finished.text(ArtifactWords.about(ArtifactRow("k", "t", ArtifactKind.Other, about, null, opens, null)))
        assertEquals("3 open notes", row(About.Notes(3, 5)))
        assertEquals("Done · 1 note", row(About.Notes(0, 1)))
        assertEquals("No notes", row(About.Notes(0, 0)))
        assertEquals("PNG · 412 KB", row(About.File(ShortType.Named("PNG"), 412_000)))
        assertEquals("Diff", row(About.File(ShortType.Diff, null)))
        assertEquals("somebody else’s words", "[harbour.example]", row(About.Link("harbour.example")))
        assertEquals("Link", row(About.Link(null)))

        fun page(count: Long, phase: Phase = Phase.Read, hasMore: Boolean = false, hasFailed: Boolean = false) = ArtifactsPage(true, phase, emptyList(), emptyList(), count, hasMore, false, hasFailed)
        assertEquals("50+", Finished.text(ArtifactWords.count(page(50, hasMore = true))!!))
        assertNull(ArtifactWords.count(page(0)))
        assertEquals("Reading artifacts…", Finished.text(ArtifactWords.empty(page(0, Phase.Reading))!!))
        assertNull("one sentence says why there are none", ArtifactWords.empty(page(0, Phase.Reading, hasFailed = true)))
        assertEquals("Couldn’t read the artifacts.", Finished.text(ArtifactWords.failed(page(0, hasFailed = true))!!))
        assertEquals("Showing the last artifacts read. The latest refresh failed.", Finished.text(ArtifactWords.failed(page(2, hasFailed = true))!!))
    }

    @Test
    fun `the filter of the dock`() {
        fun fits(fits: Long, of: Long, isOn: Boolean = true) = Finished.text(FilterWords.fits(FilterFacts(fits, of), isOn))
        assertEquals("All 12 Fonsos", fits(12, 12, isOn = false))
        assertEquals("1 Fonso", fits(1, 1, isOn = false))
        assertEquals("3 of 12 Fonsos", fits(3, 12))
        assertEquals("No Fonso matches", fits(0, 12))

        fun row(value: FilterValue, name: String?, mark: String? = null, program: Program? = null) = FilterRow(value, program, name, mark, false, 3)
        assertEquals("Claude Code, 3 Fonsos", Finished.text(FilterWords.spoken(row(FilterValue.Program("claude-code"), null, program = Program.ClaudeCode))))
        assertEquals("a program that is newer than this app", "warp", Finished.text(FilterWords.name(row(FilterValue.Program("warp"), null, program = Program.Other("warp")))))
        assertEquals("No name · 4f1c", Finished.text(FilterWords.name(row(FilterValue.Workspace("w"), null, "4f1c"))))
        assertEquals("Clear workspace", Finished.text(FilterWords.clear(FilterValue.Workspace("w"))))
        val nobody = HomeFacts(null, namesRead = true, paired = true, offline = false, filter = DockFilter.FitsNobody, roomsNameYou = false)
        assertEquals("No Fonso matches your filters.", Finished.text(HomeWords.empty(nobody, studio)))
        assertTrue("No Fonso yet" in Finished.text(HomeWords.empty(nobody.copy(filter = DockFilter.Off), studio))!!)
    }

    @Test
    fun `two that say the same are equal`() {
        val young = Ages.ago(now - 5 * MINUTE, now)
        assertEquals(young.words, Ages.ago(now - 5 * MINUTE - 1, now).words)
        assertTrue(young.words != Ages.ago(now - 6 * MINUTE, now).words)
    }
}
