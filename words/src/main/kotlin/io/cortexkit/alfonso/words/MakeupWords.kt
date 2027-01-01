package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.features.PreviewState
import io.cortexkit.alfonso.bridge.makeup.AbilityNote
import io.cortexkit.alfonso.bridge.makeup.AbilityRow
import io.cortexkit.alfonso.bridge.makeup.Bar
import io.cortexkit.alfonso.bridge.makeup.CantSave
import io.cortexkit.alfonso.bridge.makeup.Clash
import io.cortexkit.alfonso.bridge.makeup.Confirm
import io.cortexkit.alfonso.bridge.makeup.FlowRow
import io.cortexkit.alfonso.bridge.makeup.Frame
import io.cortexkit.alfonso.bridge.makeup.Group
import io.cortexkit.alfonso.bridge.makeup.Hold
import io.cortexkit.alfonso.bridge.makeup.Job
import io.cortexkit.alfonso.bridge.makeup.Memory
import io.cortexkit.alfonso.bridge.makeup.Need
import io.cortexkit.alfonso.bridge.makeup.NotSaved
import io.cortexkit.alfonso.bridge.makeup.PersonaChange
import io.cortexkit.alfonso.bridge.makeup.Place
import io.cortexkit.alfonso.bridge.makeup.PluginNote
import io.cortexkit.alfonso.bridge.makeup.PluginProblem
import io.cortexkit.alfonso.bridge.makeup.PluginRow
import io.cortexkit.alfonso.bridge.makeup.Remark
import io.cortexkit.alfonso.bridge.makeup.Role
import io.cortexkit.alfonso.bridge.makeup.RoleFrom
import io.cortexkit.alfonso.bridge.makeup.Row
import io.cortexkit.alfonso.bridge.makeup.Said
import io.cortexkit.alfonso.bridge.makeup.SectionRow
import io.cortexkit.alfonso.bridge.makeup.Shortcut
import io.cortexkit.alfonso.bridge.makeup.SilentSource
import io.cortexkit.alfonso.bridge.makeup.SkillRow
import io.cortexkit.alfonso.bridge.makeup.Source
import io.cortexkit.alfonso.bridge.makeup.Starts
import io.cortexkit.alfonso.bridge.makeup.State
import io.cortexkit.alfonso.bridge.makeup.Summary
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.makeup.ToolPage
import io.cortexkit.alfonso.bridge.makeup.ToolRow
import io.cortexkit.alfonso.bridge.makeup.Trouble
import io.cortexkit.alfonso.bridge.makeup.Use
import io.cortexkit.alfonso.bridge.makeup.Way
import io.cortexkit.alfonso.bridge.makeup.WhyNotSaved

/**
 * The words for the page about what a Fonso is made of. The names of tools, flows, skills, plugins and abilities, what they say
 * about themselves, and the choices of an ability stand on the page as they are.
 *
 * @property fonso the name of the Fonso.
 * @property computer the computer that has said what is on the page.
 */
class MakeupWords(private val fonso: String?, private val computer: ComputerName?) {
    fun title(): Sentence = say(R.string.makeup_title, calledFonso(fonso))

    /** "SWE head persona", below the title. Null when the computer gives it no name. */
    fun persona(persona: PersonaInfo?): Sentence? = nameOf(persona?.title)?.let { say(R.string.flow_persona, it) }

    fun personaChange(change: PersonaChange?): Sentence? = when (change) {
        null -> null
        is PersonaChange.Named -> nameOf(change.current)?.let { current ->
            nameOf(change.next)?.let { say(R.string.makeup_next_persona, current, it) }
                ?: say(R.string.makeup_next_persona_unnamed, current)
        }
        is PersonaChange.Unnamed -> nameOf(change.current)?.let { say(R.string.makeup_next_persona_unnamed, it) }
        is PersonaChange.Version -> nameOf(change.current)?.let { say(R.string.makeup_next_persona_version, it) }
    }

    /** Why the page of a persona has no rows. Null when it has some. */
    fun preview(state: PreviewState): Sentence? = when (state) {
        PreviewState.Ready -> null
        PreviewState.Reading -> say(R.string.makeup_reading)
        PreviewState.PersonaGone -> say(R.string.makeup_persona_gone, computer.calledComputer())
        PreviewState.NotOffered -> say(R.string.makeup_persona_not_offered, computer.calledComputer())
        PreviewState.NotRead -> say(R.string.makeup_persona_not_read, computer.calledComputer())
    }

    /** "24 capabilities, 3 flows, 2 skills", in the row of Setup. The skills are left out when their number isn't known. */
    fun summary(summary: Summary): Sentence {
        val counts = listOfNotNull(
            count(R.plurals.part_capabilities, summary.tools),
            count(R.plurals.part_flows, summary.flows),
            summary.skills?.let { count(R.plurals.part_skills, it) },
        )
        return counts.reduceRight { one, rest -> say(R.string.list_comma, Filling.Words(one), Filling.Words(rest)) }
    }

