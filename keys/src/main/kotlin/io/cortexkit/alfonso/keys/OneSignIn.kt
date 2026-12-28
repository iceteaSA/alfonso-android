package io.cortexkit.alfonso.keys

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.ComputerName as PairedName
import io.cortexkit.alfonso.bridge.connections.LinkedStatus
import io.cortexkit.alfonso.bridge.features.LinkedServices
import io.cortexkit.alfonso.bridge.features.OnSignIns
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.features.SignInsPage
import io.cortexkit.alfonso.bridge.signins.Access
import io.cortexkit.alfonso.bridge.signins.Action
import io.cortexkit.alfonso.bridge.signins.ChangeKind
import io.cortexkit.alfonso.bridge.signins.ChangeState
import io.cortexkit.alfonso.bridge.signins.Changing
import io.cortexkit.alfonso.bridge.signins.Details
import io.cortexkit.alfonso.bridge.signins.Note
import io.cortexkit.alfonso.bridge.signins.Shows
import io.cortexkit.alfonso.bridge.signins.SignInPage
import io.cortexkit.alfonso.bridge.signins.Standing
import io.cortexkit.alfonso.bridge.signins.What
import io.cortexkit.alfonso.ui.Crown
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Line
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.dotted
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.ConnectionWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed
import io.cortexkit.alfonso.words.computerName

/**
 * One sign-in or key on one computer: what it is, who may use it, and what can be done with it. Everything that is pressed goes with the
 * row that stands here, so nothing is changed that the person hasn't seen.
 */
@Composable
fun SignInScreen(page: SignInsPage?, does: (OnSignIns) -> Unit, goes: (ToKeys) -> Unit) {
    val one = page?.one
    val words = signInWords()
    Page(null, { goes(ToKeys.Back) }, say(R.string.page_back), hasCome = one != null) {
        if (one == null) return@Page
        val details = (one.shows as? Shows.Row)?.details
        if (details == null) {
            unknown(one.notes)
            one.change?.let { item("change") { RowsCard { Row(say(words.change(it, "", one.computer)), start = signOf(it)) } } }
            val shows = words.shows(one)
            if (shows != null) item("gone") { if (one.isReading && one.shows == Shows.NotKnown) Waiting(say(shows)) else Empty(say(shows), Sign.Key) }
            return@Page
        }
        item("head") {
            Crown(
                OnTile.AProvider(details.provider, own(details.name)), own(details.name), timed { now -> words.whose(details, one.computer, now) }, standsOf(details.standing),
                if (details.standing == Standing.Works) say(words.standing(details.standing, details.name)) else null,
            )
        }
        unknown(one.notes)
        words.readOnly(details, one.computer)?.let { note(say(it)) }
        if (details.hasFacts) item("facts") { Facts(one, details, does, goes) }
        words.withdrawn(details)?.let { note(say(it)) }
        change(one, details.name) { it in ABOUT_FACTS }
        (details.what as? What.Copy)?.let { copy -> note(say(words.changesOn(copy.home))) }
        page.linkedServices?.let { services(it, does) }
        if (details.access.isNotEmpty()) {
            section(say(R.string.sign_in_access))
            rowsCard(details.access, { "access ${it.grant}" }) { access ->
                Row(own(access.name), end = End.Arrow, onTap = { goes(ToKeys.Further(SignInsAt.Access(one.place, access.grant))) }, note = access.change?.let { say(words.change(it, details.name, one.computer)) })
            }
        }
        words.unnamed(details)?.let { note(say(it)) }
        words.keptOn(details, one.computer)?.let { note(say(it)) }
        if (details.actions.isNotEmpty()) item("actions") { Actions(one, details, does) }
        change(one, details.name) { it !in ABOUT_FACTS }
    }
}

