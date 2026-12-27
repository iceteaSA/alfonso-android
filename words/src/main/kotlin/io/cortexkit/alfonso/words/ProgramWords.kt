package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.programs.Bar
import io.cortexkit.alfonso.bridge.programs.Broken
import io.cortexkit.alfonso.bridge.programs.Button
import io.cortexkit.alfonso.bridge.programs.Card
import io.cortexkit.alfonso.bridge.programs.DownloadConnection
import io.cortexkit.alfonso.bridge.programs.FailedWhy
import io.cortexkit.alfonso.bridge.programs.InstallKind
import io.cortexkit.alfonso.bridge.programs.Line as ProgramLine
import io.cortexkit.alfonso.bridge.programs.NoInstall
import io.cortexkit.alfonso.bridge.programs.OpenWith
import io.cortexkit.alfonso.bridge.programs.Page
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Refusal
import io.cortexkit.alfonso.bridge.programs.Says
import io.cortexkit.alfonso.bridge.programs.Sheet
import io.cortexkit.alfonso.bridge.programs.TheirWords

/**
 * The words for a program that a chat or a sign-in needs, such as Claude Code, and for installing it on a computer.
 *
 * What a computer itself says about a trouble stands in a line of its own below ours, in quiet type: see [cardReason], [lineReason] and
 * [reason].
 *
 * @property computer the one that needs the program.
 */
class ProgramWords(private val computer: ComputerName?) {
    /** The name of a program by itself, as in a list. */
    fun name(program: Program): Sentence = known(program)?.let { say(R.string.name_alone, it) } ?: say(R.string.programs_other_first)

    /** The name of a program, in the middle of a sentence. */
    private fun inside(program: Program): Filling = known(program) ?: words(R.string.programs_other)
    private fun first(program: Program): Filling = known(program) ?: words(R.string.programs_other_first)

    /** Behind "the", "a" or "no". */
    private fun bare(program: Program): Filling = known(program) ?: words(R.string.programs_unknown)

    /** In front of a version. The 2 of "OpenCode 2" is a part of it already. */
    private fun beforeVersion(program: Program): Filling = if (program == Program.OpenCode) words(R.string.program_opencode_plain) else bare(program)

    private fun known(program: Program): Filling? = when (program) {
        Program.ClaudeCode -> words(R.string.program_claude_code)
        Program.Antigravity -> words(R.string.program_antigravity)
        Program.OpenCode -> words(R.string.program_opencode)
        Program.Pi -> words(R.string.program_pi)
        is Program.Other -> null
    }

    // ---- The card of a message ----

    /** What the card of a message says that couldn't go out because of a program. */
    fun card(card: Card): Heading {
        val line = card.line
        if (card.couldNotBeRead) return Heading(say(R.string.programs_not_read, inside(line.program), computer.inside()))
        return when (val says = line.says) {
            is Says.SwitchedOff -> Heading(switchedOff(line.program), switchedOffText(line, says.progress))
            Says.Missing -> Heading(
                say(R.string.programs_not_installed, first(line.program)), say(R.string.programs_chat_needs, inside(line.program), computer.inside()),
            )
            is Says.Broken ->
                Heading(say(R.string.programs_broken, first(line.program)), say(R.string.programs_chat_broken, inside(line.program), computer.inside()))
            Says.Found -> Heading(found(line.program, line.kind))
            Says.Asked -> Heading(say(R.string.pairing_waiting, computer.inside()))
            is Says.Installing -> Heading(under(line.kind, line.program), bar(says.bar, line.kind, line.program))
            is Says.Failed -> if (says.failedWhy is FailedWhy.Message) Heading(this.line(line))
                else Heading(failed(line.kind, line.program), failed(says.failedWhy, line.program))
            Says.Ready -> Heading(say(R.string.programs_ready, first(line.program)), say(R.string.programs_chat_ready, computer.first()))
        }
    }

