package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.features.ComputerOfPlaces
import io.cortexkit.alfonso.bridge.features.HireOf
import io.cortexkit.alfonso.bridge.features.ProposalNow
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.hiring.CannotHire
import io.cortexkit.alfonso.bridge.hiring.Change
import io.cortexkit.alfonso.bridge.hiring.Delivery
import io.cortexkit.alfonso.bridge.hiring.Ended
import io.cortexkit.alfonso.bridge.hiring.Exists
import io.cortexkit.alfonso.bridge.hiring.Field
import io.cortexkit.alfonso.bridge.hiring.FormPage
import io.cortexkit.alfonso.bridge.hiring.From
import io.cortexkit.alfonso.bridge.hiring.HirePage
import io.cortexkit.alfonso.bridge.hiring.MadeOf
import io.cortexkit.alfonso.bridge.hiring.InWorkspace
import io.cortexkit.alfonso.bridge.hiring.Mark
import io.cortexkit.alfonso.bridge.hiring.Model
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.Part
import io.cortexkit.alfonso.bridge.hiring.PartKind
import io.cortexkit.alfonso.bridge.hiring.PersonaChoice
import io.cortexkit.alfonso.bridge.hiring.PersonaNow
import io.cortexkit.alfonso.bridge.hiring.PersonaShown
import io.cortexkit.alfonso.bridge.hiring.PlaceKind
import io.cortexkit.alfonso.bridge.hiring.ProposalPage
import io.cortexkit.alfonso.bridge.hiring.Proposed
import io.cortexkit.alfonso.bridge.hiring.Reason
import io.cortexkit.alfonso.bridge.hiring.Runner
import io.cortexkit.alfonso.bridge.hiring.Said
import io.cortexkit.alfonso.bridge.hiring.ToHire
import io.cortexkit.alfonso.bridge.hiring.ToRetire
import io.cortexkit.alfonso.bridge.hiring.Written

/**
 * The words for hiring a Fonso: a proposal to hire or retire one, and hiring from this phone (the form with its place, and
 * what became of a hire).
 *
 * @param head where a function has it: the name of the Fonso that proposes it.
 */
object HiringWords {
    /** "Juniper proposes hiring a Fonso". It takes the place of [QuestionWords.title]. */
    fun title(proposed: Proposed, head: String?): Sentence = when (proposed) {
        is Proposed.Hire -> say(R.string.hire_proposes, calledFonso(head))
        is Proposed.Retire -> say(R.string.retire_proposes, calledFonso(head), calledFonso(proposed.toRetire.name))
    }

    /** The heading above the reason, which is the Fonso's own. */
    fun reason(head: String?): Sentence = say(R.string.hire_reason, calledFonso(head))

    /** Where it would work: a project by its name, or "Harbour workspace". Null when nobody knows the name. */
    fun place(hire: ToHire): Sentence? = place(hire.place?.name, hire.isWorkspace)

    fun place(retire: ToRetire): Sentence? = place(retire.atWork.place, retire.atWork.isWorkspace)

    private fun place(name: String?, isWorkspace: Boolean): Sentence? =
        nameOf(name)?.let { say(if (isWorkspace) R.string.hire_workspace else R.string.name_alone, it) }

    fun reportsTo(name: String?): Sentence? = nameOf(name)?.let { say(R.string.hire_reports_to, it) }

    /** "Known as @issue-triage". Null when that is its name anyway. */
    fun knownAs(hire: ToHire): Sentence? = nameOf(hire.knownAs)?.let { say(R.string.hire_known_as, it) }

    /** The persona: its title, or that Juniper has written a new one. */
    fun persona(persona: PersonaShown, hire: ToHire, head: String?): Sentence = when (persona) {
        is PersonaShown.Known -> {
            val name = calledPersona(persona.persona.name)
            nameOf(persona.version)?.let { say(R.string.hire_persona_version, name, it) } ?: say(R.string.name_alone, name)
        }
        is PersonaShown.Written -> {
            val workspace = nameOf(hire.place?.name)?.takeIf { hire.isWorkspace }
            workspace?.let { say(R.string.hire_persona_new_in, calledFonso(head), it) } ?: say(R.string.hire_persona_new_unknown, calledFonso(head))
        }
    }

    /** "Built on Software head", below a written persona. */
    fun basedOn(written: Written): Sentence? = nameOf(written.basedOn)?.let { say(R.string.hire_built_on, it) }

