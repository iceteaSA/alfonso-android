package io.cortexkit.alfonso.approvals.legacy

import io.cortexkit.alfonso.words.*

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.approval.AtVault
import io.cortexkit.alfonso.bridge.approval.By
import io.cortexkit.alfonso.bridge.approval.CardText
import io.cortexkit.alfonso.bridge.approval.Check
import io.cortexkit.alfonso.bridge.approval.CheckAbout
import io.cortexkit.alfonso.bridge.approval.Choosing
import io.cortexkit.alfonso.bridge.approval.Command
import io.cortexkit.alfonso.bridge.approval.End
import io.cortexkit.alfonso.bridge.approval.Ending
import io.cortexkit.alfonso.bridge.approval.Gone
import io.cortexkit.alfonso.bridge.approval.Kind
import io.cortexkit.alfonso.bridge.approval.Line as CardLine
import io.cortexkit.alfonso.bridge.approval.ForGood
import io.cortexkit.alfonso.bridge.approval.NoCheck
import io.cortexkit.alfonso.bridge.approval.Pale
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.bridge.approval.Offer
import io.cortexkit.alfonso.bridge.approval.OnlyDecline
import io.cortexkit.alfonso.bridge.approval.Outcome
import io.cortexkit.alfonso.bridge.approval.Page
import io.cortexkit.alfonso.bridge.approval.Place
import io.cortexkit.alfonso.bridge.approval.ProgramsAre
import io.cortexkit.alfonso.bridge.approval.Section
import io.cortexkit.alfonso.bridge.approval.Settled
import io.cortexkit.alfonso.bridge.approval.Silence
import io.cortexkit.alfonso.bridge.approval.Source
import io.cortexkit.alfonso.bridge.approval.State
import io.cortexkit.alfonso.bridge.approval.TextIs
import io.cortexkit.alfonso.bridge.approval.ToRead
import io.cortexkit.alfonso.bridge.approval.Who
import io.cortexkit.alfonso.bridge.approval.Without

/**
 * The words for the page of an approval.
 *
 * Whatever a card says itself is a [CardText]. It never stands in a sentence without quotation marks: who asks for something may
 * write anything, also something that looks like a sentence of the app.
 *
 * **The times of this page aren't times of day.** They are on the clock that only runs forward and that nobody can set (Android's
 * `elapsedRealtime`), and so are the `steady` that a function gets and the moment of the next change that it gives.
 */
object ApprovalWords {
    /** The title of the page: "Tally asks". */
    fun title(who: Who?): Sentence = when (who) {
        null -> say(R.string.approval_needed)
        is Who.Fonso -> nameOf(who.fonso.name)?.let { say(R.string.who_asks, it) } ?: say(R.string.who_a_fonso_asks)
        is Who.Worker -> nameOf(who.of.name)?.let { say(R.string.who_worker_asks, it) } ?: say(R.string.who_a_worker_asks)
        // The computer knows this program by its name, so it's no word of the card.
        is Who.Program -> nameOf(who.text.text)?.let { say(R.string.who_asks, it) } ?: say(R.string.approval_needed)
        is Who.QuickSession -> say(R.string.who_quick)
        Who.NotNamed -> say(R.string.approval_needed)
    }

    /** What a worker is working on, or the project of a quick session, below the title. Null for everybody else. */
    fun work(who: Who?): Sentence? = when (who) {
        is Who.Worker -> quoted(who.title?.text)?.let { say(R.string.approval_worker_title, it) }
        is Who.QuickSession -> quoted(who.project?.text)?.let { say(R.string.quick_project, it) }
        is Who.Fonso, is Who.Program, Who.NotNamed, null -> null
    }

    /** Where a yes counts. It always has to be on the page. */
    fun place(place: Place): Sentence = when (place) {
        is Place.On -> say(R.string.approval_on, inside(place.computer))
        is Place.EveryComputer -> say(R.string.approval_everywhere)
    }

    /** The computer that asks, when a yes counts on all of them. Null when [place] has named it. */
    fun askedOn(place: Place): Sentence? = when (place) {
        is Place.On -> null
        is Place.EveryComputer -> say(R.string.approval_asked_on, inside(place.askedOn))
    }