    /** The computer's own words below that. Not on a card that couldn't be read, because they may be old. */
    fun cardReason(card: Card): Line? {
        val line = card.line
        val failure = (line.says as? Says.Failed)?.failedWhy
        return if (card.couldNotBeRead || line.says is Says.SwitchedOff) null
        else if (failure is FailedWhy.Message) null
        else if (failure != null) line.noInstall?.let(::reason)
        else lineReason(line)
    }

    // ---- The line of a sign-in ----

    /** "Needs Claude Code, which isn’t on studio." */
    fun line(line: ProgramLine): Sentence = when (val says = line.says) {
        is Says.SwitchedOff -> switchedOff(line.program)
        Says.Missing -> say(R.string.programs_needs, inside(line.program), computer.inside())
        is Says.Broken -> say(R.string.programs_needs_broken, inside(line.program), computer.inside())
        // The person's own copy is on the computer, but CortexKit can't use it before it is set up.
        Says.Found -> say(R.string.programs_needs_setup, inside(line.program), computer.inside())
        Says.Asked -> say(R.string.pairing_waiting, computer.inside())
        is Says.Installing -> progress(line, says.bar)
        is Says.Failed -> (says.failedWhy as? FailedWhy.Message)?.let { reported(it.theirWords.text) } ?: failed(line.kind, line.program)
        Says.Ready -> say(R.string.programs_ready, first(line.program))
    }

    fun forSavedSignIn(need: ProgramLine): Sentence =
        if (need.says == Says.Missing) say(R.string.programs_saved_sign_in_needs, inside(need.program)) else line(need)

    /** Behind "Try again", when what is said of the failure doesn't name the computer. */
    fun retryComputer(): Sentence = computerName(computer)

    private fun progress(line: ProgramLine, bar: Bar): Sentence = when (bar) {
        is Bar.Loading -> say(
            if (line.kind is InstallKind.SetUp) R.string.programs_setting_up_so_far else R.string.programs_installing_so_far,
            inside(line.program), Filling.Words(loaded(bar)),
        )
        Bar.Checking -> if (line.kind is InstallKind.SetUp) bar(bar, line.kind, line.program) else under(line.kind, line.program)
        Bar.Starting -> under(line.kind, line.program)
    }

    private fun switchedOff(program: Program): Sentence = say(R.string.programs_switched_off, first(program), computer.inside())
    private fun switchOn(): Sentence = say(R.string.programs_switch_on, computer.inside())
    private fun switchedOffText(line: ProgramLine, bar: Bar?): Sentence = switchOn().then(bar?.let { progress(line, it) })

    fun lineReason(line: ProgramLine): Line? = when (val says = line.says) {
        is Says.SwitchedOff -> Line.Ours(switchedOffText(line, says.progress))
        is Says.Failed -> when (val why = says.failedWhy) {
            is FailedWhy.Connection, FailedWhy.TookTooLong -> failed(why, line.program)?.let(Line::Ours)
            is FailedWhy.Message -> null
            else -> line.noInstall?.let(::reason)
        }
        else -> (says as? Says.Broken)?.reason.own() ?: line.noInstall?.let(::reason)
    }

    private fun reason(why: NoInstall): Line? = when (why) {
        is NoInstall.NamedInSettings -> why.reason.own()
        is NoInstall.Broken -> why.broken.reason.own()
        is NoInstall.Unavailable -> why.theirWords.own()
        NoInstall.There, NoInstall.NoList, NoInstall.NoVersion, NoInstall.NoPi -> null
    }

    /** "Pi 0.62.1 is on studio, and CortexKit doesn’t use it yet." */
    private fun found(program: Program, kind: InstallKind): Sentence =
        nameOf((kind as? InstallKind.SetUp)?.version)?.let { say(R.string.programs_found_version, beforeVersion(program), it, computer.inside()) }
            ?: say(R.string.programs_found, first(program), computer.inside())

