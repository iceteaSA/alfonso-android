package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.features.CardNow
import io.cortexkit.alfonso.bridge.features.CardPage
import io.cortexkit.alfonso.bridge.journey.Card as JourneyCard
import io.cortexkit.alfonso.bridge.journey.CardState as JourneyState
import io.cortexkit.alfonso.bridge.journey.Costs as JourneyCosts
import io.cortexkit.alfonso.bridge.journey.Says as JourneyAvailability
import io.cortexkit.alfonso.bridge.journey.Target as JourneyTarget
import io.cortexkit.alfonso.bridge.features.ComputerOfPlaces
import io.cortexkit.alfonso.bridge.features.HireOf
import io.cortexkit.alfonso.bridge.features.HiringAt
import io.cortexkit.alfonso.bridge.features.HiringPage
import io.cortexkit.alfonso.bridge.features.MakingNow
import io.cortexkit.alfonso.bridge.features.PlacesPage
import io.cortexkit.alfonso.bridge.features.ProposalNow
import io.cortexkit.alfonso.bridge.features.ReadNow
import io.cortexkit.alfonso.bridge.features.SetupPage
import io.cortexkit.alfonso.bridge.hiring.AlsoOn
import io.cortexkit.alfonso.bridge.hiring.CannotHire
import io.cortexkit.alfonso.bridge.hiring.Ended
import io.cortexkit.alfonso.bridge.hiring.Exists
import io.cortexkit.alfonso.bridge.hiring.Field
import io.cortexkit.alfonso.bridge.hiring.FormPage
import io.cortexkit.alfonso.bridge.hiring.From
import io.cortexkit.alfonso.bridge.hiring.HirePage
import io.cortexkit.alfonso.bridge.hiring.MadeOf
import io.cortexkit.alfonso.bridge.hiring.Mark
import io.cortexkit.alfonso.bridge.hiring.ModelRow
import io.cortexkit.alfonso.bridge.hiring.NotYet
import io.cortexkit.alfonso.bridge.hiring.PersonaChoice
import io.cortexkit.alfonso.bridge.hiring.PersonaNow
import io.cortexkit.alfonso.bridge.hiring.PersonaRow
import io.cortexkit.alfonso.bridge.hiring.Place
import io.cortexkit.alfonso.bridge.hiring.PlaceKind
import io.cortexkit.alfonso.bridge.hiring.PlaceRow
import io.cortexkit.alfonso.bridge.hiring.Reason
import io.cortexkit.alfonso.bridge.hiring.ReportsTo
import io.cortexkit.alfonso.bridge.hiring.Runner
import io.cortexkit.alfonso.bridge.hiring.RunnerRow
import io.cortexkit.alfonso.bridge.hiring.Said
import io.cortexkit.alfonso.bridge.recovery.Stage
import io.cortexkit.alfonso.bridge.recovery.Code
import io.cortexkit.alfonso.bridge.recovery.Make
import io.cortexkit.alfonso.bridge.recovery.NoMake
import java.lang.reflect.Proxy

/**
 * Plays whole pages and every branch of the words of hiring, setup and recovery into a [Sink].
 *
 * The templates come from the core's own examples so that types with constructors only the bridge can call (such as a
 * page id) are never made up by hand.
 */
internal object LastPageSamples {

    interface Sink {
        fun sentence(s: Sentence?)
        fun line(l: Line?)
        fun heading(h: Heading?)
        fun timedFn(f: (Long) -> Timed?)
    }

    private var didHiringAll = false
    private var didSetupAll = false
    private var didRecoveryAll = false

    val studio = ComputerName("studio", null)
    val otherComputer = ComputerName("home-pc", null)

    internal fun formTemplate(): FormPage = templates.form
    internal fun hireTemplate(): HirePage = templates.hire
    internal fun projectPlaceTemplate(): Place = templates.projectPlace
    internal fun cardTemplate(): CardPage = templates.cardIs
    internal fun openingWordsTemplate(): io.cortexkit.alfonso.bridge.recovery.OpeningPage.Words = templates.openingWords

    private class Box {
        var projectPlace: Place? = null
        var workspacePlace: Place? = null
        var form: FormPage? = null
        var hire: HirePage? = null
        var setupPage: SetupPage? = null
        var setupCore: io.cortexkit.alfonso.bridge.setup.Page? = null
        var cardIs: CardPage? = null
        var openingWords: io.cortexkit.alfonso.bridge.recovery.OpeningPage.Words? = null

        val ready: Boolean
            get() = projectPlace != null && workspacePlace != null && form != null && hire != null &&
                setupPage != null && setupCore != null && cardIs != null && openingWords != null
    }

    private class Templates(
        val projectPlace: Place,
        val workspacePlace: Place,
        val form: FormPage,
        val hire: HirePage,
        val setupPage: SetupPage,
        val setupCore: io.cortexkit.alfonso.bridge.setup.Page,
        val cardIs: CardPage,
        val openingWords: io.cortexkit.alfonso.bridge.recovery.OpeningPage.Words,
    ) {
        val asker: Asker get() = (projectPlace.kind as PlaceKind.Project).head
    }

    private val templates: Templates by lazy {
        val b = Box()
        val proxy = Proxy.newProxyInstance(
            Examples.Taker::class.java.classLoader,
            arrayOf(Examples.Taker::class.java),
        ) { _, method, args ->
            if (args == null || args.isEmpty()) return@newProxyInstance null
            when (method.name) {
                "hiring" -> {
                    val p = args[0] as HiringPage
                    (p.at as? HiringAt.Form)?.let { f ->
                        if (b.form == null) b.form = f.form
                        if (b.hire == null && f.form.hire != null) b.hire = f.form.hire
                    }
                    p.hires.firstOrNull()?.let { h -> if (b.hire == null) b.hire = h.page }
                    (p.at as? HiringAt.Hire)?.hire?.let { h -> if (b.hire == null) b.hire = h.page }
                    val at = p.at
                    if (at is HiringAt.Places) {
                        at.placesPage.rows.forEach { r ->
                            when (r.place.kind) {
                                is PlaceKind.Project -> if (b.projectPlace == null) b.projectPlace = r.place
                                is PlaceKind.Workspace -> if (b.workspacePlace == null) b.workspacePlace = r.place
                            }
                        }
                    }
                    (p.at as? HiringAt.Form)?.form?.place?.let { pl ->
                        when (pl.kind) {
                            is PlaceKind.Project -> if (b.projectPlace == null) b.projectPlace = pl
                            is PlaceKind.Workspace -> if (b.workspacePlace == null) b.workspacePlace = pl
                        }
                    }
                }
                "setup" -> {
                    val p = args[0] as SetupPage
                    if (b.setupPage == null) b.setupPage = p
                    if (p.its != null && b.setupCore == null) b.setupCore = p.its
                }
                "recovery" -> {
                    when (val rp = args[0] as io.cortexkit.alfonso.bridge.features.RecoveryPage) {
                        is io.cortexkit.alfonso.bridge.features.RecoveryPage.Card ->
                            if (rp.cardPage.now is CardNow.Is && b.cardIs == null) b.cardIs = rp.cardPage
                        is io.cortexkit.alfonso.bridge.features.RecoveryPage.File -> {
                            val op = rp.filePage.opening
                            if (op is io.cortexkit.alfonso.bridge.recovery.OpeningPage.Words && b.openingWords == null) b.openingWords = op
                        }
                    }
                }
            }
            null
        } as Examples.Taker

        val examples = Examples(41)
        var n = 0
        while (!b.ready && n < 300_000) {
            examples.next(proxy)
            n++
        }
        check(b.ready) { "the core's examples didn't give all templates of these pages" }
        Templates(
            b.projectPlace!!, b.workspacePlace!!, b.form!!, b.hire!!, b.setupPage!!, b.setupCore!!, b.cardIs!!, b.openingWords!!,
        )
    }

    // ---- Entry points used by EveryRowTest: random pages, plus each page's full set of codes once. ----

    fun hiring(sink: Sink, page: HiringPage) {
        readHiringPage(sink, page)
        if (!didHiringAll) {
            didHiringAll = true
            hiringAll(sink)
        }
    }

    fun setup(sink: Sink, page: SetupPage) {
        readSetupPage(sink, page)
        if (!didSetupAll) {
            didSetupAll = true
            setupAll(sink)
        }
    }

    fun recovery(sink: Sink, page: io.cortexkit.alfonso.bridge.features.RecoveryPage) {
        readRecoveryPage(sink, page)
        if (!didRecoveryAll) {
            didRecoveryAll = true
            recoveryAll(sink)
        }
    }

    private fun t(sink: Sink, timed: Timed?) = sink.sentence(timed?.words)

    // ---- Hiring ----

