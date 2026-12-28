package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.PersonaSource
import io.cortexkit.alfonso.bridge.features.NameOfModel
import io.cortexkit.alfonso.bridge.programs.ModelsWhy
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.setup.ApplyButton
import io.cortexkit.alfonso.bridge.setup.Begins
import io.cortexkit.alfonso.bridge.setup.Change
import io.cortexkit.alfonso.bridge.setup.Harness
import io.cortexkit.alfonso.bridge.setup.History
import io.cortexkit.alfonso.bridge.setup.Known
import io.cortexkit.alfonso.bridge.setup.Line as DiffLine
import io.cortexkit.alfonso.bridge.setup.Member
import io.cortexkit.alfonso.bridge.setup.Model
import io.cortexkit.alfonso.bridge.setup.ModelList
import io.cortexkit.alfonso.bridge.setup.MoveCard
import io.cortexkit.alfonso.bridge.setup.MoveQuestion
import io.cortexkit.alfonso.bridge.setup.MoveSheet
import io.cortexkit.alfonso.bridge.setup.MoveState
import io.cortexkit.alfonso.bridge.setup.Offered
import io.cortexkit.alfonso.bridge.setup.OnItsWay
import io.cortexkit.alfonso.bridge.setup.Page as SetupCorePage
import io.cortexkit.alfonso.bridge.setup.Place as SetupPlace
import io.cortexkit.alfonso.bridge.setup.Plan
import io.cortexkit.alfonso.bridge.setup.PlanChanges
import io.cortexkit.alfonso.bridge.setup.PlanNews
import io.cortexkit.alfonso.bridge.setup.PlanRow
import io.cortexkit.alfonso.bridge.setup.PlanSheet
import io.cortexkit.alfonso.bridge.setup.Quiet
import io.cortexkit.alfonso.bridge.setup.QuietKind
import io.cortexkit.alfonso.bridge.setup.QuietRow
import io.cortexkit.alfonso.bridge.setup.Refusal
import io.cortexkit.alfonso.bridge.setup.ReportsTo
import io.cortexkit.alfonso.bridge.setup.Role
import io.cortexkit.alfonso.bridge.setup.Sign
import io.cortexkit.alfonso.bridge.setup.Start
import io.cortexkit.alfonso.bridge.setup.StartState
import io.cortexkit.alfonso.bridge.setup.Step
import io.cortexkit.alfonso.bridge.setup.StepName
import io.cortexkit.alfonso.bridge.setup.StepState
import io.cortexkit.alfonso.bridge.setup.StopNews
import io.cortexkit.alfonso.bridge.setup.Target
import io.cortexkit.alfonso.bridge.setup.Team
import io.cortexkit.alfonso.bridge.setup.TextChange
import io.cortexkit.alfonso.bridge.setup.TextPart
import io.cortexkit.alfonso.bridge.setup.ToolChange
import io.cortexkit.alfonso.bridge.setup.Trouble
import io.cortexkit.alfonso.bridge.setup.Until
import io.cortexkit.alfonso.bridge.setup.WaitsFor
import io.cortexkit.alfonso.bridge.setup.WayBack
import io.cortexkit.alfonso.bridge.setup.WhyNot

/**
 * The words for the page behind a chat: the tabs "Team" and "Setup", the sheet of a new plan, a move to another harness,
 * and "Do not disturb" and "Sleep". The tab "Context" has [ContextWords].
 *
 * Names of projects, workspaces and Fonsos stand as names. Purposes, the computer's notices about a move, tool names and
 * changed texts are somebody else's words: they come as [Line.Own] or in [Filling.Quoted], never as words of the app.
 */
object SetupWords {

    /** The name of a tab. Null for the chat itself and for the panel beside its field, which have no tab row. */
    fun tab(place: SetupPlace): Sentence? = when (place) {
        SetupPlace.Team -> say(R.string.setup_tab_team)
        SetupPlace.Setup -> say(R.string.setup_tab_setup)
        SetupPlace.Context -> say(R.string.ask_context)
        SetupPlace.Chat, SetupPlace.Panel -> null
    }

    /** "Claude Opus 5.6 · Anthropic", under the Fonso's name at the top of the page. Null when no model is known. */
    fun modelLine(model: Model?, models: List<NameOfModel>): Sentence? {
        model ?: return null
        return say(R.string.parts, modelFilling(model, models), providerFilling(model.provider))
    }

    /**
     * What to say when the first reading isn't current: that the computer doesn't share it, when they were last read, or
     * that its computer isn't answering. Null while the page shows its skeleton ([isStarting], or nothing of it yet).
     */
    fun detailsNote(page: SetupCorePage?, isStarting: Boolean, computer: ComputerName?, now: Long, clock: Clock): Timed? {
        if (isStarting || page == null) return null
        return when (page.details) {
            Known.NotOffered -> Timed(say(R.string.setup_details_not_offered, computer.calledComputer()), null)
            Known.NotYet -> staleNote(page, now, clock)
            Known.Failed -> staleNote(page, now, clock) ?: Timed(say(R.string.setup_computer_away, computer.calledComputer()), null)
            Known.Yes -> staleNote(page, now, clock)
        }
    }

