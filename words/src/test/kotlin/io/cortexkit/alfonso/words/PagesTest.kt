package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.approvals.legacy.ApprovalWords
import io.cortexkit.alfonso.approvals.legacy.SignedWords

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.CardPrompt
import io.cortexkit.alfonso.bridge.CheckFor
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.OmissionReason
import io.cortexkit.alfonso.bridge.PageOmission
import io.cortexkit.alfonso.bridge.Prompt
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.approval.At as CardAt
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.approval.Check
import io.cortexkit.alfonso.bridge.approval.CheckAbout
import io.cortexkit.alfonso.bridge.devices.PromptFor
import io.cortexkit.alfonso.bridge.devices.Silence
import io.cortexkit.alfonso.bridge.devices.Then
import io.cortexkit.alfonso.bridge.devices.Who
import io.cortexkit.alfonso.bridge.documents.NoPage
import io.cortexkit.alfonso.bridge.documents.WebPage
import io.cortexkit.alfonso.bridge.documents.WebState
import io.cortexkit.alfonso.bridge.hiring.CannotHire
import io.cortexkit.alfonso.bridge.hiring.Ended
import io.cortexkit.alfonso.bridge.hiring.Named
import io.cortexkit.alfonso.bridge.hiring.ProposalPage
import io.cortexkit.alfonso.bridge.hiring.Proposed
import io.cortexkit.alfonso.bridge.hiring.ToHire
import io.cortexkit.alfonso.bridge.notes.Bar
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.permissions.AllowedState
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.Effect
import io.cortexkit.alfonso.bridge.permissions.Elsewhere
import io.cortexkit.alfonso.bridge.permissions.Ends
import io.cortexkit.alfonso.bridge.permissions.HolderPage
import io.cortexkit.alfonso.bridge.permissions.HolderRow
import io.cortexkit.alfonso.bridge.permissions.Kept
import io.cortexkit.alfonso.bridge.permissions.LeftOut
import io.cortexkit.alfonso.bridge.permissions.Module
import io.cortexkit.alfonso.bridge.permissions.NotHere
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.Offer
import io.cortexkit.alfonso.bridge.permissions.OtherRow
import io.cortexkit.alfonso.bridge.permissions.Place
import io.cortexkit.alfonso.bridge.permissions.PlaceState
import io.cortexkit.alfonso.bridge.permissions.RemovalOn
import io.cortexkit.alfonso.bridge.permissions.RemovalState
import io.cortexkit.alfonso.bridge.permissions.Seen
import io.cortexkit.alfonso.bridge.permissions.SignedChange
import io.cortexkit.alfonso.bridge.permissions.SignedState
import io.cortexkit.alfonso.bridge.permissions.Waiting
import io.cortexkit.alfonso.bridge.permissions.WhichComputer
import io.cortexkit.alfonso.bridge.permissions.Row as PermissionRow
import io.cortexkit.alfonso.bridge.permissions.Change
import io.cortexkit.alfonso.bridge.permissions.Choice
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.Mail
import io.cortexkit.alfonso.bridge.permissions.MailRule
import io.cortexkit.alfonso.bridge.permissions.MailTo
import io.cortexkit.alfonso.bridge.permissions.Question
import io.cortexkit.alfonso.bridge.permissions.QuestionId
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.permissions.StoppedBy
import io.cortexkit.alfonso.bridge.permissions.TheirWords
import io.cortexkit.alfonso.bridge.permissions.WhyLeftOut
import io.cortexkit.alfonso.bridge.rooms.Author
import io.cortexkit.alfonso.bridge.rooms.Happened
import io.cortexkit.alfonso.bridge.rooms.Names
import io.cortexkit.alfonso.bridge.rooms.Shown
import io.cortexkit.alfonso.bridge.rooms.Who as Member
import io.cortexkit.alfonso.bridge.shells.End as CommandEnd
import io.cortexkit.alfonso.bridge.signed.Destination
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test
import java.time.Instant
import io.cortexkit.alfonso.bridge.approval.Place as CardPlace
import io.cortexkit.alfonso.bridge.approval.Who as Asker
import io.cortexkit.alfonso.bridge.permissions.ComputerName as PermissionComputer