    private fun under(kind: InstallKind, program: Program): Sentence =
        say(if (kind is InstallKind.SetUp) R.string.programs_setting_up else R.string.programs_installing, inside(program))

    private fun failed(kind: InstallKind, program: Program): Sentence =
        say(if (kind is InstallKind.SetUp) R.string.programs_not_set_up else R.string.programs_failed, first(program))

    /** "The OpenCode 1.0.4 on studio doesn’t work with CortexKit." */
    private fun broken(broken: Broken, program: Program): Sentence =
        nameOf(broken.version)?.let { say(R.string.programs_version_broken, beforeVersion(program), computer.inside(), it) }
            ?: say(R.string.programs_copy_broken, bare(program), computer.inside())

    /** The button of a line or a card. */
    fun open(button: OpenWith): Sentence = when (button) {
        OpenWith.Install -> say(R.string.programs_install)
        OpenWith.SetUp -> say(R.string.programs_set_up)
        OpenWith.TryAgain -> say(R.string.programs_try_again)
    }

    /** Why there's no button. */
    fun noInstall(why: NoInstall, program: Program): Sentence = when (why) {
        NoInstall.There -> say(R.string.programs_there, computer.inside())
        NoInstall.NoList -> say(R.string.programs_no_list, computer.first())
        NoInstall.NoVersion -> say(R.string.programs_no_version, computer.first(), inside(program))
        is NoInstall.NamedInSettings -> say(R.string.programs_named, bare(program), computer.inside())
        NoInstall.NoPi -> say(R.string.programs_none_there, computer.first(), bare(Program.Pi))
        is NoInstall.Broken -> broken(why.broken, program)
        // The computer's own reason stands below it.
        is NoInstall.Unavailable -> say(R.string.programs_refused, computer.first(), inside(program))
    }

    // ---- The sheet ----

    fun title(sheet: Sheet): Sentence = when (val page = sheet.page) {
        is Page.SwitchedOff -> switchedOff(sheet.program)
        is Page.Asks -> when (sheet.kind) {
            InstallKind.Install -> say(R.string.programs_ask_install, inside(sheet.program), computer.inside())
            is InstallKind.SetUp -> say(R.string.programs_ask_set_up, bare(sheet.program))
            is InstallKind.Beside ->
                if (sheet.program == Program.OpenCode) say(R.string.programs_ask_works_opencode)
                else say(R.string.programs_ask_works, bare(sheet.program), computer.inside())
            is InstallKind.BesideOpenCode1 -> say(R.string.programs_ask_opencode)
        }
        is Page.Runs ->
            if (sheet.kind is InstallKind.SetUp) under(sheet.kind, sheet.program)
            else say(R.string.programs_installing_on, inside(sheet.program), computer.inside())
        Page.Ready -> say(R.string.programs_ready, first(sheet.program))
        is Page.Failed -> (page.why as? FailedWhy.Message)?.let { reported(it.theirWords.text) } ?: failed(sheet.kind, sheet.program)
        is Page.Refused -> (page.refusal as? Refusal.Message)?.let { reported(it.theirWords.text) } ?: failed(sheet.kind, sheet.program)
        Page.Looking, Page.NotReached, Page.Asked, Page.NotSent, Page.NotConfirmed, is Page.NoInstall ->
            say(R.string.programs_on, first(sheet.program), computer.inside())
    }

