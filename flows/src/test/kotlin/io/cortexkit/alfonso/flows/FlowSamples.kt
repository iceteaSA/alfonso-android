package io.cortexkit.alfonso.flows

import io.cortexkit.alfonso.bridge.ChatOf
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.Fonso
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.WhereNow
import io.cortexkit.alfonso.bridge.automations.AsksFor
import io.cortexkit.alfonso.bridge.automations.AtEnd
import io.cortexkit.alfonso.bridge.automations.AutomationKey
import io.cortexkit.alfonso.bridge.automations.Below
import io.cortexkit.alfonso.bridge.automations.Beside
import io.cortexkit.alfonso.bridge.automations.Card
import io.cortexkit.alfonso.bridge.automations.ComputerName
import io.cortexkit.alfonso.bridge.automations.Empty
import io.cortexkit.alfonso.bridge.automations.Facts
import io.cortexkit.alfonso.bridge.automations.Filter
import io.cortexkit.alfonso.bridge.automations.Head
import io.cortexkit.alfonso.bridge.automations.Heading
import io.cortexkit.alfonso.bridge.automations.Hold
import io.cortexkit.alfonso.bridge.automations.KindCard
import io.cortexkit.alfonso.bridge.automations.KindHead
import io.cortexkit.alfonso.bridge.automations.LastRun
import io.cortexkit.alfonso.bridge.automations.LastRuns
import io.cortexkit.alfonso.bridge.automations.Line
import io.cortexkit.alfonso.bridge.automations.LineKey
import io.cortexkit.alfonso.bridge.automations.Links
import io.cortexkit.alfonso.bridge.automations.Makers
import io.cortexkit.alfonso.bridge.automations.Marks
import io.cortexkit.alfonso.bridge.automations.Name
import io.cortexkit.alfonso.bridge.automations.NamePart
import io.cortexkit.alfonso.bridge.automations.Need
import io.cortexkit.alfonso.bridge.automations.Note
import io.cortexkit.alfonso.bridge.automations.Offer
import io.cortexkit.alfonso.bridge.automations.Outcome
import io.cortexkit.alfonso.bridge.automations.PausedLink
import io.cortexkit.alfonso.bridge.automations.PersonaName
import io.cortexkit.alfonso.bridge.automations.Question
import io.cortexkit.alfonso.bridge.automations.QuestionId
import io.cortexkit.alfonso.bridge.automations.Reaches
import io.cortexkit.alfonso.bridge.automations.RunsInShort
import io.cortexkit.alfonso.bridge.automations.Shows
import io.cortexkit.alfonso.bridge.automations.Standing
import io.cortexkit.alfonso.bridge.automations.Tapped
import io.cortexkit.alfonso.bridge.automations.TemplateCard
import io.cortexkit.alfonso.bridge.automations.TheirWords
import io.cortexkit.alfonso.bridge.automations.Update
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.features.AutomationsPage
import io.cortexkit.alfonso.bridge.features.InFilter
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence

// The invented flows of the approved pictures. No name, text or id of them belongs to anybody.

internal const val AT = 1_798_034_760_000L
internal const val MINUTE = 60_000L
internal const val HOUR = 60 * MINUTE
internal const val DAY = 24 * HOUR
internal val pc = ComputerKey("home-pc")
internal val studio = ComputerKey("studio")
internal val onPc = ComputerName(pc, "home-pc", null)
internal val onStudio = ComputerName(studio, "studio", null)

private fun fonso(name: String, color: Int) =
    Fonso(FonsoId(name), name, name, Face("$name.png", Rgb(color)), null, WhereNow(null, null), ChatOf.At(pc, "claude-code", "session-of-$name"), null, null, false, null, pause = null, nextModel = null)

internal val fonsos = listOf(fonso("Harbour", 0x2bb5a0), fonso("Juniper", 0x4f9c8a), fonso("Moss", 0x7f8fb5), fonso("Tally", 0x8f7fd0))
internal val workspaces = listOf(InFilter("harbour-walk", "Harbour walk"), InFilter("sign-shop", "Sign shop"))
internal fun computers(key: ComputerKey) = io.cortexkit.alfonso.bridge.ComputerName(key.text, null)

