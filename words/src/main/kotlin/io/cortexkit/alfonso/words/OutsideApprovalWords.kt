package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.VaultCode
import io.cortexkit.alfonso.bridge.approval.ForGood
import io.cortexkit.alfonso.bridge.approval.NoCheck
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.approval.SignedLine
import io.cortexkit.alfonso.bridge.signed.Computer
import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.bridge.signed.OnlyNo
import io.cortexkit.alfonso.bridge.signed.Permission
import io.cortexkit.alfonso.bridge.signed.TimeState

/** Wording for permissions, signing and checks on screens that do not have an approval page. */
object OutsideApprovalWords {
    /** Why Android can't check that it's the person. */
    internal fun noCheck(why: NoCheck): Sentence = when (why) {
        NoCheck.NoScreenLock -> say(R.string.line_no_screen_lock)
        NoCheck.NoFinger -> say(R.string.approvals_no_finger)
        NoCheck.NoSensor -> say(R.string.approvals_no_sensor)
        NoCheck.KeyGone -> say(R.string.line_key_gone)
        NoCheck.Other -> say(R.string.line_no_check)
    }

    /** "On studio and home-pc". With more than three it's "On studio, home-pc and 2 more", and a tap shows all of them. Never "all". */
    fun computers(permission: ForGood, areAll: Boolean = false): Sentence? = on(permission.permission.computers, areAll)

    /** What stands on the main button when it has no words of the card. */
    fun allow(): Sentence = say(R.string.conn_effect_allow)

    /** That earlier permissions end with this one. Null when none does. */
    fun replaces(permission: Permission): Sentence? =
        if (permission.replaces.isEmpty()) null else count(R.plurals.permission_replaces, permission.replaces.size.toLong())

    /** How long a yes lasts, as a choice and as a fact. */
    fun lasts(lasts: Lasts, now: Long, clock: Clock): Timed = when (lasts) {
        Lasts.Once -> say(R.string.lasts_once).always()
        Lasts.Day -> say(R.string.lasts_day).always()
        is Lasts.Hour, Lasts.HourFromNow -> say(R.string.lasts_hour).always()
        is Lasts.Until -> clock.near(lasts.endsAtMs, now).let { Timed(say(R.string.lasts_until, Filling.Time(it.text)), it.changesAt) }
        Lasts.UntilRevoked -> say(R.string.lasts_revoked).always()
        Lasts.WhileInstalled -> say(R.string.lasts_installed).always()
    }

    /** "Only GET and HEAD requests". Null when there's no such limit. */
    fun methods(methods: List<String>): Sentence? = listed(methods.mapNotNull(::nameOf))?.let { say(R.string.only_methods, it) }

    /**
     * "On studio and home-pc": where something counts that is signed for several computers. They are named and never only counted. Null
     * without any.
     *
     * @param areAll whether all of them are named. Otherwise it's "On studio, home-pc and 2 more" when there are more than three.
     */
    internal fun on(computers: List<Computer>, areAll: Boolean): Sentence? {
        if (areAll || computers.size <= MOST_NAMED) return where(computers)?.let { say(R.string.perm_sheet_on, it) }
        return say(R.string.perm_sheet_on_and_more, name(computers[0]), name(computers[1]), number((computers.size - 2).toLong()))
    }

    private fun where(computers: List<Computer>): Filling? = listed(computers.map(::name))

    private fun name(computer: Computer) = calledComputerName(computer.name, computer.shortId.takeIf { computer.needsId })

    private const val MOST_NAMED = 3

    /** Why this phone can't sign for a computer or its vault. */
    fun notHere(why: NotHere, vault: ComputerName?, computer: ComputerName?): Sentence = when (why) {
        NotHere.Preparing -> aboutComputer(computer, R.string.here_preparing, R.string.here_preparing_unknown)
        NotHere.NoScreenLock -> say(R.string.here_no_lock)
        NotHere.NoFinger -> say(R.string.approvals_no_finger)
        NotHere.NoSensor -> say(R.string.approvals_no_sensor)
        NotHere.NotAccepted -> aboutComputer(computer, R.string.here_not_accepted, R.string.here_not_accepted_unknown)
        NotHere.NotAcceptedAtTheVault -> aboutComputer(vault, R.string.here_not_accepted, R.string.here_not_accepted_unknown)
        NotHere.VaultTakesNoPhones -> aboutComputer(vault ?: computer, R.string.here_no_phones, R.string.here_no_phones_unknown)
        NotHere.VaultRefusesThisPhone -> say(R.string.here_refused)
        // The command for it stands below, with this phone's fingerprint.
        // Pages without the vault command shouldn't tell the person to run it.
        is NotHere.VaultWantsAWord -> aboutComputer(vault ?: computer, R.string.here_not_accepted, R.string.here_not_accepted_unknown)
        NotHere.VaultIsElsewhere -> say(R.string.here_elsewhere)
        NotHere.VaultIsAway -> aboutComputer(vault, R.string.here_away, R.string.here_away_unknown)
    }

    /** Why the permission can only be declined, whatever the person does. */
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
        SignedLine.TapNotSetUp -> aboutComputer(computer, R.string.signed_tap_not_set_up, R.string.signed_tap_not_set_up_unknown)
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
        VaultCode.PhoneAccessOff -> aboutComputer(vault, R.string.here_no_phones, R.string.here_no_phones_unknown)
        VaultCode.SyncNotReady -> aboutComputer(vault, R.string.sign_in_why_sync, R.string.sign_in_why_sync_unknown)
        VaultCode.LocalProgramsDisabled -> aboutComputer(vault, R.string.code_no_programs, R.string.code_no_programs_unknown)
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

    private fun aboutComputer(computer: ComputerName?, named: Int, unknown: Int): Sentence =
        if (computer == null) say(unknown) else say(named, computer.calledComputer())
}