    private fun staleNote(page: SetupCorePage, now: Long, clock: Clock): Timed? {
        val at = page.readAt
        if (page.isCurrent || at == null) return null
        val written = clock.near(at, now)
        return Timed(say(R.string.context_as_of, Filling.Time(written.text)), written.changesAt)
    }

    // ---- Team ----

    /** What the Fonso is in charge of, in the words of whoever hired it. Null when it has no purpose on the page. */
    fun purpose(team: Team): Line? = own(team.purpose)

    /** Whom a Fonso reports to: "You", or the Fonso's name. */
    fun reportsTo(reportsTo: ReportsTo): Sentence = when (reportsTo) {
        ReportsTo.You -> say(R.string.talk_you)
        is ReportsTo.Fonso -> fonsoName(reportsTo.member.name)
    }

    /** Below the card "Reports to": "Change it on studio.", or "Change it on its computer." when the computer has no name. */
    fun changeReportsTo(computer: ComputerName?): Sentence =
        if (nameOf(computer?.name) != null) say(R.string.setup_change_on, computer.calledComputer()) else say(R.string.setup_change_on_its)

    fun memberName(member: Member): Sentence = fonsoName(member.name)

    fun role(role: Role): Sentence = when (role) {
        Role.Head -> say(R.string.setup_role_head)
        is Role.HeadOfProject -> say(R.string.setup_role_head_of_project, nameFilling(role.name))
        Role.WorkspaceHead -> say(R.string.setup_role_workspace_head)
        is Role.HeadOfWorkspace -> say(R.string.setup_role_head_of_workspace, nameFilling(role.name))
    }

    /** What stands under a member's name: its role if there is one, else what it is in charge of as its own words. */
    fun memberSubtitle(member: Member): Line? = member.role?.let { Line.Ours(role(it)) } ?: own(member.purpose)

    /** The small sign at a member's face, in words for somebody who listens. */
    fun sign(sign: Sign): Sentence = when (sign) {
        Sign.DoNotDisturb -> say(R.string.quiet_do_not_disturb)
        Sign.Asleep -> say(R.string.quiet_asleep)
    }

    /** Below "Workspace memory": "Context and Memory Manager keeps it for the Harbour workspace". Null when no name is known. */
    fun workspaceMemory(workspace: String?): Sentence? = workspace?.let { say(R.string.setup_workspace_memory_text, nameFilling(it)) }

    /** The last row of a workspace head's reports: "Hire under Tally…". */
    fun hireUnder(head: String?): Sentence = say(R.string.setup_hire_under, calledFonso(head))

    // ---- The Setup tab's rows ----

    /** The value of "Harness": its name, or the computer's name for it, or "another harness". Null when no harness is known. */
    fun harness(harness: Harness?): Sentence? = harness?.let { say(R.string.name_alone, harnessFilling(it)) }

    /** The value of "Model": the name the page has for it, else its word. Null when no model is known. */
    fun model(model: Model?, models: List<NameOfModel>): Sentence? = model?.let { say(R.string.name_alone, modelFilling(it, models)) }

    /** The value of "New plan": "Waiting" or "Internal changes". */
    fun planRow(row: PlanRow): Sentence = when (row) {
        PlanRow.Waits -> say(R.string.bead_waits)
        PlanRow.Internal -> say(R.string.setup_plan_row_internal)
    }

    /** "studio isn’t answering." */
    fun computerAway(computer: ComputerName?): Sentence = say(R.string.setup_computer_away, computer.calledComputer())

    /** "SWE head · Built in", below "Persona". Null when the computer says nothing about it. */
    fun persona(persona: PersonaInfo?): Sentence? {
        val from = when (val source = persona?.source) {
            null -> null
            PersonaSource.BuiltIn -> words(R.string.makeup_built_in)
            PersonaSource.Workspace -> words(R.string.scope_workspace)
            is PersonaSource.Package -> nameOf(source.name)?.let { name -> nameOf(source.version)?.let { words(R.string.hire_persona_version, name, it) } ?: name }
        }
        val title = nameOf(persona?.title)
        return if (title != null && from != null) say(R.string.parts, title, from) else (title ?: from)?.let { say(R.string.name_alone, it) }
    }

    /** What to say about the harnesses to move to while they aren't here. Null when they are here or the page is starting. */
    fun targetsNote(targets: Known, isStarting: Boolean, computer: ComputerName?): Sentence? {
        if (isStarting) return null
        return when (targets) {
            Known.Yes -> null
            Known.NotYet -> say(R.string.setup_targets_reading)
            Known.Failed -> say(R.string.setup_targets_failed)
            Known.NotOffered -> say(R.string.setup_targets_not_offered, computer.calledComputer())
        }
    }

    /** How the last yes to a move stands before there is a move. Null when there is no such yes to talk about. */
    fun startLine(start: Start?, fonso: String?, computer: ComputerName?): Sentence? {
        val s = start ?: return null
        return when (val state = s.state) {
            is StartState.OnItsWay -> when (state.onItsWay) {
                OnItsWay.Sending -> say(R.string.setup_move_starting, harnessFilling(s.to))
                OnItsWay.Checking -> say(R.string.setup_checking_start, harnessFilling(s.to))
            }
            is StartState.Trouble -> trouble(state.trouble, TroubleWhere.MoveStart, s.to, null, fonso, computer)
        }
    }