/** Finished sentences of the pages for which the iPhone has them, too. Where its tests have an example, it's taken from there. */
class PagesTest {
    private val now = Instant.parse("2026-12-23T14:06:00Z").toEpochMilli()
    private val studio = ComputerName("studio", null)

    @Test
    fun `sizes`() {
        val sizes = listOf(1L to "1 byte", 812L to "812 bytes", 4_100L to "4 KB", 999_600L to "1 MB", 1_240_000L to "1.2 MB", 3_000_000_000L to "3 GB")
        for ((bytes, words) in sizes) assertEquals(words, Finished.text(size(bytes)))
    }

    private fun leftOut(vararg files: Pair<String, OmissionReason>) =
        Finished.text(DocumentWords.leftOut(WebPage(0, "a", emptyList(), false, files.map { PageOmission(it.first, it.second) }, false))!!)

    @Test
    fun `files that are missing on a page of the web`() {
        assertEquals("“style.css” was left out: the Fonso isn’t allowed to read it.", leftOut("style.css" to OmissionReason.Denied))
        assertEquals("a new reason has no words, and isn't shown", "“style.css” was left out. The reason isn’t known.", leftOut("style.css" to OmissionReason.Other("moved_away")))
        assertEquals(
            "4 files were left out: “a.js” (not found), “b.css” (not found), “c.png” (not found), and 1 more.",
            leftOut("a.js" to OmissionReason.Missing, "b.css" to OmissionReason.Missing, "c.png" to OmissionReason.Missing, "d.js" to OmissionReason.Missing),
        )
        assertEquals("only the name of a file is said", "“x.css” was left out: too large.", leftOut("assets/deep/x.css?v=2" to OmissionReason.OverFileLimit))
        assertEquals("studio couldn’t prepare this page.", Finished.text(DocumentWords.web(WebState.Refused(NoPage.Other("new_code")), studio)!!))
    }

    private fun keyPlace(location: String) = Finished.text(SignedWords.keyPlace(Destination.Key(emptyList(), location))!!)

    @Test
    fun `where in a request a key stands`() {
        assertEquals("Key goes in the Authorization header, as a bearer token", keyPlace("authorization_bearer"))
        assertEquals("Key goes in the “X-Api-Key” header", keyPlace("header:X-Api-Key"))
        assertEquals("Key goes in the “key” query parameter", keyPlace("query:key"))
        assertEquals("Sign in as “deploy-bot” with this token", keyPlace("authorization_basic:deploy-bot"))
        assertEquals("Key goes in the JSON body at “/auth/key”", keyPlace("json_pointer:/auth/key"))
        assertEquals("Key goes in a place this app doesn’t know.", keyPlace("some_new_place"))
    }

    @Test
    fun `how a command has ended`() {
        fun end(why: String?, code: Long? = null, signal: Long? = null) = Finished.text(StepWords.end(CommandEnd(code, signal, why, null)))
        assertEquals("Finished · exit 0", end("exited", code = 0))
        assertEquals("Failed · exit 101", end("exited", code = 101))
        assertEquals("Stopped by signal 9", end("exited", signal = 9))
        assertEquals("Stopped by a timeout", end("timed_out"))
        assertEquals("Ended", end("evaporated"))
        assertEquals("Ended", end(null))
    }

    @Test
    fun `how long something lasts, as the chat rules write it`() {
        fun lasted(time: Long) = Finished.text(StepWords.lasted(1_000, 1_000 + time))
        assertEquals("840 ms", lasted(840))
        assertEquals("3.2 s", lasted(3_249))
        assertEquals("45 s", lasted(45_900))
        assertEquals("2 m 05 s", lasted(125_000))
        assertEquals("1 h 20 m", lasted(4_800_000))
        val runs = StepWords.lasts(1_000, 13_400)
        assertEquals("12 s", Finished.text(runs.words))
        assertEquals("the next second", 14_000L, runs.changesAt)
    }

