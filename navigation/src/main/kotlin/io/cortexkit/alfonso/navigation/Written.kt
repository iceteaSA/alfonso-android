package io.cortexkit.alfonso.navigation

import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenNotes
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.automations.Filter
import io.cortexkit.alfonso.bridge.automations.View
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.connections.ConnectionKey
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.Kind
import io.cortexkit.alfonso.bridge.documents.Chat
import io.cortexkit.alfonso.bridge.documents.Opening
import io.cortexkit.alfonso.bridge.documents.Opens
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.documents.Within
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.features.OpenConnection
import io.cortexkit.alfonso.bridge.features.OpenRecovery
import io.cortexkit.alfonso.bridge.features.OpenThread
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.bridge.notes.Document as Notable

/** The pages from the lowest one up to the first that can't be written down. What lay on that one would stand on nothing. */
private fun List<Destination>.kept() = takeWhile {
    when (it) {
        is Destination.Document -> it.file.canBeKept
        // These belong to one opening of their chat, and the next process opens the chat anew.
        is Destination.SearchInChat, is Destination.FoundInChat, is Destination.Step -> false
        // Its title is somebody's own words, and the next process doesn't open a transcript by itself.
        is Destination.WorkTranscript -> false
        is Destination.Persona -> false
        // Setup requests come from the current account, not from a note about the last process.
        is Destination.Device -> !it.overSetup
        Destination.SetupArrival -> false
        else -> true
    }
}

/** A picture or a file of a chat is only known by its row, a file of a call by the page of that call, and a "Show all" lies in memory. After an end of the process neither is there. */
private val OpenDocument.canBeKept
    get() = when (this) {
        is OpenDocument.Noted -> true
        is OpenDocument.Linked -> (link as? Opens.Document)?.source.let { it is Source.File || it is Source.Artifact }
        // An artifact from a Fonso's list can be opened by its id alone. A picture of a chat comes in the same form, and belongs to its row.
        is OpenDocument.Named -> opening.source is Source.Artifact && opening.within == Within.Elsewhere
        is OpenDocument.OnBoard, is OpenDocument.Attached, is OpenDocument.InChat, is OpenDocument.InCall, is OpenDocument.Whole, is OpenDocument.QuestionWhole, is OpenDocument.RoomWhole, is OpenDocument.SentWhole, is OpenDocument.ThreadWhole -> false
    }

/**
 * What a [Navigator] leaves for the next process, as a text: one line for each thing, its parts with tabs between them.
 *
 * Only the version of the app that has written it reads it, see `ScreenNote`, so it may change with any version. It holds ids,
 * and of somebody's words only the name of a document and what a list is searched for.
 *
 * @property at when it was written.
 */
internal data class Written(val at: Long, val where: Where, val used: List<String>) {
    fun write(): String = buildList {
        val above = where.above.kept()
        val program = where.program
        add(
            listOf(
                at.toString(), where.pane.name, where.sheet?.name, where.underBell?.takeIf { it < above.size || above.size == where.above.size }?.toString(),
                where.isAll.toString(),
                program?.computer?.text, program?.program?.let(::keyOfProgram), (program?.program as? Program.Other)?.word,
            ),
        )
        add(used)
        above.forEach { add(parts(it)) }
    }.joinToString("\n") { line -> line.joinToString("\t", transform = ::sealed) }