    fun sealedFor(requester: String?, place: Place): Sentence {
        val computer = inside(computerOf(place))
        return nameOf(requester)?.let { say(R.string.approval_sealed_for, it, computer) }
            ?: say(R.string.approval_sealed_on, computer)
    }

    fun comparedWith(against: String): Sentence = say(R.string.approval_compared_with, plainOrMarked(against))

    /**
     * What stands on the page when nothing can be tapped: that the card is being read, checked or sent, or how it has ended. Null
     * while it waits for an answer, and in the moment in which a newer card or the card's own page takes its place.
     */
    fun state(page: Page): Heading? {
        val computer = computerOf(page.place)
        return when (val state = page.state) {
            State.Looking -> Heading(say(R.string.approval_opening))
            // With this line the computer has answered, so it would be wrong that it can't be reached.
            State.Away -> if (page.line == CardLine.PhoneNotAccepted) Heading(line(CardLine.PhoneNotAccepted, page))
            else Heading(say(R.string.cant_reach, inside(computer)), say(R.string.approval_away, inside(computer)))
            is State.Open -> when (state.without) {
                null -> null
                Without.OnlyInforms -> Heading(say(R.string.approval_informs))
                Without.Elsewhere -> Heading(say(R.string.approval_elsewhere))
                // The old words have none for it. Its note has them.
                Without.KeyNotListed -> null
            }
            is State.Checking, is State.Signing -> Heading(say(R.string.approval_verifying))
            is State.AtTheVault -> atTheVault(state.step, page)
            is State.Sending -> Heading(say(R.string.approval_sending))
            State.Unsure -> Heading(say(R.string.approval_unsure))
            State.NotKnown -> Heading(say(R.string.approval_not_known, inside(computer)))
            State.Over -> Heading(say(R.string.approval_expired))
            // Nobody has said no to changed settings, so a new card comes for them.
            is State.Settled -> if (state.settled.how == Ending.Expired && page.what?.kind == Kind.Settings) Heading(say(R.string.settings_expired), say(R.string.settings_still_wait))
            else Heading(ending(state.settled), outcome(state.settled))
            State.HasItsOwnPage -> null
            State.Unreadable -> Heading(say(R.string.approval_elsewhere))
            // For a second at most the page stands as it was, and nobody is told anything.
            State.GivesWay -> null
            is State.Gone -> when (state.gone) {
                Gone.NotThere -> Heading(say(R.string.approval_gone), say(R.string.approval_gone_from, first(computer)))
                Gone.FonsoDecides -> Heading(say(R.string.approval_fonso_decides))
            }
        }
    }

    /** A yes that is with the store of secrets. Nothing can be tapped meanwhile, so each line says what's going on. */
    private fun atTheVault(step: AtVault, page: Page): Heading {
        val asks = page.who?.let(::nameIn)
        return when (step) {
            AtVault.Asking -> Heading(say(R.string.vault_asking, vaultOf(page).inside()), say(R.string.vault_can_close))
            AtVault.Unsure -> Heading(say(R.string.approval_unsure), say(R.string.vault_unsure, vaultOf(page).first()))
            AtVault.Telling -> Heading(say(R.string.vault_telling, asks ?: words(R.string.the_fonso)))
            AtVault.NotHeard -> Heading(say(R.string.vault_not_heard, asks ?: words(R.string.the_fonso)))
            AtVault.MayBeAllowed -> Heading(say(R.string.vault_maybe, asks ?: words(R.string.the_fonso)))
        }
    }

    private fun vaultOf(page: Page): ComputerName? = (page.signed?.vault?.name ?: computerOf(page.place)).let { ComputerName(it, null) }

    /** That another request has taken the place of this one. Below it stands a button that opens it. Null when there is none. */
    fun replaced(settled: Settled): Sentence? = if (settled.replacedBy == null) null else say(R.string.approval_replaced)

