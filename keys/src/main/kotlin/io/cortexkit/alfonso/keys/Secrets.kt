package io.cortexkit.alfonso.keys

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.features.OnSecrets
import io.cortexkit.alfonso.bridge.features.SecretsPage
import io.cortexkit.alfonso.bridge.secrets.Card
import io.cortexkit.alfonso.bridge.secrets.CardKey
import io.cortexkit.alfonso.bridge.secrets.Delete
import io.cortexkit.alfonso.bridge.secrets.EditPage
import io.cortexkit.alfonso.bridge.secrets.Elsewhere
import io.cortexkit.alfonso.bridge.secrets.Ended
import io.cortexkit.alfonso.bridge.secrets.Holder
import io.cortexkit.alfonso.bridge.secrets.HowFar
import io.cortexkit.alfonso.bridge.secrets.KeepOffer
import io.cortexkit.alfonso.bridge.secrets.Kept
import io.cortexkit.alfonso.bridge.secrets.OnOther
import io.cortexkit.alfonso.bridge.secrets.Page
import io.cortexkit.alfonso.bridge.secrets.ReportedBy
import io.cortexkit.alfonso.bridge.secrets.ReportedRow
import io.cortexkit.alfonso.bridge.secrets.Row
import io.cortexkit.alfonso.bridge.secrets.RowState
import io.cortexkit.alfonso.bridge.secrets.Sheet
import io.cortexkit.alfonso.bridge.secrets.Shown
import io.cortexkit.alfonso.bridge.secrets.SshKey
import io.cortexkit.alfonso.bridge.secrets.Used
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Badge
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.InLine
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.NoScreenshots
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.PageStack
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.Sheet as ReadSheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SmallButton
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.TwoButtonsInCard
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.below
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.plus
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.say as sayShared
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SecretWords

@Composable
internal fun secretWords(page: SecretsPage?): SecretWords {
    val computers = page?.computers
    val fonsos = page?.fonsos
    return remember(computers, fonsos) { SecretWords({ key -> computers?.find { it.first == key }?.second }, { id -> fonsos?.find { it.id == id }?.name }) }
}

/**
 * What the Fonsos may use without ever seeing it: keys, logins and passwords for `sudo`, each with who may use it. The page on which one of
 * them is changed lies over the list.
 *
 * @param page null while the core has said nothing.
 * @param means how Android checks the person on this phone.
 */
@Composable
fun SecretsScreen(page: SecretsPage?, means: Means?, does: (OnSecrets) -> Unit, goes: (ToKeys) -> Unit) {
    val open = (page?.sheet as? Sheet.Edit)?.editPage
    // A closed page still slides away, and then the core has nothing of it any more.
    val last = remember { arrayOfNulls<EditPage>(1) }
    if (open != null) last[0] = open
    val places = remember(open?.seen?.sheet) { listOfNotNull(LIST, open?.seen?.sheet?.number) }
    PageStack(places, { "secrets $it" }, { open?.let { does(OnSecrets.Dismiss(it.seen.sheet)) } }) { place ->
        val edit = last[0]?.takeIf { it.seen.sheet.number == place }
        if (place == LIST) SecretsList(page, means, does, goes)
        else if (edit != null) KeyEditScreen(edit, open?.seen?.sheet?.number == place, secretWords(page), does)
    }
}

/** The place of the list below the page of a key. No page has this number. */
private const val LIST = -1L