    // ---- The sheet "New plan" ----

    /** "Juniper's next plan". */
    fun planSheetTitle(fonso: String?): Sentence = say(R.string.setup_plan_title, calledFonso(fonso))

    /** What a plan sheet says instead of a plan: reading, couldn't load, not offered, latest, nothing waits. Null for a waiting plan. */
    fun planSheetNote(sheet: PlanSheet?, fonso: String?, computer: ComputerName?): Sentence? = when (sheet) {
        null, is PlanSheet.Waits -> null
        PlanSheet.Reading -> say(R.string.makeup_reading)
        PlanSheet.Failed -> say(R.string.setup_plan_unreadable)
        PlanSheet.NotOffered -> say(R.string.setup_plan_not_offered, computer.calledComputer())
        PlanSheet.Latest -> say(R.string.setup_plan_latest, calledFonso(fonso))
        PlanSheet.NothingWaits -> say(R.string.setup_plan_nothing_waits)
    }

    /**
     * When a waiting plan begins by itself, in one or two sentences to read one after another. Null entries are never in the
     * list; an empty list means the computer said something about timing that this version doesn't know.
     */
    fun planIntro(plan: Plan, fonso: String?, now: Long, clock: Clock): List<Timed> {
        if (plan.tap == OnItsWay.Checking) return listOf(Timed(say(R.string.setup_plan_checking), null))
        return when (val begins = plan.begins) {
            null -> emptyList()
            is Begins.AtRebuild -> {
                val base = Timed(say(R.string.setup_plan_rebuild, calledFonso(fonso)), null)
                val also = begins.also ?: return listOf(base)
                val after = clock.point(also.after, now)
                val second = say(
                    if (also.atReduction) R.string.setup_plan_also_reduction else R.string.setup_plan_also_message,
                    Filling.Time(after.text),
                )
                listOf(base, Timed(second, after.changesAt))
            }
            Begins.AtReduction -> listOf(Timed(say(R.string.setup_plan_reduction, calledFonso(fonso)), null))
            Begins.CannotWait -> listOf(Timed(say(R.string.setup_plan_fallback, calledFonso(fonso)), null))
            is Begins.WithNextMessage -> if (begins.afterThisTurn) {
                listOf(Timed(say(R.string.setup_plan_after_turn, calledFonso(fonso)), null))
            } else {
                listOf(Timed(say(R.string.setup_plan_next_message, calledFonso(fonso)), null))
            }
        }
    }

    /** "This runner can’t wait for a context reduction." above the buttons. Null when it can wait or when that is already news. */
    fun planFootnote(plan: Plan): Sentence? = if (plan.cannotWait) say(R.string.setup_plan_cant_wait) else null

    /** The sentence about the cost of applying now. Stands while there are buttons to tap. */
    fun planCost(plan: Plan, fonso: String?): Sentence? =
        if (plan.buttons.isNotEmpty()) say(R.string.setup_plan_cost, calledFonso(fonso)) else null

    /** That thinking of earlier turns may be lost with the new tools. Null when that doesn't apply. */
    fun planThinking(plan: Plan, fonso: String?): Sentence? =
        if (plan.mayLoseThinking) say(R.string.setup_plan_thinking, calledFonso(fonso)) else null

    /** That nothing begins before this turn ends, while the Fonso works and there are buttons. Null otherwise. */
    fun planBusy(plan: Plan): Sentence? {
        if (!plan.isWorking || plan.buttons.isEmpty()) return null
        val onlyMessage = plan.buttons.singleOrNull() == ApplyButton.WithNextMessage
        return say(if (onlyMessage) R.string.setup_plan_busy_message else R.string.setup_plan_busy_now)
    }

    /** "Internal plan details changed." when there is nothing in the diff that the Fonso would see. */
    fun planInternal(plan: Plan): Sentence? = if (plan.isInternal) say(R.string.setup_plan_internal) else null

    /** What the last tap on a plan's button has to say. */
    fun planNews(news: PlanNews, fonso: String?, computer: ComputerName?): Sentence = when (news) {
        PlanNews.Replaced -> say(R.string.setup_plan_replaced)
        PlanNews.CannotWaitNow -> say(R.string.setup_plan_cant_wait_now)
        is PlanNews.Trouble -> trouble(news.trouble, TroubleWhere.Plan, null, null, fonso, computer)
    }

    /** The model before and after: "Claude Opus 5.5 → Claude Opus 5.6". Null when the model doesn't change. */
    fun planModelChange(plan: Plan, models: List<NameOfModel>): Sentence? =
        plan.changes.model?.let { (before, after) -> say(R.string.setup_model_change, modelFilling(before, models), modelFilling(after, models)) }

    /** Above the model that the Fonso has now: "What Juniper sees now". */
    fun seesNow(fonso: String?): Sentence = say(R.string.setup_plan_sees_now, calledFonso(fonso))

