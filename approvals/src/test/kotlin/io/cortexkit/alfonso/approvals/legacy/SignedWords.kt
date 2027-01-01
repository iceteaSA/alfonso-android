package io.cortexkit.alfonso.approvals.legacy

import io.cortexkit.alfonso.words.*

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.VaultCode
import io.cortexkit.alfonso.bridge.approval.NoYes
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.approval.Signed
import io.cortexkit.alfonso.bridge.approval.SignedLine
import io.cortexkit.alfonso.bridge.approval.StaysOff
import io.cortexkit.alfonso.bridge.approval.Switch
import io.cortexkit.alfonso.bridge.approval.Yes
import io.cortexkit.alfonso.bridge.signed.Asker
import io.cortexkit.alfonso.bridge.signed.Choice
import io.cortexkit.alfonso.bridge.signed.Computer
import io.cortexkit.alfonso.bridge.signed.Decision
import io.cortexkit.alfonso.bridge.signed.Destination
import io.cortexkit.alfonso.bridge.signed.Effect
import io.cortexkit.alfonso.bridge.signed.Facts
import io.cortexkit.alfonso.bridge.signed.Holder
import io.cortexkit.alfonso.bridge.signed.Install
import io.cortexkit.alfonso.bridge.signed.InstallWants
import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.bridge.signed.Named
import io.cortexkit.alfonso.bridge.signed.NothingOn
import io.cortexkit.alfonso.bridge.signed.OnlyNo
import io.cortexkit.alfonso.bridge.signed.Part
import io.cortexkit.alfonso.bridge.signed.Permission
import io.cortexkit.alfonso.bridge.signed.Reach
import io.cortexkit.alfonso.bridge.signed.ResourceKind
import io.cortexkit.alfonso.bridge.signed.RunsOn
import io.cortexkit.alfonso.bridge.signed.SecretUse
import io.cortexkit.alfonso.bridge.signed.SubjectKind
import io.cortexkit.alfonso.bridge.signed.TimeState
import io.cortexkit.alfonso.bridge.signed.Undoable
import io.cortexkit.alfonso.bridge.signed.Use
import io.cortexkit.alfonso.bridge.signed.VaultAccess
import io.cortexkit.alfonso.bridge.signed.VaultChange
import io.cortexkit.alfonso.bridge.signed.VaultEntries
import io.cortexkit.alfonso.bridge.signed.VaultGrant
import io.cortexkit.alfonso.bridge.signed.VaultRight
import io.cortexkit.alfonso.bridge.signed.Wants
import io.cortexkit.alfonso.bridge.signed.Who

/**
 * The words for a card whose yes is a signature. They are made of what is signed and of nothing else on the card. Those for a change
 * of settings are in [SettingsWords].
 *
 * **A name on such a card isn't signed.** Where [Named.needsId] says that a name isn't enough, the page shows the id beside it, in
 * letters of one width and as a thing of its own. No sentence has an id in it.
 *
 * @param computer where a function has it: the computer that has sent the card.
 */
object SignedWords {
    /** The large line at the top: "Tally wants to use a secret". */
    fun title(facts: Facts, computer: ComputerName?): Sentence = when (facts) {
        is Facts.Permission -> facts.permission.signsIn() ?: decision(facts.permission.decision)
        is Facts.Permissions -> {
            val question = decision(facts.permissions.firstOrNull()?.decision ?: Decision.Use)
            say(R.string.permission_many, Filling.Words(question), number(facts.permissions.size.toLong()))
        }
        is Facts.Settings -> say(R.string.settings_on, computer.inside())
        is Facts.Install -> quoted(facts.install.automation.flowId)?.let { say(R.string.install_title, it) } ?: say(R.string.permission_install)
        is Facts.SecretUse -> wants(facts.secretUse, computer)
        is Facts.VaultAccess -> access(facts.vaultAccess)
        is Facts.RecoveryTransfer -> error("Transfer cards use the recorded page and its checked wording")
    }

    internal fun decision(decision: Decision): Sentence = when (decision) {
        Decision.Install -> say(R.string.permission_install)
        Decision.Use -> say(R.string.permission_use)
        Decision.InstallAndUse -> say(R.string.permission_install_use)
        Decision.KeepExisting -> say(R.string.permission_keep)
    }

