package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.Action
import io.cortexkit.alfonso.bridge.automations.Approval
import io.cortexkit.alfonso.bridge.automations.AsksFor
import io.cortexkit.alfonso.bridge.automations.Began
import io.cortexkit.alfonso.bridge.automations.CameFrom
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.ComputerName
import io.cortexkit.alfonso.bridge.automations.Decline
import io.cortexkit.alfonso.bridge.automations.Details
import io.cortexkit.alfonso.bridge.automations.DurationBound
import io.cortexkit.alfonso.bridge.automations.DurationUnit
import io.cortexkit.alfonso.bridge.automations.Empty
import io.cortexkit.alfonso.bridge.automations.Fires
import io.cortexkit.alfonso.bridge.automations.FiresOn
import io.cortexkit.alfonso.bridge.automations.Full
import io.cortexkit.alfonso.bridge.automations.Hold
import io.cortexkit.alfonso.bridge.automations.Install
import io.cortexkit.alfonso.bridge.automations.InstallState
import io.cortexkit.alfonso.bridge.automations.KeptBy
import io.cortexkit.alfonso.bridge.automations.KeyNeeded
import io.cortexkit.alfonso.bridge.automations.LastRun
import io.cortexkit.alfonso.bridge.automations.Maker
import io.cortexkit.alfonso.bridge.automations.Makers
import io.cortexkit.alfonso.bridge.automations.More
import io.cortexkit.alfonso.bridge.automations.Name
import io.cortexkit.alfonso.bridge.automations.NamePart
import io.cortexkit.alfonso.bridge.automations.Need
import io.cortexkit.alfonso.bridge.automations.Note
import io.cortexkit.alfonso.bridge.automations.Outcome
import io.cortexkit.alfonso.bridge.automations.ParamKind
import io.cortexkit.alfonso.bridge.automations.PersonaName
import io.cortexkit.alfonso.bridge.automations.Question
import io.cortexkit.alfonso.bridge.automations.Reaches
import io.cortexkit.alfonso.bridge.automations.Refusal
import io.cortexkit.alfonso.bridge.automations.RemovedOn
import io.cortexkit.alfonso.bridge.automations.Run
import io.cortexkit.alfonso.bridge.automations.Sheet
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.Tapped
import io.cortexkit.alfonso.bridge.automations.TemplateCard
import io.cortexkit.alfonso.bridge.automations.Update
import io.cortexkit.alfonso.bridge.automations.View
import java.time.DateTimeException
import java.time.DayOfWeek
import java.time.ZoneId
import io.cortexkit.alfonso.bridge.ComputerName as PairedName

/**
 * The words for the pages of the flows: what runs in the person's name on their computers. The core calls them automations.
 *
 * What a flow is called, what it does and what its author says about it are somebody else's words. They stand on the page as they are.
 *
 * @property fonso what a Fonso is called. The core names them only by their ids here, and the page has the names in `fonsos`.
 * @property computer what a computer is called, for the places in which the core gives only its key.
 */
class FlowWords(private val fonso: (FonsoId) -> String?, private val computer: (ComputerKey) -> PairedName?, private val clock: Clock) {
    // ---- One flow ----

    /**
     * What a flow is called, in one piece. A list can also put the parts together itself, to set found words in bold: then it writes
     * their texts as they are and takes [moment] for the others.
     */
    fun name(name: Name, now: Long): Timed =
        named(name, now).let { (words, changesAt) -> Timed(words?.let { say(R.string.name_alone, it) } ?: say(R.string.flow_name_unknown), changesAt) }

    /** A moment inside of a name. The word before it is in the name already: "18:00", "07:30 tomorrow", "09:00 on 27 Dec". */
    fun moment(at: Long, now: Long): Timed {
        val day = clock.dayOf(at, now)
        val time = Filling.Time(clock.time(at))
        val words = when (day.away) {
            0L -> say(R.string.flow_at_today, time)
            1L -> say(R.string.flow_at_tomorrow, time)
            -1L -> say(R.string.flow_at_yesterday, time)
            else -> say(R.string.flow_at_day, time, day.date)
        }
        return Timed(words, day.changesAt)
    }

