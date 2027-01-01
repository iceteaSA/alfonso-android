package io.cortexkit.alfonso.pairing

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AccountComputers
import io.cortexkit.alfonso.bridge.AccountRow
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.join.Again
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.PairingEnd
import io.cortexkit.alfonso.bridge.join.Phase
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.ProofReason
import io.cortexkit.alfonso.bridge.join.Unfinished
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Drawing
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.FullPage
import io.cortexkit.alfonso.ui.FullWords
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Mark
import io.cortexkit.alfonso.ui.MarkLook
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.NumberedWords
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Section
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.DeletionCard
import io.cortexkit.alfonso.ui.things.named
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.AppWords
import io.cortexkit.alfonso.words.JoinWords
import io.cortexkit.alfonso.words.R

/** How large the drawing on the first page is, and on the page after a pairing. */
internal val HERO = 210.dp
private val CREATURE = 150.dp

/** Shows a code on a computer that has no app with windows. */
private const val COMMAND = "ck callosum pair --qr"

@Composable
internal fun NoComputerPage(
    page: Page.NoComputer, phone: ThisPhone, account: AccountComputers?, unfinished: List<Unfinished>, does: (OnJoining) -> Unit, goes: (ToJoining) -> Unit,
    trouble: AccountTrouble?, actions: NoComputerActions?, removal: UnpairedRemoval?, camera: @Composable (Scanning) -> Unit,
) {
    var isAdding by rememberSaveable { mutableStateOf(false) }
    val adds: () -> Unit = { if (actions?.canAct?.invoke() != false) actions?.adds?.invoke() ?: run { isAdding = true } }
    if (!page.afterAll) return AddComputer(
        phone, account, unfinished, does, goes, { isAdding = false }, isFirst = !isAdding, adds = adds, signsOut = true,
        trouble = trouble, noComputer = actions, removal = removal, camera = camera,
    )
    Back(does)
    LaunchedEffect(actions?.isCovered) { actions?.waits?.invoke(!actions.isCovered) }
    val heading = JoinWords.page(page) ?: return
    FirstComputerPage(
        say(heading.title), actions,
        foot = {
            MainButton(say(R.string.scan_title), {
                // The sheet lies over this page, which stays as long as nothing was added. The pairing by six digits takes its place.
                if (actions?.adds != null) adds()
                else if (actions?.canAct?.invoke() != false) { does(OnJoining.Close); isAdding = true }
            })
            MainButton(say(R.string.leave_phone_yes), { goes(ToJoining.SignOut) }, look = ButtonLook.DangerPlain)
        },
    ) { heading.text?.let { FullWords(say(it)) } }
}

/** Account actions and the setup instructions share the scroll, but the settings button stays above them. */
@Composable
private fun FirstComputerPage(
    title: Words, actions: NoComputerActions?, foot: (@Composable ColumnScope.() -> Unit)?, content: @Composable ColumnScope.() -> Unit,
) {
    val settings = actions?.settings
    val deletion = actions?.deletion
    FullPage(
        title, foot,
        action = if (settings == null) null else ({ RoundButton(Sign.Gear, say(R.string.menu_settings), settings) }),
        beforeTitle = if (actions == null || deletion == null) null else ({
            DeletionCard(deletion, { actions.does(OnAccount.CancelDeletion(it)) }, { actions.does(OnAccount.LookAgain) })
            Spacer(Modifier.height(16.dp))
        }),
        content = content,
    )
}

/** Nobody has a computer in this account yet, as far as the account has said. */
@Composable
private fun InstallPage(
    hasCome: Boolean, unfinished: List<Unfinished>, trouble: AccountTrouble?, does: (OnJoining) -> Unit, goes: (ToJoining) -> Unit, adds: () -> Unit,
    actions: NoComputerActions?,
) {
    FirstComputerPage(say(R.string.no_computer_title), actions, foot = { SignOut(goes) }) {
        AllUnfinished(unfinished) { does(OnJoining.LookAgain(it)) }
        // With one code nobody signs in on the computer: it's added by the code that it shows.
        val before = actions?.before
        FullWords(say(if (before == null) R.string.no_computer_text else R.string.no_computer_text_code), listOf(Mark(own(INSTALL))))
        MainButton(say(R.string.no_computer_share), { goes(ToJoining.ShareLink) })
        MainButton(say(R.string.no_computer_copy), { goes(ToJoining.CopyLink) }, look = ButtonLook.Plain)
        // Also while the list is empty: it can be late, and the computer may show its code already.
        if (before != null) {
            Spacer(Modifier.height(8.dp))
            FullWords(say(before.text), listOf(Mark(say(before.computers)), Mark(say(before.addPhone))))
        }
        MainButton(before?.let { say(it.button) } ?: say(R.string.scan_title), adds, look = ButtonLook.Plain)
        // Before the list has come, nobody knows whether there's a computer.
        if (hasCome) RowsCard { Row(say(R.string.no_computer_waiting), say(R.string.no_computer_moves_on), Start.AWheel) }
        NoWayOut(trouble)
    }
}

