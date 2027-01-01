package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.deletion.Apple
import io.cortexkit.alfonso.bridge.deletion.For
import io.cortexkit.alfonso.bridge.deletion.HoldId
import io.cortexkit.alfonso.bridge.deletion.Line
import io.cortexkit.alfonso.bridge.deletion.Page
import io.cortexkit.alfonso.bridge.deletion.Step
import io.cortexkit.alfonso.bridge.devices.Cancelled
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.devices.DeletionStands
import io.cortexkit.alfonso.bridge.devices.Hold
import io.cortexkit.alfonso.bridge.devices.Kind
import io.cortexkit.alfonso.bridge.devices.Line as LineOfDevices
import io.cortexkit.alfonso.bridge.devices.SignIn
import io.cortexkit.alfonso.bridge.devices.Start
import io.cortexkit.alfonso.bridge.join.AccountWays
import io.cortexkit.alfonso.bridge.join.AgainPage
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.ProxyTrouble
import io.cortexkit.alfonso.bridge.join.Trouble
import io.cortexkit.alfonso.bridge.join.Way
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line as ProgramLine
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Says
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import java.time.Instant

class PhoneWordsTest {
    private val now = Instant.parse("2026-12-23T14:06:00Z").toEpochMilli()
    private val studio = PairedRow(ComputerKey("k"), ComputerName("studio", null), Reach.Answering, 2, Proof.Accepted, alerts = true)
    private val away = studio.copy(reach = Reach.Silent(now - 2 * 3_600_000, SilentReason.NoAnswer), fonsos = 5)

    @Test
    fun `a computer in the list`() {
        fun text(row: PairedRow, isAlerting: Boolean) = row.copy(alerts = isAlerting).let { row ->
            listOfNotNull(Finished.text(PhoneWords.computer(row, now)), PhoneWords.below(row)?.let(Finished::text)).joinToString(" | ")
        }
        assertEquals("Connected · 2 Fonsos", text(studio, true))
        assertEquals("Connected · 2 Fonsos · Alerts off", text(studio, false))
        assertEquals("Not answering · last seen 2h ago | 5 Fonsos · Alerts off", text(away, false))
        assertEquals("Update CortexKit on studio | 1 Fonso", text(studio.copy(reach = Reach.TooOld(Older.TheOther, null), fonsos = 1), true))
    }

    @Test
    fun `computer reach explains only as much as the page needs`() {
        val name = studio.name
        val maybe = Reach.Silent(null, SilentReason.MayBeUnpaired)
        val noRoute = Reach.Silent(null, SilentReason.AccountUnreachable)
        assertEquals("Not answering", Finished.text(HomeWords.reach(maybe, name, now)))
        assertEquals("Not answering", Finished.text(HomeWords.reach(noRoute, name, now)))
        assertEquals("Isn’t in your account anymore", Finished.text(HomeWords.reach(Reach.NotPaired(null), name, now)))
        assertEquals("This phone may have been unpaired there.", HomeWords.whySilent(maybe, name)?.let(Finished::text))
        assertEquals("Couldn’t ask for the way to studio. Your account can’t be reached right now.", HomeWords.whySilent(noRoute, name)?.let(Finished::text))
        assertNull(HomeWords.whySilent(Reach.Silent(null, SilentReason.Failed), name))
    }

    @Test
    fun `sign in explains certificate failures with the account words`() {
        val cases = listOf(
            ProxyTrouble.Untrusted to "Something in this network looks into your connections, and this phone doesn’t trust it. Use another network.",
            ProxyTrouble.Expired to "The certificate has expired or isn’t valid yet. Check this phone’s date and time.",
            ProxyTrouble.WrongHost to "This network answered in the account’s place. A Wi-Fi may ask you to sign in with the browser first.",
        )
        for ((why, expected) in cases) {
            assertEquals(expected, Finished.text(JoinWords.trouble(Trouble.Proxy(why))))
            assertEquals(expected, Finished.text(AppWords.proxy(why)))
        }
    }

    @Test
    fun `the Fonsos are named only when all of them are known and they are few`() {
        assertEquals("2 Fonsos: Moss and Tally", Finished.text(PhoneWords.fonsos(studio, listOf("Moss", "Tally"))))
        assertEquals("2 Fonsos", Finished.text(PhoneWords.fonsos(studio, listOf("Moss"))))
        assertEquals("2 Fonsos", Finished.text(PhoneWords.fonsos(studio, listOf("Moss", null))))
        assertEquals("5 Fonsos", Finished.text(PhoneWords.fonsos(away, listOf("A", "B", "C", "D", "E"))))
        assertEquals("0 Fonsos", Finished.text(PhoneWords.fonsos(studio.copy(fonsos = 0), emptyList())))
    }