    private fun wants(use: SecretUse, computer: ComputerName?): Sentence {
        val readable = use.requests.mapNotNull { it.says }
        // One sentence can name only one who asks.
        val askers = readable.map { asker(it.asks, computer) }.distinct()
        val who = askers.singleOrNull() ?: words(R.string.a_fonso_first)
        if (use.requests.size > 1) return say(R.string.wants_secrets, who, number(use.requests.size.toLong()))
        return when (val wants = readable.firstOrNull()?.wants) {
            is Wants.Secret -> signsIn(wants.name, wants.goesTo) ?: say(R.string.wants_secret, who)
            is Wants.Program -> error("A program request needs the signed statement’s shared wording")
            null -> say(R.string.wants_secret, who)
            is Wants.Sudo -> if (wants.user == "root") say(R.string.wants_sudo, who)
            else quoted(wants.user)?.let { say(R.string.wants_sudo_as, who, it) } ?: say(R.string.wants_sudo, who)
            is Wants.Ssh -> say(R.string.wants_ssh, who, marked(wants.host))
        }
    }

    private fun Permission.signsIn(): Sentence? =
        rows.singleOrNull()?.subject?.takeIf { decision == Decision.Use && it.kind == SubjectKind.Secret }?.let { signsIn(it.name.name, it.destination) }

    /**
     * "Sign in to example.com with the saved login “harbour”?" The Fonso's browser asks nothing more before it presses the button on the page, so the title
     * has to say what a yes means. Who asks stands above it. Only "https://" is left out, and the port that every such address has: with any other
     * beginning nothing protects what is typed there.
     *
     * @return null for a secret that isn't a login.
     */
    private fun signsIn(name: String?, goesTo: Destination?): Sentence? {
        val origins = (goesTo as? Destination.Login)?.origins ?: return null
        return login(name, origins)
    }

    internal fun login(name: String?, origins: List<String>): Sentence? {
        val login = quoted(name) ?: return null
        // Several stand below the title.
        val site = origins.singleOrNull() ?: return say(R.string.wants_login_several, login)
        val isSafe = site.startsWith("https://")
        return say(R.string.wants_login, plainAddressOrMarked(if (isSafe) site.removePrefix("https://").removeSuffix(":443") else site), login)
    }

    /** Who asks, at the beginning of a sentence. */
    private fun asker(asker: Asker, computer: ComputerName?): Filling {
        val fonso = asker.fonso?.let { nameOf(it.name) ?: words(R.string.asker_unknown) }
        return when (asker.part) {
            Part.Itself -> fonso ?: words(R.string.asker_other, computer.inside())
            Part.Worker -> if (fonso == null) words(R.string.asker_worker) else words(R.string.bell_worker, nameOf(asker.fonso?.name) ?: words(R.string.a_fonso))
            is Part.Other -> fonso ?: words(R.string.asker_other, computer.inside())
        }
    }

    /** That this phone knows no such Fonso. It stands below the title. Null when it knows it. */
    fun askerNote(asker: Asker): Sentence? =
        if (asker.fonso != null && nameOf(asker.fonso?.name) == null) say(R.string.asker_not_yours) else null

    /** What a yes does, below the title. Null when the title says it all. */
    fun explanation(facts: Facts): Sentence? = when (facts) {
        is Facts.SecretUse -> neverSeen(facts.secretUse.requests.map { it.says })
        is Facts.Install -> say(R.string.install_text)
        is Facts.VaultAccess -> when (val change = facts.vaultAccess.change) {
            is VaultChange.TakesIn -> say(if (change.gets.isEmpty()) R.string.access_nothing else R.string.access_can)
            is VaultChange.Gives -> say(R.string.access_can)
        }
        is Facts.Permission, is Facts.Permissions, is Facts.Settings, is Facts.RecoveryTransfer -> null
    }

    /**
     * How what the Fonso wants gets to where it's needed without the Fonso. The computer doesn't add a login to a request as it does a key: it types it
     * into a page, and for a card that says so it presses the button there, too.
     *
     * @param uses null for one that the app can't read.
     * @return null as soon as a program on the computer takes one of them. The title says what that program does.
     */
    private fun neverSeen(uses: List<Use?>): Sentence? {
        val wants = uses.map { it?.wants }
        if (wants.any { it != null && it !is Wants.Secret }) return null
        val places = wants.map { (it as? Wants.Secret)?.goesTo }
        return say(
            when {
                places.all { it is Destination.Login } -> if (uses.all { it?.signsIn == true }) R.string.login_pressed else R.string.login_never_seen
                !places.all { it is Destination.Key } -> R.string.neither_never_seen
                places.size > 1 -> R.string.secrets_never_seen
                else -> R.string.secret_never_seen
            },
        )
    }