/** That the network lets the phone out to nobody. It comes and goes by itself, so it stands at the end of a page, where it moves nothing. */
@Composable
private fun NoWayOut(trouble: AccountTrouble?) = AppWords.proxy(trouble)?.let { Note(say(it)) }

/** Without it, somebody who has signed in with the wrong account could never leave the pages on which the first computer is added. */
@Composable
internal fun SignOut(goes: (ToJoining) -> Unit) = MainButton(say(R.string.sign_out), { goes(ToJoining.SignOut) }, look = ButtonLook.Plain)

/** Where somebody gets CortexKit for their computer, as it stands in the sentence. */
const val INSTALL = "cortexkit.io/install"

/** The steps before the core has something to do. */
private enum class Step { Show, Network, Camera, Confirm }

/** What the person has chosen before the question about the network stood in between. */
private enum class Then { Scan, Paste, Confirm }

/**
 * Adding a computer: how it shows its code, the account's computers that another one can confirm, Android's question about the network, and the
 * camera. The same for the first computer and for every other one. As soon as a code was read or a comparison has begun, the core has a page of its own.
 *
 * @param isAgain a pairing has just come to nothing. The person knows how the computer shows its code, so it begins with the camera.
 * @param isFirst nobody has said yet that there's a computer. As long as the account has none either, it's about installing one, and [adds] says
 *   that there is one.
 * @param signsOut "Sign out" stands at the foot, because there's no other page of the app yet.
 * @param trouble why the phone has no connection to its account. With some of them it can't get to the new computer either.
 * @param removal what the person can do about a computer of the list that they don't have any more. Null where nothing can be removed.
 */
@Composable
fun AddComputer(
    phone: ThisPhone, account: AccountComputers?, unfinished: List<Unfinished>, does: (OnJoining) -> Unit, goes: (ToJoining) -> Unit, onBack: () -> Unit,
    isAgain: Boolean = false, isFirst: Boolean = false, adds: () -> Unit = {}, signsOut: Boolean = false, trouble: AccountTrouble? = null,
    noComputer: NoComputerActions? = null, removal: UnpairedRemoval? = null, camera: @Composable (Scanning) -> Unit,
) {
    var step by rememberSaveable { mutableStateOf(if (!isAgain) Step.Show else if (phone.network == NetworkRight.ToAsk) Step.Network else Step.Camera) }
    val stepsBack = { if (isAgain) onBack() else step = Step.Show }
    var then by rememberSaveable { mutableStateOf(Then.Scan) }
    var chosen by rememberSaveable { mutableStateOf<String?>(null) }

    /** Android's question comes before the computer is called, because the core tries the way through the network at once. */
    fun goesOn(to: Then) {
        if (noComputer?.canAct?.invoke() == false) return
        noComputer?.waits?.invoke(false)
        then = to
        when {
            phone.network == NetworkRight.ToAsk -> step = Step.Network
            to == Then.Scan -> step = Step.Camera
            to == Then.Confirm -> step = Step.Confirm
            else -> {
                stepsBack()
                goes(ToJoining.Paste)
            }
        }
    }
    // It can leave the list while its page is open: it was removed, or paired from elsewhere.
    val row = account?.rows?.find { it.key.text == chosen }
    val shown = if (step == Step.Confirm && row == null) Step.Show else step
    LaunchedEffect(shown, noComputer?.isCovered) { noComputer?.waits?.invoke(shown == Step.Show && !noComputer.isCovered) }
    when (shown) {
        Step.Show -> {
            val rows = account?.rows.orEmpty()
            if (isFirst && rows.isEmpty()) return InstallPage(account != null, unfinished, trouble, does, goes, adds, noComputer)
            // On the very first page there's nothing to go back to, so Android closes the app.
            if (!isFirst) BackHandler(onBack = onBack)
            ShowCodePage(
                account, unfinished, trouble, does, { goesOn(Then.Scan) }, { goesOn(Then.Paste) }, { chosen = it.key.text; goesOn(Then.Confirm) },
                foot = if (signsOut) ({ SignOut(goes) }) else null,
                actions = noComputer, removal = removal,
            )
        }
        Step.Network -> {
            BackHandler(onBack = stepsBack)
            // It's answered, on this page or in Android's question.
            LaunchedEffect(phone.network) { if (phone.network != NetworkRight.ToAsk) goesOn(then) }
            NetworkPage(goes)
        }
        Step.Camera -> {
            BackHandler(onBack = stepsBack)
            camera(Scanning({ does(OnJoining.Scanned(it)) }, { goes(ToJoining.Paste) }, { goes(ToJoining.Settings) }))
        }
        Step.Confirm -> {
            BackHandler(onBack = stepsBack)
            if (row != null) ConfirmFirstPage(row, { step = Step.Show; does(OnJoining.Confirm(row.key)) }, { goes(ToJoining.CopyCommand(it)) }, removal)
        }
    }
}