@Composable
private fun SecretsList(page: SecretsPage?, means: Means?, does: (OnSecrets) -> Unit, goes: (ToKeys) -> Unit) {
    // Not only with the form: whoever gets a picture of this page knows where the keys go and what they're called.
    NoScreenshots()
    val list = page?.list
    val shown = list?.list
    val words = secretWords(page)
    var report by remember { mutableStateOf<Pair<String, String>?>(null) }
    val cards = remember(shown) { shown?.let(::cardsOf).orEmpty() }
    // Nobody gives a key to the invented computer of the demo.
    val add = if (list?.canAdd == true && WaysOut.areOpen) ({ does(OnSecrets.Add) }) else null
    val pull = list?.let { Pull(say(R.string.quotas_refresh), it.isReading && it.list != null) { does(OnSecrets.Read) } }
    Page(
        say(R.string.sign_ins_title), { goes(ToKeys.Back) }, say(R.string.page_back),
        actions = add?.let { { RoundButton(Sign.Plus, say(R.string.secret_add), it) } }, pull = pull,
    ) {
        item("lists") {
            Column {
                TwoLists(isSecrets = true, goes)
                // Below the field for the search there's room already.
                if (shown?.isEmpty != false) Spacer(Modifier.height(8.dp))
            }
        }
        if (page == null || list == null) return@Page
        // As long as there's nothing to look through, the field would only stand in the way of why.
        if (shown?.isEmpty == false) item("search") { SearchField(say(R.string.secrets_search), page.search, { does(OnSecrets.Search(it)) }) }
        ended(list, words, does)
        above(list, words, page.vaultHolds.isNotEmpty())
        if (shown == null) {
            vaultHolds(page.vaultHolds, goes) { does(OnSecrets.RetryVault(it)) }
            return@Page
        }
        for (card in cards.filter { !it.isElsewhere }) secret(card, page, list, words, does, goes)
        val elsewhere = cards.filter { it.isElsewhere }
        if (elsewhere.isNotEmpty()) section(say(R.string.secret_only_elsewhere))
        for (card in elsewhere) secret(card, page, list, words, does, goes)
        if (shown.programsElsewhere.isNotEmpty()) {
            section(say(R.string.secret_on_others))
            rowsCard(shown.programsElsewhere, { "reported ${it.computer.id} ${it.name}" }) { one ->
                Column {
                    Row(own(one.name), say(words.reportedOn(one.computer)), Start.ASign(Sign.Key), End.Arrow, { report = one.computer.id to one.name })
                    one.delete?.let { key ->
                        Column(Modifier.padding(horizontal = 16.dp, vertical = 5.dp)) {
                            SmallButton(say(R.string.secret_delete_elsewhere), { does(OnSecrets.DeleteElsewhere(key)) }, Press.Yes, ButtonLook.DangerPlain, Sign.Bin)
                        }
                    }
                }
            }
        }
        for (by in shown.reported) reported(by, page, list, words, does)
        if (shown.shownGrantsIncomplete) {
            val kept = list.kept as? Kept.At
            // A shared list's introduction doesn't name its vault. Without reported rows, name it here instead.
            if (shown.reported.isEmpty() && kept?.everywhere == true) section(say(words.name(kept.computer)))
            note(say(words.revokesUnknown()))
        }
        words.unreadable(shown)?.let { note(say(it)) }
        words.empty(list, shown, page.search)?.let { item("empty") { Empty(say(it), if (page.search.isBlank()) Sign.Key else Sign.Search) } }
        vaultHolds(page.vaultHolds, goes) { does(OnSecrets.RetryVault(it)) }
    }
    page?.sheet?.let { SecretSheet(it, page, means, does) }
    val selectedReport = shown?.programsElsewhere?.firstOrNull { (it.computer.id to it.name) == report }
    androidx.compose.runtime.LaunchedEffect(selectedReport) { if (selectedReport == null) report = null }
    if (page?.sheet == null) selectedReport?.let { one ->
        ReadSheet({ report = null }, own(one.name), closeAtStart = true) {
            Card {
                Paragraph(say(words.reportedOn(one.computer)), Letters.Second)
                for (target in one.targets) words.program(target)?.let { Paragraph(say(it)) }
            }
        }
    }
}

/** What has become of something that the person has done, until they have put it away. */
private fun PageScope.ended(list: Page, words: SecretWords, does: (OnSecrets) -> Unit) {
    for (said in list.said) item("said ${said.id}") {
        val done = Action.Button(say(R.string.done)) { does(OnSecrets.PutAway(said.id)) }
        // This sentence doesn't name the key, so the name stands above it.
        if (said.what is Ended.LeftUnclear) RowsCard { ActionRow(own(said.name), done, say(words.said(said))) }
        else RowsCard { ActionRow(say(words.said(said)), done) }
    }
}

/** The same sealed bytes once more, or everything from the beginning. */
@Composable
internal fun AgainOrOver(again: () -> Unit, over: () -> Unit) =
    TwoButtonsInCard({ Button44(say(R.string.try_again), again, look = ButtonLook.Dark) }, { Button44(say(R.string.secret_start_over), over) })