    @Test
    fun `a part of CortexKit has its name, and never its id`() {
        assertEquals("Model Runner", Finished.text(partName("broca")))
        assertEquals("Unnamed service", Finished.text(partName("some-new-part")))
    }

    private fun bar(toSend: Count, unfinished: Count = Count(0, 0, 0), notes: Long = 3, answers: Long = 0, open: Long = 0) =
        Finished.text(NoteWords.bar(Bar(notes, open, answers, Count(0, 0, 0), toSend, unfinished, null, null, false)))

    @Test
    fun `the bar of the notes`() {
        assertEquals("1 note, 2 replies and 1 mark not sent", bar(Count(1, 2, 1)))
        assertEquals("what isn't finished isn't sent either", "2 notes not sent", bar(Count(1, 0, 0), Count(1, 0, 0)))
        assertEquals("3 notes · 1 new answer", bar(Count(0, 0, 0), answers = 1))
        assertEquals("No notes", bar(Count(0, 0, 0), notes = 0))
        assertEquals("1 note not sent · 3 open", bar(Count(1, 0, 0), open = 3))
        assertEquals("3 open notes · 1 new answer", bar(Count(0, 0, 0), answers = 1, open = 3))
        assertEquals("1 open note", bar(Count(0, 0, 0), open = 1))
    }

    private fun hire(can: Allowed<CannotHire> = Allowed.Yes) = ToHire(
        "Tide", null, null, false, null, null, null, null, emptyList(), 0, Named("claude-code", "Claude Code"), Named("m", "Claude Opus 5.6"), can,
    )

    private fun stopped(code: String) = Finished.text(HiringWords.ended(ProposalPage(Proposed.Hire(hire()), null, Ended.Stopped(code, null), false), studio)!!)

    @Test
    fun `a hire that has stopped`() {
        assertEquals("The hire stopped: Claude Code doesn’t offer Claude Opus 5.6 right now.", stopped("model_not_offered"))
        assertEquals("The hire stopped: Another Fonso in this workspace already has that name.", stopped("name_conflict"))
        assertEquals("The hire stopped: The hire couldn’t be made.", stopped("some_new_code"))
        assertEquals("This app isn’t allowed to hire on studio.", Finished.text(HiringWords.cannot(hire(Allowed.No(CannotHire.NotOffered)), studio)!!))
    }

    private fun silence(then: Then, who: Who = Who.Device, isEarliest: Boolean = false, isDue: Boolean = false, at: String = "2026-12-26T00:00:00Z") =
        Finished.text(DeviceWords.silence(Silence(then, Instant.parse(at).toEpochMilli(), isEarliest, isDue), who, now, utc))

    @Test
    fun `what happens to a device when nobody answers`() {
        assertEquals("Joins on Saturday at 00:00 unless cancelled", silence(Then.Joins))
        assertEquals("Joins on Saturday at 00:00 at the earliest, unless cancelled", silence(Then.Joins, isEarliest = true))
        assertEquals("Removes this phone’s access on Saturday at 00:00 unless cancelled", silence(Then.IsRemoved, Who.ThisPhone))
        assertEquals("Replaces its access token on Saturday at 00:00 unless cancelled", silence(Then.GetsNewToken))
        assertEquals("Links them on Saturday at 00:00 unless stopped", silence(Then.Links, Who.Account))
        assertEquals("Joins at 23:30 unless cancelled", silence(Then.Joins, at = "2026-12-23T23:30:00Z"))
        assertEquals("a weekday would be the wrong one", "Joins on 2 January at 14:30 unless cancelled", silence(Then.Joins, at = "2027-01-02T14:30:00Z"))
        assertFalse("nobody promises a moment that has passed", "soon" in silence(Then.Joins, isEarliest = true, isDue = true)!!)
    }

