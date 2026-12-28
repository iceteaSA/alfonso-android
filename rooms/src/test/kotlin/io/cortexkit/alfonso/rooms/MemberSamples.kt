package io.cortexkit.alfonso.rooms

import io.cortexkit.alfonso.bridge.BoardTrouble
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.changes.Words
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.MembersComputer
import io.cortexkit.alfonso.bridge.features.MembersPage
import io.cortexkit.alfonso.bridge.members.Act
import io.cortexkit.alfonso.bridge.members.Choice
import io.cortexkit.alfonso.bridge.members.ComputerChoice
import io.cortexkit.alfonso.bridge.members.Draft
import io.cortexkit.alfonso.bridge.members.Inviting
import io.cortexkit.alfonso.bridge.members.Joins
import io.cortexkit.alfonso.bridge.members.Look
import io.cortexkit.alfonso.bridge.members.MemberRow
import io.cortexkit.alfonso.bridge.members.Named
import io.cortexkit.alfonso.bridge.members.NewRoomPage
import io.cortexkit.alfonso.bridge.members.NotMade
import io.cortexkit.alfonso.bridge.members.Note
import io.cortexkit.alfonso.bridge.members.Page
import io.cortexkit.alfonso.bridge.members.RefusedChange
import io.cortexkit.alfonso.bridge.members.Repair
import io.cortexkit.alfonso.bridge.members.RoomPage
import io.cortexkit.alfonso.bridge.members.TitleIs
import io.cortexkit.alfonso.bridge.rooms.RoomKind
import io.cortexkit.alfonso.bridge.rooms.RoomState
import io.cortexkit.alfonso.bridge.rooms.Rsvp

// A room with five members, and the form for a new one. All names are invented.

internal val homePc = ComputerKey("k_home")
private val fonsos = listOf("Ember", "Juniper", "Moss", "Tally", "Wren")

private fun around(its: Page, reach: Reach = Reach.Answering, trouble: BoardTrouble? = null) = MembersPage(
    its, listOf(MembersComputer(studio, studioName, reach), MembersComputer(homePc, ComputerName("home-pc", null), Reach.Answering)),
    fonsos.map { FaceOf(FonsoId(it.lowercase()), Face("${it.lowercase()}.png", null)) }, trouble, refused = null, repairRefused = null,
)

internal fun named(name: String) = Named(FonsoId(name.lowercase()), name)
internal fun member(name: String, isChair: Boolean = false, rsvp: Rsvp = Rsvp.Accepted, remove: Act = Act.Offered) =
    MemberRow("m_$name", FonsoId(name.lowercase()), name, isYou = false, isChair, rsvp, isPresent = true, if (isChair) Act.No else remove)

internal val five = listOf(
    member("Juniper", isChair = true), member("Ember", rsvp = Rsvp.Invited), member("Moss"), member("Tally"),
    MemberRow("m_you", null, "Mila", isYou = true, isChair = false, Rsvp.Accepted, isPresent = true, Act.No),
)

internal fun roomPage(
    look: Look = Look.Nothing, members: List<MemberRow>? = five, inviting: List<Inviting> = emptyList(), refused: List<RefusedChange> = emptyList(), mayInvite: Boolean = true,
    candidates: List<String> = emptyList(), everybodyIsIn: Boolean = false, leave: Act = Act.Offered, end: Act = Act.Offered, note: Note? = null, kind: RoomKind = RoomKind.Channel,
    repair: Repair = Repair(Act.No, isRebuilding = false, null),
) = RoomPage(
    harbour, studio, "Harbour walk", kind, RoomState.Active, look, members, inviting, refused, mayInvite,
    candidates.map { Choice(FonsoId(it.lowercase()), it, isChosen = false) }, everybodyIsIn, leave, end, note, repair,
)

internal fun membersPage(its: RoomPage = roomPage(), reach: Reach = Reach.Answering, trouble: BoardTrouble? = null) = around(Page.Room(its), reach, trouble)

internal fun newRoom(
    title: String? = "Signs for the winter", joins: Joins = Joins.InviteOnly, chosen: List<String> = listOf("Juniper", "Moss"), titleIs: TitleIs? = null,
    fonsos: List<String> = listOf("Juniper", "Moss", "Tally"), knowsNobody: Boolean = false, isCreating: Boolean = false, canCreate: Boolean = true, ended: NotMade? = null,
    computers: List<ComputerChoice> = listOf(ComputerChoice(studio, answers = true, cannot = false), ComputerChoice(homePc, answers = true, cannot = false)), reach: Reach = Reach.Answering,
) = around(
    Page.NewRoom(
        NewRoomPage(
            Draft(title?.let(::Words), joins, chosen.map(::named), studio), titleIs, studio, computers, fonsos.map { Choice(FonsoId(it.lowercase()), it, it in chosen) }, knowsNobody,
            isCreating, canCreate, ended,
        ),
    ),
    reach,
)
