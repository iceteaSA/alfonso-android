package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.programs.Bar
import io.cortexkit.alfonso.bridge.programs.Broken
import io.cortexkit.alfonso.bridge.programs.Button
import io.cortexkit.alfonso.bridge.programs.Card
import io.cortexkit.alfonso.bridge.programs.DownloadConnection
import io.cortexkit.alfonso.bridge.programs.ExplanationPlace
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
    fun name(program: Program): Sentence = known(program)?.let { say(R.string.name_alone, it) } ?: say(R.string.programs_other_title)

    /** The name is the same at the start of a sentence and in the middle. */
    private fun called(program: Program): Filling = known(program) ?: calledProgram(null)


    /** In front of a version. The 2 of "OpenCode 2" is a part of it already. */
    private fun beforeVersion(program: Program): Filling = if (program == Program.OpenCode) words(R.string.program_opencode_plain) else called(program)

    private fun known(program: Program): Filling? = HomeWords.knownProgram(program)

    // ---- The card of a message ----

    /** What the card of a message says that couldn't go out because of a program. */
    fun card(card: Card): Heading {
        val line = card.line
        if (card.couldNotBeRead) return Heading(say(R.string.programs_not_read, called(line.program), computer.calledComputer()))
        return when (val says = line.says) {
            is Says.SwitchedOff -> Heading(switchedOff(line.program), switchedOffText(line, says.progress))
            Says.Missing -> Heading(
                say(R.string.programs_not_installed, called(line.program)), say(R.string.programs_chat_needs, called(line.program), computer.calledComputer()),
            )
            is Says.Broken ->
                Heading(say(R.string.programs_broken, called(line.program)), say(R.string.programs_chat_broken, called(line.program), computer.calledComputer()))
            Says.Found -> Heading(found(line.program, line.kind))
            Says.Asked -> Heading(say(R.string.pairing_waiting, computer.calledComputer()))
            is Says.Installing -> Heading(under(line.kind, line.program), bar(says.bar, line.kind, line.program))
            is Says.Failed -> if (says.failedWhy is FailedWhy.Message) Heading(this.line(line))
                else Heading(failed(line.kind, line.program), failed(says.failedWhy, line.program))
            Says.Ready -> Heading(say(R.string.programs_ready, called(line.program)), say(R.string.programs_chat_ready, computer.calledComputer()))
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
        Says.Missing -> known(line.program)?.let { say(R.string.programs_needs, it, computer.calledComputer()) }
            ?: say(R.string.programs_needs_unknown, computer.calledComputer())
        is Says.Broken -> say(R.string.programs_needs_broken, called(line.program), computer.calledComputer())
        // The person's own copy is on the computer, but CortexKit can't use it before it is set up.
        Says.Found -> say(R.string.programs_needs_setup, called(line.program), computer.calledComputer())
        Says.Asked -> say(R.string.pairing_waiting, computer.calledComputer())
        is Says.Installing -> progress(line, says.bar)
        is Says.Failed -> (says.failedWhy as? FailedWhy.Message)?.let { reported(it.theirWords.text) } ?: failed(line.kind, line.program)
        Says.Ready -> say(R.string.programs_ready, called(line.program))
    }

    fun forSavedSignIn(need: ProgramLine): Sentence =
        if (need.says == Says.Missing) say(R.string.programs_saved_sign_in_needs, called(need.program)) else line(need)

    /** Behind "Try again", when what is said of the failure doesn't name the computer. */
    fun retryComputer(): Sentence = computerName(computer)

    private fun progress(line: ProgramLine, bar: Bar): Sentence = when (bar) {
        is Bar.Loading -> say(
            if (line.kind is InstallKind.SetUp) R.string.programs_setting_up_so_far else R.string.programs_installing_so_far,
            called(line.program), Filling.Words(loaded(bar)),
        )
        Bar.Checking -> if (line.kind is InstallKind.SetUp) bar(bar, line.kind, line.program) else under(line.kind, line.program)
        Bar.Starting -> under(line.kind, line.program)
    }

    private fun switchedOff(program: Program): Sentence = say(R.string.programs_switched_off, called(program), computer.calledComputer())
    private fun switchOn(): Sentence = say(R.string.programs_switch_on, computer.calledComputer())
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
        nameOf((kind as? InstallKind.SetUp)?.version)?.let { say(R.string.programs_found_version, beforeVersion(program), it, computer.calledComputer()) }
            ?: say(R.string.programs_found, called(program), computer.calledComputer())

    private fun under(kind: InstallKind, program: Program): Sentence =
        say(if (kind is InstallKind.SetUp) R.string.programs_setting_up else R.string.programs_installing, called(program))

    private fun failed(kind: InstallKind, program: Program): Sentence =
        say(if (kind is InstallKind.SetUp) R.string.programs_not_set_up else R.string.programs_failed, called(program))

    /** "The OpenCode 1.0.4 on studio doesn’t work with CortexKit." */
    private fun broken(broken: Broken, program: Program): Sentence =
        nameOf(broken.version)?.let { say(R.string.programs_version_broken, beforeVersion(program), computer.calledComputer(), it) }
            ?: say(R.string.programs_copy_broken, called(program), computer.calledComputer())

    /** The button of a line or a card. */
    fun open(button: OpenWith): Sentence = when (button) {
        OpenWith.Install -> say(R.string.programs_install)
        OpenWith.SetUp -> say(R.string.programs_set_up)
        OpenWith.TryAgain -> say(R.string.programs_try_again)
    }

    /** Why there's no button. */
    fun noInstall(why: NoInstall, program: Program): Sentence = when (why) {
        NoInstall.There -> say(R.string.programs_there, computer.calledComputer())
        NoInstall.NoList -> say(R.string.programs_no_list, computer.calledComputer())
        NoInstall.NoVersion -> say(R.string.programs_no_version, computer.calledComputer(), called(program))
        is NoInstall.NamedInSettings -> say(R.string.programs_named, called(program), computer.calledComputer())
        NoInstall.NoPi -> say(R.string.programs_none_there, computer.calledComputer(), called(Program.Pi))
        is NoInstall.Broken -> broken(why.broken, program)
        // The computer's own reason stands below it.
        is NoInstall.Unavailable -> say(R.string.programs_refused, computer.calledComputer(), called(program))
    }

    // ---- The sheet ----

    fun title(sheet: Sheet): Sentence = when (val page = sheet.page) {
        is Page.SwitchedOff -> switchedOff(sheet.program)
        is Page.Asks -> when (sheet.kind) {
            InstallKind.Install -> say(R.string.programs_ask_install, called(sheet.program), computer.calledComputer())
            is InstallKind.SetUp -> say(R.string.programs_ask_set_up, called(sheet.program))
            is InstallKind.Beside ->
                if (sheet.program == Program.OpenCode) say(R.string.programs_ask_works_opencode)
                else say(R.string.programs_ask_works, called(sheet.program), computer.calledComputer())
            is InstallKind.BesideOpenCode1 -> say(R.string.programs_ask_opencode)
        }
        is Page.Runs ->
            if (sheet.kind is InstallKind.SetUp) under(sheet.kind, sheet.program)
            else say(R.string.programs_installing_on, called(sheet.program), computer.calledComputer())
        Page.Ready -> say(R.string.programs_ready, called(sheet.program))
        is Page.Failed -> (page.why as? FailedWhy.Message)?.let { reported(it.theirWords.text) } ?: failed(sheet.kind, sheet.program)
        is Page.Refused -> (page.refusal as? Refusal.Message)?.let { reported(it.theirWords.text) } ?: failed(sheet.kind, sheet.program)
        Page.Looking, Page.NotReached, Page.Asked, Page.NotSent, Page.NotConfirmed, is Page.NoInstall ->
            say(R.string.programs_on, called(sheet.program), computer.calledComputer())
    }

    /** What stands below the title, one line for each thing. The page [Page.Runs] has its bar between them. */
    fun text(sheet: Sheet): List<Sentence> = listOfNotNull(
        // An install goes on without the phone, and only what the page can say of it waits.
        if (sheet.isConnected || sheet.page == Page.NotReached) null else say(R.string.programs_paused, computer.calledComputer()),
    ) + when (val page = sheet.page) {
        is Page.SwitchedOff -> listOf(switchOn()) + page.progress?.let {
            listOf(under(sheet.kind, sheet.program), bar(it, sheet.kind, sheet.program), say(R.string.programs_goes_on))
        }.orEmpty()
        Page.Looking -> listOf(say(R.string.programs_asking, computer.calledComputer()))
        Page.NotReached -> listOf(say(R.string.programs_away, computer.calledComputer()))
        is Page.Asks -> asks(page, sheet.kind, sheet.program)
        Page.Asked -> listOf(say(R.string.pairing_waiting, computer.calledComputer()))
        is Page.Runs -> listOf(bar(page.bar, sheet.kind, sheet.program), say(R.string.programs_goes_on))
        Page.Ready -> listOfNotNull(ready(sheet.program))
        is Page.Failed -> listOfNotNull(failed(page.why, sheet.program))
        is Page.Refused -> if (sheet.explanation?.place == ExplanationPlace.Heading) emptyList() else listOfNotNull(refused(page.refusal, sheet.program))
        Page.NotSent -> listOf(say(R.string.programs_not_sent, computer.calledComputer()))
        Page.NotConfirmed -> listOf(say(R.string.programs_not_confirmed, computer.calledComputer()))
        is Page.NoInstall -> listOf(noInstall(page.noInstall, sheet.program))
    }

    private fun asks(page: Page.Asks, kind: InstallKind, program: Program): List<Sentence> {
        if (kind is InstallKind.SetUp) {
            val adds = page.size?.let { say(R.string.programs_set_up_adds_size, called(program), sized(it)) } ?: say(R.string.programs_set_up_adds, called(program))
            return listOf(found(program, kind), adds)
        }
        val download = page.size?.let { say(R.string.programs_download_size, computer.calledComputer(), sized(it)) }
            ?: say(R.string.programs_download, computer.calledComputer())
        return when (kind) {
            is InstallKind.Beside -> listOf(broken(kind.broken, program), download, say(R.string.programs_yours_stays))
            is InstallKind.BesideOpenCode1 -> listOf(say(R.string.programs_opencode_1, computer.calledComputer()), download, say(R.string.programs_opencode_1_stays))
            InstallKind.Install, is InstallKind.SetUp -> listOf(isntThere(program), download)
        }
    }

    private fun isntThere(program: Program): Sentence = when (program) {
        Program.ClaudeCode -> say(R.string.programs_claude, computer.calledComputer())
        Program.Antigravity -> say(R.string.programs_google, computer.calledComputer())
        Program.OpenCode -> say(R.string.programs_opencode, computer.calledComputer())
        Program.Pi, Program.ModelRunner, is Program.Other -> say(R.string.programs_isnt_on, called(program), computer.calledComputer())
    }

    /** "Anthropic’s terms apply.", at the end of [Page.Asks]. The words of [terms] in it are the link. Null when nobody has named any. */
    fun termsApply(program: Program): Sentence? = when (program) {
        Program.ClaudeCode -> say(R.string.programs_terms_apply_anthropic)
        Program.Antigravity -> say(R.string.programs_terms_apply_google)
        Program.OpenCode, Program.Pi, Program.ModelRunner, is Program.Other -> null
    }

    fun terms(program: Program): Sentence? = when (program) {
        Program.ClaudeCode -> say(R.string.programs_terms_anthropic)
        Program.Antigravity -> say(R.string.programs_terms_google)
        Program.OpenCode, Program.Pi, Program.ModelRunner, is Program.Other -> null
    }

    private fun ready(program: Program): Sentence? = when (program) {
        Program.ClaudeCode -> say(R.string.programs_ready_claude)
        Program.Antigravity -> say(R.string.programs_ready_google)
        Program.OpenCode -> say(R.string.programs_ready_opencode)
        Program.Pi, Program.ModelRunner, is Program.Other -> null
    }

    private fun bar(bar: Bar, kind: InstallKind, program: Program): Sentence = when (bar) {
        Bar.Starting -> say(R.string.programs_starting)
        is Bar.Loading -> loaded(bar)
        Bar.Checking ->
            if (kind is InstallKind.SetUp) say(R.string.programs_setting_up_almost, called(program)) else say(R.string.folders_checking)
    }

    private fun loaded(bar: Bar.Loading): Sentence = bar.total?.let { loaded(bar.received, it) } ?: size(bar.received)

    /** Why an install has failed. Null when nobody knows more than that it has. */
    private fun failed(why: FailedWhy, program: Program): Sentence? = when (why) {
        FailedWhy.Download -> say(R.string.programs_no_download, computer.calledComputer())
        is FailedWhy.Connection -> say(when (why.downloadConnection) {
            DownloadConnection.ProxyUnreachable -> R.string.programs_proxy_unreachable
            DownloadConnection.ProxyRefused -> R.string.programs_proxy_refused
            DownloadConnection.ProxyWantsSignIn -> R.string.programs_proxy_wants_sign_in
            DownloadConnection.TlsUntrusted -> R.string.programs_tls_untrusted
            DownloadConnection.TlsExpired -> R.string.programs_tls_expired
            DownloadConnection.TlsWrongHost -> R.string.programs_tls_wrong_host
        }, computer.calledComputer())
        FailedWhy.TookTooLong -> say(R.string.programs_took_too_long, called(program), computer.calledComputer())
        FailedWhy.WrongFile -> say(R.string.programs_wrong_file, computer.calledComputer())
        FailedWhy.DiskFull -> say(R.string.programs_disk_full, computer.calledComputer())
        FailedWhy.UnsafePath -> say(R.string.programs_unsafe, called(program), computer.calledComputer())
        FailedWhy.Internal -> say(R.string.programs_internal, computer.calledComputer())
        FailedWhy.Other, is FailedWhy.Message -> null
    }

    private fun refused(why: Refusal, program: Program): Sentence? = when (why) {
        Refusal.NoList -> say(R.string.programs_list_missing, computer.calledComputer())
        Refusal.NotListed -> say(R.string.programs_no_version, computer.calledComputer(), called(program))
        Refusal.Busy -> say(R.string.programs_busy, called(program), computer.calledComputer())
        Refusal.AlreadyAsking -> say(R.string.programs_already_asking, computer.calledComputer())
        Refusal.TooManyQuestions -> say(R.string.programs_too_many_questions, computer.calledComputer())
        Refusal.NobodyAnswered -> say(R.string.programs_nobody_answered, computer.calledComputer())
        is Refusal.Message -> null
        Refusal.UpdateRequired -> say(R.string.programs_too_old, computer.calledComputer())
        Refusal.UnsupportedPlatform -> say(R.string.programs_no_platform, called(program))
        is Refusal.NamedInSettings -> say(R.string.programs_named, called(program), computer.calledComputer())
        Refusal.UnsafePath -> say(R.string.programs_unsafe, called(program), computer.calledComputer())
        Refusal.ListDamaged, Refusal.StateDamaged -> say(R.string.programs_damaged, computer.calledComputer())
        Refusal.NotManaged -> say(R.string.programs_not_managed, called(program))
        Refusal.NotInstalled -> say(R.string.programs_none_there, computer.calledComputer(), called(program))
        Refusal.NotVerified -> say(R.string.programs_not_verified)
        // The first is a mistake of ours, and the person can't do anything about it.
        Refusal.Invalid, Refusal.Other -> say(R.string.programs_refused, computer.calledComputer(), called(program))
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
