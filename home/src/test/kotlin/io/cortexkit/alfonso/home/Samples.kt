package io.cortexkit.alfonso.home

import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ApprovalKey
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.Badge
import io.cortexkit.alfonso.bridge.Bead
import io.cortexkit.alfonso.bridge.BoardFacts
import io.cortexkit.alfonso.bridge.BoardLane
import io.cortexkit.alfonso.bridge.BoardState
import io.cortexkit.alfonso.bridge.ChainEnd
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.DockFilter
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FilterFacts
import io.cortexkit.alfonso.bridge.FilterRow
import io.cortexkit.alfonso.bridge.FilterValue
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeFacts
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Item
import io.cortexkit.alfonso.bridge.Lane
import io.cortexkit.alfonso.bridge.LaneRow
import io.cortexkit.alfonso.bridge.Lanes
import io.cortexkit.alfonso.bridge.Meta
import io.cortexkit.alfonso.bridge.Mood
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.PauseWords
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.Span
import io.cortexkit.alfonso.bridge.Speech
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.Target
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.bridge.artifacts.About
import io.cortexkit.alfonso.bridge.artifacts.Kind
import io.cortexkit.alfonso.bridge.artifacts.Opens
import io.cortexkit.alfonso.bridge.artifacts.Page as ArtifactsPage
import io.cortexkit.alfonso.bridge.artifacts.Phase
import io.cortexkit.alfonso.bridge.artifacts.Row as Artifact
import io.cortexkit.alfonso.bridge.artifacts.ShortType
import io.cortexkit.alfonso.bridge.artifacts.WithoutNotes
import io.cortexkit.alfonso.bridge.documents.Opening
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.documents.Within
import io.cortexkit.alfonso.bridge.notes.Document
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.words.Style
import io.cortexkit.alfonso.bridge.words.Styled
import io.cortexkit.alfonso.bridge.words.StyledText
import io.cortexkit.alfonso.bridge.words.Target as LinkTarget

// Values that the tests have written down: the invented Fonsos of the approved pictures.

internal const val AT = 1_798_034_760_000L
internal const val MINUTE = 60_000L
internal const val HOUR = 60 * MINUTE
internal val pc = ComputerKey("home-pc")

/** Words without any style. */
internal fun plain(text: String) = StyledText(text, emptyList())

/** Words in which some lead to a place. */
internal fun linked(text: String, vararg links: Pair<String, LinkTarget>) =
    StyledText(text, links.map { (words, target) -> text.indexOf(words).toLong().let { Styled(Span(it, it + words.length), Style.Link(target, false)) } })

internal val everything = Around(Way.entries.toSet())

internal fun fonso(
    name: String?, color: Int = 0x4f9c8a, waiting: Long = 0, stopping: Long = 0, says: Speech = Speech.Words(plain("The map is drawn. I’m checking the walking times now.")),
    standing: Standing = Standing.Working, lanes: Lanes = Lanes.Listed(listOf(), false), id: String = name ?: "somebody", file: String? = "$id.png",
) = HomeRow(
    FonsoId(id), name, null, emptyList(), "harbour", Face(file, Rgb(color)), Mood.Neutral, Badge(waiting, stopping, exact = true), null, standing, says, lanes,
    null, pc, Reach.Answering, emptyList(), null,
)

internal fun step(id: String, text: String, bead: Bead, meta: Meta = Meta.Nothing, chainEnd: ChainEnd? = null, followUp: String? = null) =
    Item(id, plain(text), bead, meta, chainEnd, followUp?.let(::plain))

internal fun lane(id: String, title: String, status: String?, changed: Long?, items: List<Item>, startsOpen: Boolean = false, overdue: Long = 0, later: Long? = null) = LaneRow(
    BoardLane(
        id, OwnWords(title), status?.let(::plain), changed, startsOpen, items.any { it.bead == Bead.WaitsForYou }, overdue, items.count { it.bead == Bead.Done }.toLong(), 0,
        emptyList(), items,
    ),
    later,
)

internal fun yours(question: String, since: Long) = Meta.Waits(Target.YourAnswer(QuestionId(question), null), AT - since)

private val done = listOf(step("1", "Draw the harbour", Bead.Done), step("2", "Mark the upper path", Bead.Done))
internal val handout = lane(
    "handout", "Handout for the harbour walk", "The map is drawn. Now I’m checking the walking times against the tide table.", AT - 4 * MINUTE,
    done + step("3", "Check the walking times against the tide table", Bead.Active) + step("4", "Send the handout to the printer", Bead.Pending),
)
internal val handoutAsks = lane(
    "handout", "Handout for the harbour walk", "The map is drawn.", AT - 4 * MINUTE,
    done + step("3", "Check the walking times against the tide table", Bead.Active) + step("5", "Choose what the first page shows", Bead.WaitsForYou, yours("q1", 12 * MINUTE)) +
        step("4", "Send the handout to the printer", Bead.Pending),
    startsOpen = true,
)
internal val signs = lane(
    "signs", "Signs at the east entrance", "The Arabic line needs a wider sign. I asked the printer for a price.", AT - 2 * HOUR,
    listOf(step("1", "Measure the entrance", Bead.Done), step("2", "Ask the printer for a price", Bead.Active)),
)
internal val counted = Lanes.Listed(
    listOf(Lane("handout", "Handout for the harbour walk", 2, 1, 0, 0, 1), Lane("signs", "Signs at the east entrance", 1, 1, 0, 0, 0)), false,
)

