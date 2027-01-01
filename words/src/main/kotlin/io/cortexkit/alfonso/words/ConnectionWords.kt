package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName as BridgeComputerName
import io.cortexkit.alfonso.bridge.connections.Access
import io.cortexkit.alfonso.bridge.connections.ActionChoice
import io.cortexkit.alfonso.bridge.connections.Approve
import io.cortexkit.alfonso.bridge.connections.ByRule
import io.cortexkit.alfonso.bridge.connections.ChangeKind
import io.cortexkit.alfonso.bridge.connections.ChangeShown
import io.cortexkit.alfonso.bridge.connections.ChangeState
import io.cortexkit.alfonso.bridge.connections.ComputerName as ConnectionComputerName
import io.cortexkit.alfonso.bridge.connections.ConnectionPage
import io.cortexkit.alfonso.bridge.connections.DraftPage
import io.cortexkit.alfonso.bridge.connections.Effect
import io.cortexkit.alfonso.bridge.connections.Ending
import io.cortexkit.alfonso.bridge.connections.Facts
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
import io.cortexkit.alfonso.bridge.connections.Standing
import io.cortexkit.alfonso.bridge.connections.StartError
import io.cortexkit.alfonso.bridge.connections.State
import io.cortexkit.alfonso.bridge.connections.TargetKind
import io.cortexkit.alfonso.bridge.connections.Title
import io.cortexkit.alfonso.bridge.connections.ToolCounts
import io.cortexkit.alfonso.bridge.connections.ToolLabel
import io.cortexkit.alfonso.bridge.connections.ToolRow
import io.cortexkit.alfonso.bridge.connections.ToolStanding
import io.cortexkit.alfonso.bridge.connections.ToolSwitch
import io.cortexkit.alfonso.bridge.connections.Tools
import io.cortexkit.alfonso.bridge.connections.UsePage
import io.cortexkit.alfonso.bridge.connections.UseRow
import io.cortexkit.alfonso.bridge.connections.UseTarget
import io.cortexkit.alfonso.bridge.connections.UsesState
import io.cortexkit.alfonso.bridge.connections.Verdict
import io.cortexkit.alfonso.bridge.connections.WaitsBecause
import io.cortexkit.alfonso.bridge.connections.Who

/**
 * The words for the connections of plugins: the list of all of them, one connection, its rules and tools, and what was done
 * in the person's name.
 *
 * Names of actions, addresses, tools and what a server says about itself are somebody else's words: they stand as
 * [Line.Own] on a row of their own, or between quotation marks. Computers and Fonsos are named as everywhere in the app.
 */
object ConnectionWords {
    // ---- Titles and the list ----

    /** The parts of a row's title in their order. The screen puts a dot (" · ") between them. */
    fun titleParts(title: Title): List<String> = listOfNotNull(title.name, title.purpose, title.account, title.address)
        .map { it.text }
        .filter { it.isNotBlank() }

    fun titleLine(title: Title): Line = own(titleParts(title).joinToString(" · "))
        ?: Line.Ours(say(R.string.conn_untitled))

    fun state(state: State, computer: ConnectionComputerName? = null): Sentence? = when (state) {
        State.Active -> null
        State.SwitchedOff -> say(R.string.conn_state_off)
        State.NeedsSignIn -> {
            val comp = bridgeOf(computer)
            if (comp != null) say(R.string.conn_needs_signin_on, comp.calledComputer()) else say(R.string.conn_needs_signin)
        }
        State.NotWorking -> say(R.string.conn_state_not_working)
        State.BeingSetUp -> say(R.string.conn_state_setting_up)
        State.Unknown -> say(R.string.conn_status_unknown)
    }

    fun waitingTools(count: Long): Sentence? =
        if (count > 0) count(R.plurals.conn_waiting_tools, count) else null

    fun needsAccessLine(rowNeedsAccess: Boolean): Sentence? =
        if (rowNeedsAccess) say(R.string.conn_needs_more_access) else null

    fun startError(error: StartError?): Sentence? = when (error) {
        null -> null
        is StartError.Credential -> say(R.string.conn_start_key)
        StartError.StartFailed -> say(R.string.conn_start_failed)
        StartError.SwitchedOff -> say(R.string.conn_start_off)
        StartError.NotConfigured -> say(R.string.conn_start_not_configured)
        StartError.Changed -> say(R.string.conn_start_changed)
        StartError.Other -> say(R.string.conn_start_other)
    }

    fun startErrorVariable(error: StartError?): Line? =
        (error as? StartError.Credential)?.variable?.let { own(it.text) }

    fun note(note: Note): Sentence = when (note) {
        is Note.GithubEnded -> note.explanation.applicationSentence().then(onComputerLabel(note.computer, note.computer != null))
        is Note.NotAnswering -> say(R.string.conn_note_offline, firstComputer(note.computer))
        is Note.CantRead -> say(R.string.conn_note_cant_read, insideComputer(note.computer))
    }