internal fun their(text: String) = TheirWords(text)
internal fun named(text: String) = Name(listOf(NamePart.Text(their(text))))
internal fun remind(who: String, at: Long) = Name(listOf(NamePart.Text(their("Remind $who at ")), NamePart.At(at)))
internal val nothing = Marks(emptyList(), emptyList())

/** A sentence of the core. The words are those of `automations-page` in alfonso-rules, so that the pictures in Turkish have no English in them. */
internal fun core(english: String, turkish: String): Sentence =
    Sentence(if (isTurkish) Language.Turkish else Language.English, listOf(Piece.Words(coreWords(english, turkish))))

/** Its words, for a test that looks for them. */
internal fun coreWords(english: String, turkish: String): String = if (isTurkish) turkish else english
private val isTurkish = System.getProperty("alfonso.language") == "tr"

internal fun flow(
    id: String, name: Name, standing: Standing, reaches: String?, words: List<String> = emptyList(), does: String? = null, computer: ComputerName? = null, lastRun: LastRun? = null,
    update: Update? = null, hold: Hold? = null, offer: Offer = Offer(pause = true, resume = false, uninstall = true), tapped: Tapped? = null, icon: String? = "workflow", version: Long? = 1,
    on: ComputerKey = pc, installer: String? = null,
) = Card(
    AutomationKey(on, id), computer, name, icon, does?.let(::their), words.map(::their), reaches?.let { Reaches.Fonso(FonsoId(it)) } ?: Reaches.EveryFonso, (reaches ?: installer)?.let(::FonsoId), installer?.let(::FonsoId), installer, standing,
    version, lastRun, update, hold, offer, tapped,
)

/** What stands in its row beside its name. @param below its short line. As the core gives it, that's its purpose, and nothing where the reason stands. */
internal fun line(card: Card, need: Need? = null, below: String? = card.does?.text.takeIf { need == null }, end: AtEnd? = null) =
    Line(if (need == null) LineKey.Automation(card.key) else LineKey.AutomationInNeed(card.key), Shows.Automation(card, Beside(need, below?.let(::their), end)))
internal fun ran(minutes: Long) = AtEnd.Ran(AT - minutes * MINUTE)
internal fun comes(at: String) = AtEnd.Says(core(at, at))

internal fun heading(heading: Heading) = Line(
    LineKey.Heading(heading),
    Shows.Heading(
        when (heading) {
            Heading.NeedsYou -> core("NEEDS YOU", "SİZİ BEKLEYENLER")
            Heading.Running -> core("RUNNING", "ETKİN")
            Heading.Today -> core("TODAY", "BUGÜN")
            Heading.Tomorrow -> core("TOMORROW", "YARIN")
            Heading.Later -> core("LATER", "DAHA SONRA")
            Heading.Paused -> core("PAUSED", "DURAKLATILANLAR")
        },
    ),
)
internal fun line(card: KindCard) = Line(card.need?.let { LineKey.KindInNeed(card.id, it) } ?: LineKey.Kind(card.id), Shows.Kind(card))
internal fun line(card: TemplateCard, marks: Marks = nothing) = Line(LineKey.Template(card.key), Shows.Template(card, marks))

private fun kind(id: String, title: String, icon: String, count: Long, summary: String) = KindCard(id, their(title), icon, Below.Theirs(their(summary)), count, null)

internal val reminders = kind("reminder", "Reminders", "bell", 71, "").copy(below = Below.Ours(core("Next: today at 18:00", "Sonraki: bugün 18:00")))
internal val boards = kind("board-tidy", "Board reminders", "clipboard-list", 38, "Finds forgotten work on a Fonso’s board")
internal val watches = kind("cpu-watch", "Processor watches", "cpu", 24, "Wakes the owner when a program works too hard for five minutes")
internal val github = kind("github-watch", "GitHub activity", "git-pull-request", 4, "Tells a Fonso about new issues and pull requests in a repository")
internal val tides = flow("tide-table", named("Tide table every morning"), Standing.Running, "Harbour", does = "Fetches the tides for the harbour walk and tells Harbour when they change.", installer = "Harbour")

