package io.cortexkit.alfonso.pairing

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AccountRow
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.join.ConfirmAgain
import io.cortexkit.alfonso.bridge.join.ConfirmEnd
import io.cortexkit.alfonso.bridge.join.ConfirmPhase
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.Unfinished
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.FullPage
import io.cortexkit.alfonso.ui.FullWords
import io.cortexkit.alfonso.ui.KeepsScreenOn
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Mark
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnlyThisWindow
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.digits
import io.cortexkit.alfonso.ui.rememberSettled
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.AppWords
import io.cortexkit.alfonso.words.JoinWords
import io.cortexkit.alfonso.words.R

// Pairing without scanning: another computer that is paired already confirms the new one, and the person compares a code on both screens.

/**
 * What has to happen on the other computer first. That one answers nothing before it's asked there, and from "Continue" on the time runs.
 *
 * @param copies the command, exactly as it stands here.
 * @param removal for somebody who doesn't have this computer any more. Null where nothing can be removed.
 */
@Composable
internal fun ConfirmFirstPage(row: AccountRow, goesOn: () -> Unit, copies: (String) -> Unit, removal: UnpairedRemoval? = null) {
    SeesUnpaired(row.key, removal)
    val line = removal.lineFor(row.key)
    val isAtFoot = isLineAtFoot()
    FullPage(say(R.string.confirm_title), foot = if (line == null || !isAtFoot) null else ({ line() })) {
        ConfirmFirst(row, goesOn, copies)
        if (!isAtFoot) line?.invoke()
    }
}

@Composable
private fun ConfirmFirst(row: AccountRow, goesOn: () -> Unit, copies: (String) -> Unit) = Column {
    FullWords(say(JoinWords.confirmFirst(row)), listOf(Mark(say(R.string.pair_app_computers)), Mark(say(R.string.confirm_add))))
    val command = row.command
    if (command != null) Box(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 16.dp)) { CodeBox(command, isWhole = true) }
    MainButton(say(R.string.network_continue), goesOn)
    if (command != null) MainButton(say(R.string.confirm_copy), { copies(command) }, look = ButtonLook.Plain)
}

@Composable
internal fun ConfirmingPage(page: Page.Confirming, does: (OnJoining) -> Unit) {
    // Here for all steps, so that nothing of it changes in the moment in which the code comes.
    OnlyThisWindow()
    KeepsScreenOn()
    // The page of its end says what stopping means. After "The codes match" the computer may still have added the phone.
    val stops = { does(OnJoining.Stop) }
    BackHandler(onBack = stops)
    val heading = JoinWords.page(page) ?: return
    val note = JoinWords.confirmingNote(page)?.let { say(it) }
    when (val phase = page.phase) {
        is ConfirmPhase.Compare -> {
            // "Cancel" stood where these buttons are, and the code comes by itself.
            val isSettled by rememberSettled(phase.code)
            Seen(phase.code) { seen ->
                val says = { same: Boolean -> if (isSettled) does(OnJoining.Compared(seen(), same)) }
                FullPage(
                    say(heading.title),
                    foot = {
                        MainButton(say(R.string.compare_yes), { says(true) })
                        MainButton(say(R.string.compare_no), { says(false) }, look = ButtonLook.DangerPlain)
                    },
                ) {
                    note?.let { Note(it) }
                    Card { Paragraph(digits(phase.code), Letters.Digits, isCentered = true) }
                    heading.text?.let { FullWords(say(it)) }
                }
            }
        }
        ConfirmPhase.Connecting, ConfirmPhase.GettingReady, is ConfirmPhase.Waiting ->
            FullPage(say(heading.title), foot = { MainButton(say(R.string.cancel), stops, look = ButtonLook.Plain) }) { heading.text?.let { Waiting(say(it), note) } }
    }
}

@Composable
internal fun ConfirmingEndedPage(page: Page.ConfirmingEnded, trouble: AccountTrouble?, does: (OnJoining) -> Unit) {
    Back(does)
    val heading = JoinWords.page(page) ?: return
    FullPage(
        say(heading.title),
        foot = {
            val again = say(JoinWords.again(page.again))
            when (page.again) {
                ConfirmAgain.Back -> MainButton(again, { does(OnJoining.Close) })
                ConfirmAgain.TryAgain -> MainButton(again, { does(OnJoining.Confirm(page.computer)) })
                ConfirmAgain.CheckAgain -> MainButton(again, { does(OnJoining.LookAgain(page.computer)) }, if (page.isChecking) Press.UnderWay else Press.Yes)
            }
            if (page.again != ConfirmAgain.Back) MainButton(say(R.string.not_now), { does(OnJoining.Close) }, look = ButtonLook.Plain)
        },
    ) {
        heading.text?.let { FullWords(say(it)) }
        JoinWords.more(page.why)?.let { FullWords(say(it)) }
        if (page.why == ConfirmEnd.NoConnection) AppWords.proxy(trouble)?.let { FullWords(say(it)) }
    }
}

/**
 * A computer that may have added this phone although its answer never came, with "Check again".
 *
 * @param checks sends [OnJoining.LookAgain]. The core opens a page of its own for what comes of it.
 */
@Composable
internal fun UnfinishedPairing(pairing: Unfinished, checks: (ComputerKey) -> Unit) = RowsCard {
    ActionRow(say(JoinWords.unfinished(pairing)), Action.Button(say(R.string.device_check_again)) { checks(pairing.computer) })
}

/** A card for each computer whose answer never came, one below the other. For every page that lists computers. */
@Composable
fun AllUnfinished(pairings: List<Unfinished>, checks: (ComputerKey) -> Unit) = Column { for (one in pairings) UnfinishedPairing(one, checks) }