    fun empty(list: ListPage): Sentence? = if (list.nothing) say(R.string.conn_none) else null
    fun reading(list: ListPage): Sentence? = if (list.reading) say(R.string.conn_reading) else null

    fun tryAgain(): Sentence = say(R.string.try_again)

    fun noComputersLabel(): Sentence = say(R.string.conn_no_computers)

    // ---- One connection ----

    fun standing(standing: Standing, computer: ConnectionComputerName? = null): Sentence? = when (standing) {
        Standing.Reading, Standing.Here -> null
        Standing.NotAnswering -> say(R.string.conn_offline_changes, firstComputer(computer))
        Standing.CantRead -> say(R.string.conn_policies_failed)
        Standing.Gone -> say(R.string.conn_gone)
        Standing.Unpaired -> say(R.string.conn_unpaired, firstComputer(computer))
    }

    fun onComputerLabel(computer: ConnectionComputerName?, namesComputer: Boolean): Sentence? =
        if (namesComputer) say(R.string.conn_on_computer, insideComputer(computer)) else null

    fun factsState(facts: Facts, computer: ConnectionComputerName? = null): Sentence? =
        state(facts.state, computer)

    /** What the computer says about a "Not working right now" connection: its own sentence, below that state. */
    fun problem(facts: Facts): Line? =
        if (facts.state == State.NotWorking) own(facts.problem?.text) else null

    fun toolCounts(counts: ToolCounts?): Sentence? {
        counts ?: return null
        return if (counts.waiting > 0) {
            count(R.plurals.conn_waiting_tools, counts.waiting)
        } else null
    }

    fun enabledFor(count: Long?): Sentence? =
        count?.let { count(R.plurals.conn_enabled_for, it) }

    // ---- Access and sign-in permissions ----

    fun needsAccessTitle(needs: NeedsAccess?): Sentence? =
        if (needs != null) say(R.string.conn_needs_more_access) else null

    fun waitsForCardLabel(): Sentence = say(R.string.conn_waits_answer)

    fun openCardLabel(): Sentence = say(R.string.open_card)

    fun needsAccessItems(needs: NeedsAccess): List<Line> = needs.what.mapNotNull { own(it.text) }

    fun signInOn(computer: ConnectionComputerName?): Sentence =
        say(R.string.approval_sign_in_on, insideComputer(computer))

    fun askForAccessLabel(on: Boolean?): Sentence? =
        if (on == null) null else say(R.string.conn_ask_access_label)

    fun askForAccessNote(on: Boolean?): Sentence? =
        if (on == false) say(R.string.conn_ask_access_off_note) else null

    fun lacksAccessLabel(service: String?): Sentence {
        val name = nameOf(service)
        return if (name != null) say(R.string.conn_lacks_at, name) else say(R.string.conn_lacks_label)
    }

    fun lacksAccessIntro(service: String?): Sentence {
        val name = nameOf(service)
        return if (name != null) say(R.string.conn_lacks_to, name) else say(R.string.conn_lacks_intro)
    }

    fun lacksAccessLines(lacks: LacksAccess?, service: String? = null, computer: ConnectionComputerName? = null): List<Sentence> {
        lacks ?: return emptyList()
        return listOf(lacksAccessLabel(service), lacksAccessIntro(service), say(R.string.conn_add_permission_on, insideComputer(computer)))
    }

    fun lacksAccessItems(lacks: LacksAccess): List<Line> {
        val items = lacks.names.mapNotNull { own(it.text) }
        return if (lacks.andMore) items + Line.Ours(say(R.string.conn_lacks_more)) else items
    }

    // ---- Policies: what Fonsos may do ----

    fun policiesPart(part: PartOfPolicies): Sentence? = when (part) {
        PartOfPolicies.Reading -> say(R.string.conn_policies_reading)
        PartOfPolicies.CantRead -> say(R.string.conn_policies_failed)
        is PartOfPolicies.Is -> null
    }

    fun sandboxPart(part: PartOfSandbox): Sentence? = when (part) {
        PartOfSandbox.Reading -> say(R.string.conn_sandbox_reading)
        PartOfSandbox.CantRead -> say(R.string.conn_sandbox_failed)
        is PartOfSandbox.Is -> null
    }

    fun toolsPart(part: PartOfTools): Sentence? = when (part) {
        PartOfTools.Reading -> say(R.string.conn_tools_reading)
        PartOfTools.CantRead -> say(R.string.conn_tools_failed)
        is PartOfTools.Is -> null
    }

    fun policiesNotes(policies: Policies): List<Sentence> = buildList {
        if (policies.mailIsApart) add(say(R.string.conn_mail_apart))
        if (policies.noRules && policies.rules.isEmpty()) add(say(R.string.conn_no_rules))
        if (policies.unreadableRules > 0) add(count(R.plurals.conn_rules_unreadable, policies.unreadableRules))
        if (policies.omittedRules > 0) add(count(R.plurals.conn_rules_omitted, policies.omittedRules))
    }