    /** A tool's name, as the computer calls it. */
    fun planToolTitle(tool: ToolChange): Line = Line.Own(tool.name)

    /** The service a changed tool or instruction belongs to, by its name when this app knows it. Null when none was named. */
    fun planModule(module: String?): Sentence? = module?.let { partName(it) }

    /** "Added", "Changed" or "Removed". */
    fun change(change: Change): Sentence = when (change) {
        Change.Added -> say(R.string.entry_added)
        Change.Changed -> say(R.string.entry_changed)
        Change.Removed -> say(R.string.entry_removed)
    }

    /** "Before", the old JSON, "After", the new JSON — only when the computer sent both. Otherwise an empty list. */
    fun planToolWords(tool: ToolChange): List<Line> {
        val (before, after) = tool.words ?: return emptyList()
        return listOf(
            Line.Ours(say(R.string.setup_before_label)),
            Line.Own(before),
            Line.Ours(say(R.string.setup_after_label)),
            Line.Own(after),
        )
    }

    /** Which part of the instructions changes: "Instructions for this Fonso", its own title as its own words, or "Instructions". */
    fun textPart(part: TextPart): Line = when (part) {
        TextPart.OfThisFonso -> Line.Ours(say(R.string.setup_head_instructions))
        is TextPart.Titled -> own(part.title) ?: Line.Ours(say(R.string.setup_instructions))
        TextPart.Other -> Line.Ours(say(R.string.setup_instructions))
    }

    /**
     * The changed lines, each with "− " or "+ " in front and in the look of somebody else's words, and at the end that only part
     * is shown if the computer cut it. When the computer didn't send the earlier version, says that instead.
     */
    fun textChangeLines(change: TextChange): List<Line> {
        val lines = change.lines ?: return listOf(Line.Ours(say(R.string.setup_earlier_missing)))
        val out = ArrayList<Line>(lines.size + 1)
        lines.forEach { line ->
            out += when (line) {
                is DiffLine.Before -> Line.Own("− ${line.text}")
                is DiffLine.After -> Line.Own("+ ${line.text}")
            }
        }
        if (change.isCut) out += Line.Ours(say(R.string.setup_partial_diff))
        return out
    }

    /** That the Fonso still uses the previous tools, instructions or both, while they differ in the plan. Null when nothing differs. */
    fun stillUsing(plan: Plan, fonso: String?): Sentence? {
        val tools = plan.changes.tools.isNotEmpty()
        val instructions = plan.changes.instructions.isNotEmpty()
        val resource = when {
            tools && instructions -> R.string.setup_still_using_both
            tools -> R.string.setup_still_using_tools
            instructions -> R.string.setup_still_using_instructions
            else -> return null
        }
        return say(resource, calledFonso(fonso))
    }

    fun applyButton(button: ApplyButton): Sentence = when (button) {
        ApplyButton.AtReduction -> say(R.string.setup_apply_reduction)
        ApplyButton.Now -> say(R.string.setup_apply_now)
        ApplyButton.WithNextMessage -> say(R.string.setup_apply_message)
    }

    // ---- The sheet "Move to another harness…" ----

    fun moveSheetTitle(sheet: MoveSheet, fonso: String?): Sentence = when (sheet) {
        is MoveSheet.Harnesses -> say(R.string.setup_move_open)
        is MoveSheet.Models -> say(R.string.name_alone, harnessFilling(sheet.to))
        is MoveSheet.Question -> moveQuestionTitle(sheet.question, fonso)
    }

    /** A line above or in place of the models or targets of a move sheet, while they aren't listed. Null when they are listed. */
    fun moveSheetLine(sheet: MoveSheet, computer: ComputerName? = null): Sentence? = when (sheet) {
        is MoveSheet.Harnesses, is MoveSheet.Question -> null
        is MoveSheet.Models -> modelsNote(sheet.models, sheet.to, computer)
    }

    /** "Reading models…", "The models could not be read yet.", or why there are none. Null once models are listed. */
    fun modelsNote(models: ModelList?, program: Harness? = null, computer: ComputerName? = null): Sentence? = when (models) {
        // OpenCode's program has "2" in its name, also when the computer calls the harness only "OpenCode".
        is ModelList.NothingToChoose -> noModels(
            models.why, program?.let { if (it.program == Program.OpenCode) words(R.string.program_opencode) else harnessFilling(it) }, computer,
        )
        null -> say(R.string.setup_models_reading)
        ModelList.Failed -> say(R.string.setup_models_failed)
        is ModelList.Models -> null
    }

    /** Why a program has no models on this computer. The same words belong to every list of models. */
    fun noModels(why: ModelsWhy, program: String?, computer: ComputerName?): Sentence = noModels(why, nameOf(program), computer)

    /** @param program its name. For the best known programs this app has one also when the computer says none. */
    private fun noModels(why: ModelsWhy, program: Filling?, computer: ComputerName?): Sentence = when (why) {
        // The same words as below a sign-in that needs it.
        is ModelsWhy.Program -> ProgramWords(computer).line(why.line)
        ModelsWhy.Pending -> say(R.string.models_pending, program ?: calledProgram(null))
        ModelsWhy.NoLoginFits -> say(R.string.models_no_login, program ?: calledProgram(null), computer.calledComputer())
        ModelsWhy.SwitchedOff -> say(R.string.models_switched_off, program ?: calledProgram(null), computer.calledComputer())
        ModelsWhy.KeysWithheld -> say(R.string.models_keys_withheld, computer.calledComputer())
    }