private const val EIGHTEEN = AT + 3 * HOUR + 54 * MINUTE
internal val atSix = flow("reminder_1", remind("Juniper", EIGHTEEN), Standing.Waiting, "Juniper", listOf("Ask the printer whether the handout is ready."))
internal val copies = listOf(
    atSix,
    flow("reminder_2", remind("Harbour", EIGHTEEN + 13 * HOUR + 30 * MINUTE), Standing.Waiting, "Harbour", listOf("Check the wind before the walk.")),
    flow("reminder_3", remind("Moss", EIGHTEEN + 3 * DAY + 15 * HOUR), Standing.Paused(FonsoId("Moss")), "Moss", listOf("Order the paper for the new signs.")),
    flow("reminder_4", remind("Juniper", EIGHTEEN + 9 * DAY + 16 * HOUR), Standing.Waiting, "Juniper", listOf("Send the invoice to the harbour office.")),
    flow("reminder_5", remind("Tally", EIGHTEEN + 10 * DAY + 15 * HOUR), Standing.Waiting, "Tally", listOf("Close the books of December.")),
)

internal val walk = flow(
    "github-watch_1d40e2f9a7b3", named("harbour-walk #14"), Standing.Running, "Juniper", does = "Wakes Juniper when somebody comments on the pull request or its checks end.",
    computer = onPc, version = 3,
)

private fun made(key: String, title: String, icon: String, copies: Long, does: String) =
    TemplateCard(key, their(title), icon, their(does), Makers.Personas(listOf(PersonaName("alfonso", their("Alfonso")))), copies, 4, null)

internal val templates = listOf(
    made("reminder", "Reminders", "alarm-clock", 12, "Wakes one Fonso once, at a time it picks, with words it chooses."),
    made("github-watch", "GitHub watches", "git-pull-request", 5, "Wakes one Fonso when a pull request, an issue or a run changes."),
    made("git-watch", "Git watches", "git-branch", 0, "Wakes one Fonso when a branch or a tag moves in a repository on this computer."),
    made("file-watch", "File watches", "file-search", 2, "Wakes one Fonso when a file appears, changes or holds a line."),
    made("review", "Review findings", "list-checks", 0, "Wakes one Fonso when a review it asked for files findings."),
)

internal fun page(
    view: View, lines: List<Line>, head: Head = links(), notes: List<Note> = emptyList(), empty: Empty? = null, checkedAt: Long? = null,
    sheet: io.cortexkit.alfonso.bridge.automations.Sheet? = null,
) = AutomationsPage(view, lines, Facts(head, checkedAt, notes, empty), sheet, null, null, emptyList(), emptyList(), 200, fonsos, workspaces, emptyList(), emptyList(), emptyList())

internal fun links(paused: Long = 9, hasRemoved: Boolean = true) = Head.All(
    Links(
        if (paused == 0L) null else PausedLink(core("Paused", "Duraklatılanlar"), paused), if (hasRemoved) core("Removed", "Kaldırılanlar") else null,
        core("What Fonsos can set up", "Fonsolar neler kurabilir?"),
    ),
)

internal val backup = flow(
    "backup", named("Nightly backup check"), Standing.LastRunFailed, "Harbour", does = "Checks every night whether the backup of the photos is whole.", lastRun = LastRun(AT - 12 * HOUR - 6 * MINUTE, Outcome.Failed),
)
internal val morning = flow("morning", named("Morning note"), Standing.Running, "Juniper", does = "Writes what’s on today and which letters wait", lastRun = LastRun(AT - 7 * HOUR, Outcome.Succeeded))
internal val cake = flow("cake", named("Prices for Saturday’s cake"), Standing.Running, "Moss", does = "Compares three bakeries every evening")

/** As in the approved picture. */
internal val much = page(
    allFlows,
    listOf(heading(Heading.NeedsYou), line(backup, Need.RunFailed), heading(Heading.Running)) + listOf(reminders, boards, watches, github).map { line(it) } +
        listOf(morning, backup, cake, tides).map { line(it) },
)