    /** "Brings 4 capabilities, 1 flow and 2 skills". Null when it brings nothing. */
    fun brings(parts: List<Part>): Sentence? {
        val counted = PartKind.entries.map { kind -> kind to parts.count { it.kind == kind }.toLong() }.filter { it.second > 0 }
        return listed(counted.map { (kind, many) -> Filling.Words(count(kindOf(kind), many)) })?.let { say(R.string.hire_brings, it) }
    }

    private fun kindOf(kind: PartKind): Int = when (kind) {
        PartKind.Capability -> R.plurals.part_capabilities
        PartKind.Flow -> R.plurals.part_flows
        PartKind.Skill -> R.plurals.part_skills
        PartKind.Option -> R.plurals.part_options
    }

    /**
     * "Code reading: off". The computer names the thing. Where it has no name, its technical one stands there, so that a person can
     * judge every change.
     */
    fun change(change: Change): Sentence {
        val line = if (!change.on) R.string.hire_change_off else when (change.delivery) {
            Delivery.Direct -> R.string.hire_change_direct
            Delivery.Pinned -> R.string.hire_change_pinned
            Delivery.Search -> R.string.hire_change_search
            null -> R.string.hire_change_on
        }
        return say(line, nameOf(change.title) ?: words(R.string.hire_a_change))
    }

    /** "2 changes from the persona's defaults", above the changes. The ones that can't be shown count, too. Null when there are none. */
    fun changed(hire: ToHire): Sentence? = (hire.changes.size + hire.hidden).takeIf { it > 0 }?.let { count(R.plurals.hire_changes, it) }

    /** What stands below the changes: that there are none, or that some can't be shown. Null when all of them are there. */
    fun changes(hire: ToHire): Sentence? = when {
        hire.hidden > 0 -> count(R.plurals.hire_hidden, hire.hidden)
        hire.changes.isEmpty() -> say(R.string.hire_defaults)
        else -> null
    }

    /** The program that it runs on. */
    fun runner(hire: ToHire): Sentence? = hire.runner?.let { say(R.string.name_alone, nameOf(it.name) ?: words(R.string.hire_other_runner)) }

    /** Its model. Null when nobody knows the name. */
    fun model(hire: ToHire): Sentence? = nameOf(hire.model?.name)?.let { say(R.string.name_alone, it) }

    /** Why there's no "Hire". Null when there is. */
    fun cannot(hire: ToHire, computer: ComputerName?): Sentence? = when (val can = hire.canHire) {
        Allowed.Yes -> null
        is Allowed.No -> cannotWhy(can.why, computer)
    }

    private fun cannotWhy(why: CannotHire, computer: ComputerName?): Sentence = when (why) {
        CannotHire.HasChoices -> say(R.string.hire_has_choices)
        CannotHire.NotAllShown -> say(R.string.hire_not_all_shown)
        CannotHire.StillReading -> say(R.string.hire_still_reading)
        CannotHire.NotOffered -> computer?.let { say(R.string.hire_not_offered, it.calledComputer()) } ?: say(R.string.hire_not_offered_unknown)
    }

    /** What retiring means, or that it can't be done here or not yet. It stands above the button. */
    fun retiring(retire: ToRetire): Sentence = when {
        retire.canRetire -> say(R.string.retire_permanent, calledFonso(retire.name))
        retire.isReading -> say(R.string.hire_still_reading)
        else -> say(R.string.retire_not_here, calledFonso(retire.name))
    }

    /** The yes. For a retirement it has to be held. */
    fun yes(proposed: Proposed): Sentence = when (proposed) {
        is Proposed.Hire -> say(R.string.hire_button, calledFonso(proposed.toHire.name))
        is Proposed.Retire -> say(R.string.retire_hold, calledFonso(proposed.toRetire.name))
    }

    /** "Tell Juniper why (optional)", in the field for a no. */
    fun tellWhy(head: String?): Sentence = say(R.string.hire_tell_why, calledFonso(head))