    /** Whoever wants something may call themselves anything, so nothing of a card can stand there. */
    @Test
    fun `what Android asks when this phone signs is always the same`() {
        for (prompt in PromptFor.entries.map { Prompt.Account(it) } + CardPrompt.entries.map { Prompt.Card(it) }) {
            val words = PromptWords.prompt(prompt)
            assertEquals("$prompt", emptyList<Filling>(), words.title.with + words.text?.with.orEmpty())
        }
    }

    private fun page(page: PromptPage) = listOf(Finished.text(page.title), Finished.text(page.second), page.text?.let { Finished.text(it) })

    @Test
    fun `what Android asks before a yes says what the person has just read and tapped`() {
        fun check(question: String, about: CheckAbout): List<String?> {
            val check = Check(CardText(question, CardAt.Piece), Asker.NotNamed, CardPlace.On("workshop"), CardText("Allow once", CardAt.Piece), about)
            return page(PromptPage(ApprovalWords.checkTitle(check), Line.Ours(ApprovalWords.checkLine(check))))
        }
        val second = "“Allow once” · on workshop"
        assertEquals(listOf("[Run the tests?]", second, null), check("Run the tests?", CheckAbout.TheCard))
        assertEquals("Android takes no page without a title", listOf("Verify it’s you", second, null), check(" ", CheckAbout.TheCard))
        assertEquals("a yes to more than the card says so", "Always allow these programs for this project?", check("Run the tests?", CheckAbout.Programs(false)).first())
        assertEquals(listOf("Verify it’s you", "[Clear the chat]", null), page(PromptWords.checkToRun("Clear the chat")))
        assertEquals(listOf("Verify it’s you", null, null), page(PromptWords.checkToRun("")))
        assertEquals(listOf("Verify it’s you", null, null), page(PromptWords.checkFor(CheckFor.DeleteHistory(ComputerName("workshop", null)))))
    }

    private fun mail(to: MailTo) = PermissionWords.mail(Mail.Rule(MailRule("mila@harbour.example", listOf("mila@harbour.example"), to, null, null, false)), isAsked = false).map(Finished::text)

    private fun question(change: Change, vararg names: String): Question {
        val computers = names.map { PermissionComputer(ComputerKey(it), it, null) }
        val all = if (computers.size > 1) listOf(Choice.Everywhere) else emptyList()
        return Question(
            QuestionId(1), change, RowKey("r"), HolderKey.AnyFonso, "Juniper", false, null, TheirWords("The key"), null, null, null, true, emptyList(),
            all + computers.map { Choice.Only(it) }, emptyList(), emptyList(),
        )
    }

    @Test
    fun `permissions`() {
        assertEquals("Account: mila@harbour.example", mail(MailTo.Anyone).first())
        assertEquals("To: anyone at harbour.example", mail(MailTo.AnyoneAt("harbour.example")).last())
        assertEquals("Only replies to mail sent to billing@example.test", mail(MailTo.RepliesTo("billing@example.test")).last())
        val checked = listOf(0L to "just now", 3 * MINUTE to "3 min ago", 2 * HOUR to "2 hr ago", DAY to "1 day ago", 5 * DAY to "5 days ago")
        for ((age, words) in checked) assertEquals("Checked $words", Finished.text(PermissionWords.checked(now - age, now)))

        val revoke = question(Change.Revoke, "home-pc", "studio")
        assertEquals("On all computers | home-pc and studio", Finished.text(PermissionWords.choice(revoke.choices[0], revoke)))
        assertEquals("Only on home-pc | studio keeps this permission.", Finished.text(PermissionWords.choice(revoke.choices[1], revoke)))
        assertEquals("Revoke on all computers", Finished.text(PermissionWords.yes(revoke.choices[0], revoke)))
        assertEquals(listOf("Juniper will have to ask again."), PermissionWords.afterwards(revoke).map(Finished::text))
        for ((change, words) in listOf(Change.Revoke to "Revoke on these computers", Change.AllowAgain to "Allow again on these computers")) {
            val some = question(change, "home-pc", "studio").run { copy(choices = listOf(Choice.These(choices.drop(1).map { (it as Choice.Only).computer })) + choices.drop(1)) }
            assertEquals("On these computers | home-pc and studio", Finished.text(PermissionWords.choice(some.choices[0], some)))
            assertEquals(words, Finished.text(PermissionWords.yes(some.choices[0], some)))
        }
        val again = question(Change.AllowAgain, "home-pc")
        assertEquals("Allow again on home-pc", Finished.text(PermissionWords.yes(again.choices.single(), again)))
        assertEquals("the other way round, more is allowed", listOf("Juniper will ask you the next time."), PermissionWords.afterwards(again).map(Finished::text))
    }