    fun effect(effect: Effect): Sentence = when (effect) {
        Effect.AskFirst -> say(R.string.conn_effect_ask)
        Effect.Allow -> say(R.string.conn_effect_allow)
        Effect.Block -> say(R.string.conn_effect_block)
    }

    fun settingName(name: SettingName): Line = when (name) {
        is SettingName.Action -> own(name.title.text) ?: Line.Ours(say(R.string.conn_status_unknown))
        SettingName.OtherActions -> Line.Ours(say(R.string.conn_other_actions))
        SettingName.Unnamed -> Line.Ours(say(R.string.conn_status_unknown))
    }

    fun settingNow(now: SettingNow): Sentence = when (now) {
        is SettingNow.Is -> effect(now.effect)
        SettingNow.Default -> say(R.string.conn_default)
        is SettingNow.Unavailable -> now.saved?.let {
            say(R.string.conn_unavailable_saved, Filling.Words(effect(it)))
        } ?: say(R.string.conn_unavailable)
        SettingNow.Unknown -> say(R.string.conn_status_unknown)
    }

    fun settingOrigin(row: SettingRow): Sentence? = when {
        row.hasMailRules -> say(R.string.conn_mail_rules)
        else -> settingFrom(row.from)
    }

    fun settingFrom(from: SettingFrom?): Sentence? = when (from) {
        null -> null
        SettingFrom.Default -> say(R.string.conn_default)
        SettingFrom.OtherActions -> say(R.string.conn_same_other)
        SettingFrom.Unknown -> say(R.string.conn_unknown)
    }

    fun settingChoiceLabel(choice: SettingChoice): Sentence = effect(choice.effect)

    fun settingChoiceNote(choice: SettingChoice): Sentence? =
        if (choice.asksThePerson) say(R.string.conn_verify) else null

    // ---- Rules ----

    fun whoLine(who: Who): Line = when (who) {
        is Who.Fonso -> own(who.name) ?: Line.Ours(say(R.string.a_fonso_first))
        Who.AnyFonso -> Line.Ours(say(R.string.conn_any_fonso))
        Who.Module -> Line.Ours(say(R.string.conn_who_service))
        is Who.OtherComputer -> own(who.name?.text) ?: Line.Ours(say(R.string.another_computer_title))
        Who.Unknown -> Line.Ours(say(R.string.conn_unknown_source))
    }

    fun ruleEffect(effect: RuleEffect?): Sentence = when (effect) {
        RuleEffect.Allow -> say(R.string.conn_rule_allowed)
        RuleEffect.Deny -> say(R.string.conn_rule_not_allowed)
        null -> say(R.string.conn_status_unknown)
    }

    fun draftEffect(effect: RuleEffect): Sentence = when (effect) {
        RuleEffect.Allow -> say(R.string.conn_effect_allow)
        RuleEffect.Deny -> say(R.string.conn_deny_choice)
    }

    fun actionLine(action: RuleAction): Line = when (action) {
        is RuleAction.One -> own(action.title.text) ?: Line.Ours(say(R.string.conn_action_unnamed))
        is RuleAction.Every -> Line.Ours(say(if (action.exceptMail) R.string.conn_every_except else R.string.conn_every_action))
    }

    fun actionChoiceLine(choice: ActionChoice): Line = actionLine(choice.action)

    fun reachLine(reach: Reach): Line = when (reach) {
        Reach.Everything -> Line.Ours(say(R.string.conn_reach_every_time))
        is Reach.Address -> own(reach.address.text) ?: Line.Ours(say(R.string.conn_target_unavailable))
        is Reach.AnyoneAt -> Line.Ours(say(R.string.conn_reach_anyone_at, marked(reach.domain.text)))
        is Reach.Site -> own(reach.site.text) ?: Line.Ours(say(R.string.conn_target_unavailable))
        is Reach.SiteAndBelow -> Line.Ours(say(R.string.conn_reach_site_below, marked(reach.site.text)))
        Reach.Unknown -> Line.Ours(say(R.string.conn_reach_unknown))
    }

    fun ruleReachLine(rule: RuleRow): Line? =
        if (rule.reach is Reach.Everything) null else reachLine(rule.reach)

    fun ruleNotes(rule: RuleRow): List<Sentence> = buildList {
        if (rule.stoppedBy != null) add(say(R.string.perm_stopped_by_other))
        if (rule.unavailable) add(say(R.string.conn_unavailable))
        if (rule.fromACard) add(say(R.string.conn_from_card))
        removalNote(rule.removal)?.let { add(it) }
    }

    fun removalOffer(removal: Removal): Sentence? = when (removal) {
        is Removal.Offered -> say(R.string.conn_remove_rule)
        Removal.NotOffered, Removal.Underway, Removal.Pending, Removal.Removed -> null
    }

    fun removalNote(removal: Removal): Sentence? = when (removal) {
        Removal.NotOffered, is Removal.Offered -> null
        Removal.Underway -> say(R.string.conn_removing)
        Removal.Pending -> say(R.string.conn_removal_pending)
        Removal.Removed -> say(R.string.conn_removed)
    }