/** The services that use this sign-in, on any of its computers. As long as they're being read, and when there are none, nothing is said. */
private fun PageScope.services(linked: LinkedServices, does: (OnSignIns) -> Unit) {
    val isIncomplete = linked.status == LinkedStatus.Unavailable
    if (linked.rows.isEmpty() && !isIncomplete) return
    section(say(R.string.sign_in_services))
    rowsCard(linked.rows, { "service ${it.key.computer.text} ${it.key.id}" }) { service ->
        // The computer always stands there, because the same service can be on two of them.
        val where = say(computerName(PairedName(service.computer.name, service.computer.mark)))
        Row(
            own(service.name.text), service.account?.let { dotted(listOf(where, exact(it.text))) } ?: where, end = End.Arrow,
            onTap = { does(OnSignIns.OpenService(service.key, service.seen)) }, note = ConnectionWords.state(service.state, service.computer)?.let { say(it) },
        )
    }
    if (isIncomplete) note(say(R.string.sign_in_services_incomplete))
}

/** The changes of what stands in the upper card. What becomes of one stands below the card that it's about. */
private val ABOUT_FACTS = setOf(ChangeKind.SetPlan, ChangeKind.SetCost, ChangeKind.KeepVersion)

private val Details.hasFacts get() = versions > 0 || standing != Standing.Works || signedInAs != null || plan != null || planOpens || cost != null || what is What.Copy

@Composable
private fun Facts(one: SignInPage, details: Details, does: (OnSignIns) -> Unit, goes: (ToKeys) -> Unit) = RowsCard {
    val words = signInWords()
    val seen = details.seen
    // What can't be opened now is only read, so there's no arrow behind it.
    fun opens(isOffered: Boolean, what: OnSignIns): (() -> Unit)? = if (isOffered && details.canChange) ({ does(what) }) else null
    words.versions(details)?.let {
        val chooses = opens(details.versionsOpen, OnSignIns.OpenVersions(seen))
        Row(say(it), if (chooses == null) null else say(R.string.sign_in_choose_version), end = if (chooses == null) null else End.Arrow, onTap = chooses, tone = Tone.Amber)
    }
    if (details.standing != Standing.Works) {
        Row(say(words.standing(details.standing, details.name)), words.explained(details)?.let { say(it) }, tone = Tone.Amber, note = words.fix(details, one.computer)?.let { say(it) }, noteTone = Tone.Soft)
    }
    words.link(details)?.let { link -> Row(say(link), end = End.Out, onTap = { details.link?.let { goes(ToKeys.Web(it)) } }) }
    (details.what as? What.Copy)?.let { copy ->
        Line(say(R.string.sign_in_kept_on), say(words.keptOn(copy.home)))
        Row(say(words.check(copy.check)))
        words.open(copy.home)?.let { open -> Row(say(open), end = End.Arrow, onTap = { copy.home.place?.let { goes(ToKeys.Further(SignInsAt.One(it))) } }) }
    }
    details.signedInAs?.let { Line(say(R.string.sign_in_as), exact(it)) }
    val plan = details.plan
    if (plan != null || details.planOpens) {
        Line(say(R.string.sign_in_plan), if (plan == null) say(R.string.sign_in_cost_unknown) else say(words.plan(plan)), opens(details.planOpens, OnSignIns.OpenPlans(seen)))
    }
    words.cost(details)?.let { Line(say(R.string.sign_in_cost), say(it), opens(details.costOpens, OnSignIns.OpenCost(seen))) }
}

@Composable
private fun Actions(one: SignInPage, details: Details, does: (OnSignIns) -> Unit) = RowsCard {
    val words = signInWords()
    for (action in details.actions) {
        val press = pressOf(one, details.canChange, action.kind)
        Row(say(words.action(action, details.name, one.computer)), onTap = { does(OnSignIns.Does(details.seen, action)) }, press = press, tone = if (action == Action.Delete) Tone.Brick else Tone.Ink)
    }
}

/** What the page says is under way when somebody taps this. */
private val Action.kind get() = when (this) {
    is Action.ClearCondition -> ChangeKind.ClearCondition
    Action.TurnBackOn -> ChangeKind.TurnBackOn
    Action.SignOut -> ChangeKind.SignOut
    Action.KeepOnlyHere -> ChangeKind.KeepOnlyHere
    Action.ShareAgain -> ChangeKind.ShareAgain
    Action.Delete -> ChangeKind.Delete
    is Action.RemoveAccess -> ChangeKind.RemoveAccess
}