@Composable
private fun ShowCodePage(
    account: AccountComputers?, unfinished: List<Unfinished>, trouble: AccountTrouble?, does: (OnJoining) -> Unit, scans: () -> Unit, pastes: () -> Unit, confirms: (AccountRow) -> Unit,
    foot: (@Composable ColumnScope.() -> Unit)?, actions: NoComputerActions?, removal: UnpairedRemoval?,
) {
    val rows = account?.rows.orEmpty()
    // With only one, everybody knows which computer it's about.
    val only = rows.singleOrNull()
    val one = only?.let { JoinWords.showCodeOf(it.name) }
    if (only != null) SeesUnpaired(only.key, removal)
    val line = only?.let { removal.lineFor(it.key) }
    val isAtFoot = isLineAtFoot()
    val end: (@Composable ColumnScope.() -> Unit)? = if (line == null || !isAtFoot) foot else ({
        line()
        foot?.invoke(this)
    })
    FirstComputerPage(one?.let { say(it.title) } ?: say(R.string.scan_title), actions, end) {
        AllUnfinished(unfinished) { does(OnJoining.LookAgain(it)) }
        FullWords(say(one?.text ?: JoinWords.showCode()), listOf(Mark(say(R.string.pair_app_computers)), Mark(say(R.string.pair_app_add))))
        Note(say(JoinWords.showCodeWithoutApp(COMMAND)), listOf(Mark(own(COMMAND), MarkLook.Code)))
        MainButton(say(R.string.pair_scan), scans)
        MainButton(say(R.string.pair_paste), pastes, look = ButtonLook.Plain)
        if (account != null && rows.isNotEmpty()) {
            if (account.canConfirm) Section(say(R.string.account_confirm))
            RowsCard { for (row in rows) key(row.key.text) { OfAccount(row, account.canConfirm) { confirms(row) } } }
        }
        NoWayOut(trouble)
        if (!isAtFoot) line?.invoke()
    }
}

/** @param canConfirm another computer could confirm this one. Otherwise there's nothing to tap, and the row only says that it's there. */
@Composable
private fun OfAccount(row: AccountRow, canConfirm: Boolean, onTap: () -> Unit) = Row(
    say(row.name.named().name), say(JoinWords.online(row)), Start.ADot(if (row.isOnline) Stands.Well else Stands.Off),
    if (canConfirm) End.Arrow else End.Value(say(R.string.account_not_paired)), if (canConfirm) onTap else null,
)

@Composable
private fun NetworkPage(goes: (ToJoining) -> Unit) = FullPage(
    say(R.string.network_title),
    foot = {
        MainButton(say(R.string.network_continue), { goes(ToJoining.AskForNetwork) })
        MainButton(say(R.string.not_now), { goes(ToJoining.NoNetwork) }, look = ButtonLook.Plain)
        Note(say(R.string.network_later))
    },
) {
    FullWords(say(R.string.network_text))
    FullWords(say(R.string.network_without))
}