    private fun place(name: String, state: PlaceState = PlaceState.Allowed, waiting: Waiting? = null) =
        Place(PermissionComputer(ComputerKey(name), name, null), Seen.WithTheList, state, null, waiting, waiting != null, null, readProblem = null)

    private fun permission(vararg places: Place, effect: Effect = Effect.Allowed) = PermissionRow(
        RowKey("r"), HolderKey.AnyFonso, null, false, TheirWords("The key"), null, null, null, Module("vault", "Vault"), false, effect, false, true, emptyList(), null,
        Ends(null, false, null), null, places.asList(), emptyList(), false, Offer.Revoke,
    )

    private fun which(name: String) = WhichComputer(null, name, "0a")

    /** Whoever reads only one line of a row must not believe that it's gone while a computer still has it. */
    @Test
    fun `a permission that still counts somewhere says where`() {
        fun where(row: PermissionRow) = PermissionWords.where(row)?.let(Finished::text)
        fun still(row: PermissionRow) = PermissionWords.stillCounts(row)?.let(Finished::text)
        fun says(row: PermissionRow) = PermissionWords.states(row).map { Finished.text(it.second) }
        val revoked = PlaceState.Revoked(false)
        val pending = PlaceState.Pending(null, null)

        val both = permission(place("home-pc"), place("studio"))
        assertEquals("home-pc, studio", where(both))
        assertNull(still(both))
        val half = permission(place("home-pc", revoked), place("studio", pending))
        assertEquals("studio", where(half))
        assertEquals(listOf("home-pc: Revoked", "studio: Revoke pending. Access may still be allowed."), says(half))
        assertEquals("It still counts on studio until the change is confirmed there.", still(half))
        val none = permission(place("home-pc", PlaceState.Revoking(false)), place("studio", PlaceState.NotKnown))
        assertEquals("It still counts on home-pc and studio until the change is confirmed there.", still(none))
        // Taken back here only, because the person wanted it so. Nothing is on its way to the other one.
        val here = permission(place("home-pc", revoked), place("studio"))
        assertEquals("studio", where(here))
        assertNull(still(here))
        // One computer alone stands above its state, but not once it's over there.
        assertEquals(listOf("Revoke pending. Access may still be allowed."), says(permission(place("studio", pending))))
        val over = permission(place("studio", revoked))
        assertNull(where(over))
        assertEquals(listOf("studio: Revoked"), says(over))
        // The same on both is said once.
        assertEquals(listOf("Revoking…"), says(permission(place("home-pc", PlaceState.Revoking(false)), place("studio", PlaceState.Revoking(false)))))
        // What was signed isn't there yet, and the others are asked by the computer itself.
        val lifted = permission(place("studio", PlaceState.Signed(SignedChange.AllowAgain, SignedState.Telling)), effect = Effect.Refused)
        assertEquals("It still counts on studio until the change is confirmed there.", still(lifted))
        val kept = Kept.Removing(listOf(RemovalOn(which("attic"), RemovalState.Queued), RemovalOn(which("studio"), RemovalState.Removed)))
        assertEquals("It still counts on attic until the change is confirmed there.", still(permission(place("home-pc", PlaceState.Kept(kept)))))
        // What stops it everywhere is said without a name, so the names stand here. Otherwise each has a line with its name.
        val stopped = place("home-pc").copy(stoppedBy = StoppedBy.Another)
        assertEquals("home-pc", where(permission(stopped)))
        assertEquals("home-pc, studio", where(permission(stopped, place("studio").copy(stoppedBy = StoppedBy.Another))))
        assertEquals("studio", where(permission(stopped, place("studio"))))
        // A refusal that is over everywhere doesn't say "Not allowed" any more, and before that it does.
        val refusal = permission(place("home-pc", revoked), effect = Effect.Refused)
        assertEquals("Not allowed", PermissionWords.mark(refusal)?.let(Finished::text))
        assertNull(PermissionWords.mark(refusal.copy(revoked = true)))
        // Where it waits it doesn't count, and that stands in its own line.
        assertEquals("studio", where(permission(place("home-pc", waiting = Waiting.NeedsCheck), place("studio"))))
    }