/** What secrets are, where they are kept, and what isn't known or can't be done. */
private fun PageScope.above(list: Page, words: SecretWords, hasVaultHolds: Boolean) {
    val kept = say(words.kept(list))
    val asking = words.asking(list)?.let(::say)
    val silent = words.silent(list)?.let(::say)
    when (val where = list.kept) {
        is Kept.At -> {
            note(kept)
            asking?.let(::note)
            silent?.let(::note)
        }
        is Kept.NoAgreement -> item("kept") {
            Wash(kept) {
                for (line in where.list) Paragraph(say(words.says(line)), tone = Tone.Ink)
                asking?.let { Paragraph(it) }
            }
        }
        Kept.NotFound -> item("kept") { if (list.asking.isEmpty()) Empty(kept, Sign.Key, silent) else Waiting(kept, asking) }
        Kept.Nowhere -> if (!hasVaultHolds) item("kept") { Empty(kept, Sign.Key, silent) }
    }
    words.noChanges(list)?.let { why -> item("no changes") { Wash(null, Sign.Warning) { Paragraph(say(why), tone = Tone.Ink) } } }
    words.list(list)?.let { heading ->
        item("list") {
            val title = say(heading.title)
            when {
                list.list != null -> Wash(title) { heading.text?.let { Paragraph(say(it), tone = Tone.Ink) } }
                list.isReading || list.trouble == null -> Waiting(title)
                else -> Empty(title, Sign.Away)
            }
        }
    }
    words.catchingUp(list)?.let { note(say(it)) }
}

// ---- One secret ----

/**
 * A card, cut into its rows: a secret can have any number of permissions, and only those that are seen are made.
 *
 * @property card which one it is. Null for what has no card in the core.
 * @property isElsewhere only other computers have it, so it stands behind the others and can't be deleted here.
 */
@Immutable
private data class Cut(val name: String, val isElsewhere: Boolean, val pieces: List<Piece>, val card: CardKey? = null, val used: Used? = null)

@Immutable
private sealed interface Piece {
    /** Unique in the card. */
    val key: String

    data class Head(val card: Card) : Piece {
        override val key get() = "head"
    }

    data class OfSsh(val ssh: SshKey) : Piece {
        override val key get() = "head"
    }

    /** @property only the one computer that has it. Null when there are several, each with a heading of its own. */
    data class OfElsewhere(val secret: Elsewhere, val only: OnOther?) : Piece {
        override val key get() = "head"
    }

    /** @property heading the computer on which it and the next ones count stands above it. */
    data class May(val row: Row, val on: OnOther?, val heading: Heading) : Piece {
        override val key get() = "may ${row.key.on} ${row.key.id} ${row.key.digest}"
    }

    /** Nobody may use it, or some permissions can't be shown. */
    data class Rest(val card: Card?, val unreadable: Long, val on: OnOther?, val heading: Heading) : Piece {
        override val key get() = "rest ${on?.computer?.key?.text ?: on.hashCode()}"
    }

    /** Where it's kept, and deleting it. */
    data class Last(val card: Card) : Piece {
        override val key get() = "last"
    }
}

private enum class Heading { None, Computer, OthersAndComputer }

private fun cardsOf(shown: Shown): List<Cut> =
    shown.cards.map { card ->
        val pieces = listOf(Piece.Head(card)) + card.here.map { Piece.May(it, null, Heading.None) } + Piece.Rest(card, card.unreadable, null, Heading.None) +
            groups(card.others, hasHeading = true, isBelowOwn = true) + Piece.Last(card)
        Cut("secret ${card.key.vault.text} ${card.key.name} ${card.key.incarnation}", false, pieces, card.key, card.used)
    } + shown.sshKeys.map { key ->
        Cut("ssh ${key.id}", false, listOf(Piece.OfSsh(key)) + key.rows.map { Piece.May(it, null, Heading.None) } + Piece.Rest(null, key.unreadable, null, Heading.None))
    } + shown.elsewhere.map { secret ->
        val only = secret.others.singleOrNull()
        Cut("elsewhere ${secret.name}", true, listOf(Piece.OfElsewhere(secret, only)) + groups(secret.others, only == null, isBelowOwn = false))
    }