internal val headOfPaused = Head.Paused(core("Paused", "Duraklatılanlar"))
internal val headOfRemoved = Head.Removed(core("Removed", "Kaldırılanlar"))

/** Hardly anything. */
internal val few = page(allFlows, listOf(heading(Heading.Running), line(morning), line(tides)), links(paused = 0, hasRemoved = false))

internal fun watch(at: Int, name: String, whom: String, standing: Standing = Standing.Running) = flow(
    "cpu-watch_$at", named(name), standing, whom, does = LONG, icon = "cpu", lastRun = LastRun(AT - (at / 3 + 2) * MINUTE, if (standing == Standing.LastRunFailed) Outcome.Failed else Outcome.Succeeded),
)
internal const val LONG = "Wakes the owner when a program works too hard for five minutes or longer. It looks every five minutes, and says which program it is and since when."
internal val server = watch(0, "Web server", "Harbour", Standing.LastRunFailed)
internal val oneKind = page(
    View.Kind("cpu-watch", noFilter),
    listOf(line(server, Need.RunFailed, below = null)) + listOf("Mail", "Search", "Database", "Calendar", "Pictures", "Voice", "Updates", "Translations").mapIndexed { at, name ->
        line(watch(at + 1, name, fonsos[at % 4].id.text), below = null, end = ran(at / 3 + 2L))
    } + heading(Heading.Paused) + line(watch(20, "Printer", "Tally", Standing.Paused(FonsoId("Tally"))), below = null),
    Head.Kind(KindHead(their("Processor watches"), their(LONG), isWhole = true)),
)

private fun once(id: String, name: String, whom: String, at: String) = line(flow("reminder_$id", named(name), Standing.Waiting, whom, icon = "bell"), below = null, end = comes(at))
internal val byDay = page(
    View.Kind("reminder", noFilter),
    listOf(
        heading(Heading.Today), once("1", "Tell the neighbour that Rosa comes on Saturday", "Juniper", "18:00"), once("2", "Is the new front page online?", "Harbour", "20:30"),
        heading(Heading.Tomorrow), once("3", "Order the lemon cake before the bakery’s noon deadline", "Moss", "09:00"), once("4", "Has the insurance answered the letter about the balcony?", "Juniper", "10:00"),
        heading(Heading.Later), once("5", "Compare the train prices for the trip to Porto again", "Moss", "4 Jan"), once("6", "Renew the library cards", "Juniper", "12 Jan"),
        once("7", "Ask whether the summer photos may go on the website", "Harbour", "1 Mar"),
    ),
    Head.Kind(KindHead(their("Reminders"), their("Each wakes one Fonso once, at a time it chose."), isWhole = true)),
)

/** How the last runs went. */
internal fun lastRuns(count: Long, failed: Long = 0, at: Long? = null) = RunsInShort(
    core("RUNS", "ÇALIŞTIRMA GEÇMİŞİ"),
    if (count == 0L) LastRuns.Never(core("It hasn’t run yet.", "Henüz çalışmadı."))
    else LastRuns.Ran(core("Last $count runs", "Son $count çalıştırma"), if (failed == 0L) core("All fine", "Hepsi sorunsuz") else core("$failed failed", "$failed kez başarısız oldu"), failed > 0, at),
)

/** Only the core gives out the number of a question. */
internal fun question(about: Card, isForAll: Boolean = false): Question {
    val id = QuestionId::class.java.getDeclaredMethod("box-impl", Long::class.java).apply { isAccessible = true }.invoke(null, 7L) as QuestionId
    return Question(id, about.key, about.name, onPc, isForAll)
}

internal fun filter(fonso: String? = null, workspace: String? = null) = Filter(listOfNotNull(fonso?.let(::FonsoId)), listOfNotNull(workspace))
internal fun asks(title: String, kind: io.cortexkit.alfonso.bridge.automations.ParamKind, required: Boolean = true) = AsksFor(their(title), kind, required)