    /** What a yes to this one login of several does, when it isn't the same for all of them. Null when the sentence below the title says it. */
    fun presses(use: Use, all: SecretUse): Sentence? =
        if (use.signsIn && all.requests.any { it.says?.signsIn != true }) say(R.string.login_presses) else null

    /** That earlier permissions end with this one. Null when none does. */
    fun replaces(permission: Permission): Sentence? =
        if (permission.replaces.isEmpty()) null else count(R.plurals.permission_replaces, permission.replaces.size.toLong())

    // ---- What a Fonso wants to use ----

    /** Where a secret may go, with every place whole. */
    fun destination(destination: Destination): Labelled = when (destination) {
        is Destination.Key -> Labelled(say(R.string.secret_sent_only), destination.rules.map { it.text })
        is Destination.Login -> Labelled(say(R.string.secret_signs_in), destination.origins)
        is Destination.Sudo -> {
            Labelled(say(R.string.secret_sudo_on, called(destination.computer).inside()), destination.users)
        }
    }

    /** A computer by its name, with the first digits of its id where the name isn't enough. Null when there's neither. */
    private fun called(computer: Computer): ComputerName? {
        val mark = computer.shortId.takeIf { computer.needsId }
        return computer.name?.let { ComputerName(it, mark) } ?: mark?.let { ComputerName(it, null) }
    }

    /** Where in a request a key stands. Null for what isn't a key. */
    fun keyPlace(destination: Destination): Sentence? = when (destination) {
        is Destination.Key -> {
            val (place, name) = destination.location.split(":", limit = 2).let { it[0] to quoted(it.getOrNull(1))?.let { name -> words(R.string.quoted, name) } }
            when {
                place == "authorization_bearer" -> say(R.string.key_bearer)
                place == "header" && name != null -> say(R.string.key_header, name)
                place == "query" && name != null -> say(R.string.key_query, name)
                place == "authorization_basic" && name != null -> say(R.string.key_basic, name)
                place == "json_pointer" && name != null -> say(R.string.key_json, name)
                else -> say(R.string.key_place_unknown)
            }
        }
        is Destination.Login, is Destination.Sudo -> null
    }

    /** Whom a yes covers. */
    fun covers(use: Use): Sentence = if (use.workers) say(R.string.covers_workers) else when (use.asks.part) {
        Part.Itself -> say(if (use.asks.fonso == null) R.string.covers_what_asked else R.string.covers_fonso)
        Part.Worker -> say(R.string.covers_worker)
        is Part.Other -> say(R.string.covers_what_asked)
    }

    /**
     * That the request comes from another computer than the one that keeps the secrets. Null when it doesn't.
     *
     * @param from the name of that computer, if this phone is paired with it.
     */
    fun askedFrom(use: Use, from: ComputerName?): Sentence? =
        if (use.askedFrom == null) null else say(R.string.asked_from, from.named() ?: words(R.string.another_computer))

    /** "Why, in Tally's words", above what the Fonso has written. */
    fun why(asker: Asker): Sentence = why(asker.fonso?.name)

    /** The same on a card whose yes is no signature. */
    fun why(fonso: String?): Sentence = say(R.string.why_in_words, nameOf(fonso) ?: words(R.string.the_fonso))

    fun expects(asker: Asker): Sentence = say(R.string.expects_in_words, nameOf(asker.fonso?.name) ?: words(R.string.the_fonso))

    /** "Tally says it can be undone". */
    fun undoable(undoable: Undoable, asker: Asker): Sentence = say(
        when (undoable) {
            Undoable.Yes -> R.string.undo_yes
            Undoable.No -> R.string.undo_no
            Undoable.Unknown -> R.string.undo_unknown
        },
        theFonsoFirst(asker.fonso?.name),
    )

    /** How long access to the vault lasts, which is the same for all of it. */
    fun untilRevoked(): Sentence = say(R.string.lasts_revoked)

    /** Every computer on which a permission counts, by its name: "On studio and home-pc". Null without any. */
    fun where(permission: Permission): Sentence? = on(permission.computers, areAll = true)