    /** The models of a chosen harness as choices in the sheet. Empty until they are here. */
    fun modelChoices(models: ModelList?, names: List<NameOfModel>): List<Sentence> =
        (models as? ModelList.Models)?.models.orEmpty().map { say(R.string.name_alone, modelFilling(it, names)) }

    /** The name of a target harness on the first page of the move sheet. */
    fun targetName(target: Target): Sentence = say(R.string.name_alone, harnessFilling(target.harness))

    /** Why a harness can't be chosen, under its name. Null when it can be chosen. */
    fun targetNote(target: Target, fonso: String?, computer: ComputerName?): Sentence? = when (val offer = target.offer) {
        is Offered.Yes -> null
        is Offered.No -> whyNot(offer.why, target.harness, fonso, computer)
    }

    /** The computer's own words about moving to a target that is offered, to show as they are. Null when there are none. */
    fun targetNotice(target: Target): Line? = (target.offer as? Offered.Yes)?.notice?.let(::own)

    private fun whyNot(why: WhyNot, harness: Harness, fonso: String?, computer: ComputerName?): Sentence = when (why) {
        WhyNot.RunsOnIt -> say(R.string.setup_move_already_runs, calledFonso(fonso), harnessFilling(harness))
        WhyNot.NotSupported -> say(R.string.setup_move_not_supported)
        is WhyNot.NotReady -> notReadyNote(why.services, computer)
        WhyNot.FonsoMoves -> say(R.string.setup_fonso_moves, calledFonso(fonso))
        WhyNot.HistoryCannotLeave -> say(R.string.setup_why_cannot_leave, calledFonso(fonso))
        WhyNot.HistoryCannotArrive -> say(R.string.setup_why_cannot_arrive, calledFonso(fonso))
        WhyNot.HistoryUnreadable -> say(R.string.setup_why_unreadable, calledFonso(fonso))
        WhyNot.MemoryCannotFollow -> say(R.string.setup_why_memory, calledFonso(fonso))
        WhyNot.Other -> say(R.string.setup_why_other_move)
    }

    private fun notReadyNote(services: List<String>, computer: ComputerName?): Sentence {
        // Only services that this app has a name for are named. An id the app doesn't know is never shown.
        val names = services.mapNotNull(::knownPart).distinct()
        val list = listed(names) ?: return say(R.string.setup_move_not_available_on, computer.calledComputer())
        return say(
            if (names.size == 1) R.string.setup_move_not_ready_one else R.string.setup_move_not_ready_many,
            computer.calledComputer(),
            list,
        )
    }

    // ---- The question before a move ----

    fun moveQuestionTitle(question: MoveQuestion, fonso: String?): Sentence =
        say(R.string.setup_move_question_title, calledFonso(fonso), harnessFilling(question.to))

    /** What happens to the chat and its memory, and whether a second move can bring it back. */
    fun moveQuestionBody(question: MoveQuestion, fonso: String?, models: List<NameOfModel>): Sentence {
        val to = harnessFilling(question.to)
        val model = modelFilling(question.model, models)
        return when (val history = question.history) {
            History.StaysBehind -> say(R.string.setup_move_question_stays, calledFonso(fonso), to, model)
            is History.Copied -> when (history.wayBack) {
                WayBack.ComesBack -> say(R.string.setup_move_question_copied, calledFonso(fonso), to, model)
                WayBack.OneWay -> say(R.string.setup_move_question_one_way, calledFonso(fonso), to, model)
                // For a harness this app doesn't know nobody can say whether a second move brings it back, so say nothing of it.
                WayBack.Unknown -> say(R.string.setup_move_question_unknown_way, calledFonso(fonso), to, model)
            }
        }
    }

    /** The computer's notice about the move, word for word and apart from our sentences. Null when there is none. */
    fun moveQuestionNotice(question: MoveQuestion): Line? = own(question.notice)

    /** That the computer's words about the move changed since the person looked. Null when they didn't. */
    fun moveChanged(question: MoveQuestion, computer: ComputerName?): Sentence? =
        if (question.hasChanged) say(R.string.setup_move_changed, computer.calledComputer()) else null

    fun moveYes(question: MoveQuestion): Sentence = say(R.string.setup_move_yes, harnessFilling(question.to))

    // ---- The card of a move ----

    /**
     * The title of the move card: "Moving to Claude Code", "Going back to OpenCode 2", or how it ended. When a part of CortexKit has refused a step, the
     * computer's own sentence says which one and what became of the move, so it stands in the place of ours.
     */
    fun moveTitle(card: MoveCard, fonso: String?): Line = own(card.state.says) ?: Line.Ours(ourMoveTitle(card, fonso))