    private fun readHiringPage(sink: Sink, page: HiringPage) {
        HiringWords.hireRowNotes(page).forEach(sink::sentence)
        page.hires.forEach { sink.sentence(HiringWords.hireRowNote(it)) }
        when (val at = page.at) {
            is HiringAt.Places -> readPlaces(sink, at.placesPage)
            is HiringAt.Proposal -> {
                sink.sentence(HiringWords.proposalNow(at.proposal, studio))
                sink.sentence(HiringWords.proposalNow(at.proposal, null))
            }
            is HiringAt.Form -> {
                readForm(sink, at.form)
                for (r in io.cortexkit.alfonso.bridge.features.ReadNow.entries) {
                    sink.sentence(HiringWords.modelsNote(r, at.form.computer))
                    sink.sentence(HiringWords.modelsNote(r, null))
                }
            }
            is HiringAt.Hire -> at.hire?.let { h ->
                sink.sentence(HiringWords.titleOf(h))
                readHire(sink, h.page, h.on)
            } ?: sink.sentence(HiringWords.titleOf(null))
        }
    }

    private fun readPlaces(sink: Sink, places: PlacesPage) {
        places.rows.forEach { row ->
            sink.sentence(HiringWords.placeTitle(row.place))
            sink.sentence(HiringWords.placeSubtitle(row.place))
            HiringWords.placeRowNote(row).forEach(sink::sentence)
        }
        places.computers.forEach { sink.sentence(HiringWords.computerPlaceNote(it)) }
    }

    private fun readForm(sink: Sink, form: FormPage) {
        sink.sentence(HiringWords.formTitle(form))
        sink.sentence(HiringWords.placeTitle(form.place))
        sink.sentence(HiringWords.placeSubtitle(form.place))
        sink.sentence(HiringWords.formComputerLine(form))
        sink.sentence(HiringWords.folderNote(form.place))
        Field.entries.forEach { sink.sentence(HiringWords.field(it)) }
        sink.sentence(HiringWords.knownAs(form))
        sink.sentence(HiringWords.personaTitle(form.persona))
        sink.sentence(HiringWords.personaFrom(form.persona.from))
        sink.sentence(HiringWords.proposedPersonaTitle(form.proposedPersona))
        form.personas.forEach { row ->
            sink.sentence(HiringWords.personaTitle(row.persona))
            sink.line(HiringWords.personaSummary(row.persona))
            sink.sentence(HiringWords.personaFrom(row.persona.from))
        }
        sink.sentence(HiringWords.madeOf(form.madeOf))
        HiringWords.formChanges(form).forEach(sink::sentence)
        sink.sentence(HiringWords.reportsToNow(form.reportsTo))
        form.reportsTo?.heads?.forEach { sink.sentence(HiringWords.headChoice(it)) }
        form.runners.forEach { sink.sentence(HiringWords.runnerName(it.runner)) }
        sink.sentence(HiringWords.chosenRunner(form))
        sink.sentence(HiringWords.runnerNote(form))
        form.models.forEach { row ->
            sink.sentence(HiringWords.modelTitle(row.model))
            sink.line(HiringWords.modelNote(row.model))
        }
        sink.sentence(HiringWords.chosenModel(form))
        val can = form.can
        if (can is Allowed.No) {
            sink.sentence(HiringWords.cannotYet(can.why, form.name.most))
        }
        NotYet.entries.forEach { sink.sentence(HiringWords.cannotYet(it, form.name.most)) }
        HiringWords.folders(form).forEach(sink::line)
        sink.sentence(HiringWords.hireButton(form))
        form.hire?.let { readHire(sink, it, form.computer) }
    }

    private fun readHire(sink: Sink, page: HirePage, computer: ComputerName?) {
        sink.sentence(HiringWords.hireTitle(page))
        HiringWords.steps(page).forEach { step ->
            sink.sentence(step.text)
            sink.sentence(HiringWords.mark(step.mark))
        }
        Mark.entries.forEach { sink.sentence(HiringWords.mark(it)) }
        sink.sentence(HiringWords.said(page, computer))
        sink.sentence(HiringWords.stillThere(page))
        sink.sentence(HiringWords.waitsForComputer(page, computer))
        sink.sentence(HiringWords.openButton(page))
    }

    fun hiringAll(sink: Sink) {
        val t = templates
        val project = t.projectPlace
        val workspace = t.workspacePlace

        // Places
        listOf(project, workspace).forEach { place ->
            sink.sentence(HiringWords.placeTitle(place))
            sink.sentence(HiringWords.placeSubtitle(place))
            sink.sentence(HiringWords.folderNote(place))
        }
        val basePlaceRow = PlaceRow(project, ComputerKey("k"), studio, true, emptyList())
        for (chosen in listOf(true, false)) {
            placeRowNotes(sink, basePlaceRow.copy(canBeChosen = chosen))
            placeRowNotes(sink, basePlaceRow.copy(canBeChosen = chosen, alsoOn = listOf(AlsoOn("attic", true), AlsoOn("cabin", false), AlsoOn(null, false), AlsoOn(null, true))))
        }
        for (computer in listOf(studio, ComputerName(" \n", null))) {
            for (read in ReadNow.entries) for (cannot in listOf(false, true)) {
                sink.sentence(HiringWords.computerPlaceNote(ComputerOfPlaces(ComputerKey("k"), computer, read, cannot)))
            }
        }

        // Form variants
        val baseForm = t.form
        for (place in listOf(project, workspace)) {
            readForm(sink, baseForm.copy(place = place, folders = emptyList()))
            readForm(sink, baseForm.copy(place = place, folders = listOf("/Users/mila/harbour-walk")))
        }
        for (title in listOf<String?>(null, "SWE head", "@scope/persona", "   ")) {
            for (from in listOf<From?>(null, From.BuiltIn, From.Publisher("@samira"))) {
                for (proposed in listOf(false, true)) {
                    sink.sentence(HiringWords.personaTitle(PersonaNow(title, from, proposed)))
                    sink.sentence(HiringWords.personaFrom(from))
                }
            }
        }
        for (choiceTitle in listOf("SWE head", "@scope/pkg", "   ")) {
            val pc = PersonaChoice("id", choiceTitle, "Does things.", From.Publisher("@sam"), PersonaInfo(null, null), true, false)
            sink.sentence(HiringWords.personaTitle(pc))
            sink.line(HiringWords.personaSummary(pc))
        }
        sink.line(HiringWords.personaSummary(PersonaChoice("id", "T", "  \n ", null, PersonaInfo(null, null), true, false)))
        for (p in listOf<String?>(null, "tag", "   ")) sink.sentence(HiringWords.proposedPersonaTitle(p))

        val personas = listOf(
            PersonaRow(PersonaChoice("a", "A persona", "About A", From.BuiltIn, PersonaInfo(null, null), true, true), true),
            PersonaRow(PersonaChoice("b", "@scope/b", null, From.Publisher("@scope"), PersonaInfo(null, null), false, false), false),
        )
        val runners = listOf(
            RunnerRow(Runner("broca", "Model Runner"), false),
            RunnerRow(Runner("opencode2", "OpenCode 2"), true),
        )
        val models = listOf(
            ModelRow(io.cortexkit.alfonso.bridge.hiring.Model("anthropic", "m1", "Claude Opus 5.6", "Note line", false), true),
            ModelRow(io.cortexkit.alfonso.bridge.hiring.Model("anthropic", "m2", "@scope/m", null, true), false),
        )
        val richForm = baseForm.copy(
            personas = personas,
            runners = runners,
            models = models,
            proposedPersona = "@scope/p",
            reportsTo = ReportsTo(null, listOf(t.asker)),
        )
        readForm(sink, richForm)
        for (r in io.cortexkit.alfonso.bridge.features.ReadNow.entries) {
            sink.sentence(HiringWords.modelsNote(r, studio))
            sink.sentence(HiringWords.modelsNote(r, null))
        }
        readForm(sink, richForm.copy(reportsTo = ReportsTo(t.asker.fonso, listOf(t.asker)), can = Allowed.No(NotYet.NameMissing)))
        readForm(sink, richForm.copy(reportsTo = ReportsTo(FonsoId("unknown"), listOf(t.asker)), runners = emptyList(), models = emptyList()))
        readForm(sink, baseForm.copy(personas = emptyList(), runners = emptyList(), models = emptyList(), proposedPersona = null, model = null, knownAs = "issue-triage"))
        readForm(sink, baseForm.copy(knownAs = "   ", can = Allowed.Yes))
        readForm(sink, baseForm.copy(changes = listOf(io.cortexkit.alfonso.bridge.hiring.Change(io.cortexkit.alfonso.bridge.hiring.PartKind.Capability, "Code search", false, null), io.cortexkit.alfonso.bridge.hiring.Change(io.cortexkit.alfonso.bridge.hiring.PartKind.Skill, "Web search", true, null))))
        for (n in listOf("Harbour-letters", "", "  ")) {
            sink.sentence(HiringWords.hireButton(baseForm.copy(name = baseForm.name.copy(text = io.cortexkit.alfonso.bridge.hiring.Words(n)))))
        }
        sink.sentence(HiringWords.titleOf(null))

        for (n in listOf(0L, 1L, 2L, 5L)) sink.sentence(HiringWords.madeOf(MadeOf(n, n, n)))
        sink.sentence(HiringWords.madeOf(null))
        sink.sentence(HiringWords.runnerName(Runner("x", "   ")))
        sink.sentence(HiringWords.modelTitle(io.cortexkit.alfonso.bridge.hiring.Model("p", "m", "@scope/m", null, false)))

        // Why "Hire" is off: every NotYet and every boundary name length.
        for (most in listOf(0L, 1L, 2L, 24L)) for (why in NotYet.entries) {
            sink.sentence(HiringWords.cannotYet(why, most))
        }

        // ProposalNow in all forms.
        for (now in ReadNow.entries) sink.sentence(HiringWords.proposalNow(ProposalNow.Reading(now), studio))
        for (why in CannotHire.entries) {
            sink.sentence(HiringWords.proposalNow(ProposalNow.Cannot(why), studio))
            sink.sentence(HiringWords.proposalNow(ProposalNow.Cannot(why), null))
        }
        sink.sentence(HiringWords.proposalNow(ProposalNow.NotAHire))
        val endedList: List<Ended> = listOf(
            Ended.UnderWay, Ended.Hired(FonsoId("f")), Ended.Declined(null), Ended.Stopped("start_failed", null),
            Ended.Stopped("newer_code", null), Ended.Retired, Ended.WasMerged, Ended.HasReports(listOf("A")), Ended.NotRetired, Ended.Closed,
        )
        endedList.forEach { sink.sentence(HiringWords.proposalNow(ProposalNow.Over(it))) }

        // Hire pages: marks, said, exists, waits, offers.
        val baseHire = t.hire
        val marks = listOf(
            listOf(Mark.Waits, Mark.Waits, Mark.Waits, Mark.Waits),
            listOf(Mark.Runs, Mark.Waits, Mark.Waits, Mark.Waits),
            listOf(Mark.Done, Mark.Runs, Mark.Waits, Mark.Waits),
            listOf(Mark.Done, Mark.Done, Mark.Failed, Mark.Waits),
            listOf(Mark.Done, Mark.Done, Mark.Done, Mark.Done),
        )
        for (m in marks + listOf(emptyList(), null)) readHire(sink, baseHire.copy(steps = m), studio)
        for (exists in Exists.entries + listOf<Exists?>(null)) {
            for (waits in listOf(false, true)) {
                for (open in listOf<FonsoId?>(FonsoId("new-f"), null)) {
                    val p = baseHire.copy(exists = exists, waitsForComputer = waits, offers = baseHire.offers.copy(open = open))
                    readHire(sink, p, studio)
                    readHire(sink, p, null)
                    sink.sentence(HiringWords.hireRowNote(HireOf("k", studio, p)))
                }
            }
        }
        val saidPages = listOf<Said?>(
            null, Said.ClosingIsFine, Said.Lost, Said.Unreadable, Said.NotStored(true), Said.NotStored(false),
        )
        for (s in saidPages) readHire(sink, baseHire.copy(said = s), studio)
        for (code in HIRE_REASON_CODES + listOf<String?>(null, "some_future_code")) {
            for (taken in listOf(false, true)) {
                val p = baseHire.copy(said = Said.Reason(Reason(code, taken)))
                readHire(sink, p, studio)
                readHire(sink, p, null)
            }
        }
        val hp = HiringPage(
            HiringAt.Hire(HireOf("k", studio, baseHire.copy(rests = false))),
            listOf(HireOf("k", studio, baseHire.copy(rests = false)), HireOf("k2", studio, baseHire)),
            emptyList(),
            refused = null,
        )
        readHiringPage(sink, hp)
    }