    /** How long a yes lasts, as a choice and as a fact. */
    fun lasts(lasts: Lasts, now: Long, clock: Clock): Timed = when (lasts) {
        Lasts.Once -> say(R.string.lasts_once).always()
        Lasts.Day -> say(R.string.lasts_day).always()
        is Lasts.Hour, Lasts.HourFromNow -> say(R.string.lasts_hour).always()
        is Lasts.Until -> clock.near(lasts.endsAtMs, now).let { Timed(say(R.string.lasts_until, Filling.Time(it.text)), it.changesAt) }
        Lasts.UntilRevoked -> say(R.string.lasts_revoked).always()
        Lasts.WhileInstalled -> say(R.string.lasts_installed).always()
    }

    /**
     * Where a yes counts, when that isn't the list of computers that stands on the page. Null when it is.
     *
     * @param vault the name of the vault's computer, if this phone is paired with it.
     */
    fun reach(reach: Reach, vault: ComputerName?, computer: ComputerName?): Sentence? = when (reach) {
        Reach.ListedComputers, Reach.EachPart -> null
        is Reach.OnlyVault -> say(R.string.reach_only, vault.inside())
        Reach.ThisComputer -> say(R.string.reach_only, computer.inside())
    }

    /** The box for a yes that lasts until somebody revokes it: who can use what from then on. Null for every other one. */
    fun lastsLong(yes: Yes, facts: Facts): Heading? {
        if (yes.choice.lasts != Lasts.UntilRevoked || facts !is Facts.SecretUse) return null
        val chosen = facts.secretUse.requests.filter { it.id in yes.things }.mapNotNull { it.says }
        val who = asker((chosen.firstOrNull() ?: return null).asks, null)
        val secret = (chosen.singleOrNull()?.wants as? Wants.Secret)?.let { quoted(it.name) }
        return Heading(
            say(R.string.far_title),
            if (secret == null) say(R.string.far_text_many, who) else say(R.string.far_text, who, secret),
        )
    }

    /** What stands on the button for the yes. It counts what is switched on. */
    fun yes(yes: Yes, signed: Signed): Sentence {
        if (yes.isArmed) return say(R.string.offer_armed)
        val (on, all) = yes.things.size.toLong() to signed.things.size.toLong()
        return when {
            yes.choice.lasts == Lasts.UntilRevoked -> say(R.string.act_allow_revoked)
            signed.facts is Facts.Settings -> say(R.string.act_approve)
            all > 1 && on < all -> say(R.string.act_allow_some, number(on), number(all))
            all == 2L -> say(R.string.act_allow_both)
            all > 2 -> say(R.string.act_allow_all, number(all))
            yes.choice.lasts == Lasts.Once -> say(R.string.act_allow_once)
            else -> say(R.string.act_allow)
        }
    }

    /** Whether a choice covers the Fonso's workers, too. Null where the card doesn't let anybody choose that. */
    fun workers(choice: Choice): Sentence? = choice.workers?.let { say(if (it) R.string.covers_workers else R.string.covers_fonso) }

    // ---- Permissions and flows ----

    /** Who may do something: "Juniper and its workers". */
    fun holder(holder: Holder): Sentence = when (holder) {
        is Holder.Fonso -> {
            val name = nameOf(holder.name.name) ?: words(R.string.asker_unknown)
            when (holder.workers) {
                true -> say(R.string.holder_with_workers, name)
                false -> say(R.string.holder_only, name)
                null -> say(R.string.name_alone, name)
            }
        }
        is Holder.Project -> named(holder.named) { say(R.string.holder_project, it) }
        is Holder.Package -> named(holder.named) { say(R.string.holder_package, it) }
        Holder.Computer -> say(R.string.holder_computer)
        is Holder.Automation -> quoted(holder.automation.flowId)?.let { say(R.string.holder_automation, it, number(holder.automation.version)) }
            ?: say(R.string.unnamed_thing)
    }

    /** What a thing is called. When nobody knows a name, the page has its id beside this sentence. */
    fun name(named: Named): Line = named.name?.ifBlank { null }?.let(Line::Own) ?: Line.Ours(say(R.string.unnamed_thing))

    private inline fun named(named: Named, words: (Filling) -> Sentence) = quoted(named.name)?.let(words) ?: say(R.string.unnamed_thing)

