package io.cortexkit.alfonso.approvals

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalResources
import io.cortexkit.alfonso.bridge.approval.*
import io.cortexkit.alfonso.bridge.approvalwords.*
import io.cortexkit.alfonso.bridge.approvalwords.ChangeWords
import io.cortexkit.alfonso.bridge.signed.Facts
import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.bridge.signed.Destination
import io.cortexkit.alfonso.bridge.signed.Permission
import io.cortexkit.alfonso.bridge.signed.Policy
import io.cortexkit.alfonso.bridge.signed.RunsOn
import io.cortexkit.alfonso.bridge.signed.Settings
import io.cortexkit.alfonso.bridge.signed.VaultChange
import io.cortexkit.alfonso.bridge.signed.Wants
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.words.Ages
import io.cortexkit.alfonso.approvals.legacy.ApprovalWords
import io.cortexkit.alfonso.approvals.legacy.legacyPartName
import io.cortexkit.alfonso.approvals.legacy.SettingsWords as OldSettings
import io.cortexkit.alfonso.approvals.legacy.SignedWords as OldSigned
import io.cortexkit.alfonso.words.Clock
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence as AndroidSentence
import io.cortexkit.alfonso.words.Texts
import io.cortexkit.alfonso.words.clockOf
import io.cortexkit.alfonso.words.textsOf
import io.cortexkit.alfonso.words.then
import java.time.Instant
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** Fixed-clock wording for hand-built pictures. The tests of recorded cards get their words from Rust instead. */
@Composable
internal fun fixtureWords(page: Page): Shown {
    val context = LocalContext.current
    val resources = LocalResources.current
    return remember(context, resources, page) { FixtureWords(textsOf(resources), clockOf(context)).of(page) }
}

private class FixtureWords(private val texts: Texts, private val clock: Clock) {
    private val now = Instant.parse("2026-12-23T14:06:00Z").toEpochMilli()
    private fun sentence(text: String) = Sentence(Language.English, listOf(Piece.Words(text)))
    private fun AndroidSentence.shared() = sentence(texts.write(this))
    private fun io.cortexkit.alfonso.words.Line.shared() = sentence(texts.write(this))
    private fun string(id: Int) = AndroidSentence(id, null, emptyList()).shared()
    private fun heading(heading: io.cortexkit.alfonso.words.Heading?) = heading?.let { Heading(it.title.shared(), it.text?.shared(), null) }

