package io.cortexkit.alfonso.settings

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.PendingAddRemoval
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.RemovalOffer
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.computers.EndWord
import io.cortexkit.alfonso.bridge.computers.Page as VersionsPage
import io.cortexkit.alfonso.bridge.features.OnAllComputers
import io.cortexkit.alfonso.bridge.features.OnComputerDevices
import io.cortexkit.alfonso.bridge.features.RestorePage
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.ProofReason
import io.cortexkit.alfonso.bridge.programs.Button
import io.cortexkit.alfonso.bridge.programs.PageId
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.programs.Sheet
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.below
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberOneTap
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.OnEachVisit
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.AppWords
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.JoinWords
import io.cortexkit.alfonso.words.PhoneWords
import io.cortexkit.alfonso.words.ProgramWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.applicationSentence

/** Where the list of the computers leads. */
sealed interface ToComputers {
    data object Back : ToComputers
    data class One(val computer: ComputerKey) : ToComputers
    data class PendingRemoval(val life: Long) : ToComputers

    /** A new one, or one that has removed this phone and has to be paired once more. */
    data object Add : ToComputers

    /** Which updates there are for all of them. */
    data object Updates : ToComputers
}

/**
 * All computers that this phone is paired with.
 *
 * @param computers in the order of pairing. Null while the core has said nothing.
 * @param unfinished those of which nobody knows whether the pairing has worked. Null when there are none.
 * @param pendingRemovals additions being taken back, not paired computers.
 * @param pressContinue those that were added from this phone and wait until somebody presses "Continue" on them. [continueWords] say so.
 * @param versions which updates there are, and what is wrong where. Null, or with nothing in it, as long as no computer has told of itself.
 * @param does what the person does with [versions].
 */
@Composable
fun ComputersScreen(
    computers: List<PairedRow>?, unfinished: (@Composable () -> Unit)? = null, pressContinue: List<ComputerKey> = emptyList(), continueWords: Sentence? = null,
    pendingRemovals: List<PendingAddRemoval> = emptyList(), versions: VersionsPage? = null, does: (OnAllComputers) -> Unit = {}, goes: (ToComputers) -> Unit,
) {
    val state = rememberPage()
    val its = steady(state, versions)
    val updates = its?.updatesRow
    ShowsWhatComesAbove(state, updates != null)
    Page(
        say(R.string.menu_computers), { goes(ToComputers.Back) }, say(R.string.page_back), state = state, hasCome = computers != null, tellsTouch = true,
        pull = pullOf(its?.pulls, versions?.pulls, does),
    ) {
        val all = computers.orEmpty().filterNot { one -> pendingRemovals.any { it.computer == one.key } }
        if (updates != null && all.isNotEmpty()) item("updates") {
            RowsCard { Row(say(updates.title), say(updates.below), Start.ASign(Sign.Again), End.Arrow, { goes(ToComputers.Updates) }) }
        }
        if (all.isNotEmpty()) section(say(R.string.computers_paired), all.size.toLong())
        for (one in all) item("computer ${one.key.text}") {
            InList(one, continueWords.takeIf { one.key in pressContinue }, its?.list?.find { it.computer == one.key }?.end, goes)
        }
        if (unfinished != null) item("unfinished") { unfinished() }
        for (one in pendingRemovals) item("pending removal ${one.life}") {
            RowsCard { Row(own(one.name), say(one.words), end = End.Arrow, onTap = { goes(ToComputers.PendingRemoval(one.life)) }) }
        }
        // Nothing is paired in the demo. Whoever wants that leaves it first.
        if (WaysOut.areOpen) item("add") {
            RowsCard { Row(say(R.string.scan_title), say(R.string.computers_add_text), Start.ASign(Sign.Plus), End.Arrow, { goes(ToComputers.Add) }) }
        }
    }
}

@Composable
private fun InList(computer: PairedRow, waitsFor: Sentence?, end: EndWord?, goes: (ToComputers) -> Unit) = RowsCard {
    val below = PhoneWords.below(computer)
    // Whether it trusts the phone matters while something could be asked of it. Its page says it at any time.
    val doubt = if (below == null) JoinWords.proof(computer.proof, computer.name)?.title else null
    Row(
        say(computer.named().name), timed { now -> PhoneWords.computer(computer, now) }, Start.ADot(computer.reach.stands()),
        end?.let { End.Value(say(it.words), it.tone) + End.Arrow } ?: End.Arrow, { goes(ToComputers.One(computer.key)) }, note = waitsFor?.let { say(it) } ?: (below ?: doubt)?.let { say(it) },
        noteTone = if (below != null && waitsFor == null) Tone.Soft else Tone.Amber,
    )
    if (computer.reach is Reach.Refused) PairAgain { goes(ToComputers.Add) }
}