    fun subject(kind: SubjectKind): Sentence = when (kind) {
        SubjectKind.Bot -> say(R.string.subject_bot)
        SubjectKind.Connection -> say(R.string.subject_connection)
        SubjectKind.Package -> say(R.string.subject_package)
        SubjectKind.Ability -> say(R.string.subject_ability)
        SubjectKind.Credential -> say(R.string.subject_credential)
        SubjectKind.Secret -> say(R.string.subject_secret)
    }

    fun resource(kind: ResourceKind): Sentence = when (kind) {
        ResourceKind.Repository -> say(R.string.resource_repository)
        ResourceKind.Account -> say(R.string.resource_account)
        ResourceKind.MailDomain -> say(R.string.resource_mail_domain)
        ResourceKind.Host -> say(R.string.resource_host)
        ResourceKind.Folder -> say(R.string.resource_folder)
        ResourceKind.Target -> say(R.string.resource_target)
        ResourceKind.Email -> say(R.string.resource_email)
        ResourceKind.Website -> say(R.string.resource_website)
    }

    /** What an ability does, as one word. The computer's own description of the ability stands behind it. */
    fun effect(effect: Effect): Sentence = when (effect) {
        Effect.Read -> say(R.string.effect_read)
        Effect.Change -> say(R.string.effect_change)
        Effect.Send -> say(R.string.effect_send)
    }

    /** "Only GET and HEAD requests". Null when there's no such limit. */
    fun methods(methods: List<String>): Sentence? = listed(methods.mapNotNull(::nameOf))?.let { say(R.string.only_methods, it) }

    /**
     * Where a flow runs.
     *
     * @param member the name of the computer that [RunsOn.Member] means, if this phone is paired with it.
     */
    fun runsOn(install: Install, computer: ComputerName?, member: ComputerName?): Sentence = when (install.runsOn) {
        RunsOn.ThisComputer -> say(R.string.install_runs_on, computer.inside())
        RunsOn.OtherComputer -> say(R.string.install_runs_elsewhere)
        RunsOn.NotKnown -> install.automation.computer?.let(::called)?.let { say(R.string.install_runs_on, it.inside()) }
            ?: say(R.string.install_runs_elsewhere)
        is RunsOn.Member -> member.named()?.let { say(R.string.install_runs_on, it) } ?: say(R.string.install_runs_elsewhere)
    }

    fun version(install: Install): Sentence = say(R.string.install_version, number(install.automation.version))

    /** What sort of thing a flow wants. Its name stands beside it, as the person gave it. */
    fun wants(wants: InstallWants): Labelled = when (wants) {
        is InstallWants.Secret -> Labelled(say(R.string.subject_secret), listOf(wants.name))
        is InstallWants.SavedKey -> Labelled(say(R.string.subject_credential), listOf(wants.name))
        is InstallWants.Connection -> Labelled(say(R.string.subject_connection), listOf(wants.name, wants.provider))
    }

    // ---- Access to the vault ----

    private fun access(access: VaultAccess): Sentence = when (access.change) {
        is VaultChange.TakesIn -> say(R.string.access_add, marked(nameIn(access.who)))
        is VaultChange.Gives -> moreAccess(access.who)
    }

    internal fun moreAccess(who: Who): Sentence = when (who) {
            is Who.Plugin -> say(R.string.access_give, marked(who.name))
            is Who.Module -> knownPart(who.name)?.let { say(R.string.access_give_part, it) }
                ?: say(R.string.access_give_unknown, marked(who.name))
    }

    private fun nameIn(who: Who): String = when (who) {
        is Who.Plugin -> who.name
        is Who.Module -> who.name
    }

    /** That a plugin has asked for another name than the one that it gets. Null when it hasn't. */
    fun askedName(access: VaultAccess): Sentence? = when (val change = access.change) {
        is VaultChange.TakesIn -> if (change.askedName == nameIn(access.who)) null else quoted(change.askedName)?.let { say(R.string.access_asked_name, it) }
        is VaultChange.Gives -> null
    }

    /** What a program could do with a part of the vault. */
    fun grant(grant: VaultGrant): Sentence = when (val entries = grant.entries) {
        is VaultEntries.One -> say(
            if (grant.right == VaultRight.Read) R.string.access_read_one else R.string.access_list_one, marked(entries.id),
        )
        is VaultEntries.Category -> say(
            if (grant.right == VaultRight.Read) R.string.access_read_all else R.string.access_list_all, marked(entries.category),
        )
    }