/** The permissions on other computers. The first row of each computer brings its name along. */
private fun groups(others: List<OnOther>, hasHeading: Boolean, isBelowOwn: Boolean): List<Piece> = others.flatMapIndexed { at, on ->
    val heading = if (!hasHeading) Heading.None else if (at == 0 && isBelowOwn) Heading.OthersAndComputer else Heading.Computer
    val rows = on.rows.mapIndexed { place, row -> Piece.May(row, on, if (place == 0) heading else Heading.None) }
    if (on.unreadable > 0 || rows.isEmpty()) rows + Piece.Rest(null, on.unreadable, on, if (rows.isEmpty()) heading else Heading.None) else rows
}

private fun PageScope.secret(cut: Cut, page: SecretsPage, list: Page, words: SecretWords, does: (OnSecrets) -> Unit, goes: (ToKeys) -> Unit) {
    val shown = list.list ?: return
    val pieces = cut.pieces.filter { piece ->
        when (piece) {
            is Piece.Rest -> piece.unreadable > 0 || piece.card?.let(words::nobody) != null || piece.heading != Heading.None
            // Why nothing can be changed is said once, at the top of the page or of the card.
            is Piece.Last -> list.noChanges == null && !piece.card.isSilent
            is Piece.Head, is Piece.OfSsh, is Piece.OfElsewhere, is Piece.May -> true
        }
    }
    rowsCard(pieces, { "${cut.name} ${it.key}" }) { piece ->
        when (piece) {
            is Piece.Head -> Head(piece.card, shown, words)
            is Piece.OfSsh -> Above {
                Named(piece.ssh.id, listOf(say(R.string.secret_kind_ssh)))
                Paragraph(exact(piece.ssh.fingerprint), Letters.Code, Tone.Soft)
            }
            is Piece.OfElsewhere -> Above {
                val only = piece.only
                Named(piece.secret.name, listOfNotNull(only?.let { say(words.only(it)) }))
                if (only != null) words.other(only, list).text?.let { Paragraph(say(it), Letters.Small, Tone.Amber) }
            }
            is Piece.May -> Column {
                Group(piece.on, piece.heading, list, cut.card, words)
                Permission(piece.row, piece.on, page, cut.used, words, does, goes)
            }
            is Piece.Rest -> Column {
                Group(piece.on, piece.heading, list, cut.card, words)
                Above {
                    piece.card?.let(words::nobody)?.let { Paragraph(say(it), Letters.Small) }
                    words.unreadable(piece.unreadable)?.let { Paragraph(say(it), Letters.Small) }
                }
            }
            is Piece.Last -> LastRow(piece.card, shown, page.sheet is Sheet.Delete, words, does)
        }
    }
}

@Composable
private fun Above(content: @Composable () -> Unit) = Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 13.dp), Arrangement.spacedBy(2.dp)) { content() }

@Composable
private fun Named(name: String, badges: List<Words>) = Box(Modifier.semantics(mergeDescendants = true) { heading() }) {
    InLine {
        Paragraph(own(name), Letters.Large)
        for (badge in badges) Badge(badge)
    }
}

@Composable
private fun Head(card: Card, shown: Shown, words: SecretWords) = Above {
    Named(card.key.name, listOfNotNull(say(words.kind(card.kind)), words.onlyOn(card)?.let { say(it) }))
    val used = words.used(card.used)
    used.forEachIndexed { at, line ->
        // The last one of a key says where in a request it goes, and that's no place in the network.
        if (card.used is Used.Key && at == used.lastIndex) Paragraph(say(line)) else Fact(if (card.used is Used.Sudo) Sign.Terminal else Sign.Globe, say(line))
    }
    for (line in card.onTheWay) {
        val words = sayShared(line)
        // It speaks of "the old one". Whoever hears only this line has to know which key that is.
        Box(Modifier.semantics(mergeDescendants = true) { contentDescription = "${card.key.name}, ${text(words)}" }) { Paragraph(words, Letters.Small, Tone.Amber) }
    }
    for (note in words.notes(card, shown)) Paragraph(say(note), Letters.Small, Tone.Amber)
}