    private val MoveState.says: String? get() = when (this) {
        is MoveState.Stuck -> says
        is MoveState.Stopped -> says
        MoveState.Moves, MoveState.GoesBack, MoveState.Done -> null
    }

    private fun ourMoveTitle(card: MoveCard, fonso: String?): Sentence = when (card.state) {
        MoveState.Moves -> say(R.string.setup_move_to, harnessFilling(card.to))
        MoveState.GoesBack -> say(R.string.setup_move_going_back, harnessFilling(card.to))
        is MoveState.Stuck -> say(R.string.setup_move_stuck, calledFonso(fonso))
        MoveState.Done -> say(R.string.setup_move_done, calledFonso(fonso), harnessFilling(card.to))
        is MoveState.Stopped -> say(R.string.setup_move_stopped, calledFonso(fonso))
    }

    /** Below "The move stopped": "You stopped the move.", or in which step it stopped. Null for every other state or an unknown step. */
    fun moveStoppedNote(card: MoveCard, fonso: String?): Sentence? = when (val state = card.state) {
        is MoveState.Stopped -> when {
            state.byPerson -> say(R.string.setup_move_stopped_by_you)
            state.during != null -> state.during?.let { stepDuring(it, card.to, fonso) }
            else -> null
        }
        MoveState.Moves, MoveState.GoesBack, is MoveState.Stuck, MoveState.Done -> null
    }

    fun moveStepName(name: StepName, to: Harness, fonso: String?): Sentence = when (name) {
        StepName.PrepareOlder -> say(R.string.setup_step_prepare_older)
        StepName.Pause -> say(R.string.setup_step_pause, calledFonso(fonso))
        StepName.Summarize -> say(R.string.setup_step_summarize)
        StepName.Translate -> say(R.string.setup_step_translate)
        StepName.Collect -> say(R.string.setup_step_collect)
        StepName.Import -> say(R.string.setup_step_import, harnessFilling(to))
        StepName.Check -> say(R.string.setup_step_check)
        StepName.CopyUndo -> say(R.string.setup_step_undo)
        StepName.MoveMemory -> say(R.string.setup_step_memory)
        StepName.SetUp -> say(R.string.setup_step_setup)
        StepName.Start -> say(R.string.setup_step_start, harnessFilling(to))
        StepName.Leave -> say(R.string.setup_step_leave)
        StepName.Other -> say(R.string.setup_step_other)
    }

    private fun stepDuring(name: StepName, to: Harness, fonso: String?): Sentence? = when (name) {
        StepName.PrepareOlder -> say(R.string.setup_stopped_while_prepare)
        StepName.Pause -> say(R.string.setup_stopped_while_pause, calledFonso(fonso))
        StepName.Summarize -> say(R.string.setup_stopped_while_summarize)
        StepName.Translate -> say(R.string.setup_stopped_while_translate)
        StepName.Collect -> say(R.string.setup_stopped_while_collect)
        StepName.Import -> say(R.string.setup_stopped_while_import, harnessFilling(to))
        StepName.Check -> say(R.string.setup_stopped_while_check)
        StepName.CopyUndo -> say(R.string.setup_stopped_while_undo)
        StepName.MoveMemory -> say(R.string.setup_stopped_while_memory)
        StepName.SetUp -> say(R.string.setup_stopped_while_setup)
        StepName.Start -> say(R.string.setup_stopped_while_start, harnessFilling(to))
        StepName.Leave -> say(R.string.setup_stopped_while_leave)
        StepName.Other -> null
    }

    /** "Done", "Running", "Waiting", "Failed" or "Not started yet". */
    fun moveStepState(state: StepState): Sentence = when (state) {
        StepState.Done -> say(R.string.done)
        StepState.Running -> say(R.string.details_running)
        is StepState.Waiting -> say(R.string.bead_waits)
        StepState.Failed -> say(R.string.step_said_failed)
        StepState.NotYet -> say(R.string.room_not_begun)
    }

    /** What a waiting step is waiting for. */
    fun waitsFor(waitsFor: WaitsFor): Sentence = when (waitsFor) {
        WaitsFor.Delivery -> say(R.string.setup_wait_delivery)
        WaitsFor.ToolCall -> say(R.string.setup_wait_tool)
        WaitsFor.Transfer -> say(R.string.setup_wait_transfer)
        WaitsFor.Summary -> say(R.string.setup_wait_summary)
        WaitsFor.ChatChange -> say(R.string.setup_wait_chat)
        WaitsFor.Run -> say(R.string.setup_wait_run)
        WaitsFor.Command -> say(R.string.setup_wait_command)
        WaitsFor.Pause -> say(R.string.setup_wait_pause)
    }

    /**
     * The small details beside or under a step, in order: "Waits until …", what it waits for, and "340 of 880". Each has its own
     * moment of change, or null when its text never changes by itself. Empty when there is nothing to add to [moveStepState].
     */
    fun moveStepDetail(step: Step, now: Long, clock: Clock): List<Timed> {
        val out = ArrayList<Timed>(3)
        val state = step.state
        if (state is StepState.Waiting) {
            state.until?.let { at ->
                val written = clock.near(at, now)
                out += Timed(say(R.string.setup_waits_until, Filling.Time(written.text)), written.changesAt)
            }
            state.waitsFor?.let { out += Timed(waitsFor(it), null) }
        }
        step.count?.let { (done, of) -> out += Timed(say(R.string.step_place, number(done), number(of)), null) }
        return out
    }

