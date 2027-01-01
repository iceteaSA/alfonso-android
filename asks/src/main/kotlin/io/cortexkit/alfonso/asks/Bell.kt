package io.cortexkit.alfonso.asks

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.BellFacts
import io.cortexkit.alfonso.bridge.BellOrder
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.CardRow
import io.cortexkit.alfonso.bridge.devices.Check
import io.cortexkit.alfonso.bridge.devices.Deletion
import io.cortexkit.alfonso.bridge.devices.Kind
import io.cortexkit.alfonso.bridge.devices.Section
import io.cortexkit.alfonso.bridge.devices.Who
import io.cortexkit.alfonso.bridge.features.NoticesPage
import io.cortexkit.alfonso.bridge.notices.Does
import io.cortexkit.alfonso.bridge.notices.NoticeKey
import io.cortexkit.alfonso.bridge.notices.Opened
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.ApprovalCard
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.Empty
import io.cortexkit.alfonso.ui.FaceSize
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.Name
import io.cortexkit.alfonso.ui.OtherList
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SectionAction
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Waiting
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.things.DeletionCard
import io.cortexkit.alfonso.ui.things.WaitsCard
import io.cortexkit.alfonso.ui.things.fonso
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.BellTab
import io.cortexkit.alfonso.words.BellWords
import io.cortexkit.alfonso.words.DeviceWords
import io.cortexkit.alfonso.words.NoticeWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Timed
import java.util.UUID
import io.cortexkit.alfonso.bridge.devices.Row as DeviceRow
import io.cortexkit.alfonso.ui.Row as RowPart
import io.cortexkit.alfonso.ui.things.say

/**
 * What the bell shows: the core's page for it, what the account says about new devices, and the notices.
 *
 * @property deletion of the account, which can be stopped here. It's there as long as it waits, and when it was cancelled until the person has gone on.
 * @property notices null while they haven't been read yet.
 */
data class Bell(val rows: List<NeedsRow>, val facts: BellFacts, val account: Section?, val deletion: Deletion? = null, val notices: NoticesPage? = null)

/** What the person does in the bell. */
sealed interface OnBell {
    data class Order(val order: BellOrder) : OnBell

    /** Ask the account again. */
    data object CheckAccount : OnBell

    data class CancelDeletion(val deletion: CardId) : OnBell
    data class Notices(val what: Does) : OnBell
}

/** Where a row of the bell leads. */
sealed interface ToBell {
    data object Close : ToBell
    data class Question(val id: QuestionId) : ToBell
    data class Approval(val key: ApprovalKey) : ToBell

    /** A new device, or one that is being removed. */
    data class Device(val id: CardId) : ToBell

    /** A computer that another device of the account has added. */
    data class Addition(val life: Long) : ToBell

    /** Something that waits at another page of the app, such as a file that isn't saved yet. */
    data class Elsewhere(val waits: WaitsKey) : ToBell

    /** What a notice has brought along. */
    data class Attachment(val attachment: io.cortexkit.alfonso.bridge.notices.Attachment) : ToBell
}

/** Where the person is in the bell. It's kept while a page is open that was opened from it, and the bell is there again as they left it. */
@Stable
class BellPlace internal constructor(
    internal val page: PageState, internal val inside: PageState, internal val tab: MutableState<BellTab>, internal val showsMuted: MutableState<Boolean>,
    private val lastVisit: MutableState<String?>,
) {
    /** A notice that was tapped on the tab "All". The tab changes when it's there, so that the list isn't seen for a moment in between. */
    internal var comes by mutableStateOf<NoticeKey?>(null)

    /** What [inside] was scrolled for. Something else begins at its top. */
    internal var seen: String? = null

    /** An alert has led to the notices. @param visit another number for each alert, so that turning the phone doesn't lead there again. */
    fun leadsToNotices(visit: Int) {
        val its = "$PROCESS $visit"
        if (lastVisit.value == its) return
        lastVisit.value = its
        tab.value = BellTab.Notices
        showsMuted.value = false
    }

    private companion object {
        /** The visits are counted anew after each start, and Android gives back what was kept before it. */
        val PROCESS = UUID.randomUUID().toString()
    }
}

@Composable
fun rememberBellPlace(): BellPlace {
    val page = rememberPage()
    val inside = rememberPage()
    val tab = rememberSaveable { mutableStateOf(BellTab.All) }
    val showsMuted = rememberSaveable { mutableStateOf(false) }
    val visit = rememberSaveable { mutableStateOf<String?>(null) }
    return remember(page, inside, tab, showsMuted, visit) { BellPlace(page, inside, tab, showsMuted, visit) }
}

/**
 * Everything that waits for the person, as a sheet over whatever is open.
 *
 * @param bell null while the core has said nothing yet.
 */