    fun tab(tab: Tab): Sentence = when (tab) {
        Tab.Tools -> say(R.string.makeup_tab_tools)
        Tab.Flows -> say(R.string.perm_flows)
        Tab.Skills -> say(R.string.makeup_tab_skills)
        Tab.Workers -> say(R.string.makeup_tab_workers)
        Tab.Plugins -> say(R.string.makeup_tab_plugins)
        Tab.Abilities -> say(R.string.makeup_tab_abilities)
        Tab.Memory -> say(R.string.makeup_tab_memory)
    }

    // ---- Around the rows ----

    /** What has to be said above the rows of every tab. Null when there's nothing to say. */
    fun above(frame: Frame, now: Long, clock: Clock): Timed? {
        place(frame.place)?.let { return it.always() }
        frame.silent?.let { silent ->
            val at = silent.saidAt ?: return say(R.string.version_no_answer, computer.calledComputer()).always()
            return clock.near(at, now).let { Timed(say(R.string.makeup_said_at, computer.calledComputer(), Filling.Time(it.text)), it.changesAt) }
        }
        return frame.refused?.let { say(R.string.makeup_refused, computer.calledComputer(), calledFonso(fonso)).always() }
    }

    private fun place(place: Place): Sentence? = when (place) {
        Place.Here -> null
        Place.Moving -> say(R.string.makeup_moving, calledFonso(fonso))
        Place.Elsewhere -> say(R.string.makeup_elsewhere, calledFonso(fonso))
    }

    /** Above the first [Group.Available], whose own [heading] is a smaller one. */
    fun available(): Sentence = say(R.string.makeup_available_to, calledFonso(fonso))

    /** The heading of some rows. */
    fun heading(group: Group): Sentence = when (group) {
        is Group.Tools -> need(group.need)
        Group.OtherTools -> say(R.string.makeup_other_tools)
        Group.Active -> say(R.string.makeup_active_for, calledFonso(fonso))
        Group.NotActive -> say(R.string.makeup_not_active)
        Group.ReadyToAdd -> say(R.string.makeup_ready)
        is Group.Available -> when (group.starts) {
            Starts.Automatic -> say(R.string.makeup_automatic)
            Starts.OnDemand -> say(R.string.makeup_on_demand)
            Starts.Other -> say(R.string.makeup_other_flows)
        }
        Group.Skills -> say(R.string.makeup_tab_skills)
        Group.Workers -> say(R.string.makeup_workers)
        Group.Plugins -> say(R.string.makeup_tab_plugins)
        Group.Abilities -> say(R.string.approval_on, computer.calledComputer())
        Group.Memory -> say(R.string.makeup_memory)
    }

    /** What stands below a heading, one sentence for each thing. Those of the skills begin with the word of the button that they explain. */
    fun hints(group: Group): List<Sentence> = when (group) {
        is Group.Available -> when (group.starts) {
            Starts.Automatic -> listOf(say(R.string.makeup_automatic_hint, calledFonso(fonso)))
            Starts.OnDemand -> listOf(say(R.string.makeup_on_demand_hint, calledFonso(fonso)))
            Starts.Other -> emptyList()
        }
        Group.Skills -> listOf(
            say(R.string.makeup_off_means), say(R.string.makeup_skill_search_means, calledFonso(fonso)), say(R.string.makeup_skill_pinned_means),
        )
        Group.Plugins -> listOf(say(R.string.makeup_plugins_hint, calledFonso(fonso)))
        Group.Abilities -> listOf(say(R.string.makeup_abilities_hint, calledFonso(fonso)))
        is Group.Tools, Group.OtherTools, Group.Active, Group.NotActive, Group.ReadyToAdd, Group.Workers, Group.Memory -> emptyList()
    }

    /** The number beside a heading: "4", "2 of 3" for the plugins, "2 of 3 on" for the abilities. Null when it isn't known. */
    fun number(group: Group, row: Row.Group): Sentence? {
        val count = row.count ?: return null
        val on = row.on ?: return say(R.string.name_alone, number(count))
        return say(if (group == Group.Abilities) R.string.makeup_count_on else R.string.step_place, number(on), number(count))
    }