    @Test
    fun `the version`() {
        assertEquals("Alfonso 1.0 (12)", PhoneWords.version("1.0 (12)")?.let(Finished::text))
    }

    @Test
    fun `a computer that has to look at this phone once more, and its programs`() {
        val studio = ComputerName("studio", null)
        assertEquals("studio hasn’t confirmed this app yet", Finished.text(PhoneWords.confirm(studio).title))
        assertEquals("When this is off, the bell never lists studio, even while it isn’t answering.", Finished.text(PhoneWords.withoutAlerts(studio)))
        assertEquals("On studio", Finished.text(PhoneWords.on(studio)))
        assertEquals("Claude Code", Finished.text(ProgramWords(studio).name(Program.ClaudeCode)))
        assertEquals("Another program", Finished.text(ProgramWords(studio).name(Program.Other("x"))))
        val missing = ProgramLine(ComputerKey("k"), Program.Other("x"), Says.Missing, InstallKind.Install, OpenWith.Install, null, null)
        assertEquals("Needs another program, which isn’t on studio.", Finished.text(ProgramWords(studio).line(missing)))
    }

    private val sunday = Instant.parse("2026-12-27T14:02:00Z").toEpochMilli()
    private val deletion = Deletion(CardId(Kind.Deletion, "d"), now, SignIn.GitHub, Start(sunday, null, false), DeletionStands.Waits, null)
    private fun text(timed: Timed?) = timed?.let(Finished::text)

    @Test
    fun `when a deletion starts`() {
        fun starts(deletion: Deletion, at: Long = now) = text(DeviceWords.starts(deletion, at, utc))
        assertEquals("Deletion starts on Sunday at 14:02. Any device can cancel it.", starts(deletion))
        assertEquals("Deletion starts at 14:02. Any device can cancel it.", starts(deletion, sunday - 3_600_000))
        for (hold in Hold.entries) {
            assertEquals("Deletion starts on Sunday at 14:02 at the earliest. Any device can cancel it.", starts(deletion.copy(starts = Start(sunday, hold, false))))
        }
        assertEquals("The deletion can start at any moment. Until then, any device can cancel it.", starts(deletion.copy(starts = Start(sunday, null, true)), sunday + 1))
        assertNull(starts(deletion.copy(starts = null)))
        assertEquals("Today at 14:06", text(DeviceWords.asked(deletion, now, utc)))
        assertEquals("GitHub", Finished.text(DeviceWords.way(SignIn.GitHub)))
    }

    @Test
    fun `cancelling a deletion never sounds as if it had worked when it hasn't`() {
        val stands = listOf(DeletionStands.Waits, DeletionStands.BeingCancelled, DeletionStands.Unsure) + Cancelled.entries.map(DeletionStands::Cancelled)
        assertEquals(
            listOf(
                null, null, "The account service didn’t answer. The deletion may be cancelled already.", "Deletion cancelled.", "It was cancelled already.",
                "It was cancelled on another device or from the email.", "Your account cancelled it, because you’re the only admin of an organization.",
            ),
            stands.map { DeviceWords.stands(deletion.copy(stands = it))?.let(Finished::text) },
        )
        fun line(line: LineOfDevices?) = DeviceWords.line(deletion.copy(line = line))?.let(Finished::text)
        assertNull(line(null))
        for (line in listOf(LineOfDevices.NotArrived, LineOfDevices.Unreachable)) {
            assertEquals("Couldn’t reach the account service. The deletion isn’t cancelled. Try again.", line(line))
        }
        assertEquals("The account service refused this. The deletion isn’t cancelled. Try again, or cancel it on another device.", line(LineOfDevices.Refused))
    }

    @Test
    fun `what asking for a deletion came to`() {
        fun said(line: Line, step: Step = Step.Overview) = text(PhoneWords.deleting(Page(step, line), now, utc))
        assertEquals("You’ve asked too often today. Try again on Sunday at 14:02.", said(Line.TooManyRequests(sunday)))
        assertEquals("This address already has a CortexKit account. Sign in with GitHub, as you did before.", said(Line.AddressHasAccount(AccountWays(listOf(Way.GitHub)))))
        assertEquals("Couldn’t reach the account service. Nothing was deleted. Try again.", said(Line.NotArrived))
        assertEquals("The deletion was cancelled meanwhile.", said(Line.CancelledMeanwhile, Step.Finished))
        // By then the deletion waits, so "Nothing was deleted" would lead somebody astray.
        val apple = listOf(Step.Asked(Apple.Offered), Step.Hold(HoldId(1), Way.Apple, 0, For.Apple), Step.SignIn(AgainPage.SignIn(null, null, null), For.Apple))
        for (step in apple) assertEquals("That didn’t work. The deletion itself isn’t affected.", said(Line.Refused, step))
        assertNull(text(PhoneWords.deleting(Page(Step.Overview, null), now, utc)))
    }
}