    // ---- The sandbox of a server on the computer ----

    fun sandboxHeading(computer: ConnectionComputerName?): Sentence =
        say(R.string.conn_sandbox_heading, insideComputer(computer))

    fun sandboxChangeNote(computer: ConnectionComputerName?): Sentence =
        say(R.string.conn_sandbox_change_note, insideComputer(computer))

    fun accessTitle(access: Access): Sentence = when (access) {
        is Access.Folders -> say(if (access.internet) R.string.conn_sandbox_folders_on else R.string.conn_sandbox_folders_off)
        is Access.Full -> say(R.string.conn_sandbox_full)
    }

    fun accessDetails(sandbox: Sandbox, computer: ConnectionComputerName? = null): List<Sentence> = when (val access = sandbox.access) {
        is Access.Folders -> buildList {
            add(say(R.string.conn_sandbox_can_read_text))
            if (sandbox.folders.isEmpty()) add(say(R.string.conn_sandbox_tmp_only)) else add(say(R.string.conn_sandbox_tmp_also))
            add(say(if (access.internet) R.string.conn_sandbox_net_on else R.string.conn_sandbox_net_off))
        }
        is Access.Full -> listOf(
            if (access.byTheSystem == true) {
                say(R.string.conn_sandbox_full_system, firstComputer(computer))
            } else {
                say(R.string.conn_sandbox_full_detail)
            },
        )
    }

    fun sandboxFolders(sandbox: Sandbox): List<Line> = sandbox.folders.mapNotNull { own(it.text) }

    fun workingFolderLine(sandbox: Sandbox): Line? = own(sandbox.workingFolder?.text)
    fun workingFolderLabel(): Sentence = say(R.string.conn_working_folder)

    fun serverState(state: ServerState, computer: ConnectionComputerName? = null): Sentence = when (state) {
        ServerState.Running -> say(R.string.conn_server_running)
        ServerState.Starting -> say(R.string.conn_server_starting)
        ServerState.Ready -> say(R.string.conn_server_ready)
        ServerState.SwitchedOff -> say(R.string.conn_state_off)
        is ServerState.Refused -> notStarted(state.why, computer)
        is ServerState.Failed -> notStarted(state.why, computer)
        ServerState.Unknown -> say(R.string.conn_status_unknown)
    }

    fun notStarted(why: NotStarted, computer: ConnectionComputerName? = null): Sentence = when (why) {
        NotStarted.FolderOutside -> say(R.string.conn_ns_folder)
        NotStarted.NoSandbox, NotStarted.SandboxFailed -> say(R.string.conn_ns_sandbox, firstComputer(computer))
        NotStarted.LauncherMissing -> say(R.string.conn_ns_launcher)
        NotStarted.CantRun -> say(R.string.conn_ns_run)
        NotStarted.TooSlow -> say(R.string.conn_ns_slow)
        NotStarted.Credential -> say(R.string.conn_ns_key)
        NotStarted.EndedEarly -> say(R.string.conn_ns_early)
        NotStarted.Other -> say(R.string.conn_ns_other)
    }

    // ---- Tools of a server ----

    /** What stands above the tools that wait. "These tools are new" only when all of them are: some may have changed. */
    fun toolsIntro(tools: Tools?): Sentence? {
        val waiting = tools?.waiting?.ifEmpty { null } ?: return null
        val areNew = waiting.all { (it.standing as? ToolStanding.Waits)?.because == WaitsBecause.New }
        return say(if (areNew) R.string.conn_tools_new else R.string.conn_tools_wait_intro)
    }

    fun toolLabel(label: ToolLabel): Sentence = when (label) {
        ToolLabel.Reads -> say(R.string.conn_tool_reads)
        is ToolLabel.Changes -> say(R.string.conn_tool_changes)
    }

    fun toolName(row: ToolRow): Line = own(row.title.text) ?: row.key?.let { own(it.name) }
        ?: Line.Ours(say(R.string.conn_tool_unnamed))

    fun toolDescription(row: ToolRow): Line? = own(row.description?.text)

    fun toolNote(row: ToolRow): Sentence? = row.notOffered?.let(::notOffered) ?: toolStanding(row.standing)

    fun toolStanding(standing: ToolStanding): Sentence? = when (standing) {
        ToolStanding.Usable -> null
        ToolStanding.SwitchedOff -> say(R.string.conn_tool_off)
        is ToolStanding.Waits -> {
            val plainWait = standing.because == WaitsBecause.New || standing.because == WaitsBecause.Changed
            if (!standing.canBeApproved && plainWait) say(R.string.conn_tool_cant_approve)
            else waitsBecause(standing.because)
        }
        ToolStanding.Unknown -> say(R.string.conn_status_unknown)
    }