    /** Something about a tab as a whole. */
    fun remark(remark: Remark, tab: Tab): Sentence = when (remark) {
        Remark.Reading -> say(if (tab == Tab.Flows) R.string.makeup_reading_flows else R.string.makeup_reading)
        is Remark.NotRead -> trouble(remark.trouble, tab)
        Remark.Nothing -> when (tab) {
            Tab.Tools -> say(R.string.makeup_no_tools)
            Tab.Flows -> say(R.string.makeup_no_flows)
            Tab.Skills -> say(R.string.makeup_no_skills)
            Tab.Plugins -> say(R.string.makeup_no_plugins, computer.calledComputer())
            Tab.Abilities -> say(R.string.makeup_no_abilities)
            // The core has other words for these two: the kinds of workers are always the same, and a missing pack is a row.
            Tab.Workers, Tab.Memory -> say(R.string.makeup_nothing)
        }
        is Remark.Unreadable -> count(R.plurals.details_unreadable, remark.number)
        Remark.NoSkillsNow -> say(R.string.makeup_no_skills_now)
        Remark.FlowsNotShared -> say(R.string.makeup_flows_not_shared, computer.calledComputer())
        Remark.FlowsAreOld -> say(R.string.makeup_flows_old)
        Remark.FlowsIncomplete -> say(R.string.makeup_flows_incomplete, computer.calledComputer())
    }

    private fun trouble(trouble: Trouble, tab: Tab): Sentence {
        val part = part(
            when (tab) {
                Tab.Plugins -> PLUGINS
                Tab.Abilities -> ABILITIES
                Tab.Tools, Tab.Flows, Tab.Skills, Tab.Workers, Tab.Memory -> SETTINGS
            },
        )
        return when (trouble) {
            Trouble.NoAnswer -> when (tab) {
                Tab.Flows -> say(R.string.makeup_flows_not_read)
                Tab.Memory -> say(R.string.makeup_memory_not_read)
                Tab.Tools, Tab.Skills, Tab.Workers, Tab.Plugins, Tab.Abilities -> say(R.string.makeup_silent_part, part, computer.calledComputer())
            }
            is Trouble.Refused -> say(R.string.makeup_refused_part, part, computer.calledComputer())
            Trouble.Unreadable -> say(R.string.makeup_unreadable_part, part, computer.calledComputer())
        }
    }

    /** Why there are no skills from one place. */
    fun source(source: SilentSource): Line = own(source.reason) ?: Line.Ours(
        say(R.string.perm_state_on, Filling.Words(sourceKind(source.kind)), Filling.Words(skillReason(source.reasonCode, R.string.makeup_why_source))),
    )

    private fun sourceKind(kind: String): Sentence = when (kind) {
        "shared" -> say(R.string.makeup_source_shared)
        "project" -> say(R.string.makeup_source_project)
        "package" -> say(R.string.subject_package)
        "plugin_package" -> say(R.string.makeup_source_plugin)
        else -> say(R.string.makeup_source_other)
    }

    /** New reasons can come at any time. */
    private fun skillReason(code: String?, otherwise: Int): Sentence = when (code) {
        "persona_required" -> say(R.string.makeup_why_required)
        "pin_limit" -> say(R.string.makeup_why_limit)
        "conflicting_choices" -> say(R.string.makeup_why_disagree)
        "source_unavailable" -> say(R.string.makeup_why_source)
        "not_installed" -> say(R.string.makeup_why_not_installed)
        "permission_required" -> say(R.string.makeup_why_permission)
        else -> say(otherwise)
    }

    private fun need(need: Need): Sentence = when (need) {
        Need.Mandatory -> say(R.string.makeup_mandatory)
        Need.Recommended -> say(R.string.ask_recommended)
        Need.Optional -> say(R.string.makeup_optional)
        is Need.Other -> say(R.string.makeup_need_unknown)
    }

    // ---- Tools ----

    /** The word of a way, also on its button. */
    fun way(way: Way): Sentence = when (way) {
        Way.Direct -> say(R.string.makeup_way_direct)
        Way.Pinned -> say(R.string.makeup_way_pinned)
        Way.Search -> say(R.string.makeup_way_search)
    }

    /** What a way means, below "How tools work" and on the page of a tool. */
    fun meaning(way: Way): Sentence = when (way) {
        Way.Direct -> say(R.string.makeup_direct_means, calledFonso(fonso))
        Way.Pinned -> say(R.string.makeup_pinned_means, calledFonso(fonso))
        Way.Search -> say(R.string.makeup_search_means, calledFonso(fonso))
    }

    /** What has to be said about a tool below what it does, one line for each thing. Empty when it's simply there. */
    fun tool(row: ToolRow): List<Sentence> = listOfNotNull(
        if (row.otherWay == null) null else say(R.string.makeup_way_unknown, calledFonso(fonso)),
        when (row.state) {
            State.Fine -> null
            State.ProviderMissing -> say(R.string.makeup_not_here, computer.calledComputer())
            State.ProviderDown -> say(R.string.makeup_not_running, service(row.service))
            State.Refused -> say(R.string.makeup_state_refused, computer.calledComputer())
            State.CatalogUnavailable -> say(R.string.makeup_not_listable)
            State.NeedsSetup -> say(R.string.makeup_needs_setup)
            is State.Other -> say(R.string.makeup_state_unknown)
        },
    )

    /** The heading above the buttons with the ways. */
    fun howItGetsIt(): Sentence = say(R.string.makeup_how, calledFonso(fonso))