    @Test
    fun `a fleet revoke and removal of a refusal use different words`() {
        val on = listOf(RemovalOn(which("Attic"), RemovalState.Pending), RemovalOn(which("Studio"), RemovalState.Removed))
        val removing = place("Studio", PlaceState.Kept(Kept.Removing(on)))
        fun perComputer(effect: Effect) = PermissionWords.removal(removing, effect).map(Finished::text)
        assertEquals(listOf("Attic: Being revoked", "Studio: Revoked"), perComputer(Effect.Allowed))
        assertEquals(listOf("Attic: Being removed", "Studio: Removed"), perComputer(Effect.Refused))
        val here = place("Studio", PlaceState.Kept(Kept.Here))
        assertEquals("Revoked on Studio.", PermissionWords.state(here, Effect.Allowed)?.let(Finished::text))
        assertEquals("Removed on Studio only.", PermissionWords.state(here, Effect.Refused)?.let(Finished::text))
    }

    @Test
    fun `who says that a permission doesn't work`() {
        val faulty = place("studio").copy(problem = TheirWords("Its description is faulty."))
        assertNull("the row has its name already", PermissionWords.says(faulty, permission(faulty)))
        val both = permission(place("home-pc"), faulty)
        assertEquals("studio:", PermissionWords.says(faulty, both)?.let(Finished::text))
        assertEquals("it still counts there", "home-pc, studio", PermissionWords.where(both)?.let(Finished::text))
    }

    @Test
    fun `a refusal from a device with a wrong clock says from when it can be lifted`() {
        val row = OtherRow(RowKey("r"), HolderKey.AnyFonso, TheirWords("Email to press@harbour.example"), null)
        // 23 December 2026, 14:06.
        val now = 1_798_034_760_000
        fun says(vararg moments: Long?) = PermissionWords.asking(Asking.NothingLeft(moments.map { LeftOut(row, WhyLeftOut.NotBefore(it)) }), now, utc)?.let { Finished.text(it.words) }
        assertEquals("This can’t be lifted yet. The device that didn’t allow it has a wrong clock.", says(null))
        assertEquals("This can be lifted from 14:20. The device that didn’t allow it has a wrong clock.", says(now + 14 * MINUTE))
        assertEquals("This can be lifted from Thu 14:06. The device that didn’t allow it has a wrong clock.", says(now + DAY))
        assertNull("each has its own line", says(null, now + DAY))
    }