/** On which computer the next permissions count. */
@Composable
private fun Group(on: OnOther?, heading: Heading, list: Page, card: CardKey?, words: SecretWords) {
    if (on == null || heading == Heading.None) return
    val other = words.other(on, list, card)
    Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp)) {
        if (heading == Heading.OthersAndComputer) Paragraph(say(R.string.secret_on_others), Letters.Small)
        Box(Modifier.semantics { heading() }) { Paragraph(say(other.title), Letters.Second, Tone.Ink) }
        other.text?.let { Paragraph(say(it), Letters.Small, Tone.Amber) }
    }
}

/** One permission: who has it and for how long, and how it stands. That of a flow ends with the flow's version, so it only leads there. */
@Composable
private fun Permission(row: Row, on: OnOther?, page: SecretsPage, used: Used?, words: SecretWords, does: (OnSecrets) -> Unit, goes: (ToKeys) -> Unit) {
    val holder = row.holder
    val title = say(words.holder(holder))
    val details = timed { now -> words.details(row, now) }
    val program = listOfNotNull((if (row.signIn) words.canSignIn(used) else words.program(row.program))?.let { say(it) }, row.covers?.let { sayShared(it) })
        .reduceOrNull { first, next -> first.below(next) }
    val state = words.state(row, on)
    val note = state?.let { heading -> say(heading.title).let { title -> heading.text?.let { title + say(it) } ?: title } }
    val tone = toneOf(row.state)
    if (holder is Holder.Automation) {
        val start = Start.ASign(Sign.Flow, Tone.Soft, isAsWideAsFace = true)
        val leads = rememberOffers().has(AppPart.Flows, row.key.vault)
        val flow = End.Value(say(R.string.secret_flow))
        val second = listOfNotNull(program, details).reduceOrNull { first, next -> first.below(next) }
        return Row(title, second, start, if (leads) flow + End.Arrow else flow, if (leads) ({ goes(ToKeys.Flow(holder.id)) }) else null, note = note, noteTone = tone)
    }
    val start = startOf(holder, page)
    if (row.canRevoke) {
        val revoke = Action.Button(say(R.string.perm_revoke), look = ButtonLook.DangerPlain) { does(OnSecrets.Revoke(row.key)) }
        ActionRow(title, revoke, program ?: details, start, note = note, noteTone = tone, third = if (program == null) null else details)
    } else Row(title, if (program == null) details else program + (details ?: program), start, note = note, noteTone = tone)
}

/** The face of the Fonso, or a sign for what has none. */
@Composable
private fun startOf(holder: Holder, page: SecretsPage): Start {
    val fonso = when (holder) {
        is Holder.Fonso -> holder.id
        is Holder.Worker -> holder.of
        is Holder.Automation, Holder.Other -> null
    }?.let { id -> page.fonsos.find { it.id == id } }
    if (fonso != null) return Start.AFace(fonso.face.shown())
    val sign = when (holder) {
        is Holder.Automation -> Sign.Flow
        Holder.Other -> Sign.Computer
        is Holder.Fonso, is Holder.Worker -> Sign.Person
    }
    return Start.ASign(sign, Tone.Soft, isAsWideAsFace = true)
}

private fun toneOf(state: RowState) = when (state) {
    RowState.Active -> Tone.Moss
    RowState.Removed -> Tone.Soft
    is RowState.NotRevoked -> Tone.Brick
    RowState.NotYet, RowState.NotConfirmed, RowState.Revoking, RowState.Removing, RowState.RemovalNotConfirmed, RowState.NotKnown, RowState.Other -> Tone.Amber
}

// ---- What another computer says that it allowed ----

/**
 * The section of one computer that reports permissions. It looks like the cards above and offers nothing but "Revoke": the secret is on that
 * computer, and one with the same name on a card is another one.
 */
private fun PageScope.reported(by: ReportedBy, page: SecretsPage, list: Page, words: SecretWords, does: (OnSecrets) -> Unit) {
    section(say(words.reportedBy(by)))
    note(say(words.reportedAbout(by, list)))
    words.notPaired(by)?.let { note(say(it)) }
    for (secret in by.secrets) {
        // The place is a part of the key, because a computer could report the very same permission twice.
        val rows = listOf<IndexedValue<ReportedRow>?>(null) + secret.rows.withIndex()
        rowsCard(rows, { row -> "reported by ${by.computer.member.id} ${secret.name} ${row?.let { "${it.index} ${it.value.key.id} ${it.value.key.digest}" }}" }) { row ->
            if (row == null) Above { Named(secret.name, emptyList()) } else Reported(row.value, secret.name, by, page, words, does)
        }
    }
}