    /** How it has ended, and what there is all the same. Null while it waits for the person. */
    fun ended(page: ProposalPage, computer: ComputerName?): Heading? {
        val ended = page.ended ?: return null
        val (name, hire) = when (val proposed = page.proposed) {
            is Proposed.Hire -> proposed.toHire.name to proposed.toHire
            is Proposed.Retire -> proposed.toRetire.name to null
        }
        val who = calledFonso(name)
        return when (ended) {
            Ended.UnderWay -> Heading(say(if (hire != null) R.string.hire_under_way else R.string.retire_under_way, calledFonso(name)))
            is Ended.Hired -> Heading(say(R.string.hire_done, who))
            is Ended.Declined -> Heading(say(R.string.proposal_declined))
            is Ended.Stopped -> Heading(
                say(R.string.hire_stopped, Filling.Words(stopped(ended.code, name, hire, computer))),
                ended.there?.second?.let { say(exists(it), who) },
            )
            Ended.Retired -> Heading(say(R.string.retire_done, who))
            Ended.WasMerged -> Heading(say(R.string.retire_merged, who))
            is Ended.HasReports -> {
                val names = ended.names.mapNotNull(::nameOf).reduceOrNull<Filling, Filling> { all, next -> words(R.string.list_comma, all, next) }
                Heading(if (names == null) say(R.string.retire_has_reports, who) else say(R.string.retire_has_reports_named, who, names))
            }
            Ended.NotRetired -> Heading(say(R.string.retire_not, who))
            Ended.Closed -> Heading(say(R.string.cant_not_open))
        }
    }

    private fun exists(exists: Exists): Int = when (exists) {
        Exists.WithoutAChat -> R.string.hire_exists_no_chat
        Exists.WithItsChat -> R.string.hire_exists_chat
        Exists.Somehow -> R.string.hire_exists
    }

    /** Why a hire has stopped. A computer can have new codes at any time, and then it's only said that it didn't work. */
    /** Why a hire has stopped. A computer can have new codes at any time, and then it's only said that it didn't work. */
    private fun stopped(code: String, name: String, hire: ToHire?, computer: ComputerName?): Sentence = reasonFor(
        Reason(code, false),
        calledFonso(name),
        calledProgram(hire?.runner?.name),
        calledModel(hire?.model?.name),
        nameOf(hire?.reportsTo?.name),
        computer,
    )

    /** The reason for a code of a hire, whether on a proposal or on the page of a hire from this phone. */
    /** @property program null when it has no name that this version knows, and the same with [head]. */
    private fun reasonFor(reason: Reason, who: Filling, program: Filling?, model: Filling, head: Filling?, computer: ComputerName?): Sentence = when (reason.code) {
        "caller_not_admitted" -> say(R.string.hire_not_offered, computer.calledComputer())
        "folder_missing" -> say(R.string.hire_why_folder_missing, computer.calledComputer())
        "folder_not_on_this_computer" -> say(R.string.hire_why_folder_elsewhere, computer.calledComputer())
        "folder_not_approved" -> say(R.string.hire_why_folder_not_approved)
        "harness_not_supported" -> program?.let { say(R.string.hire_why_harness, it) } ?: say(R.string.hire_why_harness_unknown)
        "hire_catalog_pick_required" -> say(R.string.hire_has_choices)
        "identity_key_conflict" -> say(R.string.hire_why_clash)
        "identity_pending" -> say(R.string.hire_why_name_pending, who)
        "identity_refused" -> if (reason.nameTaken) say(R.string.hire_why_name_taken) else say(R.string.hire_why_name_refused, who)
        "name_conflict" -> say(R.string.hire_why_name_taken)
        "invalid_params" -> say(R.string.hire_why_unreadable)
        "invalid_supervisor" -> say(R.string.hire_why_supervisor)
        "model_not_offered" -> program?.let { say(R.string.hire_why_model, it, model) } ?: say(R.string.hire_why_model_unknown, model)
        "persona_failed" -> say(R.string.hire_why_persona)
        "persona_not_head_persona" -> say(R.string.hire_why_not_head)
        "placement_taken" -> say(R.string.hire_why_taken)
        "project_has_no_head" -> say(R.string.hire_why_no_head)
        "project_unknown" -> say(R.string.hire_why_project_unknown, computer.calledComputer())
        "proposal_not_open" -> say(R.string.hire_why_not_open)
        "purpose_required" -> say(R.string.hire_why_purpose)
        "request_key_conflict", "request_key_reserved" -> say(R.string.hire_why_again)
        "runner_unsupported" -> program?.let { say(R.string.hire_why_cant_run, it, model) } ?: say(R.string.hire_why_cant_run_unknown, model)
        "start_failed" -> say(R.string.hire_why_chat)
        "rootless_workspace_unavailable" -> say(R.string.hire_why_own_folder, computer.calledComputer())
        "store_error" -> say(R.string.hire_why_store)
        "note_failed" -> say(R.string.hire_why_note)
        "notice_failed" -> head?.let { say(R.string.hire_why_notice, it) } ?: say(R.string.hire_why_notice_unknown)
        "unknown_op" -> say(R.string.hire_why_reports, computer.calledComputer())
        "placement_root_changed" -> say(R.string.hire_why_folders_changed)
        "supervisor_cycle" -> say(R.string.hire_why_loop)
        "workspace_head_hierarchy_unavailable" -> say(R.string.hire_why_hierarchy)
        "workspace_root_not_approved" -> say(R.string.hire_why_workspace_not_approved)
        "workspace_root_not_on_this_computer" -> say(R.string.hire_why_workspace_elsewhere)
        "workspace_root_unset" -> say(R.string.hire_why_workspace_unset)
        "hire_abandoned" -> say(R.string.hire_why_abandoned)
        else -> say(R.string.hire_why_other)
    }