    /** Without words when nothing of the name can be seen. */
    private fun named(name: Name, now: Long, isInside: Boolean = false): Pair<Filling?, Long?> {
        var changesAt: Long? = null
        val pieces = name.parts.map { part ->
            when (part) {
                is NamePart.Text -> pieceOf(part.theirWords.text).let { if (isInside) it else Filling.Name(it.text) }
                is NamePart.At -> moment(part.at, now).let {
                    changesAt = earliest(changesAt, it.changesAt)
                    Filling.Words(it.words)
                }
            }
        }
        val isEmpty = pieces.all { (it is Filling.Quoted && it.text.isBlank()) || (it is Filling.Name && it.text.isBlank()) }
        return if (isEmpty) null to null else Filling.Pieces(pieces) to changesAt
    }

    /** "Waiting · Reaches Juniper · last run succeeded 2h ago", the last line of a card. */
    fun line(card: Card, now: Long): Timed {
        val stands = standing(card).then(reachesLine(card.reaches))
        val run = card.lastRun?.let { lastRun(it, now) } ?: return stands.always()
        return Timed(stands.then(run.words), run.changesAt)
    }

    /** How it stands. */
    fun standing(card: Card): Sentence = when (val standing = card.standing) {
        Standing.Removed -> say(R.string.flow_removed)
        is Standing.TurnedOff -> standing.fonso?.let { say(R.string.flow_turned_off_for, called(it)) } ?: say(R.string.flow_turned_off)
        is Standing.Paused -> standing.by?.let { say(R.string.flow_paused_by, called(it)) } ?: say(R.string.flow_paused)
        is Standing.AfterMove -> say(R.string.flow_doesnt_run_here)
        Standing.WaitsAfterMove -> say(R.string.flow_waits_after_move)
        Standing.WaitsForApproval -> say(R.string.flow_waits_approval)
        is Standing.NotInstalled -> say(
            when (standing.decline) {
                Decline.KeysRefused -> R.string.flow_not_installed_key
                Decline.KeysTooLate -> R.string.flow_not_installed_late
                Decline.Other -> R.string.flow_not_installed
            },
        )
        Standing.WaitsForKey -> say(R.string.flow_waits_key)
        Standing.LastRunFailed -> say(R.string.flow_last_failed)
        Standing.Waiting -> say(R.string.flow_waiting)
        Standing.Running -> say(R.string.flow_running)
        Standing.NeedsReconciling -> say(R.string.flow_decision)
        is Standing.Other -> say(R.string.doing_unknown)
    }

    /**
     * Why an automation stands among those that need the person: "Failed at 02:00.". The computer's own reason stands behind it, if it has said
     * one. No version is named here, because somebody who only looks through a list has no use for its number.
     */
    fun need(card: Card, need: Need, now: Long): Timed = when (need) {
        Need.RunFailed -> card.lastRun?.let { failed(it.at, now) } ?: say(R.string.flow_last_failed).always()
        Need.UpdateApproval, Need.Key -> (card.update?.let(::updateWaits) ?: standing(card)).always()
        Need.Decision -> say(R.string.flow_decision).always()
        // The person can have asked already for it to go on. Then it's off, and that waits for a yes.
        Need.Approval -> say(if (card.standing == Standing.WaitsAfterMove) R.string.flow_waits_after_move else R.string.flow_waits_approval).always()
        Need.StoppedByComputer, Need.StoppedByMove -> when (card.standing) {
            is Standing.Paused -> say(R.string.flow_turned_off)
            else -> standing(card)
        }.always()
    }

    /** "Failed 3 min ago." within the hour, "Failed at 02:00." earlier today, and "Failed 3 d ago." on the days before. */
    private fun failed(at: Long, now: Long): Timed =
        if (between(at, now) < HOUR || !clock.isToday(at, now)) Ages.spelled(at, now).inside { say(R.string.flow_failed_ago, it) }
        else clock.near(at, now).let { Timed(say(R.string.flow_failed_at, Filling.Time(it.text)), it.changesAt) }

    /** What an update waits for, without its number. Null when it waits for nobody. */
    private fun updateWaits(update: Update): Sentence? = when (update) {
        is Update.WaitsForApproval -> say(R.string.flow_update_approval)
        is Update.WaitsForKey -> say(R.string.flow_update_key)
        is Update.NeedsKey -> say(R.string.flow_update_key_vault)
        is Update.NotAsked, is Update.NotInstalled -> null
    }

    /** The line about a newer version on the sheet, without its number. Null when only the page with the details says it, because there the number stands beside it. */
    fun updateInShort(update: Update): Sentence? = updateWaits(update) ?: if (update is Update.NotInstalled) update(update) else null