    /** What stands below the title, one line for each thing. The page [Page.Runs] has its bar between them. */
    fun text(sheet: Sheet): List<Sentence> = listOfNotNull(
        // An install goes on without the phone, and only what the page can say of it waits.
        if (sheet.isConnected || sheet.page == Page.NotReached) null else say(R.string.programs_paused, computer.first()),
    ) + when (val page = sheet.page) {
        is Page.SwitchedOff -> listOf(switchOn()) + page.progress?.let {
            listOf(under(sheet.kind, sheet.program), bar(it, sheet.kind, sheet.program), say(R.string.programs_goes_on))
        }.orEmpty()
        Page.Looking -> listOf(say(R.string.programs_asking, computer.inside()))
        Page.NotReached -> listOf(say(R.string.programs_away, computer.first()))
        is Page.Asks -> asks(page, sheet.kind, sheet.program)
        Page.Asked -> listOf(say(R.string.pairing_waiting, computer.inside()))
        is Page.Runs -> listOf(bar(page.bar, sheet.kind, sheet.program), say(R.string.programs_goes_on))
        Page.Ready -> listOfNotNull(ready(sheet.program))
        is Page.Failed -> listOfNotNull(failed(page.why, sheet.program))
        is Page.Refused -> listOfNotNull(refused(page.refusal, sheet.program))
        Page.NotSent -> listOf(say(R.string.programs_not_sent, computer.inside()))
        Page.NotConfirmed -> listOf(say(R.string.programs_not_confirmed, computer.first()))
        is Page.NoInstall -> listOf(noInstall(page.noInstall, sheet.program))
    }

    private fun asks(page: Page.Asks, kind: InstallKind, program: Program): List<Sentence> {
        if (kind is InstallKind.SetUp) {
            val adds = page.size?.let { say(R.string.programs_set_up_adds_size, bare(program), sized(it)) } ?: say(R.string.programs_set_up_adds, bare(program))
            return listOf(found(program, kind), adds)
        }
        val download = page.size?.let { say(R.string.programs_download_size, computer.first(), sized(it)) }
            ?: say(R.string.programs_download, computer.first())
        return when (kind) {
            is InstallKind.Beside -> listOf(broken(kind.broken, program), download, say(R.string.programs_yours_stays))
            is InstallKind.BesideOpenCode1 -> listOf(say(R.string.programs_opencode_1, computer.first()), download, say(R.string.programs_opencode_1_stays))
            InstallKind.Install, is InstallKind.SetUp -> listOf(isntThere(program), download)
        }
    }

    private fun isntThere(program: Program): Sentence = when (program) {
        Program.ClaudeCode -> say(R.string.programs_claude, computer.inside())
        Program.Antigravity -> say(R.string.programs_google, computer.inside())
        Program.OpenCode -> say(R.string.programs_opencode, computer.inside())
        Program.Pi, is Program.Other -> say(R.string.programs_isnt_on, first(program), computer.inside())
    }

    /** "Anthropic’s terms apply.", at the end of [Page.Asks]. The words of [terms] in it are the link. Null when nobody has named any. */
    fun termsApply(program: Program): Sentence? = terms(program)?.let { say(R.string.programs_terms_apply, Filling.Words(it)) }

    fun terms(program: Program): Sentence? = when (program) {
        Program.ClaudeCode -> say(R.string.programs_terms_anthropic)
        Program.Antigravity -> say(R.string.programs_terms_google)
        Program.OpenCode, Program.Pi, is Program.Other -> null
    }

    private fun ready(program: Program): Sentence? = when (program) {
        Program.ClaudeCode -> say(R.string.programs_ready_claude)
        Program.Antigravity -> say(R.string.programs_ready_google)
        Program.OpenCode -> say(R.string.programs_ready_opencode)
        Program.Pi, is Program.Other -> null
    }

    private fun bar(bar: Bar, kind: InstallKind, program: Program): Sentence = when (bar) {
        Bar.Starting -> say(R.string.programs_starting)
        is Bar.Loading -> loaded(bar)
        Bar.Checking ->
            if (kind is InstallKind.SetUp) say(R.string.programs_setting_up_almost, inside(program)) else say(R.string.folders_checking)
    }

    private fun loaded(bar: Bar.Loading): Sentence = bar.total?.let { loaded(bar.received, it) } ?: size(bar.received)