    // ---- Hiring from this phone: where the new Fonso works ----

    /** What the row "Project" of the form has: the project's name, "All of Harbour" for the head of a workspace, or "Pick a project". */
    fun projectNow(form: FormPage): Sentence {
        val place = form.place ?: return say(R.string.hire_pick_project)
        return when (place.kind) {
            is PlaceKind.Project -> say(R.string.name_alone, calledProject(place.name))
            is PlaceKind.Workspace -> say(R.string.hire_all_projects, calledWorkspace(place.name))
            is PlaceKind.New -> say(R.string.budget_no_project)
        }
    }

    /** What the row "Workspace" has. Null when nobody knows to which one the project belongs. Then there's no such row. */
    fun workspaceNow(workspace: InWorkspace?): Sentence? = when (workspace) {
        null -> say(R.string.hire_pick_workspace)
        InWorkspace.Unknown -> null
        InWorkspace.Nowhere -> say(R.string.hire_no_workspace)
        is InWorkspace.In -> say(R.string.name_alone, calledWorkspace(workspace.name))
    }

    fun computerName(name: ComputerName?): Sentence = say(R.string.name_alone, name.calledComputer())

    /** "It works in ~/harbour on Studio." Null without a place, and when nobody knows the folder. */
    fun worksIn(form: FormPage): Sentence? {
        val place = form.place ?: return null
        val folders = listed(form.folders.distinct().mapNotNull(::folderOf))
        return when {
            folders != null -> say(R.string.hire_works_on, folders, form.computer.calledComputer())
            place.hasOwnFolder -> say(R.string.hire_own_folder, form.computer.calledComputer())
            else -> null
        }
    }

    /** In place of the rows of a list: nothing fits what is typed, or there's nothing at all. */
    fun nothingThere(typed: String): Sentence = quoted(typed)?.let { say(R.string.hire_no_match, it) } ?: say(R.string.profile_no_places)

    /** Why the places of one computer are missing or it has no rows at all. Null when its places are here and it can hire. */
    fun computerPlaceNote(row: ComputerOfPlaces): Sentence? {
        if (row.cannotHire) return say(R.string.hire_not_offered, row.name.calledComputer())
        return when (row.read) {
            ReadNow.Yes -> null
            ReadNow.NotYet -> say(R.string.hire_places_reading, row.name.calledComputer())
            ReadNow.NotRead -> say(R.string.hire_places_not_read, row.name.calledComputer())
            ReadNow.NotOffered -> say(R.string.hire_places_not_offered, row.name.calledComputer())
            ReadNow.Away -> say(R.string.hire_places_away, row.name.calledComputer())
        }
    }

    // ---- The form ----

    /** The label of a field in which the person types. */
    fun field(field: Field): Sentence = when (field) {
        Field.Purpose -> say(R.string.hire_charge_question)
        Field.Name -> say(R.string.hire_name)
    }

    /** "Known as @issue-triage" on the form. Null when it isn't there or is the name anyway. */
    fun knownAs(form: FormPage): Sentence? = nameOf(form.knownAs)?.let { say(R.string.hire_known_as, it) }