    /** What a tool's own page says about how the Fonso gets it. Null when [tool] says it already. */
    fun how(page: ToolPage): Sentence? = when {
        page.row.state == State.CatalogUnavailable -> null
        page.row.isLocked -> if (page.row.state == State.Fine) say(R.string.makeup_always) else null
        else -> page.way?.let(::meaning)
    }

    /** What stands in place of a tool's page when the computer has no such tool. */
    fun noTool(): Sentence = say(R.string.makeup_tool_not_listed, computer.calledComputer())

    /** The name of a service that has a tool. */
    fun servedBy(service: String): Sentence = partName(service)

    /** That two tools would have the same name. */
    fun clash(clash: Clash): Sentence = say(
        R.string.makeup_clash,
        service(clash.services.firstOrNull()), marked(clash.name), part(clash.services.getOrNull(1).orEmpty()), marked(clash.titles.getOrNull(1)),
    )

    private fun service(id: String?): Filling = part(id.orEmpty())

    // ---- Flows ----

    /** What has to be said about a flow below its name and what it's for, one line for each thing. */
    fun flow(row: FlowRow): List<Sentence> = listOfNotNull(
        if (row.isOutside) say(R.string.makeup_outside) else row.need?.let(::need),
        // Without the list of the abilities the core has only an id.
        row.comesWith?.let { name ->
            quoted(name.takeIf { !it.startsWith("@") })?.let { say(R.string.makeup_comes_with, it) } ?: say(R.string.makeup_comes_with_one)
        },
        when (row.state) {
            State.Fine -> null
            State.ProviderMissing -> say(R.string.makeup_needs_part, part(row.module.orEmpty()), computer.calledComputer())
            State.ProviderDown -> say(R.string.makeup_not_running, service(row.module))
            State.Refused -> say(R.string.makeup_state_refused, computer.calledComputer())
            State.CatalogUnavailable -> say(R.string.makeup_not_listable)
            State.NeedsSetup -> say(R.string.makeup_needs_setup)
            is State.Other -> say(R.string.makeup_state_unknown)
        },
        if (row.isBeingSetUp) say(R.string.makeup_being_set_up) else null,
        row.notSaved?.let { refused(it.code) ?: say(R.string.makeup_no_change_here, computer.calledComputer()) },
    )

    /** "1 active", at the end of the row. */
    fun active(row: FlowRow): Sentence? = row.active?.let { say(R.string.makeup_active, number(it)) }

    // ---- Skills ----

    /** The word of a button. */
    fun use(use: Use): Sentence = when (use) {
        Use.Off -> say(R.string.makeup_skill_off)
        Use.Search -> say(R.string.makeup_way_search)
        Use.Pinned -> say(R.string.makeup_way_pinned)
    }

    /** The sentence about one of the three ways to use a skill. */
    private fun pick(use: Use, off: Int, search: Int, pinned: Int): Int = when (use) {
        Use.Off -> off
        Use.Search -> search
        Use.Pinned -> pinned
    }

    /**
     * Everything below the name of a skill, from top to bottom: where it's from, how much the persona wants it, why it stands as it
     * does, and how far its shortcut is.
     *
     * @param persona the name of the Fonso's persona, if the screen knows it.
     */
    fun skill(row: SkillRow, persona: String?): List<Line> = listOfNotNull(
        from(row.source),
        when (row.need) {
            Need.Mandatory -> persona(persona, R.string.makeup_required_by, R.string.makeup_required)
            Need.Recommended -> persona(persona, R.string.makeup_recommended_by, R.string.makeup_recommended_persona)
            Need.Optional, is Need.Other, null -> null
        },
        if (row.isUnavailable) Line.Ours(say(R.string.makeup_unavailable)) else null,
        if (row.isOverTheLimit) Line.Ours(say(R.string.makeup_saved_as_pinned)) else null,
        own(row.reason) ?: if (row.needsAReason) Line.Ours(skillReason(row.reasonCode, R.string.makeup_why_other)) else null,
        row.resetsTo?.let { Line.Ours(say(pick(it, R.string.makeup_resets_off, R.string.makeup_resets_search, R.string.makeup_resets_pinned))) },
        when (row.shortcut) {
            Shortcut.Settled -> null
            Shortcut.WillBeAdded -> Line.Ours(say(R.string.makeup_shortcut_added))
            Shortcut.WillBeRemoved -> Line.Ours(say(R.string.makeup_shortcut_removed))
            Shortcut.Unknown -> Line.Ours(say(R.string.makeup_shortcut_unknown))
        },
    )

    private fun from(source: Source): Line = own(source.label) ?: Line.Ours(sourceKind(source.kind))

    private fun persona(name: String?, by: Int, otherwise: Int) = Line.Ours(quoted(name)?.let { say(by, it) } ?: say(otherwise))