@Composable
fun BellSheet(bell: Bell?, place: BellPlace, does: (OnBell) -> Unit, goes: (ToBell) -> Unit) {
    val tab = place.tab.value
    val open = bell?.notices?.its?.open
    val hasMuted = bell?.notices?.its?.muted?.isNotEmpty()
    val isMuted = tab == BellTab.Notices && place.showsMuted.value && hasMuted == true
    // The last one was taken back, and a mute that comes later must not open this list by itself.
    if (hasMuted == false && place.showsMuted.value) SideEffect { place.showsMuted.value = false }
    // One that is open has a place of its own to scroll, so that the list is where it was on the way back.
    val isInside = tab == BellTab.Notices && (open != null || isMuted)
    val state = if (isInside) place.inside else place.page
    val steady = steadied(bell, state.isTouched)
    val shown = steady.bell
    val last = remember(state) { arrayOfNulls<Bell>(1) }
    if (last[0] !== shown) {
        // The list keeps the row at its upper edge where it is. Whoever is at the beginning wants to see what has come above that row.
        val isAtStart = last[0] != null && Snapshot.withoutReadObservation { state.isAtStart }
        val hasNews = shown?.notices?.its?.told.let { it != null && it != last[0]?.notices?.its?.told }
        last[0] = shown
        if (isAtStart || hasNews && !isInside) SideEffect { state.beginsAnew() }
    }
    if (open != null && place.comes != null) SideEffect {
        place.comes = null
        place.tab.value = BellTab.Notices
    }
    val what = (open as? Opened.Here)?.full?.row?.key?.text ?: isMuted.toString()
    LaunchedEffect(what) {
        if (place.seen != what) place.inside.beginsAnew()
        place.seen = what
    }
    val reading = rememberReading(shown?.notices)
    var mutes by rememberSaveable(what) { mutableStateOf(false) }
    val leaves = {
        if (open != null) does(OnBell.Notices(Does.Back))
        place.showsMuted.value = false
    }
    ListSheet(
        { goes(ToBell.Close) }, say(R.string.bell_title), state = state,
        actions = {
            // The newest notice always comes first.
            if (shown != null && tab != BellTab.Notices) Turns(shown.facts.order, does)
            RoundButton(Sign.Close, say(R.string.page_close), { goes(ToBell.Close) })
        },
        above = {
            if (shown != null) Box {
                SaysWhenDone(reading, Modifier.matchParentSize())
                Chips(
                    BellTab.entries.map { say(BellWords.tab(it, shown.facts, shown.isDeleted)) }, setOf(tab.ordinal),
                    {
                        place.comes = null
                        leaves()
                        place.tab.value = BellTab.entries[it]
                    },
                    isFilter = true, showsChosen = true,
                )
            }
        },
    ) {
        if (shown == null) return@ListSheet item("reading") { Waiting(say(R.string.bell_reading)) }
        val on = shown.notices?.let { page -> OnNotices(page, steady::takesNotice, { does(OnBell.Notices(it)) }, goes, { place.showsMuted.value = it }) { mutes = true } }
        // One notice, or what is muted, is a page of its own.
        if (!isInside) ofTheAccount(shown, does) { at, to -> if (steady.takesTap(at)) goes(to) }
        if (tab == BellTab.Notices) {
            if (shown.facts.offline) computers(shown.facts)
            if (on == null) item("reading") { Waiting(say(R.string.standing_not_read)) } else notices(on, isMuted)
        } else {
            shows(shown, tab, does) { at, to -> if (steady.takesTap(at)) goes(to) }
            if (tab == BellTab.All) unread(shown, on, steady, place, reading)
            nothing(shown, tab)
        }
    }
    BackHandler(isInside, leaves)
    if (mutes && open is Opened.Here && tab == BellTab.Notices) MuteSheet(open.full, { does(OnBell.Notices(it)); mutes = false }) { mutes = false }
}