    fun of(page: Page): Shown {
        val state = ApprovalWords.state(page)
        val note = page.line?.let { ApprovalWords.line(it, page) }?.takeUnless { it == state?.title }
        val what = page.what
        val title = what?.kind?.let(ApprovalWords::question)?.shared()
        val settled = (page.state as? State.Settled)?.settled
        val signed = page.signed
        val name = when (val who = page.who) { is Who.Fonso -> who.fonso.name; is Who.Worker -> who.of.name; else -> null }
        return Shown(
            card = null,
            head = Head(ApprovalWords.title(page.who).shared(), ApprovalWords.work(page.who)?.shared(),
                ApprovalWords.place(page.place).shared(), ApprovalWords.askedOn(page.place)?.shared(), filedBy = null),
            state = heading(state),
            settled = settled?.let { SettledWords(it.at?.let { at -> Ages.spelled(at, now).words.shared() }, string(R.string.approval_always_allowed),
                ApprovalWords.replaced(it)?.shared(), string(R.string.approval_open_newer)) },
            line = note?.shared(),
            question = title?.let { Heading(it, what?.kind?.let(ApprovalWords::warning)?.shared(), null) },
            leftOut = io.cortexkit.alfonso.bridge.approvalwords.LeftOut(null, null, emptyList(), null),
            end = ApprovalWords.end(page.end, STEADY)?.words?.shared(),
            continueUntil = ApprovalWords.continueUntil(page, STEADY)?.words?.shared(),
            silence = (ApprovalWords.silence(page.silence) as? io.cortexkit.alfonso.words.Line.Ours)?.sentence?.shared(),
            details = Details(OldSigned.why(name).shared(), what?.command?.let(ApprovalWords::keepsRunning)?.shared(),
                what?.source?.let(ApprovalWords::source)?.shared(), string(R.string.approval_trial), null,
                what?.comparison?.let { ComparisonWords(string(R.string.flow_what_changed), emptyList(), ApprovalWords.comparedWith(it.against.text).shared()) },
                string(R.string.approval_capabilities)),
            media = null,
            spendsFor = emptyList(),
            lookalikes = ApprovalWords.lookalikes(page)?.shared(),
            field = what?.field?.let { field -> FieldWords(string(R.string.approval_type_here),
                (if (field.cleared && field.state == FieldState.Empty) string(R.string.approval_field_cleared)
                else ApprovalWords.sealedFor(field.requester?.text, page.place).shared()),
                if (field.state == FieldState.TooLong) string(R.string.approval_field_too_long) else null) },
            sections = page.sections.map { SectionWords(ApprovalWords.limit(it.section).shared(), ApprovalWords.missing(it)?.shared(), null, emptyList()) },
            ticks = page.ticksAllow?.let { TicksWords(string(R.string.install_you_allow), ApprovalWords.ticks(it)?.shared(),
                (it as? TicksAllow.These)?.permissions.orEmpty().map(::permissionWords)) },
            toRead = page.text?.let { TextWords(ApprovalWords.textLabel(it).shared(), ApprovalWords.text(it)?.shared(), notes = emptyList()) },
            programs = page.programs?.let { ProgramWords(string(R.string.programs_from_now_on), string(R.string.programs_project),
                string(R.string.programs_programs), string(R.string.programs_worktrees), ApprovalWords.programs(it.are)?.shared()) },
            options = page.options.map { one ->
                val lasting = one.signs?.choice
                val changes = (signed?.facts as? Facts.Settings)?.settings?.changes?.size?.toLong() ?: 0
                val label = when {
                    ApprovalWords.isRunOnce(page, one) -> string(R.string.escape_run_once)
                    lasting != null -> ApprovalWords.forGood(lasting, now, clock).words.shared()
                    one.label.text.isNotBlank() -> null
                    signed?.noDoes == NoDoes.LeavesTheFile -> sentence("Keep the approved ones")
                    what?.kind == Kind.Settings && changes > 0 && signed?.noDoes == NoDoes.NotSaid -> sentence("Don’t use the new settings")
                    what?.kind == Kind.Settings && changes > 0 && signed?.noDoes == NoDoes.PutsBack -> OldSettings.undo(changes).shared()
                    else -> ApprovalWords.no().shared()
                }
                OptionWords(inFolderChoice = false, label, ApprovalWords.hint(one)?.shared(), one.pale?.let { ApprovalWords.pale(it, page).shared() },
                    ApprovalWords.thenATap(one)?.shared(), (ApprovalWords.waits(one) ?: page.sections.firstOrNull { !it.fits }?.let(ApprovalWords::missing)
                        ?: page.ticksAllow?.let(ApprovalWords::ticks) ?: page.text?.let(ApprovalWords::text))?.shared(), lasting?.let(::permissionWords))
            },
            folderChoice = null,
            onlyDecline = page.onlyDecline?.let { ApprovalWords.onlyDecline(it, page.who).shared() },
            danger = Heading(string(R.string.offer_danger), string(R.string.offer_danger_explained), null),
            signed = signed?.let { signed(page, it) },
            keyNote = null,
            tryAgain = string(R.string.try_again), sendAgain = null, openPermissions = string(R.string.approval_open_permissions),
        )
    }

    private fun permissionWords(good: ForGood) = PermissionWords(ApprovalWords.computers(good, areAll = true)?.shared(), OldSigned.replaces(good.permission)?.shared())