    private fun placeRowNotes(sink: Sink, row: PlaceRow) {
        sink.sentence(HiringWords.placeTitle(row.place))
        sink.sentence(HiringWords.placeSubtitle(row.place))
        HiringWords.placeRowNote(row).forEach(sink::sentence)
    }

    private val HIRE_REASON_CODES = listOf(
        "caller_not_admitted", "folder_missing", "folder_not_on_this_computer", "folder_not_approved", "harness_not_supported",
        "hire_catalog_pick_required", "identity_key_conflict", "identity_pending", "identity_refused", "name_conflict",
        "invalid_params", "invalid_supervisor", "model_not_offered", "persona_failed", "persona_not_head_persona",
        "placement_taken", "project_has_no_head", "project_unknown", "proposal_not_open", "purpose_required", "request_key_conflict",
        "request_key_reserved", "runner_unsupported", "start_failed", "rootless_workspace_unavailable", "store_error",
        "note_failed", "notice_failed", "unknown_op", "placement_root_changed", "supervisor_cycle",
        "workspace_head_hierarchy_unavailable", "workspace_root_not_approved", "workspace_root_not_on_this_computer",
        "workspace_root_unset", "hire_abandoned",
    )

    // ---- Setup: Team and Setup ----

    private fun readSetupPage(sink: Sink, page: SetupPage) {
        io.cortexkit.alfonso.bridge.setup.Place.entries.forEach { sink.sentence(SetupWords.tab(it)) }
        val its = page.its
        sink.sentence(SetupWords.modelLine(its?.setup?.model, page.models))
        sink.timedFn { now -> SetupWords.detailsNote(its, page.isStarting, page.on, now, utc) }
        if (its != null) {
            readTeam(sink, its.team, page.on)
            readSetupTab(sink, its.setup, page.name, page.on, page.models, page.isStarting)
        }
    }

    private fun readTeam(sink: Sink, team: io.cortexkit.alfonso.bridge.setup.Team, computer: ComputerName?) {
        sink.line(SetupWords.purpose(team))
        team.reportsTo?.let { r ->
            sink.sentence(SetupWords.reportsTo(r))
            if (r is io.cortexkit.alfonso.bridge.setup.ReportsTo.Fonso) sink.sentence(SetupWords.memberName(r.member))
        }
        sink.sentence(SetupWords.changeReportsTo(computer))
        team.reports.forEach { member(sink, it) }
        team.inProject.forEach { member(sink, it) }
        team.reportsTo?.let { if (it is io.cortexkit.alfonso.bridge.setup.ReportsTo.Fonso) member(sink, it.member) }
        sink.sentence(SetupWords.workspaceMemory(team.workspaceMemory))
    }

    private fun member(sink: Sink, m: io.cortexkit.alfonso.bridge.setup.Member) {
        sink.sentence(SetupWords.memberName(m))
        m.role?.let { sink.sentence(SetupWords.role(it)) }
        sink.line(SetupWords.memberSubtitle(m))
        m.sign?.let { sink.sentence(SetupWords.sign(it)) }
    }

    private fun readSetupTab(
        sink: Sink,
        tab: io.cortexkit.alfonso.bridge.setup.SetupTab,
        fonso: String?,
        computer: ComputerName?,
        models: List<io.cortexkit.alfonso.bridge.features.NameOfModel>,
        isStarting: Boolean,
    ) {
        sink.sentence(SetupWords.harness(tab.harness))
        sink.sentence(SetupWords.model(tab.model, models))
        sink.sentence(SetupWords.modelLine(tab.model, models))
        tab.plan?.let { sink.sentence(SetupWords.planRow(it)) }
        sink.sentence(SetupWords.targetsNote(tab.targets, isStarting, computer))
        sink.sentence(SetupWords.startLine(tab.start, fonso, computer))
        tab.card?.let { readMoveCard(sink, it, fonso, computer) }
        tab.quiet.forEach { row -> readQuiet(sink, row, fonso, computer) }
        tab.planSheet?.let { readPlanSheet(sink, it, fonso, computer, models) }
        tab.moveSheet?.let { readMoveSheet(sink, it, fonso, computer, models) }
    }

    private fun readPlanSheet(
        sink: Sink,
        sheet: io.cortexkit.alfonso.bridge.setup.PlanSheet,
        fonso: String?,
        computer: ComputerName?,
        models: List<io.cortexkit.alfonso.bridge.features.NameOfModel>,
    ) {
        sink.sentence(SetupWords.planSheetNote(sheet, fonso, computer))
        if (sheet is io.cortexkit.alfonso.bridge.setup.PlanSheet.Waits) readPlan(sink, sheet.plan, fonso, computer, models)
    }