@Composable
private fun PairAgain(pairs: () -> Unit) = Row(say(R.string.computer_pair_again), start = Start.ASign(Sign.Camera), end = End.Arrow, onTap = pairs)

internal fun Reach.stands() = when (this) {
    Reach.Answering -> Stands.Well
    // It comes back by itself.
    is Reach.Connecting, is Reach.Silent, Reach.Updating -> Stands.Off
    is Reach.TooOld -> Stands.Waits
    is Reach.Refused, is Reach.NotPaired -> Stands.Wrong
}

/**
 * What the page of a computer has to know beside its row.
 *
 * @property fonsos the names of the Fonsos that this phone knows on it. Null for one without a name.
 * @property fingerprint by which the computer finds this phone when it looks at it once more. Null when it isn't known.
 * @property program the sheet about one of its programs, while it's open.
 * @property trouble why the phone has no connection to its account. With some of them it can't get to a computer elsewhere either.
 * @property restore a lost computer that comes back onto this one, and what is left to do after that. Null while the computer has said nothing.
 * @property devices those that are paired with it. Null where nobody has opened them.
 * @property removal it can also be removed from the account. Null when it can't, and then nothing on the page says so.
 * @property isInFront no other page lies over this one.
 * @property versions which version of CortexKit runs there. Null, or with nothing in it, as long as no computer has told of itself.
 */
data class BesideComputer(
    val fonsos: List<String?>, val fingerprint: String?, val program: Sheet?, val trouble: AccountTrouble? = null, val restore: RestorePage? = null,
    val devices: DevicesOnPage? = null, val removal: RemovalOffer? = null, val isInFront: Boolean = false,
    val versions: VersionsPage? = null,
)

/** What the person does with a computer. */
sealed interface OnComputer {
    /** Whether the bell may say it when this computer doesn't answer. */
    data class Alerts(val on: Boolean) : OnComputer

    /** They want to remove it. What would be lost is said before anything happens, on a sheet that lies over every page. */
    data object Remove : OnComputer

    /** The page is in front of them, so somebody could see whether it can be removed from the account. */
    data object SeesRemoval : OnComputer

    /** The same for the account and not only for this phone. @property number that of the offer. */
    data class RemoveFromAccount(val number: Long) : OnComputer

    /** Try reaching this computer now instead of waiting for the next attempt. */
    data object Check : OnComputer

    /** They want to see how a program stands there. That installs nothing. */
    data class Program(val program: io.cortexkit.alfonso.bridge.programs.Program) : OnComputer
    data class Press(val page: PageId, val button: Button) : OnComputer

    /** They have ticked something that was left to do after a restore, or have taken that back. @property run the checklist on which they saw it. */
    data class Tick(val run: String, val id: String, val done: Boolean) : OnComputer

    /** Something in the list of its devices. @property computer whose list they saw. */
    data class Devices(val computer: ComputerKey, val what: OnComputerDevices) : OnComputer

    /** They have pulled the page down. */
    data class Versions(val what: OnAllComputers) : OnComputer
}

/** Where the page of a computer leads. */
sealed interface ToComputer {
    data object Back : ToComputer

    /** The camera at once, because the person has the code in front of them. */
    data object Scan : ToComputer
    data object PairAgain : ToComputer
    data object Folders : ToComputer
    data object Reach : ToComputer

    /** The parts of CortexKit there, each with its version. */
    data object Parts : ToComputer
    data class Copy(val text: String) : ToComputer

    /** The terms of the maker of a program, in the browser. */
    data class Web(val address: String) : ToComputer
}

/**
 * One computer: how it is, what it wants from this phone, and what can be done with it.
 *
 * @param computer null while the core has said nothing.
 */