    private fun destination(to: Destination) = DestinationWords(OldSigned.destination(to).label.shared(), OldSigned.keyPlace(to)?.shared())

    private fun signed(page: Page, signed: Signed): SignedWords {
        val facts = signed.facts
        val use = (facts as? Facts.SecretUse)?.secretUse
        val settings = (facts as? Facts.Settings)?.settings
        val changes = settings?.takeIf { it.effect?.rollsBackTo == null }?.changes?.size?.toLong() ?: 0L
        val title = when {
            changes > 0 -> OldSettings.changed(changes).shared()
            facts != null -> OldSigned.title(facts, page.computer).shared()
            else -> string(R.string.approval_elsewhere)
        }
        val meaning = if (changes > 0) OldSettings.notYet(changes) else facts?.let(OldSigned::explanation)
        val chosen = signed.lengths.find { it.id == signed.length }
        val covers = chosen?.let(OldSigned::workers)?.takeIf { use == null }?.let(::listOf)
            ?: use?.requests?.mapNotNull { it.says }?.map(OldSigned::covers)?.distinct().orEmpty()
        val permissions = when (facts) {
            is Facts.Permission -> listOf(facts.permission)
            is Facts.Permissions -> facts.permissions
            is Facts.Install -> facts.install.permissions.map { it.permission }
            else -> emptyList()
        }
        val vault = signed.vault?.name?.let { ComputerName(it, null) }
        return SignedWords(
            question = Heading(title, meaning?.shared(), null),
            askerNote = use?.requests?.firstNotNullOfOrNull { it.says?.asks?.let(OldSigned::askerNote) }?.shared(),
            requests = use?.requests?.mapIndexed { at, it ->
                val request = it.says
                val wants = request?.wants
                RequestWords(if (request == null) string(R.string.no_unreadable) else null, signed.things.getOrNull(at)?.let(OldSigned::switch)?.shared(),
                    (wants as? Wants.Secret)?.goesTo?.let(::destination),
                    (wants as? Wants.Sudo)?.let { OldSigned.undoable(it.undoable, request.asks).shared() },
                    request?.asks?.let { OldSigned.why(it).shared() }, request?.asks?.let { OldSigned.expects(it).shared() },
                    request?.let { OldSigned.askedFrom(it, vault)?.shared() }, request?.let { OldSigned.presses(it, use)?.shared() }, null)
            }.orEmpty(),
            lengths = signed.lengths.map { one ->
                val length = one.lasts?.let { OldSigned.lasts(it, now, clock).words }
                val with = length?.let { if (signed.lengths.count { it.lasts == one.lasts } == 1) it else it.then(OldSigned.workers(one)) }
                io.cortexkit.alfonso.bridge.ApprovalSentenceSlot(with?.shared())
            },
            lengthsTitle = string(R.string.how_long),
            reach = if (settings == null) chosen?.let { OldSigned.reach(it.reach, vault ?: page.computer, page.computer)?.shared() } else null,
            covers = covers.map { it.shared() },
            lastsLong = signed.yes?.let { yes -> facts?.let { heading(OldSigned.lastsLong(yes, it)) } },
            yes = signed.yes?.let { if (signed.noDoes == NoDoes.LeavesTheFile) sentence("Use the new settings") else OldSigned.yes(it, signed).shared() },
            noYes = if (signed.noYes == NoYes.OnlyNo && signed.onlyNo.isNotEmpty()) signed.onlyNo.map { OldSigned.onlyNo(it).shared() }.distinct()
                else listOfNotNull(signed.noYes?.let { OldSigned.noYes(it, signed, page.computer).shared() }),
            openSettings = string(R.string.open_settings),
            permissions = permissions.map { permission(it, signed, facts is Facts.Permission) },
            settings = settings?.let { settings(it, signed, page) },
            install = (facts as? Facts.Install)?.install?.let { install ->
                InstallWords(OldSigned.runsOn(install, page.computer, vault.takeIf { install.runsOn is RunsOn.Member }).shared(),
                    OldSigned.version(install).shared(), string(R.string.install_you_allow), install.requests.map { request ->
                        InstallRequestWords(OldSigned.wants(request.wants).label.shared(), destination(request.goesTo),
                            OldSigned.methods(request.methods)?.shared(), OldSigned.lasts(request.lasts, now, clock).words.shared())
                    }, string(R.string.install_says_itself),
                    signed.saysItself?.source?.let { ApprovalWords.source(it).shared() }, string(R.string.approval_trial),
                    signed.saysItself?.comparison?.let { ComparisonWords(string(R.string.flow_what_changed), emptyList(), ApprovalWords.comparedWith(it.against.text).shared()) },
                    string(R.string.approval_capabilities))
            },
            vault = (facts as? Facts.VaultAccess)?.vaultAccess?.let { access ->
                val grants = when (val change = access.change) { is VaultChange.TakesIn -> change.gets; is VaultChange.Gives -> listOf(change.grant) }
                VaultWords(grants.map { OldSigned.grant(it).shared() }, OldSigned.askedName(access)?.shared(), OldSigned.untilRevoked().shared())
            },
            transfer = null,
        )
    }