    fun waitsBecause(because: WaitsBecause): Sentence = when (because) {
        WaitsBecause.New -> say(R.string.conn_wait_new)
        WaitsBecause.Changed -> say(R.string.conn_wait_changed)
        WaitsBecause.GivesOutKeys -> say(R.string.conn_wait_keys)
        WaitsBecause.RecipientsUnclear -> say(R.string.conn_wait_recipients)
        WaitsBecause.Other -> say(R.string.conn_tool_cant_approve)
    }

    fun notOffered(reason: NotOffered): Sentence = when (reason) {
        NotOffered.NameTaken -> say(R.string.conn_nf_name)
        NotOffered.BadName -> say(R.string.conn_nf_bad_name)
        NotOffered.BadArguments -> say(R.string.conn_nf_arguments)
        NotOffered.TooLarge -> say(R.string.conn_nf_too_large)
        NotOffered.Other -> say(R.string.conn_nf_other)
    }

    fun toolSwitch(sw: ToolSwitch?): Sentence? = when (sw) {
        null -> null
        ToolSwitch.Off -> say(R.string.conn_switch_off)
        ToolSwitch.On -> say(R.string.conn_switch_on)
    }

    fun toolSwitchNote(row: ToolRow): Sentence? =
        if (row.switch == ToolSwitch.On) say(R.string.conn_verify) else null

    fun listing(listing: Listing): Sentence? = when (listing) {
        Listing.Pending -> say(R.string.conn_listing_pending)
        Listing.Failed -> say(R.string.conn_listing_failed)
        Listing.Listed -> null
        Listing.Unknown -> say(R.string.conn_listing_unknown)
    }

    fun toolsUnreadable(count: Long): Sentence? =
        if (count > 0) count(R.plurals.conn_tools_unreadable, count) else null

    fun toolsListingNote(tools: Tools): Sentence? = listing(tools.listing)

    fun approveBlock(approve: Approve): Sentence? =
        if (approve.onlyOnTheComputer) say(R.string.conn_only_computer_program) else null

    fun approveButton(approve: Approve): Sentence? {
        if (approve.onlyOnTheComputer || approve.goes <= 0) return null
        return if (approve.goes == approve.chosen) {
            say(R.string.conn_approve_n, number(approve.goes))
        } else {
            say(R.string.conn_approve_part, number(approve.goes), number(approve.chosen))
        }
    }

    // ---- Changes of a setting, a rule, tools or access ----

    fun changeKind(kind: ChangeKind): Sentence = when (kind) {
        is ChangeKind.Set -> say(
            when (kind.effect) {
                Effect.AskFirst -> R.string.conn_ck_set_ask
                Effect.Allow -> R.string.conn_ck_set_allow
                Effect.Block -> R.string.conn_ck_set_block
            },
        )
        is ChangeKind.AddRule -> draftEffect(kind.effect)
        is ChangeKind.ApproveTools -> count(R.plurals.conn_ck_tools, kind.count)
        is ChangeKind.SwitchTool -> say(
            if (kind.on) R.string.conn_ck_tool_on else R.string.conn_ck_tool_off,
            marked(kind.tool),
        )
        is ChangeKind.AskForAccess -> say(if (kind.on) R.string.conn_ck_ask_on else R.string.conn_ck_ask_off)
    }

    fun change(change: ChangeShown, computer: ConnectionComputerName? = null): Sentence? =
        changeState(change.state, addingRule = change.kind is ChangeKind.AddRule, computer = computer)

    fun changeState(
        state: ChangeState,
        addingRule: Boolean = false,
        targetKind: TargetKind? = null,
        computer: ConnectionComputerName? = null,
    ): Sentence? = when (state) {
        is ChangeState.Saving -> say(if (state.asksThePerson) R.string.approval_verifying else R.string.conn_saving)
        ChangeState.Checking -> say(R.string.conn_change_checking)
        ChangeState.Saved -> null
        ChangeState.SavedNotShown -> say(R.string.conn_change_saved_unread)
        ChangeState.WasThere -> say(R.string.conn_change_was_there)
        ChangeState.NotVerified -> say(
            if (addingRule) R.string.conn_not_added_verify else R.string.conn_not_changed_verify,
        )
        ChangeState.NotSent -> say(
            if (addingRule) R.string.conn_not_added_unanswered else R.string.conn_not_changed_unanswered,
        )
        is ChangeState.Refused -> refused(state.refused, addingRule, targetKind, computer)
        ChangeState.NotKnown -> say(R.string.conn_change_unconfirmed)
    }