    /** Below [standing] on the sheet: that nobody knows how a run has ended. Null for all others. */
    fun whyDecision(card: Card): Sentence? = if (card.standing == Standing.NeedsReconciling) say(R.string.flow_decision_why) else null

    /** "Running · last run 2 min ago". One that has failed says it in its state already, so only the age stands behind that. */
    fun inShort(card: Card, now: Long): Timed {
        val stands = standing(card)
        val run = card.lastRun ?: return stands.always()
        val age = Ages.spelled(run.at, now)
        val ran = if (card.standing == Standing.LastRunFailed) age else age.inside { say(R.string.flow_ran_somehow, it) }
        return Timed(stands.then(ran.words), ran.changesAt)
    }

    /** Below [standing] on the sheet: what a move changed about running it, with the way back where one is offered. Null for all others. */
    fun moved(sheet: Sheet): Sentence? = when (val standing = sheet.card.standing) {
        Standing.WaitsAfterMove -> {
            (sheet.card.reaches as? Reaches.Fonso)?.let { nameOf(fonso(it.fonso)) }?.let { say(R.string.flow_moved_here, it, called(sheet.computer)) }
                ?: say(R.string.flow_moved_here_unknown, called(sheet.computer))
        }
        // The computer's finished sentence says why it doesn't run here and what helps, and stays whole.
        is Standing.AfterMove -> reported(standing.says.text)
        else -> null
    }

    private fun called(fonso: FonsoId): Filling = calledFonso(this.fonso(fonso))

    /** Whom it serves, beside the label "Reaches". */
    fun reaches(reaches: Reaches): Sentence = when (reaches) {
        Reaches.EveryFonso -> say(R.string.flow_every_fonso)
        is Reaches.Fonso -> say(R.string.name_alone, calledFonso(fonso(reaches.fonso)))
        is Reaches.Workspace -> nameOf(reaches.name?.text)?.let { say(R.string.name_alone, it) } ?: say(R.string.flow_a_workspace)
        Reaches.Nobody -> say(R.string.flow_nobody)
        Reaches.Unknown -> say(R.string.flow_reaches_unknown)
    }

    /** "Reaches Juniper", as a part of a line. Null when it names nobody. */
    fun reachesLine(reaches: Reaches): Sentence? = when (reaches) {
        Reaches.EveryFonso -> say(R.string.flow_reaches_every)
        is Reaches.Fonso -> say(R.string.flow_reaches_name, called(reaches.fonso))
        is Reaches.Workspace -> quoted(reaches.name?.text)?.let { say(R.string.flow_reaches_workspace, it) } ?: say(R.string.flow_reaches_a_workspace)
        Reaches.Nobody -> null
        Reaches.Unknown -> say(R.string.flow_reaches_unknown)
    }

    /** "last run succeeded 2h ago". It never stands at the beginning of a line. */
    fun lastRun(run: LastRun, now: Long): Timed = Ages.changed(run.at, now).inside { age ->
        val how = when (run.outcome) {
            Outcome.Succeeded -> R.string.flow_last_run_succeeded
            Outcome.Failed -> R.string.flow_last_run_failed
            Outcome.Cancelled -> R.string.flow_last_run_cancelled
            Outcome.NeedsReconciling -> R.string.flow_last_run_decision
            Outcome.Pending, is Outcome.Other -> R.string.flow_ran_somehow
        }
        say(how, age)
    }

    /** "Version 2", for a flow that runs. */
    fun version(version: Long): Sentence = say(R.string.flow_version, number(version))

    /** "Version 3 is waiting for approval.": the line about a newer version. */
    fun update(update: Update): Sentence = when (update) {
        is Update.WaitsForKey -> say(R.string.flow_update_waits_key, number(update.version))
        is Update.WaitsForApproval -> say(R.string.flow_update_waits_approval, number(update.version))
        is Update.NeedsKey -> say(R.string.flow_update_needs_key, number(update.version))
        is Update.NotAsked -> say(R.string.flow_update_not_asked, number(update.version))
        is Update.NotInstalled -> say(
            when (update.decline) {
                Decline.KeysRefused -> R.string.flow_update_not_installed_key
                Decline.KeysTooLate -> R.string.flow_update_not_installed_late
                Decline.Other -> R.string.flow_update_not_installed
            },
        )
    }