    private fun permission(permission: Permission, signed: Signed, alone: Boolean) = SignedPermission(
        permission.rows.map { row -> PermissionRow(OldSigned.holder(row.holder).shared(), OldSigned.subject(row.subject.kind).shared(),
            (OldSigned.name(row.subject.name) as? io.cortexkit.alfonso.words.Line.Ours)?.sentence?.shared(),
            row.resource?.let { OldSigned.resource(it.kind).shared() }, row.abilities.map { OldSigned.effect(it.effect).shared() }, row.abilities.map { io.cortexkit.alfonso.bridge.ApprovalSentenceSlot(null) },
            OldSigned.methods(row.methods)?.shared(), row.subject.destination?.let(::destination), null) },
        OldSigned.where(permission)?.shared(),
        permission.records.singleOrNull()?.takeIf { !alone || signed.lengths.none { it.lasts != null } }?.let {
            OldSigned.lasts(it.endsAtMs?.let { at -> Lasts.Until(at) } ?: Lasts.UntilRevoked, now, clock).words.shared()
        }, OldSigned.replaces(permission)?.shared(),
    )

    private fun value(line: io.cortexkit.alfonso.words.Line) = when (line) {
        is io.cortexkit.alfonso.words.Line.Ours -> SettingValue.App(line.sentence.shared())
        is io.cortexkit.alfonso.words.Line.Own -> SettingValue.Own(line.text)
    }

    private fun nameOf(fonso: Fonso, without: String) = fonso.name?.let { Piece.Name(it, Of.Fonso, fonso.id) } ?: Piece.Words(without)

    /** The sentences that `changed_by` of the crate `approval-words` makes, by hand: these samples are made in Kotlin and never go through Rust. */
    private fun changedBy(by: ChangedBy) = ChangedByWords(
        by.authors.map { author ->
            val ran = author.byCommand
            fun line(before: String, of: Fonso, behind: String) =
                Sentence(Language.English, listOf(Piece.Words(before), nameOf(of, "a Fonso"), Piece.Words(behind)))
            fun wrote(vararg who: Piece) = author.wrote?.let { Sentence(Language.English, who.asList() + listOf(Piece.Words(" wrote: “"), Piece.Quote(it.text, null), Piece.Words("”"))) }
            when (val who = author.who) {
                is Who.Fonso -> AuthorWords(
                    if (ran) line("Changed while a command of ", who.fonso, " ran.") else line("Changed by ", who.fonso, ""),
                    wrote(nameOf(who.fonso, "A Fonso")),
                )
                is Who.Worker -> AuthorWords(
                    if (ran) line("Changed while a command of one of ", who.of, "’s workers ran.") else line("Changed by one of ", who.of, "’s workers"), wrote(Piece.Words("The worker")),
                )
                else -> AuthorWords(sentence(if (ran) "Changed while a command of a quick session ran." else "Changed in a quick session"), wrote(Piece.Words("The quick session")))
            }
        },
        when {
            by.authors.isEmpty() -> sentence("It isn’t known who changed it.")
            by.others -> sentence("A person or another program changed it, too.")
            else -> null
        },
    )