    fun refused(
        why: Refused,
        addingRule: Boolean = false,
        targetKind: TargetKind? = null,
        computer: ConnectionComputerName? = null,
    ): Sentence = when (why) {
        Refused.NotAllowedHere -> when (addingRule) {
            true -> say(R.string.conn_ref_cant_rules, insideComputer(computer))
            false -> say(R.string.conn_ref_cant_settings, insideComputer(computer))
        }
        Refused.ActionGone -> say(R.string.conn_ref_action_gone)
        Refused.ActionOff -> say(if (addingRule) R.string.conn_ref_off_add else R.string.conn_ref_off_set)
        Refused.NeedsMailRule -> say(if (addingRule) R.string.conn_ref_mail_add else R.string.conn_ref_mail_set)
        Refused.PublicMailDomain -> say(R.string.conn_ref_domain)
        Refused.BadTarget -> when (targetKind) {
            TargetKind.Address -> say(R.string.conn_ref_addr)
            TargetKind.Site -> say(R.string.conn_ref_site)
            null -> say(R.string.conn_ref_target_any)
        }
        Refused.WrongTargetKind -> say(R.string.conn_ref_wrong_kind)
        is Refused.StoppedByRule -> say(R.string.conn_ref_stopped)
        is Refused.ToolChanged -> say(R.string.conn_ref_tool_changed)
        Refused.ToolGone -> say(R.string.conn_ref_tool_gone)
        Refused.ToolNotApprovable -> say(R.string.conn_ref_tool_na)
        Refused.OnlyOnTheComputer -> say(R.string.conn_only_on_computer)
        is Refused.Other -> say(if (addingRule) R.string.conn_other_add else R.string.conn_other_set)
    }

    fun refusedOwn(why: Refused): Line? =
        (why as? Refused.StoppedByRule)?.message?.let { own(it.text) }

    // ---- The sheet that adds a rule ----

    fun sheetTitle(): Sentence = say(R.string.conn_sheet_title)
    fun whoLabel(): Sentence = say(R.string.conn_label_who)
    fun whatLabel(): Sentence = say(R.string.conn_label_what)
    fun toLabel(): Sentence = say(R.string.conn_label_to)
    fun ruleHeading(): Sentence = say(R.string.conn_rule_heading)

    fun missing(missing: Missing?): Sentence? = when (missing) {
        null -> null
        Missing.Who -> say(R.string.conn_missing_who)
        Missing.Action -> say(R.string.conn_choose_action)
        Missing.TargetKind -> say(R.string.conn_missing_kind)
    }

    fun clearFirst(kind: TargetKind?): Sentence? = when (kind) {
        null -> null
        TargetKind.Address -> say(R.string.conn_clear_address)
        TargetKind.Site -> say(R.string.conn_clear_site)
    }

    fun fieldTitle(kind: TargetKind?): Sentence? = when (kind) {
        null -> null
        TargetKind.Address -> say(R.string.conn_field_address)
        TargetKind.Site -> say(R.string.conn_field_site)
    }

    fun domainTitle(kind: TargetKind): Sentence = when (kind) {
        TargetKind.Address -> say(R.string.conn_domain_anyone)
        TargetKind.Site -> say(R.string.conn_domain_sub)
    }

    fun whoPlaceholder(): Sentence = say(R.string.conn_choose_fonso)
    fun actionPlaceholder(): Sentence = say(R.string.conn_choose_action)

    fun addRuleButton(): Sentence = say(R.string.conn_add_rule_base)

    /**
     * A local rule stays local. Round up so we never suggest asking for a new permission on all computers too early.
     */
    fun onlyHere(only: OnlyHere, now: Long, clock: Clock): Timed {
        val from = only.fromMs ?: return say(R.string.conn_only_here).always()
        val over = Math.floorMod(from, MINUTE)
        val at = if (over == 0L) from else plus(from, MINUTE - over) ?: from
        return clock.near(at, now).let { Timed(say(R.string.conn_only_here_until, Filling.Time(it.text)), it.changesAt) }
    }

    /** What stands on the button that signs the rule for all computers. Whether a tap is enough is told by the sign of the check, which isn't there then. */
    fun signButton(): Sentence = effect(Effect.Allow)

    /** The same while the signature is made. */
    fun signing(takesATap: Boolean): Sentence = if (takesATap) effect(Effect.Allow) else say(R.string.approval_verifying)

    /**
     * How far a rule for all computers is on its way. It never says that the others have it, because nobody knows that here. The computer's
     * code for a refusal is no word for a person.
     */
    fun sharing(sharing: RuleSharing): Sentence = when (sharing) {
        RuleSharing.Outdated -> say(R.string.perm_changed)
        RuleSharing.CantConfirm -> say(R.string.conn_share_not_checked)
        RuleSharing.Adding -> say(R.string.conn_saving)
        RuleSharing.AddNotKnown -> say(R.string.conn_share_add_not_known)
        RuleSharing.Publishing -> say(R.string.conn_share_sending)
        RuleSharing.Published -> say(R.string.conn_share_passed_on)
        is RuleSharing.NotPublished, RuleSharing.PublishNotSent -> say(R.string.conn_share_not_sent)
        RuleSharing.PublishNotKnown -> say(R.string.conn_share_not_known)
    }