    /** Why nothing runs for now. The title is enough on a card; the sheet has the text, too. */
    fun hold(hold: Hold, on: ComputerKey, now: Long): Heading {
        val since = hold.since?.let { clock.near(it, now) }
        val time = since?.let { Filling.Time(it.text) }
        val (title, text) = if (hold.waitsForComputer) {
            val until = if (time == null) say(R.string.flow_hold_until) else say(R.string.flow_hold_until_since, time)
            say(R.string.flow_hold, computer(on).calledComputer()) to until
        } else {
            say(R.string.flow_hold_other) to time?.let { say(R.string.flow_hold_since, it) }
        }
        return Heading(title, text, since?.changesAt)
    }

    // ---- The three buttons ----

    fun action(action: Action): Sentence = when (action) {
        Action.Pause -> say(R.string.flow_pause)
        Action.Resume -> say(R.string.flow_resume)
        Action.Uninstall -> say(R.string.flow_remove)
    }

    /** The button that says yes to [question]. */
    val removes: Sentence get() = say(R.string.flow_remove_yes)

    /** The line below a button. Null for [Action.Uninstall], which asks first. */
    fun note(action: Action): Sentence? = when (action) {
        Action.Pause -> say(R.string.flow_pause_note)
        Action.Resume -> say(R.string.flow_resume_note)
        Action.Uninstall -> null
    }

    /** What became of a tap. */
    fun tapped(tapped: Tapped, on: ComputerKey): Sentence = when (tapped) {
        is Tapped.UnderWay -> when (tapped.action) {
            Action.Pause -> say(R.string.flow_pausing)
            Action.Resume -> say(R.string.flow_resuming)
            Action.Uninstall -> say(R.string.flow_removing)
        }
        is Tapped.NotKnown -> say(
            when (tapped.action) {
                Action.Pause -> R.string.flow_unsure_pause
                Action.Resume -> R.string.flow_unsure_resume
                Action.Uninstall -> R.string.flow_unsure_remove
            },
            computer(on).calledComputer(),
        )
        is Tapped.NotReached -> say(R.string.flow_not_reached, computer(on).calledComputer())
        is Tapped.Refused -> refusal(tapped.refusal, tapped.action, computer(on))
    }

    private fun refusal(refusal: Refusal, action: Action, computer: PairedName?): Sentence = when (refusal) {
        Refusal.ManagedByCore -> when (action) {
            Action.Uninstall -> say(R.string.flow_refused_managed, computer.calledComputer())
            Action.Pause, Action.Resume -> say(R.string.flow_refused_managed_other, computer.calledComputer())
        }
        Refusal.PersonaOff -> say(R.string.flow_refused_persona_off)
        Refusal.FonsoRetired -> say(R.string.flow_refused_retired)
        Refusal.Removed -> when (action) {
            Action.Resume -> say(R.string.flow_refused_removed)
            Action.Pause, Action.Uninstall -> say(R.string.flow_refused_already_removed)
        }
        Refusal.NotFound -> say(R.string.flow_refused_gone, computer.calledComputer())
        Refusal.NotPermitted -> say(R.string.flow_refused_owner, computer.calledComputer())
        Refusal.NotConfirmed -> say(R.string.flow_refused_unconfirmed, computer.calledComputer())
        is Refusal.Other -> say(R.string.flow_refused_other, computer.calledComputer())
    }

    /** The question before something is removed. The yes is [removes], the no is "Cancel". */
    fun question(question: Question, now: Long): Heading {
        val (name, changesAt) = named(question.name, now, isInside = true)
        val stops = if (question.forEveryFonso) R.string.flow_remove_stops_every else R.string.flow_remove_stops
        val ask = name?.let { say(R.string.flow_remove_ask, it) } ?: say(R.string.flow_remove_ask_unknown)
        return Heading(ask, say(stops, called(question.computer)), changesAt)
    }

    // ---- Templates, and who has made something ----

    /** The small mark on a flow that a Fonso has installed on its own: "Installed by Harbour". Null when nobody has a name for whoever did it, and for all others. */
    fun installedBy(card: Card): Sentence? = nameOf(card.installerName)?.let { say(R.string.flow_installed_by, it) }

    /** "12 made". */
    fun made(template: TemplateCard): Sentence =
        if (template.made > 0) say(R.string.template_made, number(template.made)) else say(R.string.template_none_made)

    /** Who may make a copy. */
    fun makers(makers: Makers): Sentence = when (makers) {
        Makers.EveryFonso -> say(R.string.template_every_fonso)
        Makers.NoFonso -> say(R.string.template_no_fonso)
        is Makers.Personas -> {
            val names = makers.list.mapNotNull { nameOf(it.title?.text) }
            when {
                makers.list.isEmpty() -> say(R.string.template_no_fonso)
                names.isEmpty() -> say(R.string.template_some_persona)
                names.size < makers.list.size -> say(R.string.template_persona_or_other, names.reduce<Filling, Filling> { all, next -> words(R.string.list_comma, all, next) })
                else -> say(R.string.template_persona, listed(names, alternatives = true)!!)
            }
        }
    }

