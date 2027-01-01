package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.catalog.Button
import io.cortexkit.alfonso.bridge.call.CameraPage
import io.cortexkit.alfonso.bridge.install.Changed
import io.cortexkit.alfonso.bridge.install.ChoiceKind
import io.cortexkit.alfonso.bridge.install.FlowUpdateWhy
import io.cortexkit.alfonso.bridge.install.More
import io.cortexkit.alfonso.bridge.install.NoYes
import io.cortexkit.alfonso.bridge.install.NotChecked
import io.cortexkit.alfonso.bridge.install.PackageKind
import io.cortexkit.alfonso.bridge.install.Permissions
import io.cortexkit.alfonso.bridge.install.Risk
import io.cortexkit.alfonso.bridge.install.Status
import io.cortexkit.alfonso.bridge.install.Tools
import io.cortexkit.alfonso.bridge.install.UsedBy
import io.cortexkit.alfonso.bridge.install.What
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class FourthWordsRulesTest {
    private val now = 1_795_000_000_000L

    /** The words that stand on a line of their own on a phone 360 wide, so they must fit without wrapping. */
    @Test
    fun `short words are short`() {
        val most = mapOf(
            "conn_effect_ask" to 10, "conn_effect_allow" to 6, "conn_effect_block" to 6,
            "conn_rule_allowed" to 8, "conn_rule_not_allowed" to 12, "conn_deny_choice" to 11,
            "conn_state_off" to 13, "conn_status_unknown" to 15, "conn_unknown" to 8,
            "conn_tool_reads" to 6, "conn_tool_changes" to 8, "conn_tool_off" to 4,
            "conn_field_address" to 8, "conn_field_site" to 5, "conn_domain_anyone" to 22, "conn_domain_sub" to 30,
            "conn_verify" to 15, "conn_mail_rules" to 34, "conn_same_other" to 22, "conn_default" to 8,
            "conn_sandbox_folders_on" to 40, "conn_sandbox_folders_off" to 40, "conn_working_folder" to 15,
            "conn_sheet_title" to 11, "conn_add_rule_base" to 12, "conn_label_who" to 5, "conn_label_what" to 6,
            "conn_label_to" to 4, "conn_rule_heading" to 6,
            "voice_cancel" to 7, "voice_discard" to 8, "voice_try_again" to 9, "voice_use_it" to 7,
            "voice_working" to 21, "voice_stopped" to 23, "voice_mic_settings" to 9, "voice_ok" to 4,
            "call_mute" to 5, "call_unmute" to 7, "call_speaker" to 8, "call_camera" to 7, "call_end" to 8,
            "call_try_again" to 9, "call_close" to 6, "call_resume" to 12, "call_hang_up_label" to 8,
            "call_voice_call_label" to 11, "call_ended" to 10, "call_looking_up" to 14, "call_on_hold" to 8,
        )
        for ((key, letters) in most) {
            val sentence = Finished.all.getValue(key to null)
            assertTrue("$key: “$sentence” has ${sentence.length} letters, and there's room for $letters", sentence.length <= letters)
        }

        val running = CallPage(
            CallNumber(1, 2), FonsoId("fonso-1"), "Juniper", ComputerKey("k"), card = null, trouble = null,
            io.cortexkit.alfonso.bridge.call.State.Running(now - 84_000L), Face(null, null), false, false,
            CameraPage.NotOffered, null, null, false, false, true,
        )
        val line = Finished.text(CallWords.durationLine(running, now).words)
        assertTrue("$line is longer than one line's mark", line.length <= 18)
    }

    @Test
    fun `every plural has the right form for 0, 1 and 2`() {
        fun checkPlural(resource: Int, expected0: String, expected1: String, expected2: String, vararg with: Filling) {
            assertEquals(expected0, Finished.text(count(resource, 0, *with)))
            assertEquals(expected1, Finished.text(count(resource, 1, *with)))
            assertEquals(expected2, Finished.text(count(resource, 2, *with)))
        }

        checkPlural(R.plurals.conn_waiting_tools, "0 new tools wait for your approval", "1 new tool waits for your approval", "2 new tools wait for your approval")
        assertEquals(null, ConnectionWords.waitingTools(0))
        checkPlural(R.plurals.conn_enabled_for, "0 Fonsos can use it", "1 Fonso can use it", "2 Fonsos can use it")
        checkPlural(R.plurals.conn_rules_unreadable, "0 rules can’t be shown here.", "1 rule can’t be shown here.", "2 rules can’t be shown here.")
        checkPlural(R.plurals.conn_rules_omitted, "0 rules aren’t shown.", "1 rule isn’t shown.", "2 rules aren’t shown.")
        checkPlural(R.plurals.conn_tools_unreadable, "0 tools can’t be shown here.", "1 tool can’t be shown here.", "2 tools can’t be shown here.")
        assertEquals(null, ConnectionWords.toolsUnreadable(0))
        assertEquals("Approve 0 tools", Finished.text(ConnectionWords.changeKind(io.cortexkit.alfonso.bridge.connections.ChangeKind.ApproveTools(0))))
        assertEquals("Approve 1 tool", Finished.text(ConnectionWords.changeKind(io.cortexkit.alfonso.bridge.connections.ChangeKind.ApproveTools(1))))
        assertEquals("Approve 2 tools", Finished.text(ConnectionWords.changeKind(io.cortexkit.alfonso.bridge.connections.ChangeKind.ApproveTools(2))))

        for ((reached0, _, _) in listOf(
            Triple(io.cortexkit.alfonso.bridge.connections.Reached.Addresses(0), "address", "addresses"),
            Triple(io.cortexkit.alfonso.bridge.connections.Reached.Sites(0), "site", "sites"),
            Triple(io.cortexkit.alfonso.bridge.connections.Reached.Several(0), "target", "targets"),
        )) {
            assertTrue(Finished.text(ConnectionWords.reachedLines(reached0).first())!!.isNotBlank())
        }
        assertEquals("0 addresses", Finished.text(ConnectionWords.reachedLines(io.cortexkit.alfonso.bridge.connections.Reached.Addresses(0)).first()))
        assertEquals("1 address", Finished.text(ConnectionWords.reachedLines(io.cortexkit.alfonso.bridge.connections.Reached.Addresses(1)).first()))
        assertEquals("2 addresses", Finished.text(ConnectionWords.reachedLines(io.cortexkit.alfonso.bridge.connections.Reached.Addresses(2)).first()))
        assertEquals("0 sites", Finished.text(ConnectionWords.reachedLines(io.cortexkit.alfonso.bridge.connections.Reached.Sites(0)).first()))
        assertEquals("1 site", Finished.text(ConnectionWords.reachedLines(io.cortexkit.alfonso.bridge.connections.Reached.Sites(1)).first()))
        assertEquals("2 sites", Finished.text(ConnectionWords.reachedLines(io.cortexkit.alfonso.bridge.connections.Reached.Sites(2)).first()))
        assertEquals("0 targets", Finished.text(ConnectionWords.reachedLines(io.cortexkit.alfonso.bridge.connections.Reached.Several(0)).first()))
        assertEquals("1 target", Finished.text(ConnectionWords.reachedLines(io.cortexkit.alfonso.bridge.connections.Reached.Several(1)).first()))
        assertEquals("2 targets", Finished.text(ConnectionWords.reachedLines(io.cortexkit.alfonso.bridge.connections.Reached.Several(2)).first()))

        assertEquals("0 voice messages that aren’t text yet", Finished.text(count(R.plurals.leave_recordings, 0)))
        assertEquals("1 voice message that isn’t text yet", Finished.text(AppWords.lostRecordings(1)!!))
        assertEquals("2 voice messages that aren’t text yet", Finished.text(AppWords.lostRecordings(2)!!))
    }

    @Test
    fun `open codes never reach the screen as words of our own`() {
        val secret = "grant_secret_token"
        val texts = listOf(
            Finished.text(ConnectionWords.refused(io.cortexkit.alfonso.bridge.connections.Refused.Other(secret))),
            Finished.text(ConnectionWords.notOffered(io.cortexkit.alfonso.bridge.connections.NotOffered.Other)),
        )
        texts.forEach { text ->
            assertFalse("saw the open code: $text", text.contains(secret))
        }
    }
}