    /** The button that saves what counts already. */
    fun confirm(confirm: Confirm): Sentence = when (confirm) {
        is Confirm.Keep -> say(pick(confirm.use, R.string.makeup_keep_off, R.string.makeup_keep_search, R.string.makeup_keep_pinned))
        is Confirm.Use -> say(pick(confirm.use, R.string.makeup_use_off, R.string.makeup_use_search, R.string.makeup_use_pinned))
    }

    /** What the arrow back does, for somebody who listens. Null when there's no arrow. */
    fun reset(row: SkillRow): Sentence? = row.backTo?.let { say(pick(it, R.string.makeup_reset_off, R.string.makeup_reset_search, R.string.makeup_reset_pinned), marked(row.title)) }

    // ---- Workers and memory ----

    fun job(job: Job): Sentence = when (job) {
        Job.Masons -> say(R.string.work_masons)
        Job.Sidekicks -> say(R.string.work_sidekicks)
        Job.Panel -> say(R.string.makeup_panel)
    }

    /** What stands below a kind of worker, one line for each thing. The name of a package is somebody else's. */
    fun role(role: Role): List<Line> = listOfNotNull(
        Line.Ours(
            when (role.job) {
                Job.Masons -> say(R.string.makeup_masons_do)
                Job.Sidekicks -> say(R.string.makeup_sidekicks_do)
                Job.Panel -> say(R.string.makeup_panel_does)
            },
        ),
        Line.Ours(
            when (role.from) {
                RoleFrom.BuiltIn -> say(R.string.makeup_built_in)
                RoleFrom.Computer -> say(R.string.makeup_picked_for, computer.calledComputer())
                RoleFrom.Persona -> say(R.string.makeup_from_persona)
                RoleFrom.Unknown -> say(R.string.makeup_from_unknown)
            },
        ),
        role.`package`?.let { (name, version) -> own("${name.substringAfterLast('/')} $version") },
        if (role.isInvalid) Line.Ours(say(if (role.job == Job.Masons) R.string.makeup_no_mason else R.string.makeup_no_worker)) else null,
    )

    /** Which memory pack the project uses, and what that means. */
    fun memory(memory: Memory): Pair<Line, Sentence?> = when (memory) {
        Memory.NoProject -> Line.Ours(say(R.string.makeup_no_project)) to null
        is Memory.Pack -> {
            val name = if (memory.name == SOFTWARE_PACK) null else own(memory.name.substringAfterLast('/'))
            (name ?: Line.Ours(say(R.string.makeup_pack_software))) to nameOf(memory.version)?.let { say(R.string.makeup_pack_version, it) }
        }
        Memory.BuiltIn -> Line.Ours(say(R.string.makeup_built_in_memory)) to say(R.string.makeup_built_in_memory_text)
        Memory.Unresolved -> Line.Ours(say(R.string.makeup_no_pack)) to say(R.string.makeup_no_pack_text)
        Memory.NotInUse -> Line.Ours(say(R.string.makeup_pack_not_used)) to null
        Memory.NotSaid -> Line.Ours(say(R.string.makeup_pack_not_said)) to null
    }

    // ---- Plugins ----

    /** Everything below the name of a plugin, one line for each thing. */
    fun plugin(row: PluginRow): List<Line> = buildList {
        if (row.checked == null) add(Line.Ours(say(R.string.makeup_state_unknown)))
        when (row.problem) {
            null -> {}
            PluginProblem.Unreadable -> add(Line.Ours(say(R.string.makeup_plugin_unreadable)))
            PluginProblem.Twice -> add(Line.Ours(say(R.string.makeup_plugin_twice)))
            PluginProblem.SharedPermission -> add(Line.Ours(say(R.string.makeup_plugin_shared)))
        }
        when (val note = row.note) {
            null -> if (row.isChanged && row.checked == true) add(Line.Ours(say(R.string.makeup_plugin_check, computer.calledComputer(), marked(row.name))))
            is PluginNote.NotSaved -> add(Line.Ours(pluginRefused(note.notSaved, row.name)))
            PluginNote.TurningOff -> add(Line.Ours(say(R.string.makeup_plugin_leaving)))
            is PluginNote.NotOffYet -> {
                add(Line.Ours(say(R.string.makeup_plugin_not_off)))
                own(note.message)?.let(::add)
            }
            PluginNote.StillOn -> add(Line.Ours(say(R.string.makeup_plugin_still_on, marked(row.name))))
            PluginNote.CannotRevokeAll -> add(Line.Ours(say(R.string.makeup_plugin_cannot_revoke_all, computer.calledComputer())))
            PluginNote.UnclearRevokeTarget -> add(Line.Ours(say(R.string.makeup_plugin_unclear_revoke_target, computer.calledComputer())))
            PluginNote.NotKnown -> add(Line.Ours(say(R.string.makeup_not_known)))
            PluginNote.HasChanged -> add(Line.Ours(say(R.string.makeup_plugin_changed)))
            PluginNote.OnlyHereNow -> add(Line.Ours(say(R.string.makeup_plugin_only_here, marked(row.name), computer.calledComputer())))
            PluginNote.CantConfirm -> add(Line.Ours(say(R.string.perm_ask_cant_sign)))
        }
        if (turnsOffElsewhere(row)) add(Line.Ours(say(R.string.makeup_plugin_off_elsewhere)))
        if (row.onlyHere) add(Line.Ours(say(R.string.perm_only_on, computer.calledComputer())))
    }