    /** How a request has ended. Only what was done on this phone is said to be done by "you". */
    private fun ending(settled: Settled): Sentence = when (val how = settled.how) {
        is Ending.Allowed -> answered(how.text, settled.by)
            ?: say(whoDid(settled.by, R.string.approval_you_allowed, R.string.approval_other_device_allowed, R.string.approval_fonso_allowed, R.string.approval_allowed))
        is Ending.Declined -> answered(how.text, settled.by)
            ?: say(whoDid(settled.by, R.string.approval_you_declined, R.string.approval_other_device_declined, R.string.approval_fonso_declined, R.string.approval_declined))
        is Ending.Unclear -> answered(how.text, settled.by) ?: say(R.string.approval_unclear)
        Ending.Expired -> say(R.string.approval_expired_unanswered)
        // No invented page has ended with a Stop. The recorded ones bring the shared words.
        Ending.Withdrawn, Ending.PersonStopped -> say(R.string.approval_withdrawn)
        Ending.AccessAdded -> say(R.string.approval_access_added)
        Ending.ApprovalRecorded -> say(R.string.approval_recorded)
    }

    private fun answered(choice: CardText?, by: By): Sentence? = quoted(choice?.text)?.let {
        say(whoDid(by, R.string.approval_you_chose, R.string.approval_other_device, R.string.approval_by_fonso, R.string.approval_already), it)
    }

    private fun whoDid(by: By, you: Int, device: Int, fonso: Int, open: Int): Int = when (by) {
        By.ThisPhone -> you
        By.AnotherDevice -> device
        By.Fonso -> fonso
        By.Somebody, By.Nobody -> open
    }

    /** What became of what was allowed. Null when nothing was allowed for sure. */
    private fun outcome(settled: Settled): Sentence? {
        when (settled.how) {
            is Ending.Allowed -> {}
            is Ending.Declined, is Ending.Unclear, Ending.Expired, Ending.Withdrawn, Ending.AccessAdded,
            Ending.PersonStopped, Ending.ApprovalRecorded -> return null
        }
        return when (val outcome = settled.outcome) {
            null -> null
            Outcome.Awaited -> say(R.string.outcome_waiting)
            Outcome.Done -> say(R.string.outcome_done)
            is Outcome.NotDone -> notDone(outcome.reason)
            Outcome.NotKnown -> say(R.string.outcome_unknown)
            is Outcome.Other -> say(R.string.outcome_newer)
        }
    }

    /** New reasons can come at any time. Then it's only said that it wasn't done. */
    private fun notDone(reason: String?): Sentence = when (reason) {
        "session_ended" -> say(R.string.outcome_chat_ended)
        "target_gone" -> say(R.string.outcome_target_gone)
        "grant_store_unavailable" -> say(R.string.outcome_not_recorded)
        "refused_at_dispatch" -> say(R.string.outcome_refused)
        else -> say(R.string.outcome_not_done)
    }

    /** "Expires in 9 min". Null when it never ends by itself. */
    fun end(end: End, steady: Long): Timed? = when (end) {
        End.Never -> null
        is End.At -> countdown(end.at, steady)?.inside { say(R.string.approval_expires_in, it) }
            ?: say(R.string.approval_expired).always()
        End.NotKnown -> say(R.string.approval_end_unknown).always()
    }

    /** "Answer within 40 s to continue now". Null when nobody waits any more. */
    fun continueUntil(page: Page, steady: Long): Timed? =
        page.continueUntil?.let { countdown(it, steady) }?.inside { say(R.string.approval_continue, it) }

    /** What happens without an answer. The card can have a sentence for it, which then stands there in its own look. */
    fun silence(silence: Silence): Line? = when (silence) {
        is Silence.Words -> silence.text.text.ifBlank { null }?.let(Line::Own)
        is Silence.Option -> quoted(silence.text.text)?.let { Line.Ours(say(R.string.approval_silence, it)) }
        Silence.NotSaid -> null
    }

    /** How many things of a section can be chosen. */
    fun limit(section: Section): Sentence {
        val (min, max) = section.min to section.max
        return when {
            min == 0L && max == 0L -> say(R.string.pick_none)
            min == 0L -> say(R.string.pick_up_to, number(max))
            min == max -> say(R.string.pick_exactly, number(min))
            min == 1L && max == 2L -> say(R.string.pick_one_or_two)
            max == section.options.size.toLong() -> say(R.string.pick_at_least, number(min))
            else -> say(R.string.pick_between, number(min), number(max))
        }
    }