@Composable
private fun Reported(row: ReportedRow, secret: String, by: ReportedBy, page: SecretsPage, words: SecretWords, does: (OnSecrets) -> Unit) {
    val title = say(words.holder(row.holder))
    val details = timed { now -> words.details(row.scope, row.holder, now) }
    val state = words.state(row, by.computer)?.let { say(it) }
    val start = startOf(row.holder, page)
    if (!row.canRevoke) return Row(title, details, start, note = state)
    val revoke = Action.Button(say(R.string.perm_revoke), look = ButtonLook.DangerPlain) { does(OnSecrets.RevokeReported(row.key)) }
    // One Fonso can have several of these, for several secrets. Whoever hears only the button has to know which one it ends.
    ActionRow(title, revoke, details, start, note = state, about = dotted(listOfNotNull(own(secret), title, details)))
}

/**
 * Where the secret is kept, and deleting it. As long as it's on its way to one computer, or is being shared again, what becomes of that stands here
 * instead, and nothing else is offered.
 *
 * @param isAsked a question about deleting lies over the page.
 */
@Composable
private fun LastRow(card: Card, shown: Shown, isAsked: Boolean, words: SecretWords, does: (OnSecrets) -> Unit) {
    val change = card.keeping.change
    if (change != null) {
        val isUnderWay = change.howFar == HowFar.Checking || change.howFar is HowFar.UnderWay
        val said = say(words.change(change, card))
        return if (isUnderWay) Row(said, start = Start.AWheel, tone = Tone.Soft) else Above { Paragraph(said, Letters.Small, if (change.howFar == HowFar.Done) Tone.Soft else Tone.Amber) }
    }
    // The core refuses all others while it asks about one. That takes a moment, and then the sheet lies over them, so they stay as they are.
    val isWaiting = isAsked || shown.cards.any { it.delete == Delete.Checking }
    val later = Press.Not(say(words.notNow(card, shown)))
    Column(Modifier.padding(horizontal = 16.dp, vertical = 5.dp)) {
        if (card.keeping.offers == KeepOffer.ChooseVersionFirst) words.keep(card.keeping.offers)?.let { Paragraph(say(it), Letters.Small, Tone.Amber) }
        InLine {
            card.edit?.let { edit ->
                val press = if (edit.can || isWaiting && edit.why == null) Press.Yes else Press.Not(edit.why?.let { sayShared(it) }, isSaidElsewhere = edit.why in card.onTheWay)
                SmallButton(sayShared(edit.label), { does(OnSecrets.Edit(card.key)) }, press, about = own(card.key.name))
            }
            if (card.delete != Delete.Deleting && card.delete != Delete.NotKnown) Keep(card, if (card.keeping.works == Allowed.Yes || isWaiting) Press.Yes else later, words, does)
            val press = when (card.delete) {
                Delete.Offered -> Press.Yes
                is Delete.NotNow -> if (isWaiting) Press.Yes else later
                Delete.Checking, Delete.Deleting -> Press.UnderWay
                Delete.NotKnown -> null
            }
            if (press == null) Paragraph(say(words.delete(card)), Letters.Small, Tone.Amber)
            else SmallButton(say(words.delete(card)), { does(OnSecrets.Delete(card.key)) }, press, ButtonLook.DangerPlain, Sign.Bin)
        }
    }
}

@Composable
private fun Keep(card: Card, press: Press, words: SecretWords, does: (OnSecrets) -> Unit) {
    val offer = card.keeping.offers
    val what = when (offer) {
        KeepOffer.Nothing, KeepOffer.ChooseVersionFirst -> return
        KeepOffer.Choose -> OnSecrets.Keep(card.key)
        is KeepOffer.KeepOn -> OnSecrets.KeepOn(card.key, offer.at.key)
        KeepOffer.Share -> OnSecrets.Share(card.key)
    }
    SmallButton(say(words.keep(offer) ?: return), { does(what) }, press)
}