@Composable
fun ComputerScreen(computer: PairedRow?, beside: BesideComputer, does: (OnComputer) -> Unit, goes: (ToComputer) -> Unit, actions: TroubleActions? = null) {
    val name = computer?.name
    OnEachVisit(beside.isInFront, computer?.key) { does(OnComputer.SeesRemoval) }
    val hasFolders = rememberOffers().has(AppPart.Folders, computer?.key)
    // Another computer's restore never stands here, also not while the pages change.
    val restore = beside.restore?.takeIf { it.computer == computer?.key }
    val devices = beside.devices?.takeIf { it.computer == computer?.key }
    val listed = devices?.page?.takeIf { it.computer == computer?.key }
    val onDevices = { what: OnComputerDevices -> if (devices != null) does(OnComputer.Devices(devices.computer, what)) }
    // The run whose parts are looked at. Another run closes the sheet and doesn't take its place.
    var partsOf by rememberSaveable(computer?.key?.text) { mutableStateOf<String?>(null) }
    val parts = restore?.run?.takeIf { it.hasSheet && it.id == partsOf }
    if (restore != null && parts == null && partsOf != null) LaunchedEffect(restore) { partsOf = null }
    val state = rememberPage(computer?.key?.text)
    val all = steady(state, beside.versions)
    val versions = all?.computers?.of(computer?.key)?.takeIf { it.groups.isNotEmpty() }
    Page(
        computer?.let { say(it.named().name) }, { goes(ToComputer.Back) }, say(R.string.page_back), state = state, hasCome = computer != null, tellsTouch = true,
        pull = pullOf(all?.pulls, beside.versions?.pulls) { does(OnComputer.Versions(it)) },
    ) {
        if (computer == null) return@Page
        item("state") { State(computer, beside, does, goes) }
        if (versions != null) item("versions") { VersionRow(versions) { goes(ToComputer.Parts) } }
        listed?.approvalKey?.let { card ->
            item("approval key") { ComputerApprovalKey(card) { onDevices(OnComputerDevices.AskAgain) } }
        }
        if (computer.reach !is Reach.NotPaired) {
            (computer.proof as? Proof.NotAccepted)?.let { item("proof") { NotConfirmed(it, computer, beside.fingerprint, goes) } }
        }
        restore?.run?.let { run -> item("restore") { RestoreCard(run, computer.key, actions) { partsOf = run.id } } }
        restore?.checklist?.takeIf { it.shown.isNotEmpty() }?.let { checklist ->
            section(say(checklist.heading.applicationSentence()), checklist.shown.count { it.done != true }.toLong())
            item("to do") { RestoreToDo(checklist, computer.key, actions, does) }
        }
        if (restore != null) item("restore says") { RestoreSays(restore.notice) }
        // An invented computer installs nothing, tells nobody when it falls silent, and can't be removed.
        val isDemo = !WaysOut.areOpen
        if (!isDemo) section(say(R.string.computer_programs))
        if (!isDemo) item("programs") {
            RowsCard {
                val words = ProgramWords(name)
                for (program in PROGRAMS) Row(say(words.name(program)), start = Start.ASign(Sign.Terminal), end = End.Arrow, onTap = { does(OnComputer.Program(program)) })
            }
        }
        if (!isDemo) item("alerts") {
            RowsCard {
                ActionRow(
                    say(R.string.computer_alerts), Action.Switch(computer.alerts) { does(OnComputer.Alerts(it)) }, say(PhoneWords.withoutAlerts(name)),
                    Start.ASign(Sign.Bell),
                )
            }
        }
        item("pages") {
            RowsCard {
                if (hasFolders) Row(say(R.string.folders_title), start = Start.ASign(Sign.Folder), end = End.Arrow, onTap = { goes(ToComputer.Folders) })
                Row(say(R.string.reach_title), start = Start.ASign(Sign.Phone), end = End.Arrow, onTap = { goes(ToComputer.Reach) })
            }
        }
        listed?.section?.let { devices(it, devices, listed, onDevices) }
        if (!isDemo) item("remove") {
            RowsCard {
                Row(say(R.string.leave_computer_yes), start = Start.ASign(Sign.Bin, Tone.Brick), onTap = { does(OnComputer.Remove) }, tone = Tone.Brick)
                beside.removal?.let { offer ->
                    val tap = rememberOneTap(offer)
                    Row(
                        say(offer.label), start = Start.ASign(Sign.Bin, Tone.Brick), over = say(offer.text), tone = Tone.Brick,
                        onTap = { tap.takes { does(OnComputer.RemoveFromAccount(offer.open)) } },
                    )
                }
            }
        }
    }
    if (computer != null && parts != null) RestoreParts(parts, computer.key, actions) { partsOf = null }
    if (devices != null) RenameSheet(devices, onDevices)
    listed?.confirmation?.let { UnpairSheet(it, listed, devices.number, onDevices) }
    if (beside.program != null) ProgramSheet(beside.program, ProgramWords(name), { does(OnComputer.Press(beside.program.id, it)) }, { goes(ToComputer.Web(it)) }, actions)
}