    /** The persona chosen on the form: its title, or "Fonso" for the built-in default. An id with a slash is marked as a quote. */
    fun personaTitle(persona: PersonaNow): Sentence = persona.title?.let(::nameOrQuoted) ?: say(R.string.fonso)

    /** The title of a persona in the choice list. */
    fun personaTitle(choice: PersonaChoice): Sentence = nameOrQuoted(choice.title)

    /** The title of the proposal's persona where it stands as a choice of its own. Null when it is among the other choices. */
    fun proposedPersonaTitle(proposed: String?): Sentence? = proposed?.let(::nameOrQuoted)

    /** What a persona in the choice says about itself, as its own words. */
    fun personaSummary(choice: PersonaChoice): Line? = own(choice.description)

    /** Where a persona comes from: "Built in." or "From @publisher.". Null when that isn't worth a line. */
    fun personaFrom(from: From?): Sentence? = when (from) {
        null -> null
        From.BuiltIn -> say(R.string.hire_built_in_dot)
        is From.Publisher -> say(R.string.hire_from_publisher, placeName(from.name))
    }

    /** "24 capabilities, 3 flows, 2 skills" on the form. Null until the counts are known whole. */
    fun madeOf(madeOf: MadeOf?): Sentence? {
        madeOf ?: return null
        val counts = listOfNotNull(
            count(R.plurals.part_capabilities, madeOf.capabilities),
            count(R.plurals.part_flows, madeOf.flows),
            // Not every computer can count them, and then nothing is said of them.
            madeOf.skills?.let { count(R.plurals.part_skills, it) },
        )
        return counts.reduceRight { one, rest -> say(R.string.list_comma, Filling.Words(one), Filling.Words(rest)) }
    }

    /** The proposal's changes that still go with this form. They stand one by one as "Code search: off". */
    fun formChanges(form: FormPage): List<Sentence> = form.changes.map(::change)

    /** Whom the new Fonso reports to: "You", or a Fonso. Null while no place is picked, because the place says it. */
    fun reportsToNow(form: FormPage): Sentence? = when (val kind = form.place?.kind) {
        null -> null
        is PlaceKind.Project -> kind.head?.let { fonsoName(it.name) } ?: say(R.string.talk_you)
        is PlaceKind.New -> say(R.string.talk_you)
        is PlaceKind.Workspace -> {
            val now = form.reportsTo?.now
            if (now == null) say(R.string.talk_you) else fonsoName(form.reportsTo?.heads?.find { it.fonso == now }?.name)
        }
    }

    /** A Fonso in the choice of whom to report to. */
    fun headChoice(head: Asker): Sentence = fonsoName(head.name)

    fun runnerName(runner: Runner): Sentence = say(R.string.name_alone, nameOf(runner.name) ?: Filling.Name("…"))

    /** The runner chosen on the form. Null when none is marked chosen. */
    fun chosenRunner(form: FormPage): Sentence? = form.runners.firstOrNull { it.isChosen }?.let { runnerName(it.runner) }

    /** "Only models Model Runner can run are listed." Null when no runner is chosen. */
    fun runnerNote(form: FormPage): Sentence? {
        val runner = form.runners.firstOrNull { it.isChosen }?.runner ?: return null
        return say(R.string.hire_only_models, nameOf(runner.name) ?: Filling.Name("…"))
    }

    /** Why the model list of the chosen runner is empty (HiringAt.Form.models), or null once its models are listed. */
    fun modelsNote(read: ReadNow, computer: ComputerName? = null): Sentence? = when (read) {
        ReadNow.Yes -> null
        ReadNow.NotYet -> say(R.string.setup_models_reading)
        ReadNow.NotRead -> say(R.string.setup_models_failed)
        ReadNow.NotOffered -> say(R.string.hire_models_not_offered, computer.calledComputer())
        ReadNow.Away -> say(R.string.hire_models_away, computer.calledComputer())
    }

    /** Why the chosen runner has no model on this computer. Null when it has some, or when nobody knows. */
    fun noModels(form: FormPage): Sentence? =
        form.modelsEmpty?.let { why -> SetupWords.noModels(why, form.runners.firstOrNull { it.isChosen }?.runner?.name, form.computer) }

    /** The name of a model in the choice. */
    fun modelTitle(model: Model): Sentence = nameOrQuoted(model.name)

    /** What a model says about itself, when a computer ever sends a line for it. */
    fun modelNote(model: Model): Line? = own(model.note)