    // ---- Why there's no yes ----

    /**
     * Why no yes is offered.
     *
     * @param vault the vault's computer, by [Signed.vault].
     */
    fun noYes(noYes: NoYes, signed: Signed, computer: ComputerName?): Sentence {
        val vault = signed.vault?.name?.let { ComputerName(it, null) }
        return when (noYes) {
            NoYes.OnlyNo -> signed.onlyNo.firstOrNull()?.let(::onlyNo) ?: say(R.string.no_unreadable)
            NoYes.WordsNotReadable -> say(R.string.no_words_unreadable)
            NoYes.NoComputerName -> say(R.string.only_no_computer)
            is NoYes.VaultRefused -> say(R.string.nothing_allowed, Filling.Words(code(noYes.code, vault)))
            NoYes.RequestOver -> say(R.string.no_request_over)
            NoYes.ComputerTooOld -> say(R.string.no_too_old, computer.inside())
            NoYes.NotReadYet -> say(R.string.no_not_read_yet, computer.inside())
            is NoYes.NotHere -> notHere(noYes.why, vault, computer)
            is NoYes.NothingOn -> when (noYes.why) {
                NothingOn.NoneOn -> say(R.string.on_none)
                NothingOn.NoLengthInCommon -> say(R.string.on_no_length)
                NothingOn.NotUsable -> say(R.string.on_not_usable)
            }
        }
    }

    /**
     * "On studio and home-pc": where something counts that is signed for several computers. They are named and never only counted. Null
     * without any.
     *
     * @param areAll whether all of them are named. Otherwise it's "On studio, home-pc and 2 more" when there are more than three.
     */
    internal fun on(computers: List<Computer>, areAll: Boolean): Sentence? = where(computers, areAll)?.let { say(R.string.perm_sheet_on, it) }

    internal fun where(computers: List<Computer>, areAll: Boolean): Filling? {
        val names = computers.map { computer ->
            val name = nameOf(computer.name) ?: words(R.string.another_computer)
            if (computer.needsId) nameOf(computer.shortId)?.let { words(R.string.computer_marked, name, it) } ?: name else name
        }
        if (areAll || names.size <= MOST_NAMED) return listed(names)
        return words(R.string.perm_sheet_and_more, words(R.string.list_comma, names[0], names[1]), number((names.size - 2).toLong()))
    }

    private const val MOST_NAMED = 3

    /** Why this phone can't sign for a computer or its vault. */
    fun notHere(why: NotHere, vault: ComputerName?, computer: ComputerName?): Sentence = when (why) {
        NotHere.Preparing -> say(R.string.here_preparing, computer.inside())
        NotHere.NoScreenLock -> say(R.string.here_no_lock)
        NotHere.NoFinger -> say(R.string.approvals_no_finger)
        NotHere.NoSensor -> say(R.string.approvals_no_sensor)
        NotHere.NotAccepted -> say(R.string.here_not_accepted, computer.inside())
        NotHere.NotAcceptedAtTheVault -> say(R.string.here_not_accepted, vault.inside())
        NotHere.VaultTakesNoPhones -> say(R.string.here_no_phones, (vault ?: computer).inside())
        NotHere.VaultRefusesThisPhone -> say(R.string.here_refused)
        // The command for it stands below, with this phone's fingerprint.
        is NotHere.VaultWantsAWord -> say(R.string.here_not_accepted, (vault ?: computer).inside())
        NotHere.VaultIsElsewhere -> say(R.string.here_elsewhere)
        NotHere.VaultIsAway -> say(R.string.here_away, vault.first())
    }

    /** Why the card can only be declined, whatever the person does. */
    fun onlyNo(why: OnlyNo): Sentence = when (why) {
        is OnlyNo.Unreadable, OnlyNo.Choices -> say(R.string.no_unreadable)
        is OnlyNo.Contradiction -> say(R.string.no_contradicts)
        OnlyNo.HiddenCharacters -> say(R.string.only_hidden)
        OnlyNo.HiddenValue -> say(R.string.no_hidden_value)
        is OnlyNo.UnknownWord, OnlyNo.NewerVersion -> say(R.string.no_newer)
        OnlyNo.MoreThanShown -> say(R.string.no_more_than_shown)
        OnlyNo.NeedsMore -> say(R.string.no_needs_more)
        is OnlyNo.TooManyThings -> say(R.string.no_too_many, number(why.number))
        OnlyNo.OtherComputer -> say(R.string.no_other_computer)
        OnlyNo.OtherVault -> say(R.string.no_other_vault)
        OnlyNo.NoFonso -> say(R.string.no_fonso)
    }

