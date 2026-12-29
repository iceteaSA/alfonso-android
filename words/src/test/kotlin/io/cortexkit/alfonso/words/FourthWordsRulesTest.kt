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
            "cat_filter_all" to 5, "cat_filter_plugins" to 9, "cat_filter_skills" to 8, "cat_filter_flows" to 12,
            "cat_filter_personas" to 10, "cat_filter_memory_packs" to 14, "cat_filter_abilities" to 11,
            "cat_kind_plugin" to 9, "cat_kind_skill" to 7, "cat_kind_flow" to 10, "cat_kind_persona" to 9,
            "cat_kind_memory_pack" to 12, "cat_kind_ability" to 10, "cat_kind_package" to 8,
            "cat_update_available" to 16, "cat_state_ready" to 13, "cat_state_needs_approval" to 15,
            "cat_state_not_ready" to 14, "cat_not_installed" to 13, "cat_state_offline" to 8, "cat_state_unknown" to 15,
            "cat_selected" to 9, "cat_not_selected" to 13, "cat_removal_pending" to 16,
            "cat_review_install" to 22, "cat_turn_on_for" to 22,
            "pkg_status_will_install" to 13, "pkg_status_present" to 14, "pkg_status_will_update" to 12,
            "pkg_status_removed" to 16, "pkg_mark_new" to 4, "pkg_mark_removed" to 8, "pkg_mark_kept" to 5,
            "pkg_change_added" to 6, "pkg_change_removed" to 8, "pkg_change_changed" to 8,
            "pkg_yes_base_install" to 8, "pkg_yes_base_update" to 7,
            "pkg_sheet_installation" to 12, "pkg_try_again" to 9, "pkg_check_again" to 11, "pkg_check_status" to 12,
            "pkg_close" to 6, "pkg_cancel" to 7, "pkg_done" to 5,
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

        for (means in Means.values()) {
            val yes = Finished.text(InstallWords.yes(What.Add, "studio", false, means))
            assertTrue("$yes has ${yes.length} letters", yes.length <= 33)
            val update = Finished.text(InstallWords.yes(What.Update(null), "studio", false, means))
            assertTrue("$update has ${update.length} letters", update.length <= 32)
        }
        assertTrue(Finished.text(CatalogWords.button(Button.Update(catComputer("studio"), "4.8.0", "5.0.0"))!!).length <= 24)
        val running = CallPage(
            CallNumber(1, 2), FonsoId("fonso-1"), "Juniper", ComputerKey("k"), card = null, trouble = null,
            io.cortexkit.alfonso.bridge.call.State.Running(now - 84_000L), Face(null, null), false, false,
            CameraPage.NotOffered, null, null, false, false, true,
        )
        val line = Finished.text(CallWords.durationLine(running, now).words)
        assertTrue("$line is longer than one line's mark", line.length <= 18)
    }

    private fun computer(name: String?) = ComputerName(name.orEmpty(), null)

    private fun catComputer(name: String) = io.cortexkit.alfonso.bridge.catalog.ComputerName(ComputerKey("ck"), name, null)

    @Test
    fun `every plural has the right form for 0, 1 and 2`() {
        fun checkPlural(resource: Int, expected0: String, expected1: String, expected2: String, vararg with: Filling) {
            assertEquals(expected0, Finished.text(count(resource, 0, *with)))
            assertEquals(expected1, Finished.text(count(resource, 1, *with)))
            assertEquals(expected2, Finished.text(count(resource, 2, *with)))
        }

        checkPlural(R.plurals.cat_used_by_fonsos, "Used by 0 Fonsos", "Used by 1 Fonso", "Used by 2 Fonsos")
        checkPlural(R.plurals.cat_used_by_projects, "Used by 0 projects", "Used by 1 project", "Used by 2 projects")
        assertEquals("studio couldn’t check everything: 0 packages are missing.", Finished.text(InstallWords.noYes(NoYes.Incomplete(0), null, "studio")!!))
        assertEquals("studio couldn’t check everything: 1 package is missing.", Finished.text(InstallWords.noYes(NoYes.Incomplete(1), null, "studio")!!))
        assertEquals("studio couldn’t check everything: 2 packages are missing.", Finished.text(InstallWords.noYes(NoYes.Incomplete(2), null, "studio")!!))
        checkPlural(R.plurals.pkg_permissions_count, "0 permissions", "1 permission", "2 permissions")
        checkPlural(R.plurals.pkg_tools_reads, "0 reads", "1 read", "2 reads")
        checkPlural(R.plurals.pkg_tools_writes, "0 changes", "1 change", "2 changes")
        assertEquals("0 reads · 0 changes", Finished.text(InstallWords.pluginTools(Tools.Reviewed(0, 0))))
        assertEquals("1 read · 1 change", Finished.text(InstallWords.pluginTools(Tools.Reviewed(1, 1))))
        assertEquals("2 reads · 2 changes", Finished.text(InstallWords.pluginTools(Tools.Reviewed(2, 2))))
        assertEquals("0 Fonsos use it", Finished.text(InstallWords.usedByTotal(UsedBy(emptyList(), 0, false))))
        assertEquals("1 Fonso uses it", Finished.text(InstallWords.usedByTotal(UsedBy(emptyList(), 1, false))))
        assertEquals("2 Fonsos use it", Finished.text(InstallWords.usedByTotal(UsedBy(emptyList(), 2, false))))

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
            Finished.text(CatalogWords.memoryRole(secret)!!),
            Finished.text(CatalogWords.trouble(io.cortexkit.alfonso.bridge.catalog.Trouble.Other(secret))),
            Finished.text(CatalogWords.trouble(io.cortexkit.alfonso.bridge.catalog.CheckTrouble.Other)),
            Finished.text(InstallWords.kind(PackageKind.Other(secret))),
            Finished.text(InstallWords.title(What.Add, PackageKind.Other(secret))),
            Finished.text(InstallWords.status(Status.Other(secret))),
            Finished.text(InstallWords.changed(Changed.Other(secret))),
            Finished.text(InstallWords.risk(Risk.Other(secret))),
            Finished.text(InstallWords.refusal(io.cortexkit.alfonso.bridge.install.Refusal.Other(secret))),
            Finished.text(InstallWords.refusal(io.cortexkit.alfonso.bridge.install.Refusal.NobodyToAsk(secret))),
            Finished.text(InstallWords.refusal(io.cortexkit.alfonso.bridge.install.Refusal.NeedsNewerApp(secret))),
            Finished.text(InstallWords.noYes(NoYes.FlowUpdate(secret, FlowUpdateWhy.ErasesValues))!!),
            Finished.text(InstallWords.alsoChanged(listOf(secret))[0]),
            Finished.text(InstallWords.detach(secret)),
            Finished.text(ConnectionWords.refused(io.cortexkit.alfonso.bridge.connections.Refused.Other(secret))),
            Finished.text(ConnectionWords.notOffered(io.cortexkit.alfonso.bridge.connections.NotOffered.Other)),
            Finished.text(InstallWords.notCheckedLine(NotChecked("@example/pkg", "1.0", null, secret), computer("studio"))),
        )
        texts.forEach { text ->
            assertFalse("saw the open code: $text", text.contains(secret))
        }

        // What is somebody else's name or item is marked between quotation marks instead.
        val markedItem = Finished.text(InstallWords.moreLine(More.RoomMentions(secret)))
        assertTrue(markedItem, markedItem.contains("“$secret”"))
        val markedPkg = Finished.text(InstallWords.notCheckedLine(NotChecked(secret, "1.0", null, "other"), computer("studio")))
        assertTrue(markedPkg, markedPkg.contains("“$secret”"))
    }
}