    /** The person takes back a permission that counts on other computers as well, and hasn't saved that yet. */
    private fun turnsOffElsewhere(row: PluginRow): Boolean = row.isShared && row.isChanged && row.checked == false

    /** What is asked before [plugins] are turned on for all computers. */
    fun turnOn(plugins: Int): Sentence = count(R.plurals.makeup_sheet_title, plugins.toLong(), calledFonso(fonso))

    private fun pluginRefused(why: NotSaved, name: String): Sentence {
        val title = marked(name)
        val stays = words(if (why.turningOn) R.string.settings_no else R.string.settings_yes)
        return when (why.code) {
            null -> say(R.string.makeup_not_reached, title, stays, part(PLUGINS))
            "operator_confirmation_declined" -> say(R.string.makeup_no_check, title, stays)
            "operator_confirmation_unavailable" ->
                say(if (why.reason == "route_closed" && why.turningOn) R.string.makeup_no_check_again else R.string.makeup_no_check, title, stays)
            "plugin_not_installed" -> say(R.string.makeup_not_installed, title, stays, computer.calledComputer())
            "plugin_install_changed" -> say(R.string.makeup_install_changed, title, stays)
            "unknown_agent" -> say(R.string.makeup_fonso_unknown, title, stays)
            "fleet_unavailable" -> say(R.string.makeup_fonsos_not_read, title, stays)
            "store_failure" -> say(R.string.makeup_not_stored, title, stays)
            "store_busy" -> say(R.string.makeup_busy, computer.calledComputer())
            "operator_authority_required", "plugin_access_service_required", "not_exposed" ->
                say(R.string.makeup_no_plugins_here, title, stays, computer.calledComputer())
            else -> say(R.string.makeup_plugin_refused, title, stays)
        }
    }

    // ---- Abilities ----

    /** "@cortexkit · version 1.0.0 · It can read." Who has made it is the part of its id before the slash. */
    fun about(row: AbilityRow): Sentence {
        val version = say(R.string.hire_persona_version, marksNothing(row.id.substringBefore('/')), marksNothing(row.version))
        return version.then(say(if (row.acts || row.savedChanges) R.string.makeup_can_act else R.string.makeup_can_read))
    }

    fun changesLabel(): Sentence = say(R.string.makeup_ability_changes)

    fun changesHelp(id: String): Sentence? {
        val text = when (id) {
            "@cortexkit/ability-calendar" -> R.string.makeup_calendar_changes_help
            "@cortexkit/ability-contacts" -> R.string.makeup_contacts_changes_help
            "@cortexkit/ability-reminders" -> R.string.makeup_reminders_changes_help
            else -> return null
        }
        return say(text, calledFonso(fonso))
    }

    private fun marksNothing(text: String): Filling = nameOf(text) ?: Filling.Name("…")

    /** Everything below that, one line for each thing. */
    fun ability(row: AbilityRow): List<Line> = buildList {
        if (row.checked == null) add(Line.Ours(say(R.string.makeup_state_unknown)))
        row.reads?.let { names ->
            val all = names.mapNotNull(::nameOf).reduceRightOrNull<Filling, Filling> { one, rest -> words(R.string.list_comma, one, rest) }
            add(Line.Ours(all?.let { say(R.string.makeup_reads, it) } ?: say(R.string.makeup_reads_nothing)))
        }
        row.unavailable?.let { code -> unavailable(code).forEach { add(Line.Ours(it)) } }
        if (row.isReading) add(Line.Ours(say(R.string.makeup_reading_reach, marked(row.title))))
        when (val note = row.note) {
            null -> {}
            is AbilityNote.MayStillFinish -> {
                add(Line.Ours(say(R.string.makeup_may_finish)))
                own(note.message)?.let(::add)
            }
            is AbilityNote.NotSaved -> add(Line.Ours(abilityRefused(note.notSaved, row)))
            is AbilityNote.NotRead -> add(Line.Ours(say(R.string.makeup_reach_not_read, marked(row.title))))
            AbilityNote.ChooseAgain -> add(Line.Ours(say(R.string.makeup_choices_changed, marked(row.title), computer.calledComputer())))
            AbilityNote.ChangesStillOff -> add(Line.Ours(say(R.string.makeup_ability_changes_still_off)))
            AbilityNote.SaveUnconfirmed -> add(Line.Ours(say(R.string.makeup_ability_save_unconfirmed)))
            AbilityNote.NotKnown -> add(Line.Ours(say(R.string.makeup_not_known)))
        }
    }

