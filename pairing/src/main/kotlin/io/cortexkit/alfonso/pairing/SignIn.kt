package io.cortexkit.alfonso.pairing

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.Reason
import io.cortexkit.alfonso.bridge.SignedOut
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.Stopping
import io.cortexkit.alfonso.bridge.join.Trouble
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Drawing
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.FootLink
import io.cortexkit.alfonso.ui.FullPage
import io.cortexkit.alfonso.ui.FullWords
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Links
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Typed
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.ALL_WAYS
import io.cortexkit.alfonso.ui.things.AddressSheet
import io.cortexkit.alfonso.ui.things.CodeFromMail
import io.cortexkit.alfonso.ui.things.WaysToSignIn
import io.cortexkit.alfonso.ui.things.again
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.AppWords
import io.cortexkit.alfonso.words.JoinWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence

@Composable
internal fun SignInPage(
    page: Page.SignIn, signedOut: SignedOut?, lost: Reason?, isAtAddress: Boolean, setAtAddress: (Boolean) -> Unit,
    does: (OnJoining) -> Unit, goes: (ToJoining) -> Unit, looksAround: (() -> Unit)? = null,
) {
    // Whoever is here for the first time is welcomed. Somebody who was here before has a reason to read, or has typed something already.
    val isNew = signedOut == null && lost == null && page.trouble == null && page.address == null && page.underWay == null
    var hasBegun by rememberSaveable { mutableStateOf(false) }
    // Whoever taps a way to sign in has read the reason, and `goes(ToJoining.HasRead)` has the core forget it. The page then looks like that of
    // somebody new, so it remembers that they aren't.
    LaunchedEffect(isNew) { if (!isNew) hasBegun = true }
    if (isNew && !hasBegun) return WelcomePage(looksAround) { hasBegun = true }

    // The address belongs to an account that was opened in another way. Then only that way is offered, until the person goes back to all of them.
    val hasAccount = page.trouble as? Trouble.AddressHasAccount
    var seesAll by rememberSaveable(hasAccount == null) { mutableStateOf(false) }
    val known = hasAccount?.takeUnless { seesAll }
    // The sheet for the address is still open from before the code. Here it comes only when somebody asks for it once more.
    var asksForAddress by rememberSaveable(hasAccount == null) { mutableStateOf(false) }
    LaunchedEffect(known) { if (known != null && !asksForAddress) setAtAddress(false) }
    val isAddressOpen = isAtAddress && (known == null || asksForAddress)
    var isNaming by rememberSaveable { mutableStateOf(false) }

    // What stands at the top isn't said a second time below the buttons or in the sheet.
    val shared = page.again().let { if (known == null) it else it.copy(trouble = null) }
    val hasRead = { if (signedOut != null || lost != null) goes(ToJoining.HasRead) }
    if (known != null) BackHandler { seesAll = true }
    FullPage(say(R.string.sign_in_title)) {
        lost?.let { Wash(null) { Paragraph(say(AppWords.lost(it)), tone = Tone.Ink) } }
        signedOut?.let { SignedOutCard(AppWords.signedOut(it)) }
        FullWords(if (known != null) say(JoinWords.trouble(known)) else say(R.string.sign_in_text))
        JoinWords.thisPhone(page.phoneName)?.let {
            RowsCard { ActionRow(say(it), Action.Button(say(R.string.sign_in_change)) { isNaming = true }) }
        }
        WaysToSignIn(
            shared, isAddressOpen, { hasRead(); asksForAddress = true; setAtAddress(true) }, { hasRead(); does(OnJoining.SignIn(it)) },
            ALL_WAYS.filter { known == null || known.ways.list.isEmpty() || it in known.ways.list },
        )
        if (known == null) Note(say(R.string.sign_in_new))
        else Box(Modifier.fillMaxWidth().padding(horizontal = 24.dp), Alignment.Center) { TextLink(say(R.string.second_account_anyway), { does(OnJoining.SecondAccount) }) }
        // Before somebody signs in, and not only in the settings that they reach afterwards.
        Links(listOf(say(R.string.legal_privacy) to { goes(ToJoining.Privacy) }, say(R.string.legal_terms) to { goes(ToJoining.Terms) }))
    }
    if (isAddressOpen) AddressSheet(shared, { setAtAddress(false) }, { does(OnJoining.SignIn(it)) })
    // The core may find nothing to read in a name that isn't empty. Then the sheet is there again and says so.
    if (isNaming || page.nameIsEmpty) NameSheet(page, { isNaming = false }, does)
}

/** Why the phone is here again, and what went with it. It stays until the person chooses a way to sign in. */
@Composable
internal fun SignedOutCard(said: List<Sentence>) = Wash(null) { Paragraph(together(said.map { say(it) }), tone = Tone.Ink) }