    fun preview(rule: RuleSentence, connectionName: String? = null): Sentence {
        val mayAct = rule.effect == RuleEffect.Allow
        // Who may do it governs the verb in other languages, so each combination is a sentence of its own.
        fun ruled(anyone: Int, nobody: Int, may: Int, mayNot: Int, vararg with: Filling): Sentence = when (rule.who) {
            Who.AnyFonso -> say(if (mayAct) anyone else nobody, *with)
            is Who.Fonso, Who.Module, is Who.OtherComputer, Who.Unknown -> say(if (mayAct) may else mayNot, whoAlone(rule.who), *with)
        }
        return when (val action = rule.action) {
            is RuleAction.Every -> {
                val name = connectionName?.ifBlank { null }?.let(::marked)
                when {
                    action.exceptMail && name != null -> ruled(
                        R.string.conn_prev_any_all_except_named, R.string.conn_prev_no_all_except_named, R.string.conn_prev_may_all_except_named, R.string.conn_prev_may_not_all_except_named, name,
                    )
                    action.exceptMail -> ruled(
                        R.string.conn_prev_any_all_except_plain, R.string.conn_prev_no_all_except_plain, R.string.conn_prev_may_all_except_plain, R.string.conn_prev_may_not_all_except_plain,
                    )
                    name != null -> ruled(R.string.conn_prev_any_all_named, R.string.conn_prev_no_all_named, R.string.conn_prev_may_all_named, R.string.conn_prev_may_not_all_named, name)
                    else -> ruled(R.string.conn_prev_any_all_plain, R.string.conn_prev_no_all_plain, R.string.conn_prev_may_all_plain, R.string.conn_prev_may_not_all_plain)
                }
            }
            is RuleAction.One -> {
                val title = marked(action.title.text)
                when (val reach = rule.reach) {
                    Reach.Everything -> ruled(
                        R.string.conn_prev_any_every_time, R.string.conn_prev_no_every_time, R.string.conn_prev_may_every_time, R.string.conn_prev_may_not_every_time, title,
                    )
                    is Reach.Address -> ruled(
                        R.string.conn_prev_any_for, R.string.conn_prev_no_for, R.string.conn_prev_may_for, R.string.conn_prev_may_not_for, title, marked(reach.address.text),
                    )
                    is Reach.Site -> ruled(
                        R.string.conn_prev_any_for, R.string.conn_prev_no_for, R.string.conn_prev_may_for, R.string.conn_prev_may_not_for, title, marked(reach.site.text),
                    )
                    is Reach.AnyoneAt -> ruled(
                        R.string.conn_prev_any_for_anyone_at, R.string.conn_prev_no_for_anyone_at, R.string.conn_prev_may_for_anyone_at, R.string.conn_prev_may_not_for_anyone_at,
                        title, marked(reach.domain.text),
                    )
                    is Reach.SiteAndBelow -> ruled(
                        R.string.conn_prev_any_for_site_below, R.string.conn_prev_no_for_site_below, R.string.conn_prev_may_for_site_below, R.string.conn_prev_may_not_for_site_below,
                        title, marked(reach.site.text),
                    )
                    Reach.Unknown -> ruled(
                        R.string.conn_prev_any_for_unknown, R.string.conn_prev_no_for_unknown, R.string.conn_prev_may_for_unknown, R.string.conn_prev_may_not_for_unknown, title,
                    )
                }
            }
        }
    }

    fun draftPreview(draft: DraftPage, connectionName: String? = null): Sentence? =
        draft.rule?.let { preview(it, connectionName) }

    /** Always the subject at the beginning of its sentence, so it has the form in which it stands alone. */
    private fun whoAlone(who: Who): Filling = when (who) {
        is Who.Fonso -> nameOf(who.name) ?: words(R.string.a_fonso_first)
        Who.AnyFonso -> words(R.string.conn_any_fonso)
        Who.Module -> words(R.string.conn_who_service)
        is Who.OtherComputer -> who.name?.text?.let { words(R.string.quoted, marked(it)) } ?: words(R.string.another_computer_title)
        Who.Unknown -> words(R.string.conn_unknown_source)
    }

    // ---- Done in your name ----

    fun verdict(verdict: Verdict): Sentence = when (verdict) {
        Verdict.Allowed -> say(R.string.conn_rule_allowed)
        Verdict.Waits -> say(R.string.conn_verdict_waits)
        Verdict.Refused -> say(R.string.conn_verdict_refused)
        Verdict.Unknown -> say(R.string.conn_unknown)
    }

    fun refusedBecause(because: RefusedBecause?): Sentence? = when (because) {
        null -> null
        RefusedBecause.Rule -> say(R.string.conn_because_rule)
        RefusedBecause.Setting -> say(R.string.conn_because_setting)
        RefusedBecause.Person -> say(R.string.conn_because_person)
        RefusedBecause.ConsentExpired -> say(R.string.conn_because_consent_expired)
        RefusedBecause.ConsentWithdrawn -> say(R.string.conn_because_consent_withdrawn)
        RefusedBecause.Other -> say(R.string.conn_verdict_refused)
    }

    /** The computer's own sentence, when it has one. */
    fun useReason(row: UseRow): Line? = own(row.reason?.text) ?: refusedBecause(row.because)?.let(Line::Ours)