internal val juniper = fonso("Juniper", lanes = counted)
internal val pausedWords = PauseWords("Paused, next try 2 Jan 23:15", "Paused: the account’s usage limit was reached. Next try: 2 Jan 23:15.")
internal val pausedJuniper = juniper.copy(standing = Standing.Paused(pausedWords), speech = Speech.NothingPosted)
internal val moss = fonso(
    "Moss", 0x7f8fb5, says = Speech.Words(plain("I’m waiting for the printer’s answer.")), standing = Standing.Idle(AT - 3 * MINUTE),
    lanes = Lanes.Listed(listOf(Lane("signs", "Signs at the east entrance", 1, 1, 0, 0, 0)), false),
)
internal val all = listOf(
    fonso("Wren", 0xd9b94a), fonso("Ember", 0xe08a8a), fonso("Harbour", 0x2bb5a0, waiting = 2), juniper, moss, fonso("Tally", 0x8f7fd0, waiting = 1, stopping = 1), fonso("Plum", 0x8a1f6a),
)

internal fun homeOf(rows: List<HomeRow> = all, chosen: HomeRow? = juniper, namesRead: Boolean = true, offline: Boolean = false, rooms: Boolean = false, filter: DockFilter = DockFilter.Off) =
    Home(rows, HomeFacts(chosen?.fonso, namesRead, paired = true, offline, filter, rooms))

internal val nothingNew = BoardFacts(BoardState.Board, null, null, 0, emptyList())
internal fun board(of: HomeRow, vararg lanes: LaneRow, needs: List<NeedsRow> = emptyList(), facts: BoardFacts = nothingNew) = Board(of.fonso, needs, lanes.toList(), facts)

internal fun needs(key: NeedsKey, words: Words, readable: Boolean = true, endsAt: Long? = null) = NeedsRow(
    key, pc, 1, Asker(juniper.fonso, "Juniper", juniper.face), false, words, approvalWords = null, reviewNews = null, false, false, null, false, AT - 12 * MINUTE, null, endsAt, false, null, Reach.Answering, readable, false,
)
internal fun question(id: String, words: String) = needs(NeedsKey.Question(QuestionId(id)), Words.Text(words))
internal val approval = ApprovalKey(pc, ApprovalId("el_1"))

private fun artifact(key: String, title: String, kind: Kind, about: About, ago: Long, opens: Opens = Opens.Web("https://harbour.example", null), without: WithoutNotes? = null) =
    Artifact(key, title, kind, about, AT - ago, opens, without)

internal val handoutNotes = Opens.Review(ReviewId("r1"), pc, Document.File(FonsoId("Juniper"), "/walk/handout.md"))
internal val newReply = artifact("r1", "handout.md", Kind.Markdown, About.Notes(3, 4), 4 * MINUTE, handoutNotes)
internal val made = listOf(
    artifact("a1", "Map of the upper path", Kind.Picture, About.File(ShortType.Named("PNG"), 412_000), 38 * MINUTE),
    artifact("r2", "Tide times for December", Kind.Markdown, About.Notes(0, 2), 2 * HOUR),
    artifact("a2", "Tide table", Kind.Link, About.Link("harbour.example"), 5 * HOUR),
    artifact("a3", "Offer from the printer", Kind.Pdf, About.File(ShortType.Named("PDF"), 96_000), 26 * HOUR),
)
internal val others = listOf(
    artifact("a4", "Walk with all its stops", Kind.Other, About.File(ShortType.Named("HTML"), 48_000), 3 * HOUR, Opens.WebPage(Opening(Source.Artifact(pc, "a4"), null, "text/html", null, Within.Elsewhere, artifactIsPage = true))),
    artifact("r3", "tide-table", Kind.CodeChange, About.Notes(1, 1), 4 * HOUR, Opens.Nothing, WithoutNotes.CodeChange),
    artifact("r4", "The quay at low tide", Kind.Video, About.Notes(0, 0), 30 * HOUR, without = WithoutNotes.NoQuestion),
    artifact("a5", "A link without an address", Kind.Link, About.Link(null), 50 * HOUR, Opens.Nothing),
    artifact("a6", "Something else", Kind.Other, About.File(ShortType.File, null), 70 * HOUR),
)

internal fun artifacts(new: List<Artifact> = emptyList(), recent: List<Artifact> = emptyList(), isThere: Boolean = true, phase: Phase = Phase.Read, hasMore: Boolean = false, isLoading: Boolean = false, hasFailed: Boolean = false) =
    Artifacts(FonsoId("Juniper"), ArtifactsPage(isThere, phase, new, recent, (new.size + recent.size).toLong(), hasMore, isLoading, hasFailed))

internal fun value(value: FilterValue, name: String?, fonsos: Long, isChosen: Boolean = false, mark: String? = null, program: Program? = null) = FilterRow(value, program, name, mark, isChosen, fonsos)
internal fun choices(fits: Long, vararg chosen: String) = Choices(
    listOf(
        value(FilterValue.Workspace("g"), "Garden", 6, "Garden" in chosen), value(FilterValue.Workspace("k"), "Kitchen", 5, "Kitchen" in chosen), value(FilterValue.Workspace("h"), "Home", 3, "Home" in chosen),
        value(FilterValue.Program("opencode2"), null, 8, program = Program.OpenCode), value(FilterValue.Program("claude-code"), null, 4, program = Program.ClaudeCode),
        value(FilterValue.Program("pi"), null, 2, "Pi" in chosen, program = Program.Pi),
        value(FilterValue.Label("writes"), "writes", 4), value(FilterValue.Label("reads"), "reads", 3), value(FilterValue.Label("night"), "night", 2),
        value(FilterValue.Computer(ComputerKey("s")), "studio", 9), value(FilterValue.Computer(ComputerKey("l")), "laptop", 5),
    ),
    FilterFacts(fits, 14),
)