    /** The words that every setting can have. The crate `approval-words` has them in each language. */
    private fun common(value: List<Part>) = (value.singleOrNull() as? Part.Words)?.text?.takeIf { it == "On" || it == "Off" }?.let(::sentence)

    private fun settings(settings: Settings, signed: Signed, page: Page) = SettingsWords(
        beforeAndAfter = sentence("Before") to sentence("After"),
        changes = signed.changes.map { row ->
            val change = settings.changes.getOrNull(row.change.toInt())
            ChangeWords(change?.let { legacyPartName(it.moduleId).shared() }, title = null, row.words?.from?.let(::common), row.words?.to?.let(::common), change?.let { OldSettings.values(it).let { (a, b) -> value(a) to value(b) } },
                change?.let { OldSettings.source(it.oldSource).shared() to OldSettings.source(it.newSource).shared() },
                change?.let { OldSettings.applies(it, page.computer).shared() }, if (row.loosens) string(R.string.settings_loosens) else null, changedBy = row.changedBy?.let(::changedBy))
        },
        exact = string(R.string.settings_exact), safety = settings.safetyLevel?.let { string(R.string.settings_safety) to OldSettings.safetyLevel(it).shared() },
        replaces = settings.replaces?.let { OldSettings.replaces(it, page.computer).shared() },
        policies = settings.policies.map { policy ->
            val entries = when (policy) {
                is Policy.Declaration -> policy.entries
                is Policy.OwnSettings -> policy.entries.orEmpty()
                else -> emptyList()
            }
            val programs = (policy as? Policy.ReviewedProgram)?.let {
                val absent = SettingValue.App(string(R.string.program_none))
                (it.old?.let(SettingValue::Own) ?: absent) to (it.new?.let(SettingValue::Own) ?: absent)
            }
            PolicyWords(OldSettings.policy(policy).shared(), OldSettings.policyNote(policy)?.shared(), entries.map {
                val (before, after) = OldSettings.values(it)
                EntryWords(OldSettings.entry(it).shared(), before?.let(::value), after?.let(::value))
            }, programs)
        }, programsTitle = string(R.string.settings_programs),
        starts = settings.starts.map { start -> StartWords(legacyPartName(start.moduleId).shared(), OldSettings.start(start)?.shared(),
            start.programs.map { OldSettings.program(it.old).map(::value) to OldSettings.program(it.new).map(::value) }) },
        filesTitle = string(R.string.settings_files), files = settings.files.map { OldSettings.file(it).shared() to OldSettings.scope(it.scope).shared() },
        projectsTitle = string(R.string.folders_projects), effectsTitle = settings.effect?.takeIf {
            OldSettings.effect(it).isNotEmpty() || it.modules.isNotEmpty()
        }?.let { string(R.string.settings_when) },
        effects = settings.effect?.let { OldSettings.effect(it).map { line -> line.shared() } }.orEmpty(),
        modules = settings.effect?.modules.orEmpty().map { legacyPartName(it.moduleId).shared() to OldSettings.effect(it, page.computer).map { line -> line.shared() } },
        rollback = settings.effect?.programs.orEmpty().map { RollbackWords(legacyPartName(it.moduleId).shared(), value(OldSettings.program(it.approvedThen)), value(OldSettings.program(it.onDiskNow))) },
        notShown = string(R.string.settings_not_shown), noNote = if (signed.noDoes == NoDoes.LeavesTheFile) sentence("If you keep the approved ones, the file stays as it is and its new values have no effect.") else null,
    )
}