    /** What has to be chosen before something can be allowed. Null when enough is. */
    fun missing(choosing: Choosing): Sentence? {
        if (choosing.fits) return null
        val section = choosing.section
        val noun = nameOf(section.itemNoun)
        return when {
            noun != null -> say(if (section.max == 1L) R.string.pick_first_one else R.string.pick_first_some, noun)
            else -> quoted(section.label.text)?.let { say(R.string.pick_first_in, it) } ?: limit(section)
        }
    }

    /** The line below an option: what the next tap does, or that Android asks first. Null when there's nothing to say. */
    fun hint(offer: Offer): Sentence? = when {
        offer.isArmed && !offer.allows -> say(R.string.offer_armed_decline)
        offer.isArmed -> say(if (offer.isDangerous) R.string.offer_armed_danger else R.string.offer_armed)
        offer.allows && offer.needsCheck -> say(R.string.offer_checks)
        else -> null
    }

    /** Why nothing can be allowed here. */
    fun onlyDecline(why: OnlyDecline, who: Who?): Sentence = when (why) {
        OnlyDecline.NotBuilt -> say(R.string.approval_not_built)
        OnlyDecline.UnknownKind, OnlyDecline.UnknownChoice, OnlyDecline.NotReadable ->
            nameIn(who)?.let { say(R.string.only_unreadable, it) } ?: say(R.string.only_unreadable_nobody)
        OnlyDecline.HiddenCharacters -> say(R.string.only_hidden)
        OnlyDecline.Input -> say(R.string.only_input)
        OnlyDecline.NoDecline -> say(R.string.approval_elsewhere)
        OnlyDecline.NoComputerName -> say(R.string.only_no_computer)
        OnlyDecline.AppNotProven -> say(R.string.only_app_not_proven)
    }

    /** What has just happened. */
    fun line(line: CardLine, page: Page): Sentence = when (line) {
        CardLine.Changed -> say(R.string.line_changed)
        is CardLine.ChoicesGone -> {
            val names = line.names.mapNotNull { quoted(it.text) }
            if (names.size == 1 && line.more == 0L) say(R.string.line_choice_gone, names.single())
            else if (names.isEmpty()) say(R.string.line_changed)
            else say(R.string.line_choices_gone, Filling.Words(names.map { say(R.string.quoted, it) }.reduce(Sentence::then)))
                .then(if (line.more > 0) say(R.string.line_choices_more, number(line.more)) else null)
        }
        CardLine.Replaced -> say(R.string.line_replaced)
        CardLine.TextChanged -> say(R.string.text_changed)
        is CardLine.Signed -> SignedWords.line(line.line, ComputerName(computerOf(page.place), null), vaultOf(page))
        is CardLine.WrongChoices -> say(R.string.line_wrong_choices)
        CardLine.NothingApproved -> say(R.string.line_nothing_approved)
        CardLine.ConfirmationNowNeeded -> say(R.string.line_confirmation_now_needed)
        is CardLine.NoCheck -> noCheck(line.why)
        CardLine.NotOffered -> say(R.string.line_not_offered)
        CardLine.PhoneNotAccepted -> say(R.string.line_phone_not_accepted, inside(computerOf(page.place)))
        CardLine.YesNotAccepted -> say(R.string.line_yes_not_accepted, inside(computerOf(page.place)))
        CardLine.NotAnswered -> say(R.string.line_not_answered)
        CardLine.NotSent -> if (page.what?.field?.cleared == true) say(R.string.approval_sealed_not_sent)
            else say(R.string.line_not_sent, first(computerOf(page.place)))
    }

    /** Extra facts that can stand beside the body without changing what is offered. */
    fun lookalikes(page: Page): Sentence? {
        if (!page.hasLookalikes) return null
        val offered = if (page.state is State.Open || page.state == State.GivesWay) page.options else emptyList()
        return say(when {
            offered.any { it.allows && it.id == "always_programs" } -> R.string.escape_lookalikes_always
            offered.any { it.allows && isRunOnce(page, it) } -> R.string.escape_lookalikes
            else -> R.string.escape_lookalikes_only
        })
    }

    fun isRunOnce(page: Page, offer: Offer) = page.what?.kind == Kind.SandboxEscape && offer.id == "run_once" && offer.allows