    /** The model chosen on the form, by its name or word. Null when none is chosen yet. */
    fun chosenModel(form: FormPage): Sentence? = form.model?.let(::nameOrQuoted)

    /** Why "Hire" can't be tapped yet. */
    fun cannotYet(why: NotYet, most: Long): Sentence = when (why) {
        NotYet.PlaceMissing -> say(R.string.hire_pick_project)
        NotYet.WorkspaceMissing -> say(R.string.hire_pick_workspace)
        NotYet.ProjectName -> say(R.string.hire_why_other)
        NotYet.NameMissing -> say(R.string.hire_name_missing)
        NotYet.NameTooLong -> count(R.plurals.hire_name_long, most)
        NotYet.PurposeMissing -> say(R.string.hire_why_purpose)
        NotYet.PurposeTooLong -> say(R.string.problem_too_long, number(most))
        NotYet.ModelMissing -> say(R.string.hire_model_missing)
        NotYet.PictureMissing -> say(R.string.hire_picture_missing)
        NotYet.ProposalMissing, NotYet.Checking -> say(R.string.standing_not_read)
        NotYet.Hiring -> say(R.string.hire_hiring_open)
    }

    /** A project request uses the same service error words as the hire that would have followed it. */
    fun registerRefused(code: String, form: FormPage): Sentence = reasonFor(
        Reason(code, false), calledFonso(form.name.text.text),
        runnerFilling(form.runners.firstOrNull { it.isChosen }?.runner?.name.orEmpty()),
        calledModel(form.model.orEmpty()), null, form.computer,
    )

    /**
     * The name of a kind of creature. A newer drawing library can have one without a word here. Then its own name is made readable:
     * "creature.small-robots" is "Small robots".
     */
    fun look(kind: String): Sentence = when (kind) {
        "creature.wild" -> say(R.string.hire_look_wild)
        "creature.wild-plus" -> say(R.string.hire_look_wild_plus)
        "creature.sprouts" -> say(R.string.hire_look_sprouts)
        "creature.pixel-critters" -> say(R.string.hire_look_pixel_critters)
        "creature.knitted-toys" -> say(R.string.hire_look_knitted_toys)
        "creature.small-robots" -> say(R.string.hire_look_small_robots)
        "creature.drawn-heads" -> say(R.string.hire_look_drawn_heads)
        "creature.folded-paper" -> say(R.string.hire_look_folded_paper)
        else -> {
            val name = kind.substringAfterLast('.').split('-', '_').filter(String::isNotBlank).joinToString(" ").ifEmpty { kind }
            say(R.string.name_alone, Filling.Name(name.replaceFirstChar(Char::uppercaseChar)))
        }
    }

    /** The button that hires: "Hire Harbour-letters", or "Hire" while the name is empty. */
    fun hireButton(form: FormPage): Sentence {
        val name = form.name.text.text.trim()
        return if (name.isEmpty()) say(R.string.hire_button_alone) else say(R.string.hire_button, nameOf(name.takeIf { '/' !in it }) ?: Filling.Name("…"))
    }

    // ---- "Change first…", before its form can open ----

    /** Why the form of a proposal isn't open. One sentence, with the general words of the proposal for a state it doesn't know. */
    fun proposalNow(proposal: ProposalNow, computer: ComputerName? = null): Sentence = when (proposal) {
        is ProposalNow.Reading -> when (proposal.now) {
            ReadNow.Yes, ReadNow.NotYet -> say(R.string.hire_proposal_reading)
            ReadNow.NotRead -> say(R.string.hire_proposal_not_read)
            ReadNow.NotOffered -> say(R.string.hire_proposal_not_offered)
            ReadNow.Away -> say(R.string.hire_proposal_away)
        }
        is ProposalNow.Over -> overEnded(proposal.ended)
        is ProposalNow.Cannot -> cannotWhy(proposal.why, computer)
        ProposalNow.NotAHire -> say(R.string.hire_proposal_not_a_hire)
    }

    private fun overEnded(ended: Ended): Sentence = when (ended) {
        Ended.UnderWay -> say(R.string.hire_under_way, calledFonso(null))
        is Ended.Hired -> say(R.string.hire_done, calledFonso(null))
        is Ended.Declined -> say(R.string.proposal_declined)
        is Ended.Stopped -> say(R.string.hire_stopped, Filling.Words(stopped(ended.code, "", null, null)))
        Ended.Retired -> say(R.string.retire_done, calledFonso(null))
        Ended.WasMerged -> say(R.string.retire_merged, calledFonso(null))
        is Ended.HasReports -> say(R.string.retire_has_reports, calledFonso(null))
        Ended.NotRetired -> say(R.string.retire_not, calledFonso(null))
        Ended.Closed -> say(R.string.cant_not_open)
    }