    /** What kind of thing a template asks for. The values of a choice stand below as they are. */
    fun asksFor(asks: AsksFor): Labelled = when (val kind = asks.kind) {
        is ParamKind.Choice -> Labelled(say(R.string.template_one_of), kind.list.map { it.text })
        is ParamKind.Number -> Labelled(wholeNumber(kind.min, kind.max), emptyList())
        is ParamKind.Moment -> Labelled(kind.within?.let(::within) ?: say(R.string.template_moment), emptyList())
        is ParamKind.Duration -> Labelled(say(R.string.template_duration_between, durationBound(kind.min), durationBound(kind.max)), emptyList())
        is ParamKind.Other -> Labelled(say(R.string.template_something), emptyList())
    }

    private fun wholeNumber(min: Long?, max: Long?): Sentence = when {
        min != null && max != null -> say(R.string.template_number_between, number(min), number(max))
        min != null -> say(R.string.template_number_least, number(min))
        max != null -> say(R.string.template_number_most, number(max))
        else -> say(R.string.template_number)
    }

    private fun durationBound(bound: DurationBound): Filling.Span {
        val unit = when (bound.unit) {
            DurationUnit.Seconds -> R.plurals.span_seconds
            DurationUnit.Minutes -> R.plurals.span_minutes
            DurationUnit.Hours -> R.plurals.span_hours
            DurationUnit.Days -> R.plurals.span_days
        }
        return Filling.Span(count(unit, bound.count))
    }

    private fun within(seconds: Long): Sentence {
        val end = if (seconds > Long.MAX_VALUE / SECOND) null else Spans.inWords(seconds * SECOND, 0)
        return end?.let { say(R.string.template_moment_within, Filling.Span(it.words)) } ?: say(R.string.template_moment)
    }

    /** That a copy can do without it. Null when it can't. */
    fun optional(asks: AsksFor): Sentence? = if (asks.required) null else say(R.string.template_optional)

    // ---- What the page can't show ----

    /** What stands under the removed flows of one computer. Null when all of them are there. */
    fun removed(on: RemovedOn): Sentence? =
        on.total?.takeIf { it > on.here && on.here > 0 }?.let { say(R.string.flows_removed_shown, number(on.here), number(it)) }

    /** The way to the next ones, or how reading them goes. Null when there are none. Beside [More.NotRead] stands "Try again". */
    fun more(more: More): Sentence? = when (more) {
        More.No -> null
        More.Yes -> say(R.string.flows_removed_more)
        More.OnItsWay -> say(R.string.flows_removed_reading)
        More.NotRead -> say(R.string.flows_removed_unread)
    }

    /** "Checked 10 min ago". Null as long as the list is newer, because nobody needs to know that then. Both moments are on the steady clock. */
    fun checked(at: Long, now: Long): Timed? = if (between(at, now) < OLD) null else PermissionWords.checked(at, now)

    /** Something that the person has to know about the list. */
    fun note(note: Note, now: Long): Heading = when (note) {
        is Note.NotYetRead -> Heading(say(R.string.perm_note_not_yet, called(note.computer)))
        is Note.Silent -> note.since?.let { clock.near(it, now) }?.let {
            Heading(say(R.string.bell_computer_silent, called(note.computer)), say(R.string.flow_note_from, Filling.Time(it.text)), it.changesAt)
        } ?: Heading(say(R.string.flow_note_silent, called(note.computer)))
        is Note.NotAllowed -> Heading(
            when (note.why) {
                Refusal.NotPermitted -> say(R.string.flow_refused_owner, called(note.computer))
                Refusal.NotConfirmed -> say(R.string.flow_refused_unconfirmed, called(note.computer))
                Refusal.ManagedByCore, Refusal.PersonaOff, Refusal.FonsoRetired, Refusal.Removed, Refusal.NotFound, is Refusal.Other ->
                    say(R.string.flow_note_closed, called(note.computer))
            },
        )
        is Note.NotOffered -> Heading(say(R.string.flow_note_closed, called(note.computer)))
        is Note.Unreadable -> Heading(say(R.string.flow_note_unreadable, number(note.count), called(note.computer)))
        is Note.NoTemplates -> Heading(say(R.string.flow_note_no_templates, called(note.computer)))
        is Note.TemplatesUnreadable -> Heading(count(R.plurals.flow_note_templates, note.count, called(note.computer)))
    }