    /** Why Android can't check that it's the person. */
    internal fun noCheck(why: NoCheck): Sentence = when (why) {
        NoCheck.NoScreenLock -> say(R.string.line_no_screen_lock)
        NoCheck.NoFinger -> say(R.string.approvals_no_finger)
        NoCheck.NoSensor -> say(R.string.approvals_no_sensor)
        NoCheck.KeyGone -> say(R.string.line_key_gone)
        NoCheck.Other -> say(R.string.line_no_check)
    }

    /**
     * For a card with a list to tick, on which each ticked line becomes a permission that stays: why the page can't show what those
     * permissions are. Null when it can. Then the sentences of the permissions and [computers] stand below the list.
     */
    fun ticks(ticks: TicksAllow): Sentence? = when (ticks) {
        TicksAllow.Reading -> say(R.string.ticks_reading)
        is TicksAllow.These -> null
        TicksAllow.NotRead -> say(R.string.ticks_not_read)
        is TicksAllow.CannotBeSigned -> SignedWords.onlyNo(ticks.why)
    }

    /**
     * What stands on a choice that allows something for good. Below it stand the sentences of what is signed, and [computers].
     */
    fun forGood(permission: ForGood, now: Long, clock: Clock): Timed {
        if (permission.lasts == Lasts.UntilRevoked) return say(R.string.choice_always).always()
        return SignedWords.lasts(permission.lasts, now, clock).let { Timed(say(R.string.choice_for_now).then(it.words), it.changesAt) }
    }

    /** Above the yes, as long as nobody has seen the last thing that it allows for good. Null once somebody has. */
    fun waits(offer: Offer): Sentence? = if (offer.waitsForTheEnd) say(R.string.ticks_to_the_end) else null

    /** Below an option: that this finger is the last one for everyday permissions on this computer. Null when it isn't. */
    fun thenATap(offer: Offer): Sentence? = if (offer.thenATapIsEnough) say(R.string.choice_then_a_tap) else null

    /** "On studio and home-pc". With more than three it's "On studio, home-pc and 2 more", and a tap shows all of them. Never "all". */
    fun computers(permission: ForGood, areAll: Boolean = false): Sentence? = SignedWords.on(permission.permission.computers, areAll)

    /** Why a choice is shown pale and can't be tapped. The app never sends another choice of the card in its place. */
    fun pale(pale: Pale, page: Page): Sentence {
        val computer = ComputerName(computerOf(page.place), null)
        return when (pale) {
            is Pale.CannotBeSigned -> say(R.string.choice_unreadable)
            Pale.ComputerTooOld -> say(R.string.no_too_old, computer.inside())
            Pale.NotReadYet -> say(R.string.no_not_read_yet, computer.inside())
            is Pale.NotHere -> SignedWords.notHere(pale.why, vaultOf(page), computer)
        }
    }

    /** The app's own question for a kind of request that has one. Null when the card's title is the question. */
    fun question(kind: Kind): Sentence? = when (kind) {
        Kind.SandboxEscape -> say(R.string.escape_title)
        Kind.Consent, Kind.ToolPermission, Kind.MacosPermission, Kind.Install, Kind.FlowDecision, is Kind.Other -> null
        // These are signed, and SignedWords makes the question of what is signed.
        Kind.Permission, Kind.Settings, Kind.SecretUse, Kind.VaultAccess, Kind.RecoveryTransfer -> null
        // It has a page of its own.
        Kind.RecoveryFile -> null
    }

    /** What a yes means, for a kind of request about which the app has to say it. */
    fun warning(kind: Kind): Sentence? = when (kind) {
        Kind.SandboxEscape -> say(R.string.escape_warning)
        Kind.Consent, Kind.ToolPermission, Kind.MacosPermission, Kind.Install, Kind.FlowDecision, Kind.Permission, Kind.Settings, Kind.SecretUse, Kind.VaultAccess,
        Kind.RecoveryFile, Kind.RecoveryTransfer, is Kind.Other -> null
    }

    fun keepsRunning(command: Command): Sentence? = if (command.keepsRunning) say(R.string.escape_keeps_running) else null