    // ---- What became of a hire from this phone ----

    /** "Hiring Harbour-letters", above the four steps. */
    fun hireTitle(page: HirePage): Sentence = say(R.string.hire_under_way, nameOf(page.name) ?: Filling.Name("…"))

    /** The four steps in their order, with how each stands. Empty when nothing can be said about them yet. */
    fun steps(page: HirePage): List<HireStep> {
        val marks = page.steps ?: return emptyList()
        val titles = listOf(
            say(R.string.hire_step_make, nameOf(page.name) ?: Filling.Name("…")),
            say(R.string.hire_step_persona),
            runnerFilling(page.runner.name)?.let { say(R.string.hire_step_start, it) } ?: say(R.string.hire_step_start_unknown),
            say(R.string.hire_step_tell),
        )
        return titles.zip(marks.take(titles.size)) { text, mark -> HireStep(text, mark) }
    }

    /** What a mark on a step says to somebody who listens. */
    fun mark(mark: Mark): Sentence = when (mark) {
        Mark.Waits -> say(R.string.room_not_begun)
        Mark.Runs -> say(R.string.details_running)
        Mark.Done -> say(R.string.done)
        Mark.Failed -> say(R.string.step_said_failed)
    }

    /** The line about the hire as a whole: still going, why it failed, what couldn't be written. Null when it is simply hired. */
    fun said(page: HirePage, computer: ComputerName?): Sentence? = when (val said = page.said) {
        null -> null
        Said.ClosingIsFine -> say(R.string.hire_closing_fine)
        is Said.Reason -> reasonFor(
            said.reason,
            calledFonso(page.name),
            runnerFilling(page.runner.name),
            calledModel(page.model.name),
            nameOf(page.head?.name),
            computer,
        )
        Said.Lost -> say(R.string.hire_lost_answer)
        Said.Unreadable -> say(R.string.hire_why_other)
        is Said.NotStored -> say(if (said.full) R.string.hire_not_stored_full else R.string.hire_not_stored_write)
    }

    /** "Harbour-letters exists, with no chat yet." and its two sisters. Null when the computer hasn't said a Fonso is there. */
    fun stillThere(page: HirePage): Sentence? = page.exists?.let { say(exists(it), nameOf(page.name) ?: Filling.Name("…")) }

    /** A refusal that belongs beside the name when the same form is shown again. */
    fun nameWasTaken(page: HirePage): Boolean = (page.said as? Said.Reason)?.reason?.let {
        it.code == "name_conflict" || it.code == "identity_refused" && it.nameTaken
    } == true

    /** That the hire is waiting for its computer and goes on by itself. Null when there is a session with it. */
    fun waitsForComputer(page: HirePage, computer: ComputerName?): Sentence? =
        if (page.waitsForComputer) say(R.string.hire_wait_computer, computer.calledComputer()) else null

    /** "Open Harbour-letters", when the new Fonso can be opened from this page. Null otherwise. */
    fun openButton(page: HirePage): Sentence? =
        page.offers.open?.let { say(R.string.hire_open, nameOf(page.name) ?: Filling.Name("…")) }

    /** The row on the form for a hire that isn't over, or whose end nobody has seen. */
    fun hireRowNote(hire: HireOf): Sentence =
        if (!hire.page.rests) hireTitle(hire.page) else say(R.string.name_alone, nameOf(hire.page.name) ?: Filling.Name("…"))

    /** The core names each program that this version knows. */
    private fun runnerFilling(name: String?): Filling? = nameOf(name)

    private fun placeName(text: String?): Filling = nameOf(text?.takeIf { '/' !in it }) ?: Filling.Name("…")

    private fun nameOrQuoted(text: String): Sentence =
        if ('/' in text) say(R.string.quoted, marked(text)) else say(R.string.name_alone, nameOf(text) ?: Filling.Name("…"))
}

/** One of the four steps of a hire: its words, and the mark of how far it is. */
data class HireStep(val text: Sentence, val mark: Mark)