/** The first unread notices, below everything that waits for an answer. */
private fun PageScope.unread(bell: Bell, on: OnNotices?, steady: Steady, place: BellPlace, reading: Reading) {
    // The card of a computer that doesn't answer has said it already.
    val silent = bell.facts.silent.map { it.name } + bell.facts.unreadable.map { it.name }
    if (!bell.facts.offline) notRead(on?.its?.unreadFrom.orEmpty().filter { it !in silent }.map { say(NoticeWords.unread(it)) })
    val rows = on?.its?.firstUnread.orEmpty()
    if (bell.facts.notices == 0L && rows.isEmpty()) {
        // They were all read, and all of them are still there. Without anything else the page only says that nothing waits.
        if (bell.rows.isNotEmpty() && on?.its?.rows.orEmpty().isNotEmpty()) allNotices(place)
        return
    }
    val seen = on?.its?.readAll.orEmpty()
    val readsAll = if (on == null || rows.isEmpty() || seen.isEmpty()) null else SectionAction(say(R.string.notices_read_all).saidAs(say(R.string.notices_read_all_said))) {
        // A notice that has come only in the last half second wasn't seen yet.
        if (steady.takesUnread(0)) {
            reading.begins(seen)
            on.does(Does.ReadAll(seen))
        }
    }
    section(say(R.string.notices_heading_unread), bell.facts.notices, readsAll)
    if (on != null) for ((at, row) in rows.withIndex()) item("unread ${row.key.text}") {
        ANotice(on, row) {
            if (steady.takesUnread(at)) {
                place.comes = row.key
                on.does(Does.Open(row.key))
            }
        }
    }
    allNotices(place)
}

private fun PageScope.allNotices(place: BellPlace) = item("all notices") { OtherList(say(R.string.notices_all)) { place.tab.value = BellTab.Notices } }

@Composable
private fun Turns(order: BellOrder, does: (OnBell) -> Unit) {
    val other = if (order == BellOrder.OldestFirst) BellOrder.NewestFirst else BellOrder.OldestFirst
    // It's called what a tap does, because the order that there is can be seen.
    RoundButton(Sign.Sort, say(BellWords.order(other)), { does(OnBell.Order(other)) })
}

/** Whether the deletion of the account is one of the account's requests. A deletion that was cancelled still has its card, and isn't one any more. */
private val Bell.isDeleted get() = DeviceRow.Deletion in account?.rows.orEmpty()

/**
 * What is about the account itself: its deletion, and the file for its recovery. It stands on top under every tab, because no tab is named after it.
 *
 * @param goes gets the place of the row in [Bell.rows].
 */
private fun PageScope.ofTheAccount(bell: Bell, does: (OnBell) -> Unit, goes: (Int, ToBell) -> Unit) {
    bell.deletion?.let { deletion ->
        item("deletion") { DeletionCard(deletion, { does(OnBell.CancelDeletion(it)) }, { does(OnBell.CheckAccount) }) }
    }
    for ((at, row) in bell.rows.withIndex()) {
        val waits = (row.key as? NeedsKey.Feature)?.waits ?: continue
        item(row.key.text) { WaitsCard(row) { goes(at, ToBell.Elsewhere(waits)) } }
    }
}

/** @param goes gets the place of the row in [Bell.rows], or -1 for one that stands above them. */
private fun PageScope.shows(bell: Bell, tab: BellTab, does: (OnBell) -> Unit, goes: (Int, ToBell) -> Unit) {
    val isApprovals = tab != BellTab.Asks
    computers(bell.facts)
    val places = bell.rows.withIndex()
    val approvals = places.filter { it.value.key is NeedsKey.Approval }.takeIf { tab != BellTab.Asks }.orEmpty()
    val questions = places.filter { it.value.key is NeedsKey.Question }.takeIf { tab != BellTab.Approvals }.orEmpty()
    val devices = if (isApprovals) bell.account?.rows.orEmpty() - DeviceRow.Deletion else emptyList()
    if (bell.account?.check == Check.Failed && tab != BellTab.Asks) item("account") {
        RowsCard { ActionRow(say(R.string.account_check_failed), Action.Button(say(R.string.try_again)) { does(OnBell.CheckAccount) }, start = Start.ASign(Sign.Devices, Tone.Soft)) }
    }
    if (devices.isNotEmpty() || approvals.isNotEmpty()) {
        section(say(R.string.bell_heading_approvals), BellWords.approvals(bell.facts, bell.isDeleted), tone = Tone.Amber)
        for ((at, row) in devices.withIndex()) item("device ${row.text ?: at}") { DeviceCard(row) { goes(-1, it) } }
        for ((at, row) in approvals) item(row.key.text) { WaitsCard(row) { goes(at, ToBell.Approval((row.key as NeedsKey.Approval).approval)) } }
    }
    if (questions.isNotEmpty()) {
        section(say(R.string.bell_heading_asks), bell.facts.questions)
        var before: IndexedValue<NeedsRow>? = null
        for (one in questions) {
            val (at, row) = one
            val last = before
            if (last == null || last.value.fonso?.fonso != row.fonso?.fonso) {
                val count = questions.asSequence().dropWhile { it !== one }.takeWhile { it.value.fonso?.fonso == row.fonso?.fonso }.count()
                item("above ${row.key.text}") { Group(row, count) }
            }
            item(row.key.text) { WaitsCard(row) { goes(at, ToBell.Question((row.key as NeedsKey.Question).question)) } }
            before = one
        }
    }
}