    /** What stands in place of the lines. Null when the core gives the sentence itself. */
    fun empty(empty: Empty, view: View): Sentence? = when (empty) {
        is Empty.NothingYet -> null
        Empty.Reading -> say(R.string.flows_reading)
        Empty.Nothing -> say(if (view is View.Templates) R.string.flows_no_templates else R.string.flows_none_here)
        Empty.NoHits -> noHits(view)
        Empty.Hidden -> say(R.string.flows_none_fit)
        Empty.NotKnown -> say(R.string.flows_unread)
    }

    private fun noHits(view: View): Sentence = when (view) {
        is View.All -> quoted(view.search)?.let { say(R.string.flows_no_match, it) }
        is View.Templates -> quoted(view.search)?.let { say(R.string.flows_no_template_match, it) }
        is View.Kind, is View.Paused, is View.Template, View.Removed -> null
    } ?: say(R.string.flows_none_fit)

    /** What the filter lets through, for whoever can't see that its button is on: "Juniper · Harbour". */
    fun filter(fonsos: List<String?>, workspaces: List<String>): Sentence? =
        (fonsos.map { say(R.string.name_alone, calledFonso(it)) } + workspaces.mapNotNull { nameOf(it) }.map { say(R.string.name_alone, it) })
            .reduceOrNull { all, next -> all.then(next) }

    // ---- The sheet of one flow ----

    /** Beside "Came from". Null when nobody has recorded it. */
    fun cameFrom(sheet: Sheet, now: Long): Timed? = when (val from = sheet.cameFrom) {
        is CameFrom.Persona -> (persona(from.personaName)?.let { say(R.string.flow_from_persona, it) } ?: say(R.string.flow_from_a_persona)).always()
        is CameFrom.Template -> {
            val template = nameOf(from.title?.text)
            when (val by = from.by) {
                null -> template?.let { say(R.string.flow_from_template, it) } ?: say(R.string.flow_from_a_template)
                Maker.You -> template?.let { say(R.string.flow_from_template_you, it) } ?: say(R.string.flow_from_a_template_you)
                is Maker.Fonso -> template?.let { say(R.string.flow_from_template_by, it, called(by.fonso)) } ?: say(R.string.flow_from_a_template_by, called(by.fonso))
            }.always()
        }
        is CameFrom.Installed -> from.approvedAt?.let { clock.date(it, now) }?.let {
            Timed(say(R.string.flow_installed_approved, called(from.by), Filling.Time(it.text)), it.changesAt)
        } ?: say(R.string.flow_installed_by, called(from.by)).always()
        CameFrom.NotKnown -> null
    }

    private fun persona(persona: PersonaName): Filling? = nameOf(persona.title?.text)

    /** Who has set it up, beside "Set up by". Null when nobody has recorded it. */
    fun setUpBy(sheet: Sheet): SetUpBy? {
        val by = when (val from = sheet.cameFrom) {
            is CameFrom.Template -> from.by
            is CameFrom.Installed -> Maker.Fonso(from.by)
            is CameFrom.Persona, CameFrom.NotKnown -> null
        }
        val kept = sheet.keptBy
        return when {
            by is Maker.Fonso -> SetUpBy(say(R.string.name_alone, calledFonso(fonso(by.fonso))), by.fonso)
            by == Maker.You -> SetUpBy(say(R.string.talk_you), null)
            kept is KeptBy.Module -> SetUpBy(say(R.string.name_alone, part(kept.text)), null)
            else -> ((sheet.cameFrom as? CameFrom.Persona)?.personaName ?: (kept as? KeptBy.Persona)?.personaName)
                ?.let { its -> SetUpBy(persona(its)?.let { say(R.string.flow_persona, it) } ?: say(R.string.flow_a_persona), null) }
        }
    }

    /** @property fonso whose face stands before the name. Null when it's nobody with a face. */
    data class SetUpBy(val name: Sentence, val fonso: FonsoId?)

    /** The label beside [reaches]. One Fonso is woken, and everything else is only for somebody. */
    fun reachesLabel(reaches: Reaches): Sentence = say(if (reaches is Reaches.Fonso) R.string.flow_wakes else R.string.flow_reaches)