@Composable
private fun State(computer: PairedRow, beside: BesideComputer, does: (OnComputer) -> Unit, goes: (ToComputer) -> Unit) = RowsCard {
    val isAnswering = computer.reach == Reach.Answering
    // In the phone's own network a computer answers without the proxy. The other states are what a computer has said, so it was reached.
    val isOutOfReach = computer.reach is Reach.Silent || computer.reach is Reach.Connecting
    val network = if (isOutOfReach) AppWords.proxy(beside.trouble)?.let { say(it) } else null
    // What the other pages still show of it is from before.
    val showsLast = if (isAnswering || computer.fonsos == 0L) null else say(R.string.bell_computer_shows_last)
    val explanation = HomeWords.whySilent(computer.reach, computer.name)?.let { say(it) }
    val note = listOfNotNull(explanation, showsLast, network).reduceOrNull { before, after -> before.below(after) }
    Row(
        timed { now -> HomeWords.reach(computer.reach, computer.name, now) } ?: say(R.string.computers_none_name),
        say(PhoneWords.fonsos(computer, beside.fonsos)), Start.ADot(computer.reach.stands()),
        note = note, noteTone = if (network == null) Tone.Soft else Tone.Amber,
    )
    if (computer.reach is Reach.Refused) PairAgain { goes(ToComputer.PairAgain) }
    val reason = (computer.reach as? Reach.Silent)?.reason
    if (reason != null && reason != SilentReason.NoAnswer) {
        Box(Modifier.padding(horizontal = 16.dp, vertical = 10.dp)) {
            InLine {
                SmallButton(say(R.string.try_again), { does(OnComputer.Check) }, look = ButtonLook.Dark)
                if (reason == SilentReason.MayBeUnpaired) {
                    SmallButton(say(R.string.computer_pair_again), { goes(ToComputer.PairAgain) }, look = ButtonLook.Dark, sign = Sign.Camera)
                }
            }
        }
    }
}

/** The computer doesn't trust that this is the real app on a phone that nobody has tampered with. */
@Composable
private fun NotConfirmed(proof: Proof.NotAccepted, computer: PairedRow, fingerprint: String?, goes: (ToComputer) -> Unit) = Card {
    val heading = JoinWords.proof(proof, computer.name)
    if (!proof.why.canLookAgain) {
        if (heading != null) {
            Paragraph(say(heading.title), Letters.Title)
            heading.text?.let { Box(Modifier.padding(top = 6.dp)) { Paragraph(say(it)) } }
        }
        return@Card
    }
    val again = PhoneWords.confirm(computer.name)
    Paragraph(say(again.title), Letters.Title)
    Column(Modifier.padding(top = 6.dp, bottom = 10.dp)) {
        // The computer has said why, and what it means when it says so again.
        if (proof.why == ProofReason.Invalid) heading?.text?.let { Box(Modifier.padding(bottom = 6.dp)) { Paragraph(say(it)) } }
        again.text?.let { Paragraph(say(it)) }
    }
    val command = listOfNotNull(COMMAND, fingerprint).joinToString(" ")
    // Whole, because the person may type it on the computer.
    CodeBox(command, isWhole = true)
    InLine {
        SmallButton(say(R.string.pair_scan), { goes(ToComputer.Scan) }, look = ButtonLook.Dark, sign = Sign.Camera)
        SmallButton(say(R.string.copy), { goes(ToComputer.Copy(command)) }, sign = Sign.Copy)
    }
}

/** Shows a code with which the computer looks once more at the app of a phone that it knows. */
private const val COMMAND = "ck callosum pair --qr --attest"

/** Another look can change the answer. For the other reasons it would come to the same again, or the computer looks by itself. */
private val ProofReason.canLookAgain get() = when (this) {
    ProofReason.Invalid, ProofReason.Other -> true
    ProofReason.Unlocked, ProofReason.NotHardware, ProofReason.Revoked, ProofReason.RevokedLater, ProofReason.OtherApp, ProofReason.ListTooOld -> false
}

/** Those that can be installed from a phone. */
private val PROGRAMS = listOf(Program.ClaudeCode, Program.OpenCode, Program.Antigravity, Program.Pi)
