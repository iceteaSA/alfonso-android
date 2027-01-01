package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.connections.Access
import io.cortexkit.alfonso.bridge.connections.ActionChoice
import io.cortexkit.alfonso.bridge.connections.Approve
import io.cortexkit.alfonso.bridge.connections.ByRule
import io.cortexkit.alfonso.bridge.connections.ChangeKind
import io.cortexkit.alfonso.bridge.connections.ChangeShown
import io.cortexkit.alfonso.bridge.connections.ChangeState
import io.cortexkit.alfonso.bridge.connections.ComputerName
import io.cortexkit.alfonso.bridge.connections.DraftPage
import io.cortexkit.alfonso.bridge.connections.Effect
import io.cortexkit.alfonso.bridge.connections.Ending
import io.cortexkit.alfonso.bridge.connections.HistoryItem
import io.cortexkit.alfonso.bridge.connections.HistoryPage
import io.cortexkit.alfonso.bridge.connections.LacksAccess
import io.cortexkit.alfonso.bridge.connections.ListPage
import io.cortexkit.alfonso.bridge.connections.Listing
import io.cortexkit.alfonso.bridge.connections.Missing
import io.cortexkit.alfonso.bridge.connections.MoreState
import io.cortexkit.alfonso.bridge.connections.NeedsAccess
import io.cortexkit.alfonso.bridge.connections.NotOffered
import io.cortexkit.alfonso.bridge.connections.NotStarted
import io.cortexkit.alfonso.bridge.connections.Note
import io.cortexkit.alfonso.bridge.connections.OnlyHere
import io.cortexkit.alfonso.bridge.connections.PartOfPolicies
import io.cortexkit.alfonso.bridge.connections.PartOfSandbox
import io.cortexkit.alfonso.bridge.connections.PartOfTools
import io.cortexkit.alfonso.bridge.connections.Policies
import io.cortexkit.alfonso.bridge.connections.Reach
import io.cortexkit.alfonso.bridge.connections.Reached
import io.cortexkit.alfonso.bridge.connections.Refused
import io.cortexkit.alfonso.bridge.connections.RefusedBecause
import io.cortexkit.alfonso.bridge.connections.Removal
import io.cortexkit.alfonso.bridge.connections.RuleAction
import io.cortexkit.alfonso.bridge.connections.RuleEffect
import io.cortexkit.alfonso.bridge.connections.RuleRow
import io.cortexkit.alfonso.bridge.connections.RuleSentence
import io.cortexkit.alfonso.bridge.connections.RuleSharing
import io.cortexkit.alfonso.bridge.connections.Sandbox
import io.cortexkit.alfonso.bridge.connections.ServerState
import io.cortexkit.alfonso.bridge.connections.SettingChoice
import io.cortexkit.alfonso.bridge.connections.SettingFrom
import io.cortexkit.alfonso.bridge.connections.SettingName
import io.cortexkit.alfonso.bridge.connections.SettingNow
import io.cortexkit.alfonso.bridge.connections.SettingRow
import io.cortexkit.alfonso.bridge.connections.StoppedBy
import io.cortexkit.alfonso.bridge.connections.Stamp
import io.cortexkit.alfonso.bridge.connections.Standing
import io.cortexkit.alfonso.bridge.connections.StartError
import io.cortexkit.alfonso.bridge.connections.State
import io.cortexkit.alfonso.bridge.connections.TargetKind
import io.cortexkit.alfonso.bridge.connections.TheirWords
import io.cortexkit.alfonso.bridge.connections.Title
import io.cortexkit.alfonso.bridge.connections.ToolCounts
import io.cortexkit.alfonso.bridge.connections.ToolKey
import io.cortexkit.alfonso.bridge.connections.ToolLabel
import io.cortexkit.alfonso.bridge.connections.ToolRow
import io.cortexkit.alfonso.bridge.connections.ToolStanding
import io.cortexkit.alfonso.bridge.connections.ToolSwitch
import io.cortexkit.alfonso.bridge.connections.Tools
import io.cortexkit.alfonso.bridge.connections.UseId
import io.cortexkit.alfonso.bridge.connections.UsePage
import io.cortexkit.alfonso.bridge.connections.UseRow
import io.cortexkit.alfonso.bridge.connections.UseTarget
import io.cortexkit.alfonso.bridge.connections.UsesState
import io.cortexkit.alfonso.bridge.connections.Verdict
import io.cortexkit.alfonso.bridge.connections.WaitsBecause
import io.cortexkit.alfonso.bridge.connections.Who
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ConnectionWordsTest {
    @Test
    fun `a consent refusal uses the computer's words before the fallback`() {
        val expired = UseRow(UseId(7), TheirWords("Send mail"), Reached.Nothing, Who.AnyFonso, 0, Verdict.Refused, RefusedBecause.ConsentExpired, null)
        assertEquals("The approval expired", ConnectionWords.useReason(expired)?.let(Finished::text))
        assertEquals("The approval was withdrawn", ConnectionWords.useReason(expired.copy(because = RefusedBecause.ConsentWithdrawn))?.let(Finished::text))
        assertEquals("[The approval expired before it could be used]", ConnectionWords.useReason(expired.copy(reason = TheirWords("The approval expired before it could be used")))?.let(Finished::text))
    }
    private val studio = ComputerName(ComputerKey("ck-studio"), "studio", null)

    private val sharings = mapOf(
        RuleSharing.Outdated to "This changed meanwhile, so nothing was done. Look at it again.",
        RuleSharing.CantConfirm to "This permission couldn’t be checked. Nothing was added.",
        RuleSharing.Adding to "Saving…",
        RuleSharing.AddNotKnown to "It isn’t known whether this rule was added.",
        RuleSharing.Publishing to "Allowed on this computer. Sending the permission to your other computers…",
        RuleSharing.Published to "Allowed on this computer. It will pass the permission on to your other computers.",
        RuleSharing.NotPublished("fleet_secret_code") to "Allowed on this computer. The permission couldn’t be sent to your other computers.",
        RuleSharing.PublishNotSent to "Allowed on this computer. The permission couldn’t be sent to your other computers.",
        RuleSharing.PublishNotKnown to "Allowed on this computer. It isn’t known whether the permission reached your other computers.",
    )

    @Test
    fun `each step of a rule for all computers has its sentence, and none shows a code`() {
        for ((sharing, words) in sharings) assertEquals(words, Finished.text(ConnectionWords.sharing(sharing)))
    }

    @Test
    fun `a rule for this computer says from when on it could count everywhere, rounded up to the minute`() {
        val now = 1_798_034_760_000L // 23 December 2026, 14:06
        val minute = 60_000L
        fun says(fromMs: Long?) = Finished.text(ConnectionWords.onlyHere(OnlyHere(fromMs, wasShared = false), now, utc))
        assertEquals("Counts on this computer only.", says(null))
        assertEquals("Counts on this computer only. From 14:20 you can allow it on all your computers.", says(now + 14 * minute))
        assertEquals("Counts on this computer only. From 14:20 you can allow it on all your computers.", says(now + 13 * minute + 1))
        assertEquals("Counts on this computer only. From Thu 00:00 you can allow it on all your computers.", says(now + 593 * minute + 59_999))
        assertEquals("Counts on this computer only. From 12 Jan, 14:06 you can allow it on all your computers.", says(now + 20 * 24 * 60 * minute))
        // It's written anew exactly when it would say something else, for example when that day has come.
        for (from in listOf(null, now, now + 1, now + 3 * DAY, now + 30 * DAY)) FourthSupport().showTimed("$from", now) { ConnectionWords.onlyHere(OnlyHere(from, wasShared = false), it, utc) }
        says(Long.MAX_VALUE)
        says(Long.MIN_VALUE)
    }

    @Test
    fun `a button for a tap promises no check of the person`() {
        // Whether one comes is told by the sign beside these words.
        assertEquals("Allow", Finished.text(ConnectionWords.signButton()))
        assertEquals("Allow", Finished.text(ConnectionWords.signing(takesATap = true)))
        assertEquals("Waiting for you to verify it’s you…", Finished.text(ConnectionWords.signing(takesATap = false)))
    }

    @Test
    fun `the words of connections cover every code and keep foreign words out`() {
        val out = FourthSupport()

        assertEquals(listOf("Gmail", "anna@harbour.example"), ConnectionWords.titleParts(Title(TheirWords("Gmail"), null, TheirWords("anna@harbour.example"), null)))
        out.showLine("Title full", ConnectionWords.titleLine(Title(TheirWords("Gmail"), TheirWords("Inbox"), TheirWords("mila@harbour.example"), null)))
        out.showLine("Title empty", ConnectionWords.titleLine(Title(null, null, null, null)))
        assertEquals("A connection", Finished.text(ConnectionWords.titleLine(Title(null, null, null, null))))

        listOf(State.Active, State.SwitchedOff, State.NeedsSignIn, State.NotWorking, State.BeingSetUp, State.Unknown).forEach { st ->
            out.show("State $st with computer", ConnectionWords.state(st, studio))
            out.show("State $st without computer", ConnectionWords.state(st, null))
        }
        assertNull(ConnectionWords.state(State.Active, studio))

        out.show("Waiting tools 0", ConnectionWords.waitingTools(0))
        out.show("Waiting tools 1", ConnectionWords.waitingTools(1))
        out.show("Waiting tools 2", ConnectionWords.waitingTools(2))
        assertEquals("2 new tools wait for your approval", Finished.text(ConnectionWords.waitingTools(2)!!))
        out.show("Needs access line", ConnectionWords.needsAccessLine(true))
        assertNull(ConnectionWords.needsAccessLine(false))

        val startErrors = listOf<StartError>(
            StartError.Credential(TheirWords("API_TOKEN")), StartError.Credential(null), StartError.StartFailed,
            StartError.SwitchedOff, StartError.NotConfigured, StartError.Changed, StartError.Other,
        )
        startErrors.forEach { err ->
            out.show("StartError $err", ConnectionWords.startError(err))
            out.showLine("StartError variable", ConnectionWords.startErrorVariable(err))
        }

        out.show("List note offline", ConnectionWords.note(Note.NotAnswering(studio)))
        out.show("List note cant read", ConnectionWords.note(Note.CantRead(studio)))
        assertEquals("studio isn’t answering. Its connections aren’t shown.", Finished.text(ConnectionWords.note(Note.NotAnswering(studio))))
        out.show("List none", ConnectionWords.empty(ListPage(emptyList(), emptyList(), nothing = true, reading = false)))
        assertNull(ConnectionWords.empty(ListPage(emptyList(), emptyList(), nothing = false, reading = true)))
        out.show("List reading", ConnectionWords.reading(ListPage(emptyList(), emptyList(), nothing = false, reading = true)))
        ConnectionWords.noComputersLabel().let { out.show("No computers", it) }
        out.show("Try again", ConnectionWords.tryAgain())

        listOf(Standing.Reading, Standing.Here, Standing.NotAnswering, Standing.CantRead, Standing.Gone, Standing.Unpaired).forEach { st ->
            out.show("Standing $st", ConnectionWords.standing(st, studio))
        }
        assertNull(ConnectionWords.standing(Standing.Here))
        out.show("On computer yes", ConnectionWords.onComputerLabel(studio, true))
        assertNull(ConnectionWords.onComputerLabel(studio, false))

        out.show("Needs access title null", ConnectionWords.needsAccessTitle(null))
        out.show("Waits for card", ConnectionWords.waitsForCardLabel())
        out.show("Open card label", ConnectionWords.openCardLabel())
        out.show("Needs access title some", ConnectionWords.needsAccessTitle(NeedsAccess(listOf(TheirWords("calendar.write")), now(), "el_1")))
        ConnectionWords.needsAccessItems(NeedsAccess(listOf(TheirWords("calendar.write")), null, null)).forEach { out.showLine("Needs access item", it) }
        out.show("Sign in on", ConnectionWords.signInOn(studio))
        assertEquals("Sign in on studio", Finished.text(ConnectionWords.signInOn(studio)))

        for (on in listOf<Boolean?>(null, true, false)) {
            out.show("Ask for access label $on", ConnectionWords.askForAccessLabel(on))
            out.show("Ask for access note $on", ConnectionWords.askForAccessNote(on))
        }
        for (service in listOf<String?>("Gmail", null)) {
            out.show("Lacks label $service", ConnectionWords.lacksAccessLabel(service))
            out.show("Lacks intro $service", ConnectionWords.lacksAccessIntro(service))
        }
        val lacks = LacksAccess(listOf(TheirWords("Read calendars"), TheirWords("Write calendars")), andMore = true)
        out.showEach("Lacks lines with service", ConnectionWords.lacksAccessLines(lacks, "Gmail", studio))
        out.showEach("Lacks lines no service", ConnectionWords.lacksAccessLines(lacks, null, null))
        out.showLines("Lacks items", ConnectionWords.lacksAccessItems(lacks))
        out.showLines("Lacks items no more", ConnectionWords.lacksAccessItems(LacksAccess(listOf(TheirWords("Read")), false)))
        assertEquals(emptyList<String>(), ConnectionWords.lacksAccessLines(null).map { Finished.text(it) })

        // One connection page from the core for Facts, plus targeted copies.
        val core = FourthPages(41).connections(25) { it.`one`?.facts != null }
        for (page in core) {
            val one = page.one
            val facts = one?.facts
            if (facts != null) {
                out.show("Facts state", ConnectionWords.factsState(facts, one.computer))
                out.showLine("Facts problem", ConnectionWords.problem(facts))
                for (n in listOf(0L, 1L, 2L)) out.show("enabledFor $n", ConnectionWords.enabledFor(n))
                out.show("Facts tool counts", ConnectionWords.toolCounts(facts.tools))
                out.show("Facts tool counts zero", ConnectionWords.toolCounts(ToolCounts(3, 0)))
                out.show("Facts tool counts null", ConnectionWords.toolCounts(null))
                facts.needsAccess?.let { na ->
                    out.show("Facts needsAccess title", ConnectionWords.needsAccessTitle(na))
                    ConnectionWords.needsAccessItems(na).forEach { out.showLine("Facts needsAccess item", it) }
                }
            }
        }
        val sampleFacts = core.first().one!!.facts!!
        out.showLine("Problem on not working", ConnectionWords.problem(sampleFacts.copy(state = State.NotWorking, problem = TheirWords("The proxy certificate is not trusted. Check its settings on the computer."))))
        assertNull(ConnectionWords.problem(sampleFacts.copy(state = State.Active, problem = TheirWords("Should not show"))))

        // Parts and policies.
        out.show("PartOfPolicies reading", ConnectionWords.policiesPart(PartOfPolicies.Reading))
        out.show("PartOfPolicies cant read", ConnectionWords.policiesPart(PartOfPolicies.CantRead))
        assertNull(ConnectionWords.policiesPart(PartOfPolicies.Is(Policies(emptyList(), emptyList(), true, 0, 0, false, true))))
        out.show("PartOfSandbox reading", ConnectionWords.sandboxPart(PartOfSandbox.Reading))
        out.show("PartOfSandbox cant read", ConnectionWords.sandboxPart(PartOfSandbox.CantRead))
        out.show("PartOfTools reading", ConnectionWords.toolsPart(PartOfTools.Reading))
        out.show("PartOfTools cant read", ConnectionWords.toolsPart(PartOfTools.CantRead))

        val basePolicies = Policies(emptyList(), emptyList(), true, 0, 0, false, true)
        for (u in listOf(0L, 1L, 2L)) {
            for (o in listOf(0L, 1L, 2L)) {
                ConnectionWords.policiesNotes(basePolicies.copy(unreadableRules = u, omittedRules = o, mailIsApart = true)).forEach { out.show("Policies note u=$u o=$o", it) }
            }
        }
        out.showEach("Policies with rules", ConnectionWords.policiesNotes(basePolicies.copy(noRules = false)))

        Effect.values().forEach { eff -> out.show("Effect $eff", ConnectionWords.effect(eff)) }
        assertEquals("Ask first", Finished.text(ConnectionWords.effect(Effect.AskFirst)))

        listOf(SettingName.Action(TheirWords("Create issue")), SettingName.Action(TheirWords(" ")), SettingName.OtherActions, SettingName.Unnamed)
            .forEach { name -> out.showLine("SettingName $name", ConnectionWords.settingName(name)) }
        listOf<SettingNow>(
            SettingNow.Is(Effect.AskFirst), SettingNow.Is(Effect.Allow), SettingNow.Is(Effect.Block), SettingNow.Default,
            SettingNow.Unavailable(Effect.Allow), SettingNow.Unavailable(null), SettingNow.Unknown,
        ).forEach { nowState -> out.show("SettingNow $nowState", ConnectionWords.settingNow(nowState)) }
        listOf<SettingFrom?>(null, SettingFrom.Default, SettingFrom.OtherActions, SettingFrom.Unknown)
            .forEach { from -> out.show("SettingFrom $from", ConnectionWords.settingFrom(from)) }

        val setting = SettingRow("act", Stamp(1), SettingName.Action(TheirWords("Write drafts")), SettingNow.Is(Effect.Allow), null, false, listOf(
            SettingChoice(Effect.AskFirst, isSet = false, asksThePerson = false),
            SettingChoice(Effect.Allow, isSet = true, asksThePerson = true),
        ), changing = false)
        out.show("Setting origin null", ConnectionWords.settingOrigin(setting))
        out.show("Setting origin mail", ConnectionWords.settingOrigin(setting.copy(hasMailRules = true)))
        setting.choices.forEach { choice ->
            out.show("Setting choice label", ConnectionWords.settingChoiceLabel(choice))
            out.show("Setting choice note", ConnectionWords.settingChoiceNote(choice))
        }

        // Who, effects and rules.
        val whos = listOf<Who>(
            Who.Fonso(FonsoId("f1"), "Juniper"), Who.Fonso(FonsoId("f2"), null), Who.AnyFonso,
            Who.Module, Who.OtherComputer(TheirWords("attic")), Who.OtherComputer(null), Who.Unknown,
        )
        whos.forEach { who -> out.showLine("Who $who", ConnectionWords.whoLine(who)) }
        out.show("RuleEffect Allow", ConnectionWords.ruleEffect(RuleEffect.Allow))
        out.show("RuleEffect Deny", ConnectionWords.ruleEffect(RuleEffect.Deny))
        out.show("RuleEffect null", ConnectionWords.ruleEffect(null))
        out.show("DraftEffect Allow", ConnectionWords.draftEffect(RuleEffect.Allow))
        out.show("DraftEffect Deny", ConnectionWords.draftEffect(RuleEffect.Deny))

        val actions = listOf<RuleAction>(
            RuleAction.One(TheirWords("Send mail")), RuleAction.One(TheirWords(" ")),
            RuleAction.Every(exceptMail = false), RuleAction.Every(exceptMail = true),
        )
        actions.forEach { action ->
            out.showLine("RuleAction", ConnectionWords.actionLine(action))
            out.showLine("ActionChoice", ConnectionWords.actionChoiceLine(ActionChoice("id-" + action.hashCode(), action)))
        }

        val reaches = listOf<Reach>(
            Reach.Everything, Reach.Address(TheirWords("anna@harbour.example")), Reach.AnyoneAt(TheirWords("harbour.example")),
            Reach.Site(TheirWords("docs.example.com")), Reach.SiteAndBelow(TheirWords("example.com")), Reach.Unknown,
        )
        reaches.forEach { reach -> out.showLine("Reach $reach", ConnectionWords.reachLine(reach)) }

        val baseRule = RuleRow(
            id = "r1", stamp = Stamp(2), who = Who.Fonso(FonsoId("f1"), "Juniper"),
            action = RuleAction.One(TheirWords("Send mail")), reach = Reach.Address(TheirWords("anna@harbour.example")),
            effect = RuleEffect.Allow, stoppedBy = StoppedBy(null), unavailable = false, fromACard = false, removal = Removal.Offered(false),
        )
        val removals = listOf<Removal>(Removal.NotOffered, Removal.Offered(true), Removal.Underway, Removal.Pending, Removal.Removed)
        removals.forEach { rem ->
            out.show("Removal offer $rem", ConnectionWords.removalOffer(rem))
            out.show("Removal note $rem", ConnectionWords.removalNote(rem))
            out.showEach("Rule notes $rem", ConnectionWords.ruleNotes(baseRule.copy(removal = rem, stoppedBy = StoppedBy(null), unavailable = true, fromACard = true)))
        }
        assertNull(ConnectionWords.ruleReachLine(baseRule.copy(reach = Reach.Everything)))
        assertEquals("Remove…", Finished.text(ConnectionWords.removalOffer(Removal.Offered(false))!!))
        val ruleStopped = baseRule.copy(stoppedBy = StoppedBy(baseRule))
        assertTrue(ConnectionWords.ruleNotes(ruleStopped).isNotEmpty())
        out.showLine("Rule reach", ConnectionWords.ruleReachLine(baseRule))

        // Sandbox.
        out.show("Sandbox heading", ConnectionWords.sandboxHeading(studio))
        out.show("Sandbox change note", ConnectionWords.sandboxChangeNote(studio))
        listOf<Access>(Access.Folders(true), Access.Folders(false), Access.Full(true), Access.Full(false), Access.Full(null)).forEach { acc ->
            out.show("Access title $acc", ConnectionWords.accessTitle(acc))
            val sb = Sandbox(acc, listOf(TheirWords("/Users/mila/harbour")), TheirWords("/Users/mila/harbour"), ServerState.Running)
            ConnectionWords.accessDetails(sb, studio).forEach { out.show("Access detail $acc", it) }
            ConnectionWords.sandboxFolders(sb).forEach { out.showLine("Sandbox folder", it) }
            out.showLine("Working folder", ConnectionWords.workingFolderLine(sb))
        }
        ConnectionWords.accessDetails(Sandbox(Access.Folders(false), emptyList(), null, ServerState.Ready), studio).forEach { out.show("Access empty folders", it) }
        ConnectionWords.workingFolderLabel().let { out.show("Working folder label", it) }

        val servers = listOf<ServerState>(
            ServerState.Running, ServerState.Starting, ServerState.Ready, ServerState.SwitchedOff,
            ServerState.Refused(NotStarted.FolderOutside), ServerState.Failed(NotStarted.CantRun), ServerState.Unknown,
        )
        servers.forEach { ss -> out.show("ServerState $ss", ConnectionWords.serverState(ss, studio)) }
        NotStarted.values().forEach { ns ->
            out.show("NotStarted $ns", ConnectionWords.notStarted(ns, studio))
            out.show("NotStarted no comp $ns", ConnectionWords.notStarted(ns, null))
        }

        // Tools.
        out.show("Tools intro some", ConnectionWords.toolsIntro(Tools(Listing.Listed, listOf(toolRow()), emptyList(), 0, Approve(Stamp(1), 1, 1, false))))
        assertNull(ConnectionWords.toolsIntro(Tools(Listing.Listed, emptyList(), emptyList(), 0, Approve(Stamp(1), 0, 0, false))))
        out.show("ToolLabel Reads", ConnectionWords.toolLabel(ToolLabel.Reads))
        out.show("ToolLabel Changes", ConnectionWords.toolLabel(ToolLabel.Changes(true)))
        out.showLine("Tool name", ConnectionWords.toolName(toolRow()))
        out.showLine("Tool name blank with key", ConnectionWords.toolName(toolRow().copy(title = TheirWords(" "))))
        out.showLine("Tool name blank no key", ConnectionWords.toolName(toolRow().copy(title = TheirWords(" "), key = null)))
        out.showLine("Tool desc", ConnectionWords.toolDescription(toolRow()))

        listOf<NotOffered>(NotOffered.NameTaken, NotOffered.BadName, NotOffered.BadArguments, NotOffered.TooLarge, NotOffered.Other)
            .forEach { nf -> out.show("NotOffered $nf", ConnectionWords.notOffered(nf)) }
        WaitsBecause.values().forEach { wb -> out.show("WaitsBecause $wb", ConnectionWords.waitsBecause(wb)) }
        val standings = listOf<ToolStanding>(
            ToolStanding.Usable, ToolStanding.SwitchedOff, ToolStanding.Unknown,
            ToolStanding.Waits(WaitsBecause.New, true, chosen = true, isNewHere = true),
            ToolStanding.Waits(WaitsBecause.New, false, chosen = false, isNewHere = true),
            ToolStanding.Waits(WaitsBecause.GivesOutKeys, false, chosen = false, isNewHere = false),
            ToolStanding.Waits(WaitsBecause.RecipientsUnclear, true, chosen = true, isNewHere = false),
            ToolStanding.Waits(WaitsBecause.Changed, true, chosen = true, isNewHere = false),
        )
        standings.forEach { ts ->
            out.show("ToolStanding $ts", ConnectionWords.toolStanding(ts))
            out.show("ToolNote via row $ts", ConnectionWords.toolNote(toolRow().copy(standing = ts)))
        }
        out.show("ToolNote via notOffered", ConnectionWords.toolNote(toolRow().copy(notOffered = NotOffered.TooLarge)))
        listOf<ToolSwitch?>(null, ToolSwitch.Off, ToolSwitch.On).forEach { sw ->
            out.show("ToolSwitch $sw", ConnectionWords.toolSwitch(sw))
            out.show("ToolSwitch note $sw", ConnectionWords.toolSwitchNote(toolRow().copy(switch = sw)))
        }
        Listing.values().forEach { l -> out.show("Listing $l", ConnectionWords.listing(l)) }
        for (n in listOf(0L, 1L, 2L)) out.show("Tools unreadable $n", ConnectionWords.toolsUnreadable(n))
        out.show("Tools listing note", ConnectionWords.toolsListingNote(Tools(Listing.Pending, emptyList(), emptyList(), 0, Approve(Stamp(1), 0, 0, false))))

        for (approve in listOf(
            Approve(Stamp(1), chosen = 2, goes = 2, onlyOnTheComputer = false),
            Approve(Stamp(1), chosen = 10, goes = 3, onlyOnTheComputer = false),
            Approve(Stamp(1), chosen = 0, goes = 0, onlyOnTheComputer = false),
            Approve(Stamp(1), chosen = 2, goes = 2, onlyOnTheComputer = true),
        )) {
            out.show("Approve block", ConnectionWords.approveBlock(approve))
            out.show("Approve button $approve", ConnectionWords.approveButton(approve))
        }
        assertEquals("Approve 2", Finished.text(ConnectionWords.approveButton(Approve(Stamp(1), 2, 2, false))!!))

        // Changes and refusals.
        val ckinds = listOf<ChangeKind>(
            ChangeKind.Set("act", Effect.Allow), ChangeKind.Set("act", Effect.AskFirst), ChangeKind.Set("act", Effect.Block), ChangeKind.AddRule(RuleEffect.Allow), ChangeKind.AddRule(RuleEffect.Deny),
            ChangeKind.ApproveTools(1), ChangeKind.ApproveTools(3), ChangeKind.SwitchTool("delete_page", true),
            ChangeKind.SwitchTool("delete_page", false), ChangeKind.AskForAccess(true), ChangeKind.AskForAccess(false),
        )
        ckinds.forEach { ck -> out.show("ChangeKind $ck", ConnectionWords.changeKind(ck)) }

        val refCases = listOf<Refused>(
            Refused.NotAllowedHere, Refused.ActionGone, Refused.ActionOff, Refused.NeedsMailRule, Refused.PublicMailDomain,
            Refused.BadTarget, Refused.WrongTargetKind, Refused.StoppedByRule(TheirWords("Rule r1 says no to everything here."), "r1"),
            Refused.StoppedByRule(null, null), Refused.ToolChanged(TheirWords("post")), Refused.ToolGone, Refused.ToolNotApprovable,
            Refused.OnlyOnTheComputer, Refused.Other("code_from_computer"), Refused.Other(null),
        )
        for (r in refCases) {
            for (adding in listOf(false, true)) {
                for (tk in listOf<TargetKind?>(null, TargetKind.Address, TargetKind.Site)) {
                    out.show("Refused ${r::class.simpleName} add=$adding tk=$tk", ConnectionWords.refused(r, adding, tk, studio))
                }
            }
            out.showLine("Refused own words", ConnectionWords.refusedOwn(r))
        }
        assertNull(ConnectionWords.refusedOwn(Refused.ActionOff))

        val states = listOf<ChangeState>(
            ChangeState.Saving(false), ChangeState.Saving(true), ChangeState.Checking, ChangeState.Saved,
            ChangeState.SavedNotShown, ChangeState.WasThere, ChangeState.NotVerified, ChangeState.NotSent,
            ChangeState.Refused(Refused.ActionOff), ChangeState.NotKnown,
        )
        states.forEach { cs ->
            out.show("ChangeState $cs add=false", ConnectionWords.changeState(cs, addingRule = false, computer = studio))
            out.show("ChangeState $cs add=true", ConnectionWords.changeState(cs, addingRule = true, computer = studio))
            out.show("Change via ChangeShown $cs", ConnectionWords.change(ChangeShown(ChangeKind.AddRule(RuleEffect.Allow), cs), studio))
        }
        assertNull(ConnectionWords.changeState(ChangeState.Saved))

        // Rule sheet.
        out.show("Sheet title", ConnectionWords.sheetTitle())
        out.show("Label who", ConnectionWords.whoLabel())
        out.show("Label what", ConnectionWords.whatLabel())
        out.show("Label to", ConnectionWords.toLabel())
        out.show("Rule heading", ConnectionWords.ruleHeading())
        listOf<Missing?>(null, Missing.Who, Missing.Action, Missing.TargetKind).forEach { m -> out.show("Missing $m", ConnectionWords.missing(m)) }
        listOf<TargetKind?>(null, TargetKind.Address, TargetKind.Site).forEach { k ->
            out.show("ClearFirst $k", ConnectionWords.clearFirst(k))
            out.show("FieldTitle $k", ConnectionWords.fieldTitle(k))
            k?.let { out.show("DomainTitle $it", ConnectionWords.domainTitle(it)) }
        }
        out.show("Who placeholder", ConnectionWords.whoPlaceholder())
        out.show("Action placeholder", ConnectionWords.actionPlaceholder())
        out.show("Add rule btn", ConnectionWords.addRuleButton())
        assertEquals("Add the rule", Finished.text(ConnectionWords.addRuleButton()))

        for (from in listOf(null, now() + 1)) out.show("Only here $from", ConnectionWords.onlyHere(OnlyHere(from, false), now(), utc).words)
        for (sharing in sharings.keys) out.show("Sharing ${sharing::class.simpleName}", ConnectionWords.sharing(sharing))
        out.show("Sign button", ConnectionWords.signButton())
        for (tap in listOf(false, true)) out.show("Signing $tap", ConnectionWords.signing(tap))

        for (who in whos) for (eff in listOf(RuleEffect.Allow, RuleEffect.Deny)) for (act in listOf<RuleAction>(RuleAction.One(TheirWords("Send mail")), RuleAction.Every(exceptMail = false), RuleAction.Every(exceptMail = true))) {
            for (reach in reaches) {
                val rs = RuleSentence(who, eff, act, TheirWords("send mail to"), reach)
                val text = Finished.text(ConnectionWords.preview(rs, "Gmail"))
                assertTrue(!text.contains("send mail to") || reach !is Reach.Everything)
                out.show("Preview ${who::class.simpleName} $eff ${act::class.simpleName} ${reach::class.simpleName}", ConnectionWords.preview(rs, "Gmail"))
            }
            out.show("Preview no conn name", ConnectionWords.preview(RuleSentence(who, eff, act, null, Reach.Everything), null))
        }
        assertEquals(
            "Juniper may use every action on “Gmail”. This doesn’t cover sending email.",
            Finished.text(ConnectionWords.preview(RuleSentence(Who.Fonso(FonsoId("f1"), "Juniper"), RuleEffect.Allow, RuleAction.Every(exceptMail = true), null, Reach.Everything), "Gmail")),
        )
        assertEquals("Juniper may use “Send mail” every time.", Finished.text(ConnectionWords.preview(RuleSentence(Who.Fonso(FonsoId("f1"), "Juniper"), RuleEffect.Allow, RuleAction.One(TheirWords("Send mail")), null, Reach.Everything), "Gmail")))

        // Verdicts, endings, uses and history.
        Verdict.values().forEach { v -> out.show("Verdict $v", ConnectionWords.verdict(v)) }
        (listOf(null) + RefusedBecause.entries)
            .forEach { rb -> out.show("RefusedBecause $rb", ConnectionWords.refusedBecause(rb)) }
        Ending.values().forEach { e -> out.show("Ending $e", ConnectionWords.ending(e)) }

        val reachedCases = listOf<Reached>(
            Reached.Nothing, Reached.One(TheirWords("anna@harbour.example")), Reached.One(null),
            Reached.Addresses(0), Reached.Addresses(1), Reached.Addresses(2),
            Reached.Sites(0), Reached.Sites(1), Reached.Sites(2),
            Reached.Several(0), Reached.Several(1), Reached.Several(2),
        )
        reachedCases.forEach { r -> out.showLines("Reached $r", ConnectionWords.reachedLines(r)) }

        for (v in Verdict.values()) {
            val ur = UseRow(UseId(7), TheirWords("Send mail"), Reached.Addresses(2), Who.Fonso(FonsoId("f1"), "Juniper"), now(), v, if (v == Verdict.Refused) RefusedBecause.Setting else null, null)
            out.showLines("Use title lines", ConnectionWords.useTitleLines(ur))
            out.showLines("Use subtitle lines", ConnectionWords.useSubtitleLines(ur))
            out.show("Use verdict", ConnectionWords.useVerdict(ur))
        }
        val byRuleNow = ByRule("r1", baseRule)
        val byRuleGone = ByRule("r2", null)
        val target1 = UseTarget(TargetKind.Address, TheirWords("anna@harbour.example"), byRuleNow)
        val target2 = UseTarget(null, null, null)
        listOf(target1, target2).forEach { t ->
            out.showLine("Target line", ConnectionWords.targetLine(t))
            out.show("Target kind", ConnectionWords.targetKindLabel(t.kind))
            out.showLines("ByRule", ConnectionWords.byRuleLines(t.byRule))
        }
        assertNull(ConnectionWords.targetKindLabel(null))

        val usePage = UsePage(UseRow(UseId(7), TheirWords("Send mail"), Reached.Nothing, Who.AnyFonso, now(), Verdict.Refused, RefusedBecause.Rule, null), listOf(target1, target2), byRuleNow, Ending.Failed, TheirWords("mail_rule_required"))
        out.show("Use ending", ConnectionWords.useEnding(usePage))
        out.showLine("Use code line", ConnectionWords.useCodeLine(usePage))
        out.show("Refusal code label", ConnectionWords.refusalCodeLabel())
        out.showLines("Use byRule gone", ConnectionWords.byRuleLines(byRuleGone))

        for (reading in listOf(false, true)) for (cantRead in listOf(false, true)) for (someUn in listOf(false, true)) for (nothing in listOf(false, true)) {
            ConnectionWords.usesNotes(UsesState(reading, cantRead, someUn, nothing)).forEach { out.show("UsesState", it) }
        }
        MoreState.values().forEach { ms -> out.show("MoreState $ms", ConnectionWords.moreNote(ms)) }
        val historyRow = UseRow(UseId(8), TheirWords("List issues"), Reached.One(TheirWords("repo")), Who.Module, now(), Verdict.Allowed, null, null)
        assertNull(ConnectionWords.historyMore(HistoryItem.Use(historyRow)))
        MoreState.values().forEach { ms -> out.show("HistoryItem More $ms", ConnectionWords.historyMore(HistoryItem.More(null, ms))) }
        val hp = HistoryPage(listOf(HistoryItem.Use(historyRow)), UsesState(false, false, false, true))
        ConnectionWords.historyNotes(hp).forEach { out.show("History note", it) }

        out.show("Title all", ConnectionWords.titleAll())
        out.show("What Fonsos heading", ConnectionWords.whatFonsosHeading())
        out.show("Rules heading", ConnectionWords.rulesHeading())
        out.show("Add rule label", ConnectionWords.addRuleLabel())
        out.show("Done heading", ConnectionWords.doneHeading())
        out.show("See all", ConnectionWords.seeAllLabel())
        out.show("Uses footer", ConnectionWords.usesFooter())
        out.show("In use label", ConnectionWords.inUseLabel())
        out.show("Today label", ConnectionWords.todayLabel())

        // Play whole core pages too.
        core.forEach { page ->
            val one = page.one
            if (one != null) {
                ConnectionWords.policiesNotes((one.policies as? PartOfPolicies.Is)?.value ?: Policies(emptyList(), emptyList(), false, 0, 0, false, false)).forEach { out.show("Core policy note", it) }
            }
            page.draft?.let { draft ->
                out.show("Core draft preview", ConnectionWords.draftPreview(draft, "Gmail"))
            }
        }

        out.show("Own server", say(R.string.conn_own_server))
        val new = toolRow().copy(standing = ToolStanding.Waits(WaitsBecause.New, canBeApproved = true, chosen = true, isNewHere = false))
        val changed = new.copy(standing = ToolStanding.Waits(WaitsBecause.Changed, canBeApproved = true, chosen = true, isNewHere = false))
        fun intro(vararg waiting: ToolRow) = ConnectionWords.toolsIntro(Tools(Listing.Listed, waiting.toList(), emptyList(), 0, Approve(Stamp(1), 1, 1, false)))
        out.show("New tools", intro(new))
        assertEquals("These tools are new. No Fonso can use them before you approve them.", Finished.text(intro(new)!!))
        assertEquals("No Fonso can use these tools before you approve them.", Finished.text(intro(new, changed)!!))

        out.write("connections-story", "conn_")
    }

    private fun toolRow() = ToolRow(
        key = ToolKey("post_comment", "rev1"), title = TheirWords("Post comment"),
        description = TheirWords("Posts a comment on a page"), label = ToolLabel.Changes(false),
        standing = ToolStanding.Usable, notOffered = null, switch = ToolSwitch.Off, changing = false,
    )

    private fun now() = 1_795_000_000_000L
}