    /** When the last one of the runs failed, beside "Last failure". */
    fun lastFailure(at: Long, now: Long): Timed = clock.dayAndTime(at, now)

    /** When or on what it runs. Null when only the computer's own line says it; then that line stands there as it is. */
    fun fires(fires: Fires, now: Long): Timed? = when (val on = fires.on) {
        is FiresOn.Once -> clock.dayAndTime(on.at, now)
        is FiresOn.Daily -> daily(on)?.always()
        is FiresOn.Weekly -> weekly(on)?.always()
        is FiresOn.Every -> every(on.seconds)?.always()
        is FiresOn.Event -> event(on)?.always() ?: if (fires.line == null) say(R.string.flow_on_event, part(on.module)).always() else null
        FiresOn.AsItSays -> null
    } ?: if (fires.line == null) say(R.string.flow_when_unknown).always() else null

    /** The zone stands there only if it's another one than the phone's. */
    private fun daily(daily: FiresOn.Daily): Sentence? {
        val zone = try { ZoneId.of(daily.zone) } catch (_: DateTimeException) { return null }
        val time = clock.hour(daily.hour, daily.minute) ?: return null
        val words = say(if (daily.onWeekdays) R.string.flow_weekdays else R.string.flow_daily, time)
        return if (zone == clock.zone) words else say(R.string.flow_in_zone, Filling.Words(words), Filling.Time(zone.id.replace('_', ' ')))
    }

    private fun weekly(weekly: FiresOn.Weekly): Sentence? {
        val zone = try { ZoneId.of(weekly.zone) } catch (_: DateTimeException) { return null }
        val time = clock.hour(weekly.hour, weekly.minute) ?: return null
        val day = clock.weekday(DayOfWeek.valueOf(weekly.day.name.uppercase()))
        val words = say(R.string.flow_weekly, day, time)
        // People name a city's zone by its city, as in "Every Monday at 09:00 (New York)", without "America/" in front.
        val place = zone.id.substringAfterLast('/').replace('_', ' ')
        return if (zone == clock.zone) words else say(R.string.flow_in_zone, Filling.Words(words), Filling.Time(place))
    }

    private fun every(seconds: Long): Sentence? {
        val (unit, words) = when {
            seconds <= 0 -> return null
            seconds % (DAY / SECOND) == 0L -> (DAY / SECOND) to R.plurals.flow_every_days
            seconds % (HOUR / SECOND) == 0L -> (HOUR / SECOND) to R.plurals.flow_every_hours
            seconds % (MINUTE / SECOND) == 0L -> (MINUTE / SECOND) to R.plurals.flow_every_minutes
            else -> 1L to R.plurals.flow_every_seconds
        }
        return count(words, seconds / unit)
    }

    private fun event(event: FiresOn.Event): Sentence? = when (event.module to event.name) {
        "plexus" to "pull_request_review" -> say(R.string.flow_on_feedback)
        "magic-context" to "docs_proposal" -> say(R.string.flow_on_proposal)
        "magic-context" to "memory_keeper_list" -> say(R.string.flow_on_review)
        else -> null
    }

    /** Beside "Stops", one line for each thing that ends it. Empty when it goes on. */
    fun stops(sheet: Sheet, now: Long): List<Timed> = listOfNotNull(
        if (sheet.endsWithFirstMatch) say(R.string.flow_stops_match).always() else null,
        sheet.endsAt?.let { clock.dayAndTime(it, now) },
    )

    /** Who would put it back. Null when nobody would. */
    fun keptBy(sheet: Sheet): Sentence? = when (val by = sheet.keptBy) {
        null -> null
        is KeptBy.Persona -> persona(by.personaName)?.let { say(R.string.flow_kept_by_persona, it) } ?: say(R.string.flow_kept_by_a_persona)
        is KeptBy.Module -> say(R.string.flow_kept_by, part(by.text))
        KeptBy.Other -> say(R.string.flow_kept_by_other, called(sheet.computer))
    }

    /** A key that is missing. The name of the connection stands below as it is. */
    fun key(key: KeyNeeded): Sentence = say(R.string.flow_key_of, quoted(key.provider) ?: Filling.Quoted("…"))

    /** The button that leads to the place for it. Null once the time to add it is over. */
    fun addKey(key: KeyNeeded, now: Long): Timed? = if (key.until?.let { it <= now } == true) null else Timed(say(R.string.flow_key_add), key.until)