    @Test
    fun `a holder without permissions has none only when everything was read`() {
        val page = HolderPage(HolderRow(HolderKey.Programs, null, false, 0), emptyList(), 0, emptyList(), emptyList(), null, emptyList())
        assertEquals("No permissions.", Finished.text(PermissionWords.none(page)))
        val silent = page.copy(notes = listOf(Note.Silent(PermissionComputer(ComputerKey("studio"), "studio", null), null)))
        assertEquals("No permissions are listed here.", Finished.text(PermissionWords.none(silent)))
    }

    /** The name of a computer that isn't paired is only somebody's word. Where the person decides because of it, its id stands there, too. */
    @Test
    fun `a computer that isn't paired has its id where something is asked, and none in a row`() {
        val computers = listOf(
            WhichComputer(null, "studio", "a1b2c3d4"), WhichComputer(null, null, "a1b2c3d4"), WhichComputer(PermissionComputer(ComputerKey("k"), "studio", null), "attic", "a1b2c3d4"),
        )
        fun from(isAsked: Boolean) = computers.map {
            val rule = MailRule("mila@harbour.example", emptyList(), MailTo.Anyone, "work", it, false)
            Finished.text(PermissionWords.mail(Mail.Rule(rule), isAsked).last())
        }
        fun also(why: NotHere, isAsked: Boolean) = computers.map { Finished.text(PermissionWords.elsewhere(Elsewhere(it, AllowedState.Active, why), Effect.Allowed, isAsked)) }

        assertEquals(listOf("Sent from studio · a1b2c3d4", "Sent from another computer · a1b2c3d4", "Sent from studio"), from(isAsked = true))
        assertEquals(listOf("Sent from studio", "Sent from another computer", "Sent from studio"), from(isAsked = false))
        val notThere = listOf("studio · a1b2c3d4: Not there yet", "Another computer · a1b2c3d4: Not there yet", "studio: Not there yet")
        assertEquals(notThere, also(NotHere.NotThereYet, isAsked = true))
        assertEquals(notThere.map { it.replace(" · a1b2c3d4", "") }, also(NotHere.NotThereYet, isAsked = false))
        for (why in listOf(NotHere.NotPaired, NotHere.NotRead, NotHere.NotKnown)) {
            val asked = also(why, isAsked = true)
            assertEquals("$why", listOf(true, true, false), asked.map { " · a1b2c3d4" in it })
            assertEquals("$why", asked.map { it.replace(" · a1b2c3d4", "") }, also(why, isAsked = false))
        }
    }

    private fun member(name: String?) = Author(if (name == "You") Member.You else Member.Member(null), name)
    private fun names(vararg names: String?, others: Long = 0) = Names(names.map(::member), others)
    private fun line(happened: Happened) = Finished.text(RoomWords.row(Shown.Happened(happened))!!)

    @Test
    fun `the quiet lines of a room`() {
        assertEquals("Alma and Wren joined", line(Happened.Came(names("Alma", "Wren"))))
        assertEquals("Alma, Wren and 3 others joined", line(Happened.Came(names("Alma", "Wren", "Bo", others = 2))))
        assertEquals("Alma invited Juniper and Bo", line(Happened.Invited(member("Alma"), names("Juniper", "Bo"))))
        assertEquals("Alma invited you", line(Happened.Invited(member("Alma"), names("You"))))
        assertEquals("You removed Scout", line(Happened.Removed(names("Scout"))))
        assertEquals("Someone left", line(Happened.Left(names(null))))
        assertEquals("The room was adjourned", line(Happened.Ended(Author(Member.Room, null))))
    }

    @Test
    fun `a command that a page has refused`() {
        assertEquals("The Fonso has it already.", Finished.text(TapWords.end(End.Refused(Refused.HasArrived), studio, null)!!))
        assertEquals(
            "Juniper is on a computer now that this phone isn’t paired with, so nothing was sent.",
            Finished.text(TapWords.end(End.Refused(Refused.MovedAway), studio, "Juniper")!!),
        )
        assertNull("what somebody wanted to read isn't said again", TapWords.end(End.Done, studio, null))
    }
}