    /** New reasons can come at any time. */
    private fun unavailable(code: String): List<Sentence> = when (code) {
        "ability_changed" -> listOf(say(R.string.makeup_gone_changing, computer.calledComputer()))
        "ability_host_unavailable" -> listOf(say(R.string.makeup_gone_host), say(R.string.makeup_gone_host_text))
        "ability_version_revoked" -> listOf(say(R.string.makeup_gone_withdrawn), say(R.string.makeup_gone_withdrawn_text))
        "platform_unlisted" -> listOf(say(R.string.makeup_gone_platform, computer.calledComputer()), say(R.string.makeup_gone_platform_text))
        "reach_unenforceable" -> listOf(say(R.string.makeup_gone_limits, computer.calledComputer()), say(R.string.makeup_gone_limits_text))
        else -> listOf(say(R.string.makeup_gone_other))
    }

    private fun abilityRefused(why: NotSaved, row: AbilityRow): Sentence {
        val title = marked(row.title)
        val stays = words(
            when {
                !why.turningOn -> R.string.settings_yes
                // It was on before with another choice, and that one counts on.
                row.reads != null -> R.string.makeup_as_it_was
                else -> R.string.settings_no
            },
        )
        val here = computer.calledComputer()
        return when (why.code) {
            null -> say(R.string.makeup_not_reached, title, stays, part(ABILITIES))
            "operator_confirmation_declined" -> say(R.string.makeup_no_check, title, stays)
            "operator_confirmation_unavailable" -> say(R.string.makeup_ability_check, title, stays)
            "ability_changed" -> say(R.string.makeup_choices_changed, title, here)
            "ability_changes_required" -> say(R.string.makeup_ability_changes_required, calledFonso(fonso))
            "ability_store_unavailable" -> when (why.reason) {
                "helper_unverified" -> say(R.string.makeup_reader_unverified, title, here)
                "helper_revision_mismatch" -> say(R.string.makeup_reader_version, title, here)
                "setup_needed" -> say(R.string.makeup_ability_access, title, here)
                else -> say(R.string.makeup_ability_no_source, title, stays, here)
            }
            "ability_setup_declined" -> say(R.string.makeup_ability_declined, title, here)
            "ability_nothing_to_pick" -> say(R.string.makeup_ability_nothing, title, stays, here)
            "ability_not_installed", "ability_unknown" -> say(R.string.makeup_not_installed, title, stays, here)
            "ability_grants_unavailable" -> say(R.string.makeup_ability_not_stored, title, stays)
            "store_busy" -> say(R.string.makeup_busy, here)
            "operator_authority_required", "not_exposed" -> say(R.string.makeup_ability_no_right, title, stays, here)
            "invalid_request" -> when (why.reason) {
                "not_offered", "too_many_picks", "no_picks" -> say(R.string.makeup_ability_offer, title, stays)
                else -> say(R.string.makeup_ability_not_taken, title, stays)
            }
            "cancelled" -> say(R.string.makeup_ability_cancelled, title, stays)
            "unknown_method" -> say(R.string.makeup_ability_too_old, title, stays, here)
            else -> say(R.string.makeup_ability_refused, title, stays)
        }
    }

    /** "Choose up to 3", beside the name of a list. */
    fun limit(section: SectionRow): Sentence = when {
        section.max <= 0 -> say(R.string.pick_none)
        section.max == section.min -> say(R.string.pick_exactly, number(section.max))
        section.min <= 0 -> say(R.string.pick_up_to, number(section.max))
        else -> say(R.string.pick_between, number(section.min), number(section.max))
    }

    // ---- At the bottom ----

    /** "2 changes". Null when nothing is changed. */
    fun changes(bar: Bar): Sentence? = if (bar.changes > 0) count(R.plurals.makeup_changes, bar.changes) else null

    fun save(bar: Bar): Sentence = say(
        when {
            bar.isSaving -> R.string.makeup_saving
            bar.needsCheck -> R.string.makeup_save_check
            else -> R.string.makeup_save
        },
    )

    /** What to ask before everything that isn't saved is given up. */
    fun discard(bar: Bar): Heading = Heading(count(R.plurals.makeup_discard, bar.changes), say(R.string.makeup_discard_text, calledFonso(fonso)))