    /** Until when a key can be added. Null when nobody says it. */
    fun keyUntil(key: KeyNeeded, now: Long): Timed? = key.until?.let { until ->
        if (until <= now) say(R.string.flow_key_over).always()
        else clock.near(until, now).let { Timed(say(R.string.flow_key_until, Filling.Time(it.text)), earliest(it.changesAt, until)) }
    }

    /** What stands in place of the details. Null when they are there. Beside [Details.NotRead] stands "Try again". */
    fun details(sheet: Sheet): Sentence? = when (sheet.details) {
        Details.Reading -> say(R.string.flow_details_reading)
        Details.NotRead -> say(R.string.flow_details_unread)
        Details.NotYet -> say(R.string.flow_details_later)
        Details.Gone -> say(R.string.flow_refused_gone, called(sheet.computer))
        is Details.Here -> null
    }

    /** How many runs and installs can't be shown. Null when all are there. */
    fun unreadable(full: Full): Sentence? = if (full.unreadable > 0) count(R.plurals.flow_unreadable, full.unreadable) else null

    /** How a run has ended or stands. */
    fun outcome(run: Run): Sentence = when (run.outcome) {
        Outcome.Succeeded -> say(R.string.flow_run_succeeded)
        Outcome.Failed -> say(R.string.flow_run_failed)
        Outcome.Cancelled -> say(R.string.flow_run_cancelled)
        Outcome.NeedsReconciling -> say(R.string.flow_decision)
        Outcome.Pending -> say(R.string.flow_run_pending)
        is Outcome.Other -> say(R.string.flow_run_unknown)
        null -> say(if (run.endedAt == null) R.string.flow_run_running else R.string.flow_run_ended)
    }

    /** "4m ago", since its end or, while it runs, since its beginning. */
    fun age(run: Run, now: Long): Timed? = (run.endedAt ?: run.at)?.let { Ages.changed(it, now) }

    /** Why a run began. The name of an event is the computer's own. Null when nobody says it. */
    fun began(began: Began): Line? = when (began) {
        Began.Schedule -> Line.Ours(say(R.string.flow_began_schedule))
        Began.ByHand -> Line.Ours(say(R.string.flow_began_by_hand))
        is Began.Event -> Line.Own(began.theirWords.text)
        Began.NotKnown -> null
    }

    /** "Version 3 · Approved". */
    fun install(install: Install, on: ComputerName): Sentence {
        val state = when (val state = install.state) {
            InstallState.Pending -> say(R.string.flow_install_pending)
            InstallState.Approved -> say(R.string.flow_install_approved)
            InstallState.Declined -> say(R.string.flow_install_declined)
            is InstallState.NotInstalled -> say(
                when (state.decline) {
                    Decline.KeysRefused -> R.string.flow_not_installed_key
                    Decline.KeysTooLate -> R.string.flow_not_installed_late
                    Decline.Other -> R.string.flow_not_installed
                },
            )
            InstallState.Expired -> say(R.string.flow_install_expired)
            InstallState.Rejected -> say(R.string.flow_install_rejected, called(on))
            InstallState.Stale -> say(R.string.flow_install_stale)
            is InstallState.Other -> say(R.string.flow_install_unknown)
        }
        return say(R.string.flow_install_head, number(install.version), Filling.Words(state))
    }

    fun age(install: Install, now: Long): Timed? = (install.decidedAt ?: install.askedAt)?.let { Ages.changed(it, now) }

    /** "Asked by Juniper · on an approval card". Null when nothing of it is known. */
    fun asked(install: Install): Sentence? {
        val by = when (val by = install.askedBy) {
            null -> null
            Maker.You -> say(R.string.flow_asked_by_you)
            is Maker.Fonso -> say(R.string.flow_asked_by, called(by.fonso))
        }
        val how = when (val approval = install.approval) {
            null, Approval.Other -> null
            Approval.Card -> say(R.string.flow_on_card)
            is Approval.EarlierCard -> approval.from?.let { say(R.string.flow_on_earlier_card, number(it)) } ?: say(R.string.flow_on_an_earlier_card)
            is Approval.Rule -> quoted(approval.theirWords?.text)?.let { say(R.string.flow_by_rule, it) } ?: say(R.string.flow_by_a_rule)
        }
        return by?.then(how) ?: how
    }

    private fun called(computer: ComputerName) = PairedName(computer.name, computer.mark).calledComputer()
}

/** From this age on, the list of a computer counts as old. It's read every half minute, so one of this age has missed many readings. */
private const val OLD = 10 * MINUTE