/**
 * Whether something can be changed on this page now, and if not, why.
 *
 * @param kind what this one changes. While another change is under way, it's only pale: a wheel would say that this one is.
 */
@Composable
internal fun pressOf(one: SignInPage, canChange: Boolean, kind: ChangeKind? = null): Press {
    if (canChange) return Press.Yes
    val words = signInWords()
    val change = one.change
    if (change != null && change.isUnderWay) return if (kind == null || kind == change.kind) Press.UnderWay else Press.Not()
    val away = one.notes.firstOrNull { it is Note.Silent || it is Note.CantRead || it is Note.PhoneAccessOff || it is Note.NotOffered }
    val why = away?.let { note -> timed { now -> words.note(note, now).let { Timed(it.title, it.changesAt) } } }
    if (why != null) return Press.Not(why)
    // The list is read anew after each change, and until it's there nobody knows what the row is now.
    return Press.UnderWay
}

private val Changing.isUnderWay get() = state == ChangeState.CheckingPrices || state is ChangeState.UnderWay

/** What becomes of the last change, if it's one of [these]. */
private fun PageScope.change(one: SignInPage, name: String, these: (ChangeKind) -> Boolean) {
    val change = one.change?.takeIf { these(it.kind) } ?: return
    item("change") { Change(change, name, one) }
}

@Composable
private fun Change(change: Changing, name: String, one: SignInPage) {
    val words = say(signInWords().change(change, name, one.computer))
    if (change.isUnderWay) RowsCard { Row(words, start = Start.AWheel) } else Note(words)
}

private fun signOf(change: Changing): Start = when (change.state) {
    ChangeState.CheckingPrices, is ChangeState.UnderWay -> Start.AWheel
    ChangeState.Done, ChangeState.Happened -> Start.ASign(Sign.Good, Tone.Moss)
    ChangeState.NotKnown, ChangeState.DidNotHappen, is ChangeState.NotDone -> Start.ASign(Sign.Warning, Tone.Amber)
}

/** One permission to use a sign-in or key, and the way to end it. */
@Composable
fun AccessScreen(page: SignInsPage?, does: (OnSignIns) -> Unit, goes: (ToKeys) -> Unit) {
    val shown = page?.access
    val one = page?.one
    val access = shown?.access
    val details = (one?.shows as? Shows.Row)?.details
    val words = signInWords()
    Page(access?.let { own(it.name) }, { goes(ToKeys.Back) }, say(R.string.page_back), hasCome = shown != null) {
        if (shown == null) return@Page
        if (one != null) unknown(one.notes)
        if (access != null && one != null && details != null) {
            item("facts") {
                RowsCard {
                    Line(say(R.string.sign_in_label), own(details.name))
                    details.signedInAs?.let { Line(say(R.string.sign_in_as), exact(it)) }
                }
            }
            words.readOnly(details, one.computer)?.let { note(say(it)) }
            item("actions") { Removal(access, one, details, does) }
        } else words.access(shown)?.let { item("gone") { Empty(say(it), Sign.Key) } }
        shown.change?.let { change -> if (one != null) item("change") { Change(change, details?.name.orEmpty(), one) } }
    }
}

@Composable
private fun Removal(access: Access, one: SignInPage, details: Details, does: (OnSignIns) -> Unit) = RowsCard {
    val remove = Action.RemoveAccess(access.grant)
    val change = access.change
    val readOnly = signInWords().readOnly(details, one.computer)
    val press = when {
        change != null && change.isUnderWay -> Press.UnderWay
        // Nothing is under way, so nothing would ever end the wheel.
        readOnly != null -> Press.Not(say(readOnly), isSaidElsewhere = true)
        else -> pressOf(one, access.canRemove)
    }
    Row(say(signInWords().action(remove, details.name, one.computer)), onTap = { does(OnSignIns.Does(details.seen, remove)) }, press = press, tone = Tone.Brick)
}