    /** What holds the save back, in the place of [changes]. */
    fun hold(hold: Hold): Sentence = when (hold) {
        Hold.Silent -> say(R.string.version_no_answer, computer.calledComputer())
        is Hold.Moved -> place(hold.place) ?: say(R.string.makeup_not_possible)
        Hold.Compares -> say(R.string.makeup_compares, computer.calledComputer())
        is Hold.WaitsForTools -> say(R.string.makeup_waits_for_tools, marked(hold.tool))
        is Hold.Clash -> say(R.string.makeup_uncheck_one, marked(hold.clash.name))
        is Hold.ReadsChoices -> say(R.string.makeup_reading_reach, marked(hold.ability))
        is Hold.ChoicesNotRead -> say(R.string.makeup_reach_not_read, marked(hold.ability))
        is Hold.Choose -> {
            val noun = nameOf(hold.missing.noun)
            if (noun != null && hold.missing.least <= 1) say(R.string.pick_first_some, noun)
            else say(R.string.makeup_choose_many, number(maxOf(1, hold.missing.least)), marked(hold.ability))
        }
        is Hold.TooManyAbilities -> count(R.plurals.makeup_at_most, hold.number)
        Hold.NoPlugins -> say(R.string.makeup_silent_part, part(PLUGINS), computer.calledComputer())
        Hold.NoAbilities -> say(R.string.makeup_silent_part, part(ABILITIES), computer.calledComputer())
        Hold.NotPossible -> say(R.string.makeup_not_possible)
    }

    /** Why one change can't be saved. Its row can be on another tab, so the sentence names it. */
    fun cantSave(change: CantSave): Sentence = when (val why = change.why) {
        WhyNotSaved.NoRevision -> say(R.string.programs_too_old, computer.calledComputer())
        WhyNotSaved.NotOffered -> say(R.string.makeup_not_offered, plainOrMarked(change.name))
        is WhyNotSaved.ProviderDown -> say(R.string.makeup_not_running, service(why.name))
    }

    /** What the save would do on other computers, too. It stands above the buttons, because the rows can be on another tab. Null when it does nothing there. */
    fun endsElsewhere(bar: Bar): Sentence? = if (bar.endsElsewhere > 0) count(R.plurals.makeup_ends_elsewhere, bar.endsElsewhere) else null

    /** What has to be said after a save or a fresh reading. */
    fun said(said: Said): Sentence = when (said) {
        Said.Saved -> say(R.string.makeup_saved)
        // The change of a row that was locked meanwhile is out of the draft. For the person it's the same as any other change from outside.
        Said.Changed, Said.RowLocked -> say(R.string.makeup_changed)
        Said.SkillsChanged -> say(R.string.makeup_skills_changed)
        is Said.FellOut -> {
            val names = said.list.map { words(R.string.quoted, marked(it)) }
            say(R.string.makeup_fell_out, names.reduceRightOrNull { one, rest -> words(R.string.list_comma, one, rest) } ?: Filling.Name("…"))
        }
        is Said.Refused -> refused(said.code) ?: say(R.string.makeup_no_change, computer.calledComputer())
        Said.NotSaved -> say(R.string.makeup_not_saved)
        Said.NotVerified -> say(R.string.makeup_not_verified)
        is Said.AtMost -> count(R.plurals.makeup_at_most, said.most)
        Said.BeingSetUp -> say(R.string.makeup_set_up_later)
        Said.NotKnown -> say(R.string.makeup_maybe_saved)
    }

    /** Why a change of tools, flows and skills wasn't taken. Null for a code that this version doesn't know. */
    private fun refused(code: String?): Sentence? = when (code) {
        "configuration_changed" -> say(R.string.makeup_changed)
        "skill_inventory_stale" -> say(R.string.makeup_skills_changed)
        "skill_source_unavailable" -> say(R.string.makeup_no_source)
        "agent_moving" -> say(R.string.makeup_moving, calledFonso(fonso))
        "agent_held_elsewhere" -> say(R.string.makeup_elsewhere, calledFonso(fonso))
        "delivery_not_allowed", "invalid" -> say(R.string.makeup_no_way)
        "item_locked", "hire_in_progress" -> say(R.string.makeup_no_item)
        "served_by_unknown" -> say(R.string.makeup_no_service, computer.calledComputer())
        "tool_name_clash" -> say(R.string.makeup_no_clash)
        "operator_carrier_required" -> say(R.string.makeup_no_right)
        "flow_change_pending" -> say(R.string.makeup_no_pending)
        "flow_change_must_be_alone" -> say(R.string.makeup_no_alone)
        "flow_not_installed" -> say(R.string.makeup_no_flow_there)
        "flow_unavailable" -> say(R.string.makeup_no_flow_now)
        "flow_change_refused" -> say(R.string.makeup_no_flow_refused)
        "store_busy" -> say(R.string.makeup_busy, computer.calledComputer())
        else -> null
    }

    private companion object {
        /** The parts of CortexKit that have these tabs, by the ids that the computers use for them. */
        const val SETTINGS = "prefrontal"
        const val PLUGINS = "plexus"
        const val ABILITIES = "cerebellum"
        const val SOFTWARE_PACK = "@cortexkit/memory-swe"
    }
}