    companion object {
        /** Null when the text is damaged or was cut off. */
        fun read(text: String): Written? = try {
            val lines = text.split("\n").map { line -> if (line.isEmpty()) emptyList() else line.split("\t").map(::unsealed) }
            val fields = lines[0]
            val (at, pane, sheet, underBell) = fields
            Written(
                at!!.toLong(),
                Where(
                    Pane.valueOf(pane!!), lines.drop(2).map(::destination), sheet?.let(Sheet::valueOf), underBell?.toInt(),
                    isAll = fields[4]!!.toBooleanStrict(), program = programOf(fields.drop(5)),
                ),
                lines[1].map { it!! },
            )
        } catch (_: RuntimeException) {
            // Any mistake in it ends as one of several exceptions, and all of them mean the same.
            null
        }

        private fun parts(page: Destination): List<String?> = when (page) {
            is Destination.Question -> listOf("question", page.id.text, page.computer?.text)
            is Destination.Approval -> listOf("approval", page.computer.text, page.id.text)
            is Destination.Device -> listOf("device", page.card.kind.name, page.card.id)
            Destination.Arrived -> listOf("arrived")
            Destination.SetupArrival -> error("An account alert over setup isn't restored")
            is Destination.History -> listOf("history", page.fonso?.text)
            Destination.Catalog -> listOf("catalog")
            is Destination.CatalogPackage -> listOf("package", page.id.kind, page.id.name)
            Destination.Computers -> listOf("computers")
            is Destination.Computer -> listOf("computer", page.key.text)
            is Destination.Parts -> listOf("parts", page.computer.text)
            Destination.Updates -> listOf("updates")
            is Destination.Folders -> listOf("folders", page.computer.text)
            is Destination.Reach -> listOf("reach", page.computer.text)
            Destination.AddComputer -> listOf("add")
            is Destination.Connections -> listOf("connections") + parts(page.at)
            is Destination.Project -> listOf("project", page.computer.text, page.project)
            is Destination.Hiring -> listOf("hiring")
            Destination.Budgets -> listOf("budgets")
            Destination.Quotas -> listOf("quotas")
            Destination.Rooms -> listOf("rooms")
            Destination.NewRoom -> listOf("new room")
            is Destination.Room -> listOf("room", page.id.text, page.post?.toString())
            is Destination.Thread -> page.open.let { listOf("thread", it.fonso.text, it.other.text, it.computer.text, it.message) }
            Destination.ScanCode -> listOf("scan")
            is Destination.Settings -> listOf("settings", page.page.name)
            is Destination.SignIns -> listOf(if (page.isSecrets) "secrets" else "sign-ins", page.seeks?.computer?.text, page.seeks?.id,
                page.provider?.provider, page.provider?.computer?.text)
            is Destination.Recovery -> (page.opens as? OpenRecovery.Card)?.let { listOf("recovery-card", it.computer.text, it.card) } ?: listOf("recovery")
            is Destination.Behind -> listOf("behind", page.fonso.text, page.place.name)
            is Destination.MadeOf -> listOf("made of", page.fonso.text, page.tab.name, page.visit.toString())
            is Destination.Mail -> listOf("mail", page.fonso.text)
            // It lies over the form of a hire, and what was filled in there isn't kept in this text.
            is Destination.Persona -> throw IllegalArgumentException("it isn't kept")
            is Destination.Flows -> listOf("flows", page.key?.computer?.text, page.key?.provider, page.key?.connection) + parts(page.view)
            is Destination.Run -> listOf("run", page.computer.text, page.run, page.fonso?.text)
            // Without the permission at which it began: by then the person has scrolled somewhere else.
            is Destination.Permissions -> listOf("permissions") + page.holder?.let(::parts).orEmpty()
            is Destination.Removal -> listOf("removal", page.computer.text, page.module, page.id)
            is Destination.Step -> throw IllegalArgumentException("it isn't kept")
            is Destination.Notes -> listOf("notes", page.review.text, page.computer?.text)
            is Destination.SearchInChat, is Destination.FoundInChat, is Destination.WorkTranscript -> throw IllegalArgumentException("it isn't kept")
            is Destination.Document -> listOf("document", if (page.isLastCopy) "copy" else null) + parts(page.notes) + parts(page.file)
        }

        private fun parts(view: View): List<String?> = when (view) {
            is View.All -> listOf("all", view.search) + parts(view.filter)
            is View.Kind -> listOf("kind", view.id) + parts(view.filter)
            is View.Paused -> listOf("paused") + parts(view.filter)
            is View.Templates -> listOf("templates", view.search)
            is View.Template -> listOf("template", view.text)
            View.Removed -> listOf("removed")
        }

        /** How many Fonsos there are, because the workspaces stand behind them. */
        private fun parts(filter: Filter): List<String> = listOf(filter.fonsos.size.toString()) + filter.fonsos.map { it.text } + filter.workspaces

        private fun filter(parts: List<String?>): Filter {
            val fonsos = parts[0]!!.toInt()
            val ids = parts.drop(1).map { it!! }
            return Filter(ids.take(fonsos).map(::FonsoId), ids.drop(fonsos))
        }

        private fun flows(parts: List<String?>): View = when (parts[0]) {
            "all" -> View.All(parts[1]!!, filter(parts.drop(2)))
            "kind" -> View.Kind(parts[1]!!, filter(parts.drop(2)))
            "paused" -> View.Paused(filter(parts.drop(1)))
            "templates" -> View.Templates(parts[1]!!)
            "template" -> View.Template(parts[1]!!)
            "removed" -> View.Removed
            else -> throw IllegalArgumentException("no such list of flows")
        }

        private fun parts(at: ConnectionsAt): List<String?> = when (at) {
            ConnectionsAt.List -> listOf("list")
            is ConnectionsAt.One -> listOf("one") + parts(at.openConnection)
            is ConnectionsAt.Tools -> listOf("tools") + parts(at.openConnection)
            is ConnectionsAt.History -> listOf("history") + parts(at.openConnection)
        }

        /** Without the row that was tapped. The core then takes whatever sign-in is there. */
        private fun parts(open: OpenConnection) = listOf(open.key.computer.text, open.key.id)

        private fun connections(parts: List<String?>): ConnectionsAt {
            fun open() = OpenConnection(ConnectionKey(ComputerKey(parts[1]!!), parts[2]!!), null)
            return when (parts[0]) {
                "list" -> ConnectionsAt.List
                "one" -> ConnectionsAt.One(open())
                "tools" -> ConnectionsAt.Tools(open())
                "history" -> ConnectionsAt.History(open())
                else -> throw IllegalArgumentException("no such page of the connections")
            }
        }

        private fun parts(holder: HolderKey): List<String> = when (holder) {
            is HolderKey.Fonso -> listOf("fonso", holder.fonso.text)
            is HolderKey.FonsoAndWorkers -> listOf("workers", holder.fonso.text)
            is HolderKey.Project -> listOf("project", holder.folder)
            is HolderKey.Installed -> listOf("installed", holder.text)
            HolderKey.AnyFonso, HolderKey.Modules, HolderKey.Programs, HolderKey.Flows, HolderKey.Yours, HolderKey.Others -> listOf(GROUPS.getValue(holder))
        }

        private fun holder(parts: List<String?>): HolderKey = when (parts[1]) {
            "fonso" -> HolderKey.Fonso(FonsoId(parts[2]!!))
            "workers" -> HolderKey.FonsoAndWorkers(FonsoId(parts[2]!!))
            "project" -> HolderKey.Project(parts[2]!!)
            "installed" -> HolderKey.Installed(parts[2]!!)
            else -> GROUPS.entries.first { it.value == parts[1] }.key
        }

        private fun keyOfProgram(program: Program): String = when (program) {
            Program.ClaudeCode -> "claude"
            Program.Antigravity -> "google"
            Program.OpenCode -> "opencode"
            Program.Pi -> "pi"
            Program.ModelRunner -> "runner"
            is Program.Other -> "other"
        }

        private fun programOf(parts: List<String?>): ProgramPlace? {
            val computer = parts.getOrNull(0) ?: return null
            val program = when (parts.getOrNull(1)) {
                "claude" -> Program.ClaudeCode
                "google" -> Program.Antigravity
                "opencode" -> Program.OpenCode
                "pi" -> Program.Pi
                "runner" -> Program.ModelRunner
                "other" -> Program.Other(parts.getOrNull(2) ?: throw IllegalArgumentException("an unnamed program"))
                else -> throw IllegalArgumentException("no such program")
            }
            return ProgramPlace(ComputerKey(computer), program)
        }

        private val GROUPS = mapOf(
            HolderKey.AnyFonso to "any", HolderKey.Modules to "modules", HolderKey.Programs to "programs", HolderKey.Flows to "flows",
            HolderKey.Yours to "yours", HolderKey.Others to "others",
        )

        private fun destination(parts: List<String?>): Destination = when (parts[0]) {
            "question" -> Destination.Question(QuestionId(parts[1]!!), parts[2]?.let(::ComputerKey))
            "approval" -> Destination.Approval(ComputerKey(parts[1]!!), ApprovalId(parts[2]!!))
            "device" -> Destination.Device(CardId(Kind.valueOf(parts[1]!!), parts[2]!!))
            "arrived" -> Destination.Arrived
            "history" -> Destination.History(parts[1]?.let(::FonsoId))
            "catalog" -> Destination.Catalog
            "package" -> Destination.CatalogPackage(PackageId(parts[1]!!, parts[2]!!))
            "computers" -> Destination.Computers
            "computer" -> Destination.Computer(ComputerKey(parts[1]!!))
            "parts" -> Destination.Parts(ComputerKey(parts[1]!!))
            "updates" -> Destination.Updates
            "folders" -> Destination.Folders(ComputerKey(parts[1]!!))
            "reach" -> Destination.Reach(ComputerKey(parts[1]!!))
            "add" -> Destination.AddComputer
            "connections" -> Destination.Connections(connections(parts.drop(1)))
            "project" -> Destination.Project(ComputerKey(parts[1]!!), parts[2]!!)
            "hiring" -> Destination.Hiring()
            "budgets" -> Destination.Budgets
            "quotas" -> Destination.Quotas
            "rooms" -> Destination.Rooms
            "new room" -> Destination.NewRoom
            "room" -> Destination.Room(RoomId(parts[1]!!), parts[2]?.toLong())
            "thread" -> Destination.Thread(OpenThread(FonsoId(parts[1]!!), FonsoId(parts[2]!!), ComputerKey(parts[3]!!), parts[4]))
            "scan" -> Destination.ScanCode
            "settings" -> Destination.Settings(SettingsPage.valueOf(parts[1]!!))
            "sign-ins", "secrets" -> Destination.SignIns(parts[0] == "secrets",
                seeks = parts.getOrNull(1)?.let { SignInsAt.Credential(ComputerKey(it), parts[2]!!) },
                provider = parts.getOrNull(3)?.let { SignInsAt.Provider(it, parts.getOrNull(4)?.let(::ComputerKey)) })
            "recovery" -> Destination.Recovery(OpenRecovery.File)
            "recovery-card" -> Destination.Recovery(OpenRecovery.Card(ComputerKey(parts[1]!!), parts[2]!!))
            "behind" -> Destination.Behind(FonsoId(parts[1]!!), Place.valueOf(parts[2]!!))
            "made of" -> Destination.MadeOf(FonsoId(parts[1]!!), Tab.valueOf(parts[2]!!), parts[3]!!.toInt())
            "mail" -> Destination.Mail(FonsoId(parts[1]!!))
            "flows" -> Destination.Flows(flows(parts.drop(4)), parts[1]?.let { FlowKey(ComputerKey(it), parts[2]!!, parts[3]!!) })
            "run" -> Destination.Run(ComputerKey(parts[1]!!), parts[2]!!, parts[3]?.let(::FonsoId))
            "permissions" -> Destination.Permissions(if (parts.size == 1) null else holder(parts))
            "removal" -> Destination.Removal(ComputerKey(parts[1]!!), parts[2]!!, parts[3]!!)
            "notes" -> Destination.Notes(ReviewId(parts[1]!!), parts[2]?.let(::ComputerKey))
            "document" -> Destination.Document(file(parts.drop(NOTABLE + 2)), notes(parts.drop(2)), isLastCopy = parts[1] != null)
            else -> throw IllegalArgumentException("no such page")
        }

        /** So many parts name what notes are kept under. */
        private const val NOTABLE = 3

        private fun parts(notes: OpenNotes?): List<String?> = when (notes) {
            null -> listOf(null, null, null)
            is OpenNotes.On -> parts(notes.document)
            is OpenNotes.Review -> listOf("review", notes.review.text, notes.sender?.text)
        }

        private fun notes(parts: List<String?>): OpenNotes? = when (parts[0]) {
            null -> null
            "review" -> OpenNotes.Review(ReviewId(parts[1]!!), parts[2]?.let(::ComputerKey))
            else -> OpenNotes.On(notable(parts))
        }

        private fun parts(notes: Notable): List<String?> = when (notes) {
            is Notable.File -> listOf("file", notes.fonso.text, notes.path)
            is Notable.Attachment -> listOf("attachment", notes.question.text, notes.artifact)
        }

        private fun notable(parts: List<String?>): Notable = when (parts[0]) {
            "file" -> Notable.File(FonsoId(parts[1]!!), parts[2]!!)
            "attachment" -> Notable.Attachment(QuestionId(parts[1]!!), parts[2]!!)
            else -> throw IllegalArgumentException("no such document")
        }

        private fun parts(file: OpenDocument): List<String?> = when (file) {
            is OpenDocument.Noted -> listOf("noted") + parts(file.document)
            is OpenDocument.Linked -> {
                val link = file.link as Opens.Document
                val source = when (val source = link.source) {
                    is Source.File -> listOf("file", source.computer.text, source.path)
                    is Source.Artifact -> listOf("artifact", source.computer.text, source.id)
                    is Source.Attachment, is Source.Media -> throw IllegalArgumentException("it isn't kept")
                }
                val from = when (val from = file.from) {
                    is LinkIn.Chat -> listOf("chat", from.chat.computer.text, from.chat.harness, from.chat.session)
                    is LinkIn.Board -> listOf("board", from.fonso.text)
                    LinkIn.Elsewhere -> listOf("elsewhere")
                }
                listOf("linked") + source + listOf(link.line?.toString(), link.size?.toString(), link.name) + from
            }
            is OpenDocument.Named -> {
                val opening = file.opening
                val source = opening.source as Source.Artifact
                listOf("named", source.computer.text, source.id, opening.name, opening.mime, opening.line?.toString(), opening.artifactIsPage?.toString())
            }
            is OpenDocument.OnBoard, is OpenDocument.Attached, is OpenDocument.InChat, is OpenDocument.InCall, is OpenDocument.Whole, is OpenDocument.QuestionWhole, is OpenDocument.RoomWhole, is OpenDocument.SentWhole, is OpenDocument.ThreadWhole -> throw IllegalArgumentException("it isn't kept")
        }

        private fun file(parts: List<String?>): OpenDocument {
            if (parts[0] == "noted") return OpenDocument.Noted(notable(parts.drop(1)))
            if (parts[0] == "named") {
                val source = Source.Artifact(ComputerKey(parts[1]!!), parts[2]!!)
                return OpenDocument.Named(Opening(source, parts[3], parts[4], parts[5]?.toLong(), Within.Elsewhere, artifactIsPage = parts[6]?.toBooleanStrict()))
            }
            require(parts[0] == "linked") { "no such document" }
            val computer = ComputerKey(parts[2]!!)
            val source = if (parts[1] == "file") Source.File(computer, parts[3]!!) else Source.Artifact(computer, parts[3]!!)
            val from = when (parts[7]) {
                "chat" -> LinkIn.Chat(Chat(ComputerKey(parts[8]!!), parts[9]!!, parts[10]!!))
                "board" -> LinkIn.Board(FonsoId(parts[8]!!))
                else -> LinkIn.Elsewhere
            }
            return OpenDocument.Linked(from, Opens.Document(source, parts[4]?.toLong(), parts[5]?.toLong(), parts[6]))
        }

        /** A part never holds a tab or a line break then. A minus stands for null, and a plus before everything else. */
        private fun sealed(part: String?): String =
            if (part == null) "-" else "+" + part.replace("\\", "\\\\").replace("\t", "\\t").replace("\n", "\\n")

        private fun unsealed(part: String): String? {
            if (part == "-") return null
            require(part.startsWith("+")) { "a part without a sign" }
            return ESCAPED.replace(part.substring(1)) {
                when (it.value) {
                    "\\t" -> "\t"
                    "\\n" -> "\n"
                    else -> "\\"
                }
            }
        }

        private val ESCAPED = Regex("""\\[tn\\]""")
    }
}