    /** What stands about "Stop the move" when a tap on it didn't just go through: too late, or a trouble. Null when nothing to say. */
    fun moveStopNews(card: MoveCard, fonso: String?, computer: ComputerName?): Sentence? = when (val news = card.stopNews) {
        null -> null
        StopNews.TooLate -> say(R.string.setup_stop_too_late)
        is StopNews.Trouble -> trouble(news.trouble, TroubleWhere.MoveStop, card.to, null, fonso, computer)
    }

    /** While a tap on "Stop the move" is on its way. Null when there is no such tap. */
    fun stopOnItsWay(stop: OnItsWay?): Sentence? = when (stop) {
        null -> null
        OnItsWay.Sending -> say(R.string.setup_stopping_move)
        OnItsWay.Checking -> say(R.string.setup_checking_stop)
    }

    /** Why a start of a move with this code was refused. For a code that the app doesn't know: "The move couldn’t start." */
    fun moveRefusal(code: String, fonso: String?, to: Harness, model: String?, computer: ComputerName?): Sentence =
        moveCode(code, TroubleWhere.MoveStart, to, model, fonso, computer)

    // ---- Do not disturb and Sleep ----

    fun quietKind(kind: QuietKind): Sentence = when (kind) {
        QuietKind.DoNotDisturb -> say(R.string.quiet_do_not_disturb)
        QuietKind.Sleep -> say(R.string.setup_sleep)
    }

    /** What the row of "Do not disturb" or "Sleep" says under its title. Null when it is off. */
    fun quietDetail(kind: QuietKind, state: Quiet?, fonso: String?, clock: Clock): Sentence? = when (state) {
        null -> null
        is Quiet.ByPerson -> when (kind) {
            QuietKind.Sleep -> state.until?.let { say(R.string.setup_quiet_asleep_until, Filling.Time(clock.time(it))) }
                ?: say(R.string.setup_quiet_asleep_wake)
            QuietKind.DoNotDisturb -> state.until?.let { say(R.string.setup_quiet_on_until, Filling.Time(clock.time(it))) }
                ?: say(R.string.setup_quiet_on_turn_off)
        }
        is Quiet.ByItself -> say(R.string.setup_quiet_by_itself, calledFonso(fonso), Filling.Time(clock.time(state.until)))
        is Quiet.ForAll -> state.until?.let { say(R.string.setup_quiet_all_until, Filling.Time(clock.time(it))) }
            ?: say(R.string.setup_quiet_all_off)
        Quiet.UntilRestart -> say(R.string.quiet_restart)
    }

    fun quietDetail(row: QuietRow, fonso: String?, clock: Clock): Sentence? = quietDetail(row.kind, row.state, fonso, clock)

    /** The title of the sheet: "Sleep for…" or "Do not disturb for…". */
    fun quietSheetTitle(kind: QuietKind): Sentence = say(
        when (kind) {
            QuietKind.DoNotDisturb -> R.string.setup_quiet_for_do_not_disturb
            QuietKind.Sleep -> R.string.setup_quiet_for_sleep
        },
    )

    /** One of the three choices for how long: "For 1 hour", "Until 08:00" as the phone writes it, or "Until I wake it" / "Until I turn it off". */
    fun until(until: Until, kind: QuietKind, clock: Clock): Sentence = when (until) {
        Until.OneHour -> say(R.string.setup_until_hour)
        Until.Morning -> say(R.string.setup_until_morning, Filling.Time(clock.timeOfDay(8)))
        Until.IEndIt -> when (kind) {
            QuietKind.Sleep -> say(R.string.setup_until_wake)
            QuietKind.DoNotDisturb -> say(R.string.setup_until_off)
        }
    }

    /** The last choice when it can be ended: "Wake Juniper" or "Turn off Do not disturb". */
    fun endQuiet(kind: QuietKind, fonso: String?): Sentence = when (kind) {
        QuietKind.Sleep -> say(R.string.setup_quiet_wake, calledFonso(fonso))
        QuietKind.DoNotDisturb -> say(R.string.setup_quiet_end_dnd)
    }

    fun quietNews(row: QuietRow, fonso: String?, computer: ComputerName?): Sentence? =
        row.news?.let { trouble(it, TroubleWhere.Quiet, null, row.kind, fonso, computer) }

    // ---- Troubles and refusals ----

    private enum class TroubleWhere { Plan, MoveStart, MoveStop, Quiet }