/** That a tab has nothing on it, and whether that's sure. */
private fun PageScope.nothing(bell: Bell, tab: BellTab) {
    val facts = bell.facts
    val hasRows = when (tab) {
        BellTab.All -> bell.rows.isNotEmpty() || bell.account?.rows?.isNotEmpty() == true || facts.notices > 0 || bell.notices?.its?.firstUnread?.isNotEmpty() == true
        BellTab.Approvals -> bell.rows.any { it.key is NeedsKey.Approval } || bell.account?.rows.orEmpty().any { it != DeviceRow.Deletion }
        BellTab.Asks -> bell.rows.any { it.key is NeedsKey.Question }
        BellTab.Notices -> true
    }
    if (hasRows) return
    item("empty") {
        val words = say(BellWords.empty(tab, facts))
        when {
            facts.nothingWaits -> Empty(words, Sign.Good)
            // It's said above already, and once is enough.
            facts.offline -> Unit
            else -> Empty(words, Sign.Bell)
        }
    }
}

/** What can't be asked just now, above everything else: something may wait there that isn't in the list. */
private fun PageScope.computers(facts: BellFacts) {
    if (facts.offline) return item("offline") { RowsCard { RowPart(say(R.string.home_offline), start = Start.ASign(Sign.Away, Tone.Soft)) } }
    if (facts.silent.isEmpty() && facts.unreadable.isEmpty()) return
    item("computers") {
        RowsCard {
            for (one in facts.silent) {
                // Only the line below it has a time in it.
                val title = BellWords.silent(one, 0).title
                RowPart(say(title), timed { time -> BellWords.silent(one, time).run { text?.let { Timed(it, changesAt) } } }, Start.ASign(Sign.Computer, Tone.Soft))
            }
            for (one in facts.unreadable) RowPart(say(BellWords.unreadable(one)), say(BellWords.unreadableText(one)), Start.ASign(Sign.Computer, Tone.Soft))
        }
    }
}

/** The Fonso whose asks stand below. */
@Composable
private fun Group(row: NeedsRow, count: Int) {
    Row(
        Modifier.padding(start = 18.dp, end = 18.dp, top = 3.dp, bottom = 7.dp).semantics(mergeDescendants = true) { heading() },
        Arrangement.spacedBy(7.dp), Alignment.CenterVertically,
    ) {
        val asker = row.fonso
        if (asker == null) Paragraph(say(BellWords.group(row)), Letters.Title) else Name(fonso(asker.name, asker.face), FaceSize.Small)
        Paragraph(own(count.toString()), Letters.Meta, Tone.Faint)
    }
}

/** A device that wants to join, one that is being removed, or a computer that was added elsewhere. What happens without an answer is the most important thing on it. */
@Composable
private fun DeviceCard(row: DeviceRow, opens: (ToBell) -> Unit) {
    val title = say(DeviceWords.title(row))
    when (row) {
        is DeviceRow.Unreadable -> ApprovalCard(null, title, null, sign = Sign.Devices)
        // It has a card of its own above everything else, see `deletion`.
        DeviceRow.Deletion -> Unit
        is DeviceRow.Addition -> {
            val added = row.additionRow
            ApprovalCard(null, title, { opens(ToBell.Addition(added.life)) }, why = say(added.text), sign = Sign.Laptop, shortWhy = say(added.name))
        }
        is DeviceRow.Card -> {
            val card = row.row
            val clock = clock()
            ApprovalCard(
                DeviceWords.name(card.name)?.let { say(it) }, title, { opens(ToBell.Device(card.id)) }, timed { now -> DeviceWords.silence(card.silence, card.who, now, clock) }, sign = signOf(card),
            )
        }
    }
}

private fun signOf(card: CardRow) = when {
    card.id.kind == Kind.Link -> Sign.Link
    card.who == Who.ThisPhone -> Sign.Phone
    card.who == Who.Computer -> Sign.Laptop
    else -> Sign.Devices
}

private val DeviceRow.text: String? get() = when (this) {
    is DeviceRow.Card -> "${row.id.kind} ${row.id.id}"
    is DeviceRow.Unreadable -> id?.let { "$kind $it" }
    is DeviceRow.Addition -> "addition ${additionRow.life}"
    DeviceRow.Deletion -> "deletion"
}

/** The key of a row as a text, because the list keeps it in the saved state of the app. */
internal val NeedsKey.text: String get() = when (this) {
    is NeedsKey.Approval -> "approval ${approval.computer.text} ${approval.id.text}"
    is NeedsKey.Question -> "ask ${question.text}"
    is NeedsKey.Feature -> "waits ${waits.feature} ${waits.code} ${waits.computer.text}"
}