@Composable
private fun NameSheet(page: Page.SignIn, closes: () -> Unit, does: (OnJoining) -> Unit) {
    val present = rememberSaveable { page.phoneName }
    var typed by rememberSaveable { mutableStateOf(present) }
    val press = if (typed.isBlank()) Press.Not(say(R.string.name_empty)) else Press.Yes
    val saves = {
        if (press == Press.Yes) {
            does(OnJoining.Rename(typed))
            closes()
        }
    }
    Sheet(
        // To the core this means only that the field is closed. A sign-in that is under way goes on.
        { if (page.nameIsEmpty) does(OnJoining.Close); closes() },
        say(R.string.name_title), foot = { MainButton(say(R.string.done), saves, press) }, isUnkept = { typed != present },
    ) {
        Field(
            say(R.string.name_title), typed, { typed = it }, note = say(R.string.name_text), typed = Typed.Name, wrong = if (page.nameIsEmpty) say(R.string.name_empty) else null,
            isKept = true, onDone = saves, showsLabel = false, isFirst = true,
        )
    }
}

/** @param looksAround opens the demo, for somebody who has no computer with CortexKit yet. Null while the core doesn't offer it. */
@Composable
private fun WelcomePage(looksAround: (() -> Unit)?, begins: () -> Unit) = FullPage(
    say(R.string.welcome_title),
    foot = {
        MainButton(say(R.string.welcome_start), begins)
        if (looksAround != null) FootLink(say(R.string.look_around_first), looksAround)
    },
) {
    Drawing(io.cortexkit.alfonso.pairing.R.drawable.pairing_alfonso, HERO)
    FullWords(say(R.string.welcome_text))
}

/** @param begun what stands in the field at first, for a picture of the page. */
@Composable
internal fun EmailCodePage(page: Page.EmailCode, begun: String = "", does: (OnJoining) -> Unit) {
    Back(does)
    val heading = JoinWords.page(page) ?: return
    FullPage(say(heading.title)) {
        heading.text?.let { FullWords(say(it)) }
        CodeFromMail(page.again(), { does(OnJoining.EnterCode(it)) }, { does(OnJoining.SendAgain) }, { does(OnJoining.Close) }, begun)
    }
}

@Composable
internal fun JoiningPage(page: Page.Joining, does: (OnJoining) -> Unit) {
    // Without a connection it goes on by itself for some seconds, so until then there's nothing to press.
    val trouble = page.trouble ?: return FullPage(null) { Waiting(say(R.string.joining_title)) }
    Back(does)
    FullPage(
        say(R.string.joining_title),
        foot = {
            MainButton(say(R.string.try_again), { does(OnJoining.TryAgain) })
            MainButton(say(R.string.cancel), { does(OnJoining.Close) }, look = ButtonLook.Plain)
        },
    ) { FullWords(say(JoinWords.trouble(trouble))) }
}

@Composable
internal fun WaitingPage(page: Page.WaitingForApproval, does: (OnJoining) -> Unit, goes: (ToJoining) -> Unit) {
    val stopping: Sentence? = JoinWords.stopping(page.stopping)
    val compact = page.stopping != Stopping.AlreadyIn && LocalDensity.current.fontScale > 1.3f
    FullPage(
        say(R.string.waiting_title),
        compact = compact,
        foot = {
            // Once somebody has let this phone in, there's no request left to cancel. Signing out takes the phone off the account.
            if (page.stopping == Stopping.AlreadyIn) SignOut(goes)
            else {
                val failure = when {
                    page.accountKeyUnproven -> say(R.string.waiting_key_unproven)
                    page.stopping == Stopping.UnderWay -> null
                    else -> stopping?.let { say(it) }
                }
                Failure(failure)
                Wash(say(R.string.waiting_cancel_warning_title)) {
                    Paragraph(say(R.string.waiting_cancel_warning_text), tone = Tone.Ink)
                }
                val press = if (page.stopping == Stopping.UnderWay) Press.UnderWay else Press.Yes
                MainButton(say(R.string.waiting_cancel), { does(OnJoining.StopWaiting) }, press, ButtonLook.Plain)
            }
        },
    ) {
        if (stopping != null && page.stopping == Stopping.AlreadyIn) Wash(null) { Paragraph(say(stopping), tone = Tone.Ink) }
        if (page.stopping != Stopping.AlreadyIn) {
            FullWords(say(R.string.waiting_text), compact = compact)
            FullWords(say(R.string.waiting_code), compact = compact)
            Card { Paragraph(own(page.code), Letters.Digits, isCentered = true) }
        }
    }
}