    private fun trouble(t: Trouble, where: TroubleWhere, to: Harness?, kind: QuietKind?, fonso: String?, computer: ComputerName?): Sentence = when (t) {
        Trouble.NotSent -> say(R.string.setup_not_sent)
        Trouble.NotKnown -> when (where) {
            TroubleWhere.Plan -> say(R.string.setup_plan_not_known, computer.calledComputer())
            TroubleWhere.MoveStart -> say(R.string.setup_move_not_known, computer.calledComputer())
            TroubleWhere.MoveStop -> say(R.string.setup_stop_not_known, computer.calledComputer())
            TroubleWhere.Quiet -> say(R.string.setup_quiet_refuse_other, calledFonso(fonso))
        }
        is Trouble.Refused -> when (val refusal = t.refusal) {
            Refusal.FonsoMoves -> say(R.string.setup_fonso_moves, calledFonso(fonso))
            Refusal.Storage -> say(R.string.refused_storage)
            is Refusal.Code -> refusalCode(refusal.code, where, to, kind, null, fonso, computer)
        }
    }

    private fun refusalCode(
        code: String,
        where: TroubleWhere,
        to: Harness?,
        kind: QuietKind?,
        model: String?,
        fonso: String?,
        computer: ComputerName?,
    ): Sentence = when (where) {
        TroubleWhere.Plan -> planCode(code)
        TroubleWhere.MoveStart, TroubleWhere.MoveStop -> moveCode(code, where, to, model, fonso, computer)
        TroubleWhere.Quiet -> quietCode(code, kind ?: QuietKind.DoNotDisturb, fonso)
    }

    private fun planCode(code: String): Sentence = when (code) {
        "operator_required" -> say(R.string.setup_plan_refuse_operator)
        "runner_head_not_runner_head" -> say(R.string.setup_plan_refuse_not_runner)
        else -> say(R.string.setup_plan_refuse_other)
    }

    private fun moveCode(code: String, where: TroubleWhere, to: Harness?, model: String?, fonso: String?, computer: ComputerName?): Sentence = when (code) {
        "agent_moving" -> say(R.string.setup_fonso_moves, calledFonso(fonso))
        "agent_archived" -> say(R.string.setup_move_refuse_archived, calledFonso(fonso))
        "switch_in_progress" -> say(R.string.setup_move_refuse_in_progress, calledFonso(fonso))
        "same_harness" -> say(R.string.setup_move_already_runs, calledFonso(fonso), harnessFilling(to))
        "harness_unsupported" -> say(R.string.setup_move_refuse_unsupported, calledFonso(fonso), harnessFilling(to))
        "move_unavailable" -> say(R.string.setup_move_refuse_unavailable, computer.calledComputer())
        "agent_unknown" -> say(R.string.setup_move_refuse_unknown, calledFonso(fonso), computer.calledComputer())
        "store_unavailable" -> say(R.string.setup_move_refuse_store)
        "sealed_history_source_unsupported" -> say(R.string.setup_move_refuse_source, calledFonso(fonso), computer.calledComputer())
        "sealed_history_destination_unsupported" ->
            say(R.string.setup_move_refuse_dest, harnessFilling(to), calledFonso(fonso), computer.calledComputer())
        "sealed_history_parts_unreadable" -> say(R.string.setup_move_refuse_parts, harnessFilling(to), calledFonso(fonso))
        "sealed_history_compaction_unsupported" ->
            say(R.string.setup_move_refuse_memory, calledFonso(fonso), harnessFilling(to), computer.calledComputer())
        "move_check_unavailable" -> say(R.string.setup_move_refuse_check)
        "model_not_served" -> if (model != null) {
            say(R.string.setup_move_refuse_model, harnessFilling(to), nameFilling(model))
        } else {
            say(R.string.setup_move_refuse_model_unnamed, harnessFilling(to))
        }
        "switch_not_cancellable" -> say(R.string.setup_stop_too_late)
        else -> say(if (where == TroubleWhere.MoveStop) R.string.setup_move_stop_other else R.string.setup_move_start_other)
    }

    private fun quietCode(code: String, kind: QuietKind, fonso: String?): Sentence = when (code) {
        "until_not_in_future" -> say(R.string.setup_quiet_refuse_time)
        "person_route_required" -> when (kind) {
            QuietKind.Sleep -> say(R.string.setup_quiet_refuse_sleep_person)
            QuietKind.DoNotDisturb -> say(R.string.setup_quiet_refuse_person)
        }
        "operator_required" -> say(R.string.setup_quiet_refuse_person)
        "unknown_head" -> say(R.string.setup_quiet_refuse_unknown, calledFonso(fonso))
        "invalid_request" -> say(R.string.setup_quiet_refuse_choice)
        "storage_error" -> say(R.string.setup_quiet_refuse_save, calledFonso(fonso))
        else -> say(R.string.setup_quiet_refuse_other, calledFonso(fonso))
    }

    // ---- Shared helpers ----

    private fun harnessFilling(harness: Harness?): Filling {
        if (harness == null) return calledProgram(null)
        return nameOf(harness.name?.takeIf { '/' !in it }) ?: HomeWords.program(harness.program)
    }

    private fun modelFilling(model: Model, models: List<NameOfModel>): Filling {
        val known = models.find { it.id == "${model.provider}/${model.model}" }?.name
        return nameFilling(known ?: model.model)
    }

    private fun providerFilling(provider: String): Filling = knownProviderName(provider) ?: nameFilling(provider)

    private fun nameFilling(text: String?): Filling = nameOf(text?.takeIf { '/' !in it }) ?: Filling.Name("…")
}