    fun ending(ending: Ending): Sentence = when (ending) {
        Ending.Completed -> say(R.string.conn_ending_completed)
        Ending.Failed -> say(R.string.conn_ending_failed)
        Ending.NotSent -> say(R.string.conn_ending_not_sent)
        Ending.NotRecorded -> say(R.string.conn_ending_not_recorded)
        Ending.Unknown -> say(R.string.conn_unknown)
    }

    fun useTitleLines(row: UseRow): List<Line> {
        val first = own(row.action.text) ?: Line.Ours(say(R.string.conn_action_unnamed))
        return listOf(first) + reachedLines(row.reached)
    }

    fun reachedLines(reached: Reached): List<Line> = when (reached) {
        Reached.Nothing -> emptyList()
        is Reached.One -> listOf(own(reached.name?.text) ?: Line.Ours(say(R.string.conn_target_unavailable)))
        is Reached.Addresses -> listOf(Line.Ours(count(R.plurals.conn_reached_addresses, reached.count)))
        is Reached.Sites -> listOf(Line.Ours(count(R.plurals.conn_reached_sites, reached.count)))
        is Reached.Several -> listOf(Line.Ours(count(R.plurals.conn_reached_several, reached.count)))
    }

    /** Who did it, and why it didn't go through or waits. Segments separated by " · ". */
    fun useSubtitleLines(row: UseRow): List<Line> {
        val extra = when (row.verdict) {
            Verdict.Allowed -> null
            Verdict.Waits, Verdict.Unknown -> Line.Ours(verdict(row.verdict))
            Verdict.Refused -> useReason(row) ?: Line.Ours(verdict(Verdict.Refused))
        }
        return listOfNotNull(whoLine(row.who), extra)
    }

    /** When it was, at the end of its row: "13:48", "Mon 13:48", "23 Dec". */
    fun usedAt(row: UseRow, now: Long, clock: Clock): Timed =
        clock.point(row.at, now).let { Timed(say(R.string.name_alone, Filling.Time(it.text)), it.changesAt) }

    /** Only the time, below the heading of its day. */
    fun usedAtTime(row: UseRow, clock: Clock): Sentence = say(R.string.name_alone, Filling.Time(clock.time(row.at)))

    fun useVerdict(row: UseRow): Sentence = verdict(row.verdict)

    fun targetLine(target: UseTarget): Line =
        own(target.value?.text) ?: Line.Ours(say(R.string.conn_target_unavailable))

    fun targetKindLabel(kind: TargetKind?): Sentence? = fieldTitle(kind)

    fun byRuleLines(by: ByRule?): List<Line> {
        by ?: return emptyList()
        val now = by.now ?: return listOf(Line.Ours(say(R.string.conn_rule_not_in_list)))
        return listOf(actionLine(now.action), reachLine(now.reach))
    }

    fun useEnding(use: UsePage): Sentence = ending(use.ending)

    fun useCodeLine(use: UsePage): Line? = own(use.code?.text)
    fun refusalCodeLabel(): Sentence = say(R.string.conn_label_code)

    fun usesNotes(state: UsesState): List<Sentence> = buildList {
        if (state.reading) add(say(R.string.conn_reading_plain))
        if (state.cantRead) add(say(R.string.conn_history_failed))
        if (state.someUnreadable) add(say(R.string.conn_history_partial))
        if (state.nothing) add(say(R.string.conn_history_empty))
    }

    fun moreNote(state: MoreState): Sentence? = when (state) {
        MoreState.Waiting -> null
        MoreState.Reading -> say(R.string.details_older_reading)
        MoreState.CantRead -> say(R.string.conn_more_failed)
        MoreState.Circles -> say(R.string.conn_more_circles)
    }

    fun historyMore(item: HistoryItem): Sentence? = when (item) {
        is HistoryItem.Use -> null
        is HistoryItem.More -> moreNote(item.state)
    }

    fun historyNotes(page: HistoryPage): List<Sentence> = usesNotes(page.state)

    // ---- Static headings and buttons ----

    fun titleAll(): Sentence = say(R.string.conn_title_all)
    fun whatFonsosHeading(): Sentence = say(R.string.conn_what_fonsos)
    fun rulesHeading(): Sentence = say(R.string.conn_rules_heading)
    fun addRuleLabel(): Sentence = say(R.string.conn_add_rule_button)
    fun doneHeading(): Sentence = say(R.string.conn_done_heading)
    fun seeAllLabel(): Sentence = say(R.string.conn_see_all)
    fun usesFooter(): Sentence = say(R.string.conn_used_footer)

    fun inUseLabel(): Sentence = say(R.string.conn_in_use_label)
    fun todayLabel(): Sentence = say(R.string.day_today)
}

private fun bridgeOf(computer: ConnectionComputerName?): BridgeComputerName? =
    computer?.let { BridgeComputerName(it.name, it.mark) }

private fun insideComputer(computer: ConnectionComputerName?): Filling = bridgeOf(computer).calledComputer()

private fun firstComputer(computer: ConnectionComputerName?): Filling = bridgeOf(computer).calledComputer()