    /** "Sign in on studio". The computer has a button for it beside the card, and this phone has none, so it's only said. Null without one. */
    fun signIn(page: Page): Sentence? =
        if (page.what?.hasSignIn == true) say(R.string.approval_sign_in_on, inside(computerOf(page.place))) else null

    /** What stands on the no of a card whose yes is a signature. All others have words of their own. */
    fun no(): Sentence = say(R.string.act_decline)

    /** "Draft · Shown only here", above a text that has to be read before a yes. */
    fun textLabel(text: ToRead): Line =
        nameOf(text.label.text)?.let { Line.Ours(say(R.string.text_shown_here, it)) } ?: Line.Ours(say(R.string.details))

    /** What stands in place of that text, or on the button as long as nobody has seen its end. Null when it was read. */
    fun text(text: ToRead): Sentence? = when (val how = text.`is`) {
        TextIs.Opening -> say(R.string.text_opening)
        is TextIs.Here -> if (how.wasRead) null else say(R.string.text_scroll)
        TextIs.Failed, TextIs.NotOnThisPhone -> say(R.string.text_not_opened)
    }

    /** What there is to say about programs that may always run from now on. Null when they are allowed already. */
    fun programs(are: ProgramsAre): Sentence? = when (are) {
        ProgramsAre.Offered -> say(R.string.programs_warning)
        ProgramsAre.NotVisible -> say(R.string.programs_hidden)
        ProgramsAre.NotPlain -> say(R.string.programs_not_plain)
        ProgramsAre.Allowed -> null
    }

    /** The heading above the text of a program. */
    fun source(source: Source): Sentence {
        val language = when (source.language.lowercase()) {
            "typescript" -> "TypeScript"
            "javascript" -> "JavaScript"
            "python" -> "Python"
            "rust" -> "Rust"
            "swift" -> "Swift"
            "shell" -> "Shell"
            else -> return say(R.string.source)
        }
        return say(R.string.source_in, checkNotNull(nameOf(language)))
    }

    /** The second line of Android's own page: "Tally · “Allow once” · on home-pc". The first line is the card's question. */
    fun checkLine(check: Check): Sentence {
        val place = when (val place = check.place) {
            is Place.On -> words(R.string.check_on, inside(place.computer))
            is Place.EveryComputer -> words(R.string.check_everywhere)
        }
        val who = when (val who = check.who) {
            is Who.Fonso -> aFonso(who.fonso.name)
            is Who.Worker -> words(R.string.bell_worker, aFonso(who.of.name))
            is Who.Program -> nameOf(who.text.text)
            is Who.QuickSession -> words(R.string.who_quick_name)
            Who.NotNamed -> null
        }
        val choice = quoted(check.option.text)
        return when {
            who != null && choice != null -> say(R.string.check_line, who, choice, place)
            choice != null -> say(R.string.check_line_nobody, choice, place)
            who != null -> say(R.string.parts, who, place)
            else -> say(R.string.name_alone, place)
        }
    }

    /** The title of Android's own page: the card's question, or what a yes to its programs means, which goes further. */
    fun checkTitle(check: Check): Line = when (val about = check.about) {
        CheckAbout.TheCard -> cardTitle(check)
        is CheckAbout.Programs -> Line.Ours(say(if (about.withWorktrees) R.string.programs_ask_worktrees else R.string.programs_ask))
    }

    private fun cardTitle(check: Check): Line = check.question.text.ifBlank { null }?.let(Line::Own) ?: Line.Ours(say(R.string.check_title))

    private fun nameIn(who: Who?): Filling? = when (who) {
        is Who.Fonso -> aFonso(who.fonso.name)
        is Who.Worker -> words(R.string.worker_inside, aFonso(who.of.name))
        is Who.Program -> nameOf(who.text.text)
        is Who.QuickSession -> words(R.string.who_quick_inside)
        Who.NotNamed, null -> null
    }

    private fun computerOf(place: Place): String = when (place) {
        is Place.On -> place.computer
        is Place.EveryComputer -> place.askedOn
    }

    private fun inside(computer: String) = ComputerName(computer, null).inside()
    private fun first(computer: String) = ComputerName(computer, null).first()
}

/** With what this phone finds out whether it's the person. Only Android knows it. */