@Composable
internal fun PairingPage(page: Page.Pairing, does: (OnJoining) -> Unit) {
    val heading = JoinWords.page(page) ?: return
    val note = JoinWords.pairingNote(page)?.let { say(it) }
    // After the yes the computer is being saved, and nothing can stop that. The core goes on by itself after some seconds.
    val canStop = page.phase != Phase.ConnectingAgain
    if (canStop) Back(does)
    val cancel = @Composable { if (canStop) MainButton(say(R.string.cancel), { does(OnJoining.Close) }, look = ButtonLook.Plain) }
    when (val phase = page.phase) {
        is Phase.Words -> FullPage(say(heading.title), foot = { cancel() }) {
            heading.text?.let { FullWords(say(it)) }
            NumberedWords(phase.words.map(::own))
            RowsCard { Row(say(JoinWords.waitingFor(page.name)), start = Start.AWheel) }
            note?.let { Note(it) }
        }
        Phase.DidItAccept -> FullPage(
            say(heading.title),
            foot = {
                MainButton(say(R.string.pairing_yes), { does(OnJoining.Accepted(true)) })
                MainButton(say(R.string.pairing_no), { does(OnJoining.Accepted(false)) }, look = ButtonLook.DangerPlain)
            },
        ) { heading.text?.let { FullWords(say(it)) } }
        Phase.LookingAtTheCode, Phase.Connecting, Phase.GettingReady, Phase.ConnectingAgain ->
            FullPage(say(heading.title), foot = { cancel() }) { heading.text?.let { Waiting(say(it), note) } }
    }
}

@Composable
internal fun PairedPage(page: Page.Paired, does: (OnJoining) -> Unit, goes: (ToJoining) -> Unit) {
    Back(does)
    val heading = JoinWords.page(page) ?: return
    val proof = page.proof
    if (proof !is Proof.NotAccepted) {
        return FullPage(say(heading.title), foot = { MainButton(say(R.string.network_continue), { does(OnJoining.Close) }) }) {
            Drawing(io.cortexkit.alfonso.pairing.R.drawable.pairing_creature, CREATURE)
            heading.text?.let { FullWords(say(it)) }
        }
    }
    FullPage(
        say(heading.title),
        foot = {
            MainButton(say(R.string.done), { does(OnJoining.Close) })
            // Here the computer checks again by itself, so nobody has to do anything.
            if (proof.why != ProofReason.ListTooOld) MainButton(say(R.string.sign_out), { goes(ToJoining.SignOut) }, look = ButtonLook.Plain)
        },
    ) {
        heading.text?.let { FullWords(say(it)) }
        RowsCard { Row(say(R.string.proof_why), say(JoinWords.why(proof.why, io.cortexkit.alfonso.bridge.ComputerName(page.name, null)))) }
    }
}

@Composable
internal fun EndedPage(
    page: Page.PairingEnded, phone: ThisPhone, account: AccountComputers?, unfinished: List<Unfinished>, does: (OnJoining) -> Unit, goes: (ToJoining) -> Unit,
    trouble: AccountTrouble?, camera: @Composable (Scanning) -> Unit,
) {
    var isAdding by rememberSaveable(page) { mutableStateOf(false) }
    if (isAdding) return AddComputer(phone, account, unfinished, does, goes, { isAdding = false }, isAgain = true, trouble = trouble, camera = camera)
    Back(does)
    val heading = JoinWords.page(page) ?: return
    FullPage(
        say(heading.title),
        foot = {
            if (page.again == Again.Done) {
                MainButton(say(JoinWords.again(page.again)), { does(OnJoining.Close) })
            } else {
                if (page.why == PairingEnd.LocalNetworkNotAllowed) MainButton(say(R.string.open_settings), { goes(ToJoining.Settings) })
                else MainButton(say(JoinWords.again(page.again)), { if (page.again == Again.PairItToo) does(OnJoining.PairItToo) else isAdding = true })
                MainButton(say(R.string.not_now), { does(OnJoining.Close) }, look = ButtonLook.Plain)
            }
        },
    ) {
        heading.text?.let { FullWords(say(it)) }
        JoinWords.advice(page.why)?.let { FullWords(say(it)) }
        if (page.why == PairingEnd.NoNetworkPath) AppWords.proxy(trouble)?.let { FullWords(say(it)) }
    }
}