    private fun readPlan(
        sink: Sink,
        plan: io.cortexkit.alfonso.bridge.setup.Plan,
        fonso: String?,
        computer: ComputerName?,
        models: List<io.cortexkit.alfonso.bridge.features.NameOfModel>,
    ) {
        sink.sentence(SetupWords.planSheetTitle(fonso))
        for (now in listOf(0L, 1_798_000_000_000L)) {
            SetupWords.planIntro(plan, fonso, now, utc).forEach { t(sink, it) }
        }
        sink.timedFn { now -> SetupWords.planIntro(plan, fonso, now, utc).firstOrNull() }
        sink.sentence(SetupWords.planFootnote(plan))
        sink.sentence(SetupWords.planCost(plan, fonso))
        sink.sentence(SetupWords.planThinking(plan, fonso))
        sink.sentence(SetupWords.planBusy(plan))
        sink.sentence(SetupWords.planInternal(plan))
        plan.news?.let { sink.sentence(SetupWords.planNews(it, fonso, computer)) }
        sink.sentence(SetupWords.planModelChange(plan, models))
        plan.changes.tools.forEach { tool ->
            sink.line(SetupWords.planToolTitle(tool))
            sink.sentence(SetupWords.planModule(tool.module))
            sink.sentence(SetupWords.change(tool.change))
            SetupWords.planToolWords(tool).forEach(sink::line)
        }
        plan.changes.instructions.forEach { change ->
            sink.line(SetupWords.textPart(change.part))
            sink.sentence(SetupWords.planModule(change.module))
            sink.sentence(SetupWords.change(change.change))
            SetupWords.textChangeLines(change).forEach(sink::line)
        }
        sink.sentence(SetupWords.stillUsing(plan, fonso))
        plan.buttons.forEach { sink.sentence(SetupWords.applyButton(it)) }
    }

    private fun readMoveCard(sink: Sink, card: io.cortexkit.alfonso.bridge.setup.MoveCard, fonso: String?, computer: ComputerName?) {
        sink.line(SetupWords.moveTitle(card, fonso))
        sink.sentence(SetupWords.moveStoppedNote(card, fonso))
        card.steps.forEach { step ->
            sink.sentence(SetupWords.moveStepName(step.name, card.to, fonso))
            sink.sentence(SetupWords.moveStepState(step.state))
            SetupWords.moveStepDetail(step, 1_798_000_000_000L, utc).forEach { t(sink, it) }
            sink.timedFn { now -> SetupWords.moveStepDetail(step, now, utc).firstOrNull() }
        }
        sink.sentence(SetupWords.moveStopNews(card, fonso, computer))
        sink.sentence(SetupWords.stopOnItsWay(card.stop))
    }

    private fun readMoveSheet(
        sink: Sink,
        sheet: io.cortexkit.alfonso.bridge.setup.MoveSheet,
        fonso: String?,
        computer: ComputerName?,
        models: List<io.cortexkit.alfonso.bridge.features.NameOfModel>,
    ) {
        sink.sentence(SetupWords.moveSheetTitle(sheet, fonso))
        sink.sentence(SetupWords.moveSheetLine(sheet, computer))
        when (sheet) {
            is io.cortexkit.alfonso.bridge.setup.MoveSheet.Harnesses -> sheet.targets.forEach { target ->
                sink.sentence(SetupWords.targetName(target))
                sink.sentence(SetupWords.targetNote(target, fonso, computer))
                sink.line(SetupWords.targetNotice(target))
            }
            is io.cortexkit.alfonso.bridge.setup.MoveSheet.Models -> {
                sink.sentence(SetupWords.modelsNote(sheet.models))
                SetupWords.modelChoices(sheet.models, models).forEach(sink::sentence)
            }
            is io.cortexkit.alfonso.bridge.setup.MoveSheet.Question -> {
                val q = sheet.question
                sink.sentence(SetupWords.moveQuestionTitle(q, fonso))
                sink.sentence(SetupWords.moveQuestionBody(q, fonso, models))
                sink.line(SetupWords.moveQuestionNotice(q))
                sink.sentence(SetupWords.moveChanged(q, computer))
                sink.sentence(SetupWords.moveYes(q))
            }
        }
    }

    private fun readQuiet(sink: Sink, row: io.cortexkit.alfonso.bridge.setup.QuietRow, fonso: String?, computer: ComputerName?) {
        sink.sentence(SetupWords.quietKind(row.kind))
        sink.sentence(SetupWords.quietDetail(row, fonso, utc))
        sink.sentence(SetupWords.quietDetail(row.kind, row.state, fonso, utc))
        sink.sentence(SetupWords.quietSheetTitle(row.kind))
        row.choices.forEach { sink.sentence(SetupWords.until(it, row.kind, utc)) }
        if (row.canEnd) sink.sentence(SetupWords.endQuiet(row.kind, fonso))
        sink.sentence(SetupWords.quietNews(row, fonso, computer))
    }

    // ---- Recovery ----

    private fun readRecoveryPage(sink: Sink, page: io.cortexkit.alfonso.bridge.features.RecoveryPage) {
        when (page) {
            is io.cortexkit.alfonso.bridge.features.RecoveryPage.Card -> readCardPage(sink, page.cardPage)
            is io.cortexkit.alfonso.bridge.features.RecoveryPage.File -> readFilePage(sink, page.filePage)
        }
    }

    private fun readCardPage(sink: Sink, card: CardPage) {
        sink.sentence(RecoveryWords.sender())
        sink.heading(RecoveryWords.cardNow(card))
        sink.sentence(RecoveryWords.notVault())
        val making = (card.now as? CardNow.Is)?.making ?: return
        sink.sentence(RecoveryWords.askedText(card))
        sink.timedFn { steady -> RecoveryWords.expiry(making, steady) }
        sink.sentence(RecoveryWords.keyFact(making))
        sink.timedFn { now -> RecoveryWords.askedAt(making, now, utc) }
        RecoveryWords.steps(making.page.stage, card.name).forEach { st ->
            sink.sentence(st.text)
            sink.sentence(RecoveryWords.mark(st.mark))
        }
        sink.sentence(RecoveryWords.stageNote(making.page.stage))
        sink.sentence(RecoveryWords.unsavedNote(making.page.stage))
        sink.sentence(RecoveryWords.againNote(making.page.stage))
        sink.heading(RecoveryWords.cannotLock(card))
        RecoveryWords.savedLines(card).forEach(sink::line)
        sink.sentence(RecoveryWords.passkeyNote(card))
        sink.heading(RecoveryWords.leaveQuestion(card))
        sink.sentence(RecoveryWords.verifyNote(making.page.make))
        sink.sentence(RecoveryWords.makeReason(card))
        making.page.line?.let { sink.sentence(RecoveryWords.line(it, card.name)) }
        (making.page.stage as? io.cortexkit.alfonso.bridge.recovery.Stage.Over)?.let { over ->
            sink.sentence(RecoveryWords.end(over.end, card))
        }
    }

    private fun readFilePage(sink: Sink, file: io.cortexkit.alfonso.bridge.features.FilePage) {
        val opening = file.opening
        sink.sentence(RecoveryWords.openingTitle(opening))
        RecoveryWords.openingIntro().forEach(sink::sentence)
        sink.sentence(RecoveryWords.openButton(opening))
        sink.heading(RecoveryWords.openTroubleOrNull(opening))
        sink.sentence(RecoveryWords.wordsKeyLine(opening, studio))
        sink.sentence(RecoveryWords.wordsKeyLine(opening, null))
        sink.sentence(RecoveryWords.wordsDoneButton())
        RecoveryWords.wordsLines(opening).forEach(sink::sentence)
        file.unfinished.forEach { f ->
            sink.sentence(RecoveryWords.unfinishedTitle(f))
            sink.sentence(RecoveryWords.unfinishedNote(f, utc))
        }
    }

