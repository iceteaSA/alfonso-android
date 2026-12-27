package io.cortexkit.alfonso.rooms

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.changes.Words
import io.cortexkit.alfonso.bridge.features.MembersPage
import io.cortexkit.alfonso.bridge.members.Did
import io.cortexkit.alfonso.bridge.members.Joins
import io.cortexkit.alfonso.bridge.members.NewRoomPage
import io.cortexkit.alfonso.bridge.members.NotMade
import io.cortexkit.alfonso.bridge.members.Page
import io.cortexkit.alfonso.bridge.members.Refusal
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.Failure
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.Label
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.SearchField
import io.cortexkit.alfonso.ui.SheetTop
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.MemberWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.computerName

/**
 * The sheet that makes a room. Closing it while the room is on its way loses nothing: the list of the rooms has it.
 *
 * @param page null until the core has opened the form.
 */
@Composable
fun NewRoomSheet(page: MembersPage?, does: (Did) -> Unit, onClose: () -> Unit) {
    val its = (page?.its as? Page.NewRoom)?.newRoomPage
    // The core has each letter, and the field on the screen is never written anew while somebody types.
    var search by rememberSaveable { mutableStateOf("") }
    val first = if (its == null) null else rememberSaveable { its.values() }
    // An answering computer can be selected without a tap. Compare computers only after someone chooses one.
    var beforeComputer by rememberSaveable { mutableStateOf<String?>(null) }
    var sent by rememberSaveable { mutableStateOf<List<String>?>(null) }
    ListSheet(
        onClose, say(R.string.new_room), top = { close -> SheetTop(say(R.string.new_room), end = { RoundButton(Sign.Close, say(R.string.page_close), close) }) },
        foot = if (page == null || its == null) null else ({ Creates(page, its) {
            sent = its.values()
            does(Did.Create)
        } }),
        isUnkept = {
            if (its == null || its.isCreating) false else {
                val values = its.values()
                (its.ended != NotMade.NotKnown || sent != null && values != sent) &&
                    (values != first || beforeComputer?.let { it != its.computer?.text } == true)
            }
        },
    ) {
        if (page == null || its == null) return@ListSheet
        val press = if (its.isCreating) Press.UnderWay else Press.Yes
        item("computer") {
            OnComputer(page, its, press) { choice ->
                if (beforeComputer == null && choice is Did.On && choice.computer != its.computer) beforeComputer = its.computer?.text
                does(choice)
            }
        }
        item("title") {
            Field(
                say(R.string.new_room_title), its.draft.title?.text.orEmpty(), { does(Did.Title(Words(it))) }, wrong = its.titleIs?.let { say(MemberWords.title(it)) },
                hint = say(R.string.new_room_title_hint), press = press, isKept = true,
            )
        }
        item("joins") {
            Column {
                Label(say(R.string.new_room_joins), press)
                Chips(Joins.entries.map { say(MemberWords.joins(it)) }, setOf(its.draft.joins.ordinal), { does(Did.Joins(Joins.entries[it])) }, press = press)
                Note(say(MemberWords.joinsMeans(its.draft.joins)))
            }
        }
        item("search") {
            Column {
                Label(say(MemberWords.invites(its.draft.fonsos.size)), press)
                if (!its.knowsNobody) SearchField(say(R.string.new_room_search), search, {
                    search = it
                    does(Did.Search(Words(it)))
                })
            }
        }
        rowsCard(its.fonsos, { it.fonso.text }) { one ->
            val face = facesOf(page)(one.fonso)
            Row(own(one.name), start = Start.AFace(face), end = End.Tick(one.isChosen), onTap = if (its.isCreating) null else ({ does(Did.Choose(one.fonso)) }))
        }
        if (its.fonsos.isEmpty()) item("nobody") { Note(say(if (its.knowsNobody) R.string.new_room_no_fonsos else R.string.new_room_no_match)) }
    }
}

/** Use Fonso IDs rather than names, which can arrive separately while the form is open. */
private fun NewRoomPage.values() = arrayListOf(draft.title?.text.orEmpty(), draft.joins.name).apply {
    addAll(draft.fonsos.mapNotNull { it.fonso?.text })
}

/** Which computer makes it, when there's a choice, and what speaks against the one that is chosen. */
@Composable
private fun OnComputer(page: MembersPage, its: NewRoomPage, press: Press, does: (Did) -> Unit) = Column {
    val all = its.computers
    val named = page.computers.associateBy { it.key }
    val isChoice = all.size > 1
    if (isChoice) {
        Label(say(R.string.new_room_computer), press)
        Chips(all.map { say(computerName(named[it.key]?.name)) }, all.indices.filter { all[it].key == its.computer }.toSet(), { does(Did.On(all[it].key)) }, press = press)
        Spacer(Modifier.height(10.dp))
    }
    val chosen = all.find { it.key == its.computer } ?: return@Column
    val computer = named[chosen.key]
    if (chosen.cannot) Note(say(MemberWords.cannot(computer?.name)))
    else if (!chosen.answers && computer != null && computer.reach != Reach.Answering) timed { now -> HomeWords.reach(computer.reach, computer.name, now) }?.let { Note(it) }
}

@Composable
private fun Creates(page: MembersPage, its: NewRoomPage, creates: () -> Unit) {
    val computer = page.computers.find { it.key == its.computer }?.name
    val ended = its.ended
    Failure(ended?.let { say(MemberWords.notMade(it, computer)) })
    val notReady = NotMade.Refused(Refusal.NotReady, null)
    // It stands below the computers already.
    val cannot = its.computers.any { it.key == its.computer && it.cannot }
    val why = if (cannot) MemberWords.cannot(computer) else MemberWords.notMade(notReady, computer)
    MainButton(
        say(if (its.isCreating) R.string.room_creating else R.string.new_room_create), creates,
        // The computer has said how long it will refuse new rooms. The core waits for that time and then allows the button again.
        if (its.isCreating) Press.UnderWay else if (its.canCreate) Press.Yes else Press.Not(say(why), isSaidElsewhere = cannot || ended == notReady),
    )
}