    /** Why an install has failed. Null when nobody knows more than that it has. */
    private fun failed(why: FailedWhy, program: Program): Sentence? = when (why) {
        FailedWhy.Download -> say(R.string.programs_no_download, computer.first())
        is FailedWhy.Connection -> say(when (why.downloadConnection) {
            DownloadConnection.ProxyUnreachable -> R.string.programs_proxy_unreachable
            DownloadConnection.ProxyRefused -> R.string.programs_proxy_refused
            DownloadConnection.ProxyWantsSignIn -> R.string.programs_proxy_wants_sign_in
            DownloadConnection.TlsUntrusted -> R.string.programs_tls_untrusted
            DownloadConnection.TlsExpired -> R.string.programs_tls_expired
            DownloadConnection.TlsWrongHost -> R.string.programs_tls_wrong_host
        }, computer.inside())
        FailedWhy.TookTooLong -> say(R.string.programs_took_too_long, first(program), computer.inside())
        FailedWhy.WrongFile -> say(R.string.programs_wrong_file, computer.inside())
        FailedWhy.DiskFull -> say(R.string.programs_disk_full, computer.inside())
        FailedWhy.UnsafePath -> say(R.string.programs_unsafe, inside(program), computer.inside())
        FailedWhy.Internal -> say(R.string.programs_internal, computer.inside())
        FailedWhy.Other, is FailedWhy.Message -> null
    }

    private fun refused(why: Refusal, program: Program): Sentence? = when (why) {
        Refusal.NoList -> say(R.string.programs_list_missing, computer.first())
        Refusal.NotListed -> say(R.string.programs_no_version, computer.first(), inside(program))
        Refusal.Busy -> say(R.string.programs_busy, first(program), computer.inside())
        Refusal.AlreadyAsking -> say(R.string.programs_already_asking, computer.first())
        Refusal.TooManyQuestions -> say(R.string.programs_too_many_questions, computer.inside())
        Refusal.NobodyAnswered -> say(R.string.programs_nobody_answered, computer.inside())
        is Refusal.Message -> null
        Refusal.UpdateRequired -> say(R.string.programs_too_old, computer.inside())
        Refusal.UnsupportedPlatform -> say(R.string.programs_no_platform, bare(program))
        is Refusal.NamedInSettings -> say(R.string.programs_named, bare(program), computer.inside())
        Refusal.UnsafePath -> say(R.string.programs_unsafe, inside(program), computer.inside())
        Refusal.ListDamaged, Refusal.StateDamaged -> say(R.string.programs_damaged, computer.inside())
        Refusal.NotManaged -> say(R.string.programs_not_managed, inside(program))
        Refusal.NotInstalled -> say(R.string.programs_none_there, computer.first(), bare(program))
        Refusal.NotVerified -> say(R.string.programs_not_verified)
        // The first is a mistake of ours, and the person can't do anything about it.
        Refusal.Invalid, Refusal.Other -> say(R.string.programs_refused, computer.first(), inside(program))
    }

    /** The computer's own words below [text]. */
    fun reason(sheet: Sheet): Line? = when (val page = sheet.page) {
        is Page.Asks -> (sheet.kind as? InstallKind.Beside)?.broken?.reason.own()
        is Page.Failed -> page.reason.own()
        is Page.Refused -> (page.refusal as? Refusal.NamedInSettings)?.reason.own()
        is Page.NoInstall -> reason(page.noInstall)
        Page.Looking, Page.NotReached, Page.Asked, is Page.Runs, is Page.SwitchedOff, Page.Ready, Page.NotSent, Page.NotConfirmed -> null
    }

    private fun TheirWords?.own(): Line? = own(this?.text)

    fun button(button: Button): Sentence = when (button) {
        Button.NotNow -> say(R.string.not_now)
        Button.Install -> say(R.string.programs_install_now)
        Button.SetUp -> say(R.string.programs_set_up_now)
        Button.TryAgain -> say(R.string.try_again)
        Button.Close -> say(R.string.programs_close)
        Button.Done -> say(R.string.done)
    }
}