    fun setupAll(sink: Sink) {
        val base = templates.setupPage
        val its = templates.setupCore
        val names = base.models + listOf(io.cortexkit.alfonso.bridge.features.NameOfModel("anthropic/claude", "Claude Opus 5.6"))
        val fonsoNames = listOf<String?>("Juniper", null)
        val computerNames = listOf<ComputerName?>(studio, null)

        val journey = JourneyWords("Juniper")
        sink.sentence(journey.button(JourneyTarget("far", null, JourneyAvailability.CannotTakeIt, JourneyCosts(false, null, emptyList()))))
        sink.sentence(journey.cardTitle(JourneyCard("move", studio, null, JourneyState.StopIsStuck(null))))

        for (place in io.cortexkit.alfonso.bridge.setup.Place.entries) sink.sentence(SetupWords.tab(place))
        for (starting in listOf(false, true)) for (computer in computerNames) for (now in listOf(0L, 1_798_000_000_000L)) {
            for (details in io.cortexkit.alfonso.bridge.setup.Known.entries) {
                for (current in listOf(true, false)) for (readAt in listOf<Long?>(null, now - 3 * 60_000L, now - 3 * 86_400_000L)) {
                    sink.timedFn { n -> SetupWords.detailsNote(its.copy(details = details, isCurrent = current, readAt = readAt), starting, computer, n, utc) }
                }
            }
            sink.timedFn { n -> SetupWords.detailsNote(null, starting, computer, n, utc) }
        }

        // Team
        val memberBase = io.cortexkit.alfonso.bridge.setup.Member(FonsoId("f1"), "Tally", null, null, null)
        val roles = listOf<io.cortexkit.alfonso.bridge.setup.Role?>(
            null, io.cortexkit.alfonso.bridge.setup.Role.Head, io.cortexkit.alfonso.bridge.setup.Role.HeadOfProject("Harbour walk"),
            io.cortexkit.alfonso.bridge.setup.Role.WorkspaceHead, io.cortexkit.alfonso.bridge.setup.Role.HeadOfWorkspace("Harbour"),
        )
        val signs = listOf<io.cortexkit.alfonso.bridge.setup.Sign?>(null, io.cortexkit.alfonso.bridge.setup.Sign.DoNotDisturb, io.cortexkit.alfonso.bridge.setup.Sign.Asleep)
        for (role in roles) sink.sentence(SetupWords.role(role ?: io.cortexkit.alfonso.bridge.setup.Role.Head).let { if (role == null) null else it })
        val members = mutableListOf<io.cortexkit.alfonso.bridge.setup.Member>()
        for (r in roles) for (s in signs) for (purpose in listOf<String?>(null, "Draws maps")) {
            val m = memberBase.copy(role = r, sign = s, purpose = purpose)
            members += m
            member(sink, m)
        }
        sink.line(SetupWords.purpose(io.cortexkit.alfonso.bridge.setup.Team(null, null, null, null, emptyList(), null, emptyList())))
        for (reportsTo in listOf<io.cortexkit.alfonso.bridge.setup.ReportsTo?>(null, io.cortexkit.alfonso.bridge.setup.ReportsTo.You, io.cortexkit.alfonso.bridge.setup.ReportsTo.Fonso(members.first()))) {
            for (ws in listOf<String?>(null, "Harbour")) for (computer in computerNames) {
                val team = io.cortexkit.alfonso.bridge.setup.Team(
                    "Harbour walk", "project-1", "Makes handouts", reportsTo, members.take(3), ws, members.take(4),
                )
                readTeam(sink, team, computer)
                sink.sentence(SetupWords.reportsTo(reportsTo ?: io.cortexkit.alfonso.bridge.setup.ReportsTo.You))
            }
        }
        sink.sentence(SetupWords.hireUnder("Tally"))
        sink.sentence(SetupWords.hireUnder(null))

        // Setup tab rows and harnesses
        val harnesses = listOf<io.cortexkit.alfonso.bridge.setup.Harness?>(
            null, io.cortexkit.alfonso.bridge.setup.Harness("opencode2", null, io.cortexkit.alfonso.bridge.programs.Program.OpenCode),
            io.cortexkit.alfonso.bridge.setup.Harness("claude-code", null, io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode),
            io.cortexkit.alfonso.bridge.setup.Harness("broca", null, io.cortexkit.alfonso.bridge.programs.Program.ModelRunner),
            io.cortexkit.alfonso.bridge.setup.Harness("antigravity", null, io.cortexkit.alfonso.bridge.programs.Program.Antigravity),
            io.cortexkit.alfonso.bridge.setup.Harness("pi", null, io.cortexkit.alfonso.bridge.programs.Program.Pi),
            io.cortexkit.alfonso.bridge.setup.Harness("new-harness", "New Runner", io.cortexkit.alfonso.bridge.programs.Program.Other("new-harness")),
            io.cortexkit.alfonso.bridge.setup.Harness("new-harness", null, io.cortexkit.alfonso.bridge.programs.Program.Other("new-harness")),
        )
        for (h in harnesses) sink.sentence(SetupWords.harness(h))
        val modelsList = listOf<io.cortexkit.alfonso.bridge.setup.Model?>(
            null, io.cortexkit.alfonso.bridge.setup.Model("anthropic", "claude", null, null),
            io.cortexkit.alfonso.bridge.setup.Model("openai", "gpt", null, null),
            io.cortexkit.alfonso.bridge.setup.Model("other/p", "m", null, null),
        )
        for (m in modelsList) {
            sink.sentence(SetupWords.model(m, names))
            sink.sentence(SetupWords.modelLine(m, names))
        }
        for (row in io.cortexkit.alfonso.bridge.setup.PlanRow.entries) sink.sentence(SetupWords.planRow(row))
        for (k in io.cortexkit.alfonso.bridge.setup.Known.entries) for (starting in listOf(false, true)) {
            sink.sentence(SetupWords.targetsNote(k, starting, studio))
            sink.sentence(SetupWords.targetsNote(k, starting, null))
        }

        // Trouble and Refusal in all contexts, via plan news, start trouble, stop news and quiet news.
        val baseStart = io.cortexkit.alfonso.bridge.setup.Start(io.cortexkit.alfonso.bridge.setup.Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode), io.cortexkit.alfonso.bridge.setup.StartState.OnItsWay(io.cortexkit.alfonso.bridge.setup.OnItsWay.Sending))
        for (st in listOf(io.cortexkit.alfonso.bridge.setup.OnItsWay.Sending, io.cortexkit.alfonso.bridge.setup.OnItsWay.Checking)) {
            sink.sentence(SetupWords.startLine(baseStart.copy(state = io.cortexkit.alfonso.bridge.setup.StartState.OnItsWay(st)), "Juniper", studio))
        }
        sink.sentence(SetupWords.startLine(null, null, null))