    /** What stands below one of several requests: why it stays off, or that it was left out. Null when there's nothing to say. */
    fun switch(switch: Switch): Sentence? = if (switch.leftOut != null) say(R.string.thing_left_out) else when (val why = switch.staysOff) {
        null -> null
        is StaysOff.CannotBeAllowed -> onlyNo(why.why)
        StaysOff.Over -> say(R.string.thing_over)
    }

    /** What has just happened to the yes. */
    fun line(line: SignedLine, computer: ComputerName?, vault: ComputerName?): Sentence = when (line) {
        SignedLine.ChangedMeanwhile -> say(R.string.signed_changed)
        SignedLine.WrongSignature -> say(R.string.signed_wrong)
        SignedLine.CannotBeWritten -> say(R.string.signed_cannot)
        is SignedLine.Time -> time(line.timing.state)
        SignedLine.NotVerified -> say(R.string.signed_not_verified)
        is SignedLine.VaultNotAllowed -> say(if (line.granted.isEmpty()) R.string.signed_vault_refused else R.string.signed_vault_not_all)
        is SignedLine.VaultRefused -> say(R.string.nothing_allowed, Filling.Words(code(line.code, vault)))
        SignedLine.VaultNotReached -> say(R.string.signed_vault_away)
        SignedLine.TapNotSetUp -> say(R.string.signed_tap_not_set_up, computer.inside())
    }

    /** Why something can't be signed at this moment. */
    internal fun time(state: TimeState): Sentence = when (state) {
        TimeState.CheckClock -> say(R.string.signed_check_clock)
        TimeState.PermissionOver -> say(R.string.signed_permission_over)
        TimeState.DeliveryOver -> say(R.string.signed_delivery_over)
        // By the time that it's read, the time can be right again. Then nothing has happened, and the person tries once more.
        TimeState.Open -> say(R.string.line_not_answered)
        TimeState.RequestOver -> say(R.string.code_expired)
    }

    /** What a vault says when it refuses. The words of new codes never reach the screen. */
    fun code(code: VaultCode, vault: ComputerName?): Sentence = when (code) {
        VaultCode.ApprovalInvalid -> say(R.string.code_invalid)
        VaultCode.PhoneNotRegistered -> say(R.string.code_no_keys)
        VaultCode.PhoneNotAttested -> say(R.string.code_not_genuine)
        VaultCode.PhoneKeyConflict -> say(R.string.code_other_keys)
        VaultCode.ApprovalKeyUnproven -> say(R.string.code_key_unproven)
        VaultCode.PairingUnavailable -> say(R.string.code_no_pairing)
        VaultCode.StoreError -> say(R.string.code_store)
        VaultCode.NotFound -> say(R.string.code_not_found)
        VaultCode.PhoneAccessOff -> say(R.string.here_no_phones, vault.inside())
        VaultCode.SyncNotReady -> say(R.string.sign_in_why_sync, vault.first())
        VaultCode.LocalProgramsDisabled -> say(R.string.code_no_programs, vault.first())
        VaultCode.HomeElsewhere -> say(R.string.code_home_elsewhere)
        VaultCode.SetupIncomplete -> say(R.string.code_setup)
        VaultCode.RemoteSetupIncomplete -> say(R.string.code_remote_setup)
        VaultCode.AlreadyDecided -> say(R.string.code_decided)
        VaultCode.Expired -> say(R.string.code_expired)
        VaultCode.StatementChanged, VaultCode.PrincipalNotEnrolled -> say(R.string.code_changed)
        VaultCode.EnrollmentNameInUse, VaultCode.EnrollmentNameHasGrants -> say(R.string.code_name_used)
        VaultCode.GrantConflict -> say(R.string.code_grant_conflict)
        VaultCode.CredentialReplaced -> say(R.string.code_replaced)
        VaultCode.GrantRevocationsPending -> say(R.string.code_revoking)
        VaultCode.LimitExceeded -> say(R.string.code_too_large)
        VaultCode.InvalidParams, VaultCode.UnknownMethod -> say(R.string.code_not_understood)
        is VaultCode.Other -> say(R.string.code_other)
    }
}