        val baseCard = makeCard(io.cortexkit.alfonso.bridge.setup.Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode))
        val baseRow = makeQuietRow(io.cortexkit.alfonso.bridge.setup.QuietKind.DoNotDisturb)
        val troubles = allTroubles()
        for (tr in troubles) {
            for (computer in computerNames) for (fonso in fonsoNames) {
                sink.sentence(SetupWords.planNews(io.cortexkit.alfonso.bridge.setup.PlanNews.Trouble(tr), fonso, computer))
                sink.sentence(SetupWords.startLine(baseStart.copy(state = io.cortexkit.alfonso.bridge.setup.StartState.Trouble(tr)), fonso, computer))
                sink.sentence(SetupWords.moveStopNews(baseCard.copy(stopNews = io.cortexkit.alfonso.bridge.setup.StopNews.Trouble(tr)), fonso, computer))
                for (kind in io.cortexkit.alfonso.bridge.setup.QuietKind.entries) {
                    sink.sentence(SetupWords.quietNews(baseRow.copy(kind = kind, news = tr), fonso, computer))
                }
            }
        }
        sink.sentence(SetupWords.planNews(io.cortexkit.alfonso.bridge.setup.PlanNews.Replaced, "Juniper", studio))
        sink.sentence(SetupWords.planNews(io.cortexkit.alfonso.bridge.setup.PlanNews.CannotWaitNow, null, null))
        for (code in MOVE_CODES + listOf("model_not_served", "switch_not_cancellable", "brand_new_move_code")) {
            for (model in listOf<String?>(null, "Claude Opus 5.6")) {
                sink.sentence(SetupWords.moveRefusal(code, "Juniper", io.cortexkit.alfonso.bridge.setup.Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode), model, studio))
            }
        }

        // Plan sheets and plans
        val plan = makePlan()
        val sheetVariants: List<io.cortexkit.alfonso.bridge.setup.PlanSheet?> = listOf(
            null, io.cortexkit.alfonso.bridge.setup.PlanSheet.Reading, io.cortexkit.alfonso.bridge.setup.PlanSheet.Failed,
            io.cortexkit.alfonso.bridge.setup.PlanSheet.NotOffered, io.cortexkit.alfonso.bridge.setup.PlanSheet.Latest,
            io.cortexkit.alfonso.bridge.setup.PlanSheet.NothingWaits, io.cortexkit.alfonso.bridge.setup.PlanSheet.Waits(plan),
        )
        for (s in sheetVariants) for (fonso in fonsoNames) for (computer in computerNames) {
            sink.sentence(SetupWords.planSheetNote(s, fonso, computer))
        }
        sink.sentence(SetupWords.planSheetTitle("Juniper"))
        sink.sentence(SetupWords.planSheetTitle(null))

        val modelPair = io.cortexkit.alfonso.bridge.setup.Model("anthropic", "m1", null, null) to io.cortexkit.alfonso.bridge.setup.Model("anthropic", "m2", null, null)
        val changesVariants = listOf(
            io.cortexkit.alfonso.bridge.setup.PlanChanges(null, emptyList(), emptyList(), false),
            io.cortexkit.alfonso.bridge.setup.PlanChanges(modelPair, listOf(toolChange()), listOf(textChange()), true),
            io.cortexkit.alfonso.bridge.setup.PlanChanges(null, listOf(toolChange()), emptyList(), false),
            io.cortexkit.alfonso.bridge.setup.PlanChanges(null, emptyList(), listOf(textChange()), false),
        )
        val beginsList = listOf<io.cortexkit.alfonso.bridge.setup.Begins?>(
            null,
            io.cortexkit.alfonso.bridge.setup.Begins.AtRebuild(null),
            io.cortexkit.alfonso.bridge.setup.Begins.AtRebuild(io.cortexkit.alfonso.bridge.setup.Also(1_798_000_000_000L + 3600_000L, true)),
            io.cortexkit.alfonso.bridge.setup.Begins.AtRebuild(io.cortexkit.alfonso.bridge.setup.Also(1_798_000_000_000L + 3 * 86_400_000L, false)),
            io.cortexkit.alfonso.bridge.setup.Begins.AtReduction,
            io.cortexkit.alfonso.bridge.setup.Begins.CannotWait,
            io.cortexkit.alfonso.bridge.setup.Begins.WithNextMessage(false),
            io.cortexkit.alfonso.bridge.setup.Begins.WithNextMessage(true),
        )
        val buttonLists = listOf(
            emptyList(), listOf(io.cortexkit.alfonso.bridge.setup.ApplyButton.AtReduction, io.cortexkit.alfonso.bridge.setup.ApplyButton.Now),
            listOf(io.cortexkit.alfonso.bridge.setup.ApplyButton.Now), listOf(io.cortexkit.alfonso.bridge.setup.ApplyButton.WithNextMessage),
        )
        for (ch in changesVariants) for (b in beginsList) for (buttons in buttonLists) {
            for (tap in listOf<io.cortexkit.alfonso.bridge.setup.OnItsWay?>(null, io.cortexkit.alfonso.bridge.setup.OnItsWay.Sending, io.cortexkit.alfonso.bridge.setup.OnItsWay.Checking)) {
                for (flags in listOf(Triple(false, false, false), Triple(true, true, true), Triple(true, false, true), Triple(false, true, false))) {
                    val p = plan.copy(
                        begins = b, changes = ch, buttons = buttons, tap = tap,
                        cannotWait = flags.first, mayLoseThinking = flags.second, isWorking = flags.third, isInternal = ch.tools.isEmpty() && ch.instructions.isEmpty() && ch.model == null,
                        news = null,
                    )
                    for (fonso in listOf<String?>("Juniper", null)) readPlan(sink, p, fonso, studio, names)
                }
            }
        }
        for (btn in io.cortexkit.alfonso.bridge.setup.ApplyButton.entries) sink.sentence(SetupWords.applyButton(btn))
        for (c in io.cortexkit.alfonso.bridge.setup.Change.entries) sink.sentence(SetupWords.change(c))
        for (part in listOf(io.cortexkit.alfonso.bridge.setup.TextPart.OfThisFonso, io.cortexkit.alfonso.bridge.setup.TextPart.Titled("Project instructions"), io.cortexkit.alfonso.bridge.setup.TextPart.Titled("  "), io.cortexkit.alfonso.bridge.setup.TextPart.Other)) {
            sink.line(SetupWords.textPart(part))
        }
        for (mod in listOf<String?>(null, "prefrontal", "cerebellum", "magic-context", "unknown-mod")) {
            sink.sentence(SetupWords.planModule(mod))
            sink.sentence(SetupWords.planModule(mod))
        }
        sink.sentence(SetupWords.planInternal(plan.copy(isInternal = false)))
        SetupWords.planToolWords(toolChange().copy(words = null)).forEach(sink::line)

        // Move sheets and targets
        val targetHarnesses = listOf(
            io.cortexkit.alfonso.bridge.setup.Harness("claude-code", "Claude Code", io.cortexkit.alfonso.bridge.programs.Program.ClaudeCode),
            io.cortexkit.alfonso.bridge.setup.Harness("other", "Other Harness", io.cortexkit.alfonso.bridge.programs.Program.Other("other")),
            io.cortexkit.alfonso.bridge.setup.Harness("other2", null, io.cortexkit.alfonso.bridge.programs.Program.Other("other2")),
        )
        val whyNots = listOf<io.cortexkit.alfonso.bridge.setup.WhyNot>(
            io.cortexkit.alfonso.bridge.setup.WhyNot.RunsOnIt,
            io.cortexkit.alfonso.bridge.setup.WhyNot.NotSupported,
            io.cortexkit.alfonso.bridge.setup.WhyNot.NotReady(emptyList()),
            io.cortexkit.alfonso.bridge.setup.WhyNot.NotReady(listOf("magic-context")),
            io.cortexkit.alfonso.bridge.setup.WhyNot.NotReady(listOf("magic-context", "prefrontal")),
            io.cortexkit.alfonso.bridge.setup.WhyNot.NotReady(listOf("magic-context", "prefrontal", "broca", "unknown-mod", "unknown-mod")),
            io.cortexkit.alfonso.bridge.setup.WhyNot.FonsoMoves,
            io.cortexkit.alfonso.bridge.setup.WhyNot.HistoryCannotLeave,
            io.cortexkit.alfonso.bridge.setup.WhyNot.HistoryCannotArrive,
            io.cortexkit.alfonso.bridge.setup.WhyNot.HistoryUnreadable,
            io.cortexkit.alfonso.bridge.setup.WhyNot.MemoryCannotFollow,
            io.cortexkit.alfonso.bridge.setup.WhyNot.Other,
        )
        val targets = whyNots.map { io.cortexkit.alfonso.bridge.setup.Target(targetHarnesses[0], "module", io.cortexkit.alfonso.bridge.setup.Offered.No(it)) } +
            listOf(io.cortexkit.alfonso.bridge.setup.Target(targetHarnesses[1], "module", io.cortexkit.alfonso.bridge.setup.Offered.Yes(io.cortexkit.alfonso.bridge.setup.History.StaysBehind, "Notice text")))
        readMoveSheet(sink, io.cortexkit.alfonso.bridge.setup.MoveSheet.Harnesses(targets), "Juniper", studio, names)
        readMoveSheet(sink, io.cortexkit.alfonso.bridge.setup.MoveSheet.Harnesses(targets), null, null, names)
        for (ml in listOf<io.cortexkit.alfonso.bridge.setup.ModelList?>(null, io.cortexkit.alfonso.bridge.setup.ModelList.Failed, io.cortexkit.alfonso.bridge.setup.ModelList.Models(listOf(io.cortexkit.alfonso.bridge.setup.Model("a", "b", null, null))))) {
            readMoveSheet(sink, io.cortexkit.alfonso.bridge.setup.MoveSheet.Models(targetHarnesses[0], ml), "Juniper", studio, names)
        }
        val histories = listOf(
            io.cortexkit.alfonso.bridge.setup.History.StaysBehind,
            io.cortexkit.alfonso.bridge.setup.History.Copied(io.cortexkit.alfonso.bridge.setup.WayBack.ComesBack),
            io.cortexkit.alfonso.bridge.setup.History.Copied(io.cortexkit.alfonso.bridge.setup.WayBack.OneWay),
            io.cortexkit.alfonso.bridge.setup.History.Copied(io.cortexkit.alfonso.bridge.setup.WayBack.Unknown),
        )
        for (hist in histories) for (notice in listOf<String?>(null, "Read this notice first")) for (changed in listOf(false, true)) for (toH in targetHarnesses) {
            val q = io.cortexkit.alfonso.bridge.setup.MoveQuestion(io.cortexkit.alfonso.bridge.setup.QuestionId(1), toH, io.cortexkit.alfonso.bridge.setup.Model("anthropic", "m1", null, null), hist, notice, changed, true)
            readMoveSheet(sink, io.cortexkit.alfonso.bridge.setup.MoveSheet.Question(q), "Juniper", studio, names)
            readMoveSheet(sink, io.cortexkit.alfonso.bridge.setup.MoveSheet.Question(q), null, null, names)
        }

        // Move cards
        val moveStates = listOf(
            io.cortexkit.alfonso.bridge.setup.MoveState.Moves, io.cortexkit.alfonso.bridge.setup.MoveState.GoesBack,
            io.cortexkit.alfonso.bridge.setup.MoveState.Stuck(null), io.cortexkit.alfonso.bridge.setup.MoveState.Done,
            io.cortexkit.alfonso.bridge.setup.MoveState.Stopped(true, null, null),
            io.cortexkit.alfonso.bridge.setup.MoveState.Stopped(false, null, null),
            io.cortexkit.alfonso.bridge.setup.MoveState.Stuck("Context and Memory Manager refused a step of the move, so the move couldn’t finish."),
        ) + io.cortexkit.alfonso.bridge.setup.StepName.entries.map { io.cortexkit.alfonso.bridge.setup.MoveState.Stopped(false, it, null) }
        val stepStates = listOf<io.cortexkit.alfonso.bridge.setup.StepState>(
            io.cortexkit.alfonso.bridge.setup.StepState.Done, io.cortexkit.alfonso.bridge.setup.StepState.Running,
            io.cortexkit.alfonso.bridge.setup.StepState.Waiting(null, null),
            io.cortexkit.alfonso.bridge.setup.StepState.Waiting(1_798_000_000_000L + 600_000L, null),
        ) + io.cortexkit.alfonso.bridge.setup.WaitsFor.entries.map { io.cortexkit.alfonso.bridge.setup.StepState.Waiting(1_798_000_000_000L + 600_000L, it) } +
            listOf(io.cortexkit.alfonso.bridge.setup.StepState.Failed, io.cortexkit.alfonso.bridge.setup.StepState.NotYet)
        val stopNewsList = listOf<io.cortexkit.alfonso.bridge.setup.StopNews?>(null, io.cortexkit.alfonso.bridge.setup.StopNews.TooLate)
        for (ms in moveStates) for (ss in stepStates) {
            val steps = listOf(io.cortexkit.alfonso.bridge.setup.Step(io.cortexkit.alfonso.bridge.setup.StepName.Summarize, ss, 340L to 880L), io.cortexkit.alfonso.bridge.setup.Step(io.cortexkit.alfonso.bridge.setup.StepName.Pause, ss, null))
            val c = baseCard.copy(state = ms, steps = steps)
            readMoveCard(sink, c, "Juniper", studio)
        }
        for (sn in stopNewsList) sink.sentence(SetupWords.moveStopNews(baseCard.copy(stopNews = sn), "Juniper", studio))
        for (onw in listOf<io.cortexkit.alfonso.bridge.setup.OnItsWay?>(null, io.cortexkit.alfonso.bridge.setup.OnItsWay.Sending, io.cortexkit.alfonso.bridge.setup.OnItsWay.Checking)) {
            sink.sentence(SetupWords.stopOnItsWay(onw))
        }
        for (sn in io.cortexkit.alfonso.bridge.setup.StepName.entries) {
            sink.sentence(SetupWords.moveStepName(sn, targetHarnesses[2], "Juniper"))
            sink.sentence(SetupWords.moveStepName(sn, targetHarnesses[0], null))
        }
        for (w in io.cortexkit.alfonso.bridge.setup.WaitsFor.entries) sink.sentence(SetupWords.waitsFor(w))
        for (part in listOf(io.cortexkit.alfonso.bridge.setup.StepState.Done, io.cortexkit.alfonso.bridge.setup.StepState.Running, io.cortexkit.alfonso.bridge.setup.StepState.Waiting(null, null), io.cortexkit.alfonso.bridge.setup.StepState.Failed, io.cortexkit.alfonso.bridge.setup.StepState.NotYet)) {
            sink.sentence(SetupWords.moveStepState(part))
        }

        // Quiet states and choices
        val quiest = listOf<io.cortexkit.alfonso.bridge.setup.Quiet?>(
            null,
            io.cortexkit.alfonso.bridge.setup.Quiet.ByPerson(null), io.cortexkit.alfonso.bridge.setup.Quiet.ByPerson(1_798_000_000_000L),
            io.cortexkit.alfonso.bridge.setup.Quiet.ByItself(1_798_000_000_000L),
            io.cortexkit.alfonso.bridge.setup.Quiet.ForAll(null), io.cortexkit.alfonso.bridge.setup.Quiet.ForAll(1_798_000_000_000L),
            io.cortexkit.alfonso.bridge.setup.Quiet.UntilRestart,
        )
        for (kind in io.cortexkit.alfonso.bridge.setup.QuietKind.entries) for (q in quiest) for (fonso in fonsoNames) {
            val r = baseRow.copy(kind = kind, state = q, canEnd = true, choices = io.cortexkit.alfonso.bridge.setup.Until.entries)
            readQuiet(sink, r, fonso, studio)
            sink.sentence(SetupWords.endQuiet(kind, fonso))
        }

        // Exhaustive line diff before/after
        for (lines in listOf<List<io.cortexkit.alfonso.bridge.setup.Line>?>(null, emptyList(), listOf(io.cortexkit.alfonso.bridge.setup.Line.Before("old {x}"), io.cortexkit.alfonso.bridge.setup.Line.After("new /y")))) {
            for (cut in listOf(false, true)) {
                SetupWords.textChangeLines(textChange().copy(lines = lines, isCut = cut)).forEach(sink::line)
            }
        }
    }

    private fun toolChange() = io.cortexkit.alfonso.bridge.setup.ToolChange("read_file", "cerebellum", io.cortexkit.alfonso.bridge.setup.Change.Changed, Pair("{\"a\":1}", "{\"a\":2}"))

    private fun textChange() = io.cortexkit.alfonso.bridge.setup.TextChange(io.cortexkit.alfonso.bridge.setup.TextPart.Other, "prefrontal", io.cortexkit.alfonso.bridge.setup.Change.Changed, listOf(io.cortexkit.alfonso.bridge.setup.Line.Before("old")), false)

    private fun makePlan() = io.cortexkit.alfonso.bridge.setup.Plan(
        generation = 1, begins = io.cortexkit.alfonso.bridge.setup.Begins.AtReduction,
        changes = io.cortexkit.alfonso.bridge.setup.PlanChanges(null, emptyList(), emptyList(), false),
        isInternal = false, seesNow = null, buttons = listOf(io.cortexkit.alfonso.bridge.setup.ApplyButton.AtReduction, io.cortexkit.alfonso.bridge.setup.ApplyButton.Now),
        canTap = true, cannotWait = false, mayLoseThinking = false, isWorking = false, tap = null, news = null,
    )

    private fun makeCard(harness: io.cortexkit.alfonso.bridge.setup.Harness) = io.cortexkit.alfonso.bridge.setup.MoveCard(
        switch = "sw1", to = harness, state = io.cortexkit.alfonso.bridge.setup.MoveState.Moves, steps = emptyList(),
        canStop = true, stop = null, stopNews = null, canTryAgain = false,
    )

    private fun makeQuietRow(kind: io.cortexkit.alfonso.bridge.setup.QuietKind) = io.cortexkit.alfonso.bridge.setup.QuietRow(
        kind = kind, state = null, choices = io.cortexkit.alfonso.bridge.setup.Until.entries, canEnd = true, isSending = false, news = null,
    )

    private fun allTroubles(): List<io.cortexkit.alfonso.bridge.setup.Trouble> {
        val codes = PLAN_CODES + QUIET_CODES + MOVE_CODES + listOf("unknown_code")
        val refusals = listOf<io.cortexkit.alfonso.bridge.setup.Refusal>(
            io.cortexkit.alfonso.bridge.setup.Refusal.FonsoMoves, io.cortexkit.alfonso.bridge.setup.Refusal.Storage,
        ) + codes.map { io.cortexkit.alfonso.bridge.setup.Refusal.Code(it) }
        return listOf(io.cortexkit.alfonso.bridge.setup.Trouble.NotSent, io.cortexkit.alfonso.bridge.setup.Trouble.NotKnown) +
            refusals.map { io.cortexkit.alfonso.bridge.setup.Trouble.Refused(it) }
    }

    private val PLAN_CODES = listOf("operator_required", "runner_head_not_runner_head")
    private val QUIET_CODES = listOf("until_not_in_future", "person_route_required", "operator_required", "unknown_head", "invalid_request", "storage_error")
    private val MOVE_CODES = listOf(
        "agent_moving", "agent_archived", "switch_in_progress", "same_harness", "harness_unsupported", "move_unavailable",
        "agent_unknown", "store_unavailable", "sealed_history_source_unsupported", "sealed_history_destination_unsupported",
        "sealed_history_parts_unreadable", "sealed_history_compaction_unsupported", "move_check_unavailable",
    )

    fun recoveryAll(sink: Sink) {
        sink.sentence(RecoveryWords.notSavedOutside())
        for (name in listOf(null, "backup.ckrec", "my backup.ckrec")) sink.heading(RecoveryWords.leftBehind(name))
        io.cortexkit.alfonso.bridge.recovery.Touch.entries.forEach { sink.sentence(RecoveryWords.button(it)) }
        Means.entries.forEach { sink.sentence(RecoveryWords.make(it)) }
        sink.sentence(RecoveryWords.verifyNote(io.cortexkit.alfonso.bridge.recovery.Make.Works))
        sink.sentence(RecoveryWords.verifyNote(io.cortexkit.alfonso.bridge.recovery.Make.Past))
        RecoveryMark.entries.forEach { sink.sentence(RecoveryWords.mark(it)) }
        val baseCard = templates.cardIs
        val making = (baseCard.now as CardNow.Is).making
        val basePage = making.page
        val computers = listOf<ComputerName?>(studio, null, ComputerName(" ", null))

        for (cn in computers) {
            val c = baseCard.copy(name = cn)
            sink.sentence(RecoveryWords.sender())
            for (now in listOf<CardNow>(CardNow.Reading, CardNow.NotRead, CardNow.NoLongerOpen, CardNow.Is(making))) {
                sink.heading(RecoveryWords.cardNow(c.copy(now = now)))
            }
            sink.sentence(RecoveryWords.notVault())
            sink.sentence(RecoveryWords.askedText(c))
            readCardPage(sink, c)
            t(sink, RecoveryWords.expiry(making.copy(page = basePage.copy(stage = Stage.Asked, endsAt = 1_798_000_000_000L + 9 * 60_000L)), 1_798_000_000_000L))
            for (sk in listOf<String?>(null, "3f9c a1d2")) sink.sentence(RecoveryWords.keyFact(making.copy(shortKey = sk)))
            for (fa in listOf<io.cortexkit.alfonso.bridge.recovery.Facts?>(null, io.cortexkit.alfonso.bridge.recovery.Facts("a".repeat(32), 1_798_000_000_000L))) {
                sink.timedFn { now -> RecoveryWords.askedAt(making.copy(page = basePage.copy(facts = fa)), now, utc) }
            }
            // stage variants with all lines, makes and flags
            val stages = listOf<Stage>(
                Stage.Asked, Stage.Passkey, Stage.CannotLock, Stage.Approval, Stage.Sealing, Stage.Again,
                Stage.Unsaved("file.ckrec", false), Stage.Unsaved("file.ckrec", true), Stage.Saving("file.ckrec"), Stage.Saved("file.ckrec"),
                Stage.Declining,
            ) + allEnds().map { Stage.Over(it) }
            for (stage in stages) {
                for (passkeyLeft in listOf(false, true)) for (mayExist in listOf(false, true)) for (askLeave in listOf(false, true)) {
                    for (passkey in listOf<String?>("CortexKit recovery 3f9ca1d2", null)) {
                        val m = making.copy(stageAndPage(basePage, stage, passkeyLeft, mayExist, askLeave), passkey = passkey)
                        val card = c.copy(now = CardNow.Is(m))
                        readCardPage(sink, card)
                    }
                }
            }
            // All lines and makes on Asked/Sealing
            for (line in allRecoveryLines()) {
                sink.sentence(RecoveryWords.line(line, cn))
                val p = basePage.copy(line = line)
                readCardPage(sink, c.copy(now = CardNow.Is(making.copy(page = p))))
            }
            for (mk in listOf<Make>(Make.Works, Make.Past) + allNoMakes().map { Make.Not(it) }) {
                for (declines in listOf(false, true)) {
                    readCardPage(sink, c.copy(now = CardNow.Is(making.copy(page = basePage.copy(make = mk, declines = declines)))))
                }
            }
            // All refusals directly with and without remedy
            for (code in ALL_RECOVERY_CODES) for (rem in listOf<ComputerName?>(null, otherComputer)) {
                sink.sentence(RecoveryWords.refusal(io.cortexkit.alfonso.bridge.recovery.Refusal(code, rem?.name), rem, cn))
            }
        }

        // OpeningPage and troubles
        val wordsPage = templates.openingWords
        val starts = listOf<io.cortexkit.alfonso.bridge.recovery.OpeningPage>(
            io.cortexkit.alfonso.bridge.recovery.OpeningPage.Start(null, false),
            io.cortexkit.alfonso.bridge.recovery.OpeningPage.Start(io.cortexkit.alfonso.bridge.recovery.Trouble.NotAFile, false),
        ) + io.cortexkit.alfonso.bridge.recovery.NotOpened.entries.map {
            io.cortexkit.alfonso.bridge.recovery.OpeningPage.Start(io.cortexkit.alfonso.bridge.recovery.Trouble.NotOpened(it), isBusy = true)
        }
        for (op in starts + listOf<io.cortexkit.alfonso.bridge.recovery.OpeningPage>(wordsPage)) {
            sink.sentence(RecoveryWords.openingTitle(op))
            RecoveryWords.openingIntro().forEach(sink::sentence)
            sink.sentence(RecoveryWords.openButton(op))
            sink.heading(RecoveryWords.openTroubleOrNull(op))
            sink.sentence(RecoveryWords.wordsKeyLine(op, studio))
            sink.sentence(RecoveryWords.wordsKeyLine(op, null))
            sink.sentence(RecoveryWords.wordsDoneButton())
            RecoveryWords.wordsLines(op).forEach(sink::sentence)
        }
        sink.heading(RecoveryWords.openTrouble(io.cortexkit.alfonso.bridge.recovery.Trouble.NotAFile))
        for (no in io.cortexkit.alfonso.bridge.recovery.NotOpened.entries) {
            sink.heading(RecoveryWords.openTrouble(io.cortexkit.alfonso.bridge.recovery.Trouble.NotOpened(no)))
        }

        // Unfinished files
        for (has in listOf(false, true)) for (name in listOf<ComputerName?>(studio, null)) {
            val uf = io.cortexkit.alfonso.bridge.features.UnfinishedFile(ComputerKey("k"), name, "card", 1_798_000_000_000L, has, "3f9c a1d2")
            sink.sentence(RecoveryWords.unfinishedTitle(uf))
            sink.sentence(RecoveryWords.unfinishedNote(uf, utc))
        }
    }

    private fun stageAndPage(base: io.cortexkit.alfonso.bridge.recovery.Page, stage: Stage, passkeyLeft: Boolean, mayExist: Boolean, askLeave: Boolean): io.cortexkit.alfonso.bridge.recovery.Page =
        base.copy(stage = stage, passkeyIsLeft = passkeyLeft, mayExist = mayExist, asksToLeave = askLeave)

    private fun allEnds(): List<io.cortexkit.alfonso.bridge.recovery.End> = listOf(
        io.cortexkit.alfonso.bridge.recovery.End.Expired, io.cortexkit.alfonso.bridge.recovery.End.Withdrawn,
        io.cortexkit.alfonso.bridge.recovery.End.AnsweredElsewhere, io.cortexkit.alfonso.bridge.recovery.End.Declined,
        io.cortexkit.alfonso.bridge.recovery.End.NoLongerOpen, io.cortexkit.alfonso.bridge.recovery.End.WrongFile,
        io.cortexkit.alfonso.bridge.recovery.End.NoAnswer, io.cortexkit.alfonso.bridge.recovery.End.Left,
        io.cortexkit.alfonso.bridge.recovery.End.WasApproved,
    ) + ALL_RECOVERY_CODES.map { io.cortexkit.alfonso.bridge.recovery.End.Refused(io.cortexkit.alfonso.bridge.recovery.Refusal(it, "fed-computer:0011")) }

    private fun allRecoveryLines(): List<io.cortexkit.alfonso.bridge.recovery.Line> {
        val base = listOf<io.cortexkit.alfonso.bridge.recovery.Line>(
            io.cortexkit.alfonso.bridge.recovery.Line.PasskeyFailed, io.cortexkit.alfonso.bridge.recovery.Line.CouldNotLock,
            io.cortexkit.alfonso.bridge.recovery.Line.NotApproved, io.cortexkit.alfonso.bridge.recovery.Line.WrongSignature,
            io.cortexkit.alfonso.bridge.recovery.Line.NotStored, io.cortexkit.alfonso.bridge.recovery.Line.NotDeclined,
            io.cortexkit.alfonso.bridge.recovery.Line.NoFileYet(null),
        ) + ALL_RECOVERY_CODES.map { io.cortexkit.alfonso.bridge.recovery.Line.NoFileYet(io.cortexkit.alfonso.bridge.recovery.Refusal(it, null)) }
        val noChecks = listOf(
            io.cortexkit.alfonso.bridge.approval.NoCheck.NoScreenLock, io.cortexkit.alfonso.bridge.approval.NoCheck.KeyGone, io.cortexkit.alfonso.bridge.approval.NoCheck.Other,
        )
        return base + noChecks.map { io.cortexkit.alfonso.bridge.recovery.Line.NoCheck(it) }
    }

    private fun allNoMakes(): List<NoMake> {
        val base = listOf<NoMake>(
            NoMake.CannotBeRead, NoMake.Over(io.cortexkit.alfonso.bridge.signed.Clock.Computer),
            NoMake.Over(io.cortexkit.alfonso.bridge.signed.Clock.Phone), NoMake.MayBeDeclined, NoMake.NoPasskeys,
        )
        val notHere = listOf(
            io.cortexkit.alfonso.bridge.approval.NotHere.Preparing, io.cortexkit.alfonso.bridge.approval.NotHere.NoScreenLock,
            io.cortexkit.alfonso.bridge.approval.NotHere.NotAccepted, io.cortexkit.alfonso.bridge.approval.NotHere.NotAcceptedAtTheVault,
            io.cortexkit.alfonso.bridge.approval.NotHere.VaultTakesNoPhones, io.cortexkit.alfonso.bridge.approval.NotHere.VaultRefusesThisPhone,
            io.cortexkit.alfonso.bridge.approval.NotHere.VaultWantsAWord("ab12"), io.cortexkit.alfonso.bridge.approval.NotHere.VaultIsElsewhere,
            io.cortexkit.alfonso.bridge.approval.NotHere.VaultIsAway,
        )
        return base + notHere.map { NoMake.NotHere(it) }
    }

    private val ALL_RECOVERY_CODES: List<Code> = listOf(
        Code.CarrierRequired, Code.NotFound, Code.PhoneNotAttested, Code.InvalidParams, Code.PairingUnavailable,
        Code.PhoneNotRegistered, Code.ApprovalKeyUnproven, Code.HomeElsewhere, Code.SetupIncomplete, Code.ApprovalInvalid,
        Code.RequestUnknown, Code.InProgress, Code.TransportInvalid, Code.ChangeUnfinished, Code.NoRecoveryKey,
        Code.KeyChanged, Code.KeyUnreadable, Code.StoreError, Code.NoAnswerInTime, Code.ProviderUnavailable,
        Code.Warming, Code.Reloading, Code.TargetUnavailable, Code.Other("brand_new_vault_code"),
    )
}

