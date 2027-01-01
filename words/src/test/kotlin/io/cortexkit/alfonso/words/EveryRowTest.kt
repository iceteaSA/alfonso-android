package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.approvals.legacy.ApprovalWords
import io.cortexkit.alfonso.approvals.legacy.SettingsWords
import io.cortexkit.alfonso.approvals.legacy.SignedWords

import io.cortexkit.alfonso.bridge.Became
import io.cortexkit.alfonso.bridge.AccountFacts
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.BellFacts
import io.cortexkit.alfonso.bridge.BoardFacts
import io.cortexkit.alfonso.bridge.CanAdd
import io.cortexkit.alfonso.bridge.CheckFor
import io.cortexkit.alfonso.bridge.ClosedLine
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.CommandsFacts
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.DetailsFacts
import io.cortexkit.alfonso.bridge.DocumentNews
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.EventLine
import io.cortexkit.alfonso.bridge.FonsoFacts
import io.cortexkit.alfonso.bridge.HomeFacts
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.LaneRow
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.NotesNews
import io.cortexkit.alfonso.bridge.OpenVersion
import io.cortexkit.alfonso.bridge.PermissionsFacts
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.PictureShows
import io.cortexkit.alfonso.bridge.Prompt
import io.cortexkit.alfonso.bridge.RoomEntry
import io.cortexkit.alfonso.bridge.RoomLine
import io.cortexkit.alfonso.bridge.RoomListFacts
import io.cortexkit.alfonso.bridge.RoomPageFacts
import io.cortexkit.alfonso.bridge.RoomPageRow
import io.cortexkit.alfonso.bridge.RoomsFacts
import io.cortexkit.alfonso.bridge.SearchNews
import io.cortexkit.alfonso.bridge.ShareFacts
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.StepNews
import io.cortexkit.alfonso.bridge.VersionIs
import io.cortexkit.alfonso.bridge.WorkLine
import io.cortexkit.alfonso.bridge.catalog.Kind as CatalogKind
import io.cortexkit.alfonso.bridge.catalog.Filter as CatalogFilter
import io.cortexkit.alfonso.bridge.catalog.Newer
import io.cortexkit.alfonso.bridge.catalog.OneVersion as CatalogVersion
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.ConnectionsPage
import io.cortexkit.alfonso.bridge.install.Page as InstallPage
import io.cortexkit.alfonso.bridge.install.Text as InstallText
import io.cortexkit.alfonso.bridge.install.TextContent
import io.cortexkit.alfonso.bridge.voice.NotBegun
import io.cortexkit.alfonso.bridge.voice.Strip as VoiceStrip
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.CallsFacts
import io.cortexkit.alfonso.bridge.FieldsFacts
import io.cortexkit.alfonso.bridge.call.CameraPage
import io.cortexkit.alfonso.bridge.approval.Check
import io.cortexkit.alfonso.bridge.connections.PartOfPolicies
import io.cortexkit.alfonso.bridge.connections.PartOfSandbox
import io.cortexkit.alfonso.bridge.connections.PartOfTools
import io.cortexkit.alfonso.bridge.approval.ForGood
import io.cortexkit.alfonso.bridge.approval.Signed
import io.cortexkit.alfonso.bridge.approval.State as CardState
import io.cortexkit.alfonso.bridge.approval.TicksAllow
import io.cortexkit.alfonso.bridge.changes.MuteScope
import io.cortexkit.alfonso.bridge.changes.MuteTime
import io.cortexkit.alfonso.bridge.changes.Owed
import io.cortexkit.alfonso.bridge.chat.Batch
import io.cortexkit.alfonso.bridge.commands.Doing
import io.cortexkit.alfonso.bridge.context.StepRow as ContextStep
import io.cortexkit.alfonso.bridge.context.Fills
import io.cortexkit.alfonso.bridge.chat.Change
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.details.Tab
import io.cortexkit.alfonso.bridge.details.WorkRow
import io.cortexkit.alfonso.bridge.details.WorkTime
import io.cortexkit.alfonso.bridge.devices.Button
import io.cortexkit.alfonso.bridge.devices.Page as DevicePage
import io.cortexkit.alfonso.bridge.devices.Row as DeviceRow
import io.cortexkit.alfonso.bridge.devices.State as DeviceState
import io.cortexkit.alfonso.bridge.documents.State as DocumentState
import io.cortexkit.alfonso.bridge.documents.WebState
import io.cortexkit.alfonso.bridge.features.ContextPage
import io.cortexkit.alfonso.bridge.features.ContextShown
import io.cortexkit.alfonso.bridge.features.FoldersPage
import io.cortexkit.alfonso.bridge.features.MakeupPage
import io.cortexkit.alfonso.bridge.features.ProfilePage
import io.cortexkit.alfonso.bridge.features.ProgramsPage
import io.cortexkit.alfonso.bridge.features.ProjectPage
import io.cortexkit.alfonso.bridge.features.ReachPage
import io.cortexkit.alfonso.bridge.features.RunPage
import io.cortexkit.alfonso.bridge.features.ShellsPage
import io.cortexkit.alfonso.bridge.features.Whole as WholeOutput
import io.cortexkit.alfonso.bridge.hiring.PersonaShown
import io.cortexkit.alfonso.bridge.hiring.ProposalPage
import io.cortexkit.alfonso.bridge.hiring.Proposed
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.bridge.join.Page as JoinPage
import io.cortexkit.alfonso.bridge.makeup.Key as MakeupKey
import io.cortexkit.alfonso.bridge.makeup.Row as MakeupRow
import io.cortexkit.alfonso.bridge.makeup.Use
import io.cortexkit.alfonso.bridge.makeup.Way as ToolWay
import io.cortexkit.alfonso.bridge.notes.Version
import io.cortexkit.alfonso.bridge.programs.Line as ProgramLine
import io.cortexkit.alfonso.bridge.project.FactOfListOfMember
import io.cortexkit.alfonso.bridge.project.Step as ProjectStep
import io.cortexkit.alfonso.bridge.notes.Way
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.Sheet
import io.cortexkit.alfonso.bridge.question.Answering
import io.cortexkit.alfonso.bridge.question.RecordedWhole
import io.cortexkit.alfonso.bridge.question.Round
import io.cortexkit.alfonso.bridge.question.Settled
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.bridge.question.What
import io.cortexkit.alfonso.bridge.rooms.PostRow
import io.cortexkit.alfonso.bridge.rooms.Quote
import io.cortexkit.alfonso.bridge.rooms.Shown
import io.cortexkit.alfonso.bridge.shells.ShellRow
import io.cortexkit.alfonso.bridge.shells.What as LineWhat
import io.cortexkit.alfonso.bridge.signed.Destination
import io.cortexkit.alfonso.bridge.signed.Facts
import io.cortexkit.alfonso.bridge.signed.Permission as SignedPermission
import io.cortexkit.alfonso.bridge.signed.Policy
import io.cortexkit.alfonso.bridge.signed.Settings
import io.cortexkit.alfonso.bridge.signed.VaultChange
import io.cortexkit.alfonso.bridge.signed.Wants
import java.util.TreeMap
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test


/**
 * Everything that the core can give gets its words, with every name, number and moment that can cross, and also with those that make
 * no sense. The examples are the ones with which bridge/ tests that everything crosses.
 */
class EveryRowTest : RowChecks(seed = 1) {
    /** For each page beside the core: one text for every sentence that it can say, by the key of the sentence. */
    private val texts = TreeMap<String, TreeMap<String, String>>()
    private var page: String? = null

    private inline fun on(name: String, block: () -> Unit) {
        page = name
        block()
        page = null
    }

    override fun said(sentence: Sentence) {
        page?.let { texts.getOrPut(it, ::TreeMap).putIfAbsent(Finished.keyOf(sentence), Finished.write(sentence)) }
    }

    private fun computer(key: ComputerKey): ComputerName? = if (key.text.hashCode() % 2 == 0) ComputerName("studio", null) else null

    private val taker = object : Examples.Taker {
        override fun app(facts: AppFacts) {
            ours(AppWords.stage(facts.stage))
            ours(AppWords.storageFull(facts))
            ours(AppWords.alerts(facts))
            facts.lost?.let { ours(AppWords.lost(it)) }
            facts.accountTrouble?.let { ours(AppWords.account(it)) }
            facts.signedOut?.let { AppWords.signedOut(it).forEach(::ours) }
            facts.untold.forEach { ours(AppWords.mayHaveRun(it, ::computer)) }
            facts.computers.forEach { row ->
                ours { HomeWords.computer(row, it) }
                ours(JoinWords.proof(row.proof, row.name))
                ours(computerName(row.name))
            }
            facts.leaving?.let { leaving ->
                ours(AppWords.leaving(leaving, ::computer))
                ours(AppWords.leave(leaving.what))
                ours(AppWords.leavingStep(leaving, ::computer))
                ours(AppWords.leaveAnyway(leaving.step))
                ours(AppWords.lostTitle(leaving.what, ::computer))
                AppWords.lost(leaving.lost) { null }.forEach(::ours)
                AppWords.lost(leaving.lost) { "Juniper" }.forEach(::ours)
                ours(AppWords.onTheWay(leaving.lost) { "Juniper" })
                ours(AppWords.lostRecordings(leaving.lost.recordings))
            }
            facts.unfinished.forEach { ours(JoinWords.unfinished(it)) }
            facts.accountComputers?.rows?.forEach {
                ours(JoinWords.online(it))
                ours(JoinWords.confirmFirst(it))
                ours(JoinWords.showCodeOf(it.name))
            }
            facts.offer?.let { offer ->
                ours(BatchWords.offer(offer))
                ours(BatchWords.yes(offer))
                BatchWords.warnings(offer).forEach(::ours)
                for (row in offer.computers) {
                    ours(BatchWords.state(row.state))
                    ours(BatchWords.why(row, offer.from))
                }
            }
            facts.joining?.let { joining(if (it is JoinPage.EmailCode) it.copy(address = Address("ada@harbour.example")) else it) }
            for ((_, owed) in facts.done) if (owed is Owed.NoticeMuted) {
                ours(TapWords.mute(owed.scope))
                ours(TapWords.mute(owed.time))
            }
        }

        private fun joining(page: JoinPage) {
            ours(JoinWords.page(page))
            when (page) {
                is JoinPage.SignIn -> {
                    page.underWay?.let { ours(JoinWords.way(it)) }
                    page.trouble?.let { trouble -> ours { JoinWords.trouble(trouble, it, utc) } }
                }
                is JoinPage.EmailCode -> {
                    ours { JoinWords.code(page, it) }
                    page.trouble?.let { trouble -> ours { JoinWords.trouble(trouble, it, utc) } }
                }
                is JoinPage.WaitingForApproval -> ours(JoinWords.stopping(page.stopping))
                is JoinPage.Pairing -> ours(JoinWords.pairingNote(page))
                is JoinPage.Paired -> ours(JoinWords.proof(page.proof, ComputerName(page.name, null)))
                is JoinPage.PairingEnded -> {
                    ours(JoinWords.advice(page.why))
                    ours(JoinWords.again(page.again))
                }
                is JoinPage.Confirming -> ours(JoinWords.confirmingNote(page))
                is JoinPage.ConfirmingEnded -> {
                    ours(JoinWords.more(page.why))
                    ours(JoinWords.again(page.again))
                }
                is JoinPage.Joining, is JoinPage.NoComputer, JoinPage.Done -> {}
            }
        }

        override fun home(rows: List<HomeRow>, facts: HomeFacts) {
            rows.forEach(::row)
            ours(HomeWords.empty(facts, null))
            ours(HomeWords.offline(facts, null))
            ours(HomeWords.rooms(facts))
        }

        private fun row(row: HomeRow) {
            ours(fonsoName(row.name))
            ours { HomeWords.standing(row, it) }
            (row.standing as? Standing.Held)?.let { ours(ChatWords.held(it, row.name)) }
            row.quiet?.let { ours(HomeWords.quiet(it)) }
            ours(HomeWords.speech(row.speech))
            ours(HomeWords.lanes(row.lanes, row.name))
            (row.lanes as? io.cortexkit.alfonso.bridge.Lanes.Listed)?.lanes?.forEach { ours(HomeWords.lane(it)) }
            ours(HomeWords.notRead(row))
            ours(HomeWords.badge(row.badge))
            ours(HomeWords.unsent(row))
            row.reach?.let { reach -> ours { HomeWords.reach(reach, row.computer, it) } }
        }

        override fun bell(rows: List<NeedsRow>, facts: BellFacts) {
            rows.forEach(::needs)
            facts.silent.forEach { silent ->
                ours(BellWords.silent(silent, moment()))
                ours { now -> BellWords.silent(silent, now).let { Timed(it.text!!, it.changesAt) } }
            }
            BellTab.entries.forEach {
                ours(BellWords.tab(it, facts, isDeleted = false))
                ours(BellWords.empty(it, facts))
            }
            ours(BellWords.order(facts.order))
            facts.unreadable.forEach {
                ours(BellWords.unreadable(it))
                ours(BellWords.unreadableText(it))
            }
        }

        private fun needs(row: NeedsRow) {
            ours(BellWords.question(row))
            ours(BellWords.cantOpen(row))
            ours(BellWords.byline(row))
            ours(BellWords.group(row))
            ours(BellWords.worker(row))
            BellWords.marks(row).forEach(::ours)
            ours { BellWords.age(row, it) }
            ours { BellWords.end(row, it) }
        }

        override fun fonso(needs: List<NeedsRow>, lanes: List<LaneRow>, facts: FonsoFacts) {
            needs.forEach(::needs)
            facts.row?.let(::row)
            board(facts.board, lanes, facts.row)
            for (row in lanes) {
                ours(BoardWords.folded(row.lane))
                ours(BoardWords.finished(row.lane))
                ours(BoardWords.unreadableItems(row.lane))
                ours(BoardWords.running(row.lane))
                ours { BoardWords.later(row, it, utc) }
                for (item in row.lane.items) {
                    ours(BoardWords.bead(item.bead))
                    ours { BoardWords.meta(item.meta, it) }
                    // A name that isn't known begins with a small letter here, as on the iPhone.
                    item.chainEnd?.let { Finished.text(BoardWords.chainEnd(it, moment())) }
                }
            }
        }

        private fun board(board: BoardFacts, lanes: List<LaneRow>, row: HomeRow?) {
            ours(BoardWords.state(board, lanes.isNotEmpty(), row?.name, row?.computer))
            ours { BoardWords.age(board, it) }
            ours(BoardWords.unreadableLanes(board))
            ours(BoardWords.running(board.running))
        }

        override fun rooms(rooms: List<RoomLine>, facts: RoomListFacts, posts: RoomsFacts) {
            ours(RoomWords.empty(facts))
            for (line in rooms) {
                ours(RoomWords.part(line.part))
                when (val entry = line.room) {
                    is RoomEntry.Making -> ours(RoomWords.making(entry.making, line.computer))
                    is RoomEntry.Room -> {
                        val room = entry.room
                        ours(RoomWords.title(room.title))
                        ours(RoomWords.kind(room.kind))
                        ours(RoomWords.state(room.state))
                        room.fault?.let { ours(RoomWords.fault(it)) }
                        room.namesYou?.let { ours(RoomWords.namesYou(it)) }
                        room.unread?.let { ours(RoomWords.unread(it)) }
                        ours(RoomWords.spoken(room.namesYou, room.unread))
                    }
                }
            }
        }

        override fun room(rows: List<RoomPageRow>, facts: RoomPageFacts) {
            for (hasRows in listOf(true, false)) ours(RoomWords.note(facts, hasRows))
            ours(RoomWords.noRows(facts))
            ours(RoomWords.cantPost(facts))
            facts.goal?.let { ours(RoomWords.way(it.way)) }
            for (line in rows) when (line) {
                is RoomPageRow.Waits -> Unit // The core has already made these sentences.
                is RoomPageRow.There -> {
                    ours(RoomWords.agreement(line.agreement))
                    val shown = line.row.what
                    ours(RoomWords.row(shown))
                    if (shown is Shown.Unreadable) ours(RoomWords.author(shown.author))
                    if (shown is Shown.Post) roomPost(shown.post)
                }
            }
        }

        private fun roomPost(post: PostRow) {
            ours(RoomWords.author(post.author))
            ours(RoomWords.agreed(post))
            post.agreed.forEach { ours(RoomWords.agreed(it)) }
            post.answers?.let { ours(RoomWords.answered(it.post)) }
            ours(RoomWords.unreadableQuotes(post))
            ours(RoomWords.cut(post))
            ours(RoomWords.urgent(post))
            for (quote in post.quotes) {
                ours(RoomWords.quote(quote))
                if (quote is Quote.Answer) quote.form.forEach { ours(RoomWords.own(it)) }
            }
        }

        override fun details(work: List<WorkLine>, open: List<NeedsRow>, closed: List<ClosedLine>, events: List<EventLine>, facts: DetailsFacts) {
            open.forEach(::needs)
            facts.row?.let(::row)
            for (isEmpty in listOf(true, false)) ours { DetailsWords.note(facts, isEmpty, it) }
            for ((tab, list) in listOf(Tab.Work to facts.work.list, Tab.Asks to facts.closed, Tab.Timeline to facts.timeline)) {
                ours(DetailsWords.tab(tab))
                ours(DetailsWords.empty(tab, list, facts.work.chosen))
                ours(DetailsWords.older(tab, list.older))
                ours(DetailsWords.unreadable(list))
            }
            ours(DetailsWords.choice(facts.work.chosen))
            facts.work.kinds.forEach { ours(DetailsWords.choice(it.kind)) }
            facts.card?.let { card ->
                work(card.row)
                ours(DetailsWords.request(card.request))
                ours(DetailsWords.transcript(card))
            }
            for (line in work) {
                ours(DetailsWords.part(line.part))
                work(line.row)
            }
            for (line in closed) ours { DetailsWords.closed(line.ask, it, utc) }
            for (line in events) {
                ours(DetailsWords.happened(line.event.what))
                ours { utc.dayName(line.event.at, it) }
            }
        }

        private fun work(row: WorkRow) {
            ours(DetailsWords.kind(row.key.kind))
            ours { DetailsWords.doing(row, it, utc) }
            ours { DetailsWords.time(row.time, it) }
            (row.time as? WorkTime.Took)?.let { took -> ours { now -> DetailsWords.tookFromTo(took, now, utc) } }
            ours(DetailsWords.showRun(row))
            ours(DetailsWords.of(row))
            row.score?.let { ours(DetailsWords.score(it)) }
        }

        override fun chat(batch: Batch) {
            for (name in listOf("Juniper", null)) {
                for (hasRows in listOf(true, false)) ours(ChatWords.shows(batch.facts.shows, name, null, hasRows))
                ours(ChatWords.note(batch.facts, name, null))
            }
            ours(ChatWords.looking(batch.facts.looking))
            ours(ChatWords.below(batch.facts.below))
            for (change in batch.changes) when (change) {
                is Change.Put -> says(change.row.says)
                is Change.Replace -> says(change.row.says)
                is Change.Beside -> says(change.row.says)
                is Change.Remove, is Change.Words, is Change.Typed -> {}
            }
        }

        private fun says(says: Says) = when (says) {
            is Says.Person -> {
                ours(ChatWords.stands(says.person.stands))
                ours(ChatWords.takenBack(says.person))
            }
            is Says.Own -> {
                ours(says.own.takingBack?.let(ChatWords::takingBack))
            }
            is Says.Stretch -> {
                ours(ChatWords.failed(says.stretch))
                ours(ChatWords.tokens(says.stretch))
            }
            is Says.Now -> ours(ChatWords.now(says))
            is Says.Call -> ours(StepWords.state(says.call.state))
            is Says.Words, is Says.Aside, is Says.Thinking, is Says.Note, is Says.Arrivals, is Says.BetweenFonsos, is Says.Question,
            is Says.Answer, is Says.Changes, is Says.Pictures, is Says.Notice, is Says.VoiceCall -> {}
        }

        override fun picture(picture: PictureShows) {
            ours(DocumentWords.small(picture.small.shows, isVideo = picture.small.video != null))
        }

        override fun step(news: StepNews) {
            val step = news.step
            ours(StepWords.whole(step.whole))
            ours(StepWords.place(step))
            ours(StepWords.shortened(step))
            ours(StepWords.arguments(step))
            ours(StepWords.nothingGiven(step))
            ours(StepWords.state(step.row.state))
            ours(StepWords.first(step.first))
            ours(StepWords.noOutput(step))
            step.output?.let {
                ours(StepWords.output(it))
                ours(StepWords.earlier(it))
            }
            step.end?.let { ours(StepWords.end(it)) }
            news.copied?.let { ours(StepWords.copied(it)) }
            ours(StepWords.copy(news.file))
            news.pictures.forEach(::picture)
            for (line in news.lines.flatMap { it.lines.lines }) {
                ours(StepWords.line(line.what))
                ours(StepWords.cut(line))
                (line.what as? LineWhat.Head)?.let { ours(StepWords.changed(it.head)) }
            }
        }

        override fun search(news: SearchNews) {
            for (hasHits in listOf(true, false)) ours(ChatWords.finding(news.state, hasHits, null))
            for (hit in news.hits) {
                ours(ChatWords.speaker(hit.from, "Juniper"))
                ours { ChatWords.time(hit, it, utc) }
            }
        }

        override fun document(news: DocumentNews) {
            for (computer in listOf(ComputerName("studio", null), null)) {
                ours(DocumentWords.state(news.page, computer))
                ours(DocumentWords.newer(news.page, computer))
                ours(DocumentWords.sourceIsGone(news.page))
                news.page.web?.let { ours(DocumentWords.web(it.state, computer)) }
            }
            ours(StepWords.copy(news.copy))
            when (val state = news.page.state) {
                is DocumentState.Large -> ours(DocumentWords.kind(state.kind))
                is DocumentState.Ready -> ours(DocumentWords.kind(state.kind))
                is DocumentState.Leads, DocumentState.Loading, is DocumentState.Playing, DocumentState.BeingWritten, is DocumentState.Failed -> {}
            }
            (news.page.web?.state as? WebState.There)?.let {
                ours(DocumentWords.leftOut(it.page))
                ours(DocumentWords.detail(it.page, null))
            }
            ours(DocumentWords.detail(news.page, null))
            ours(DocumentWords.progress(news.page))
        }

        override fun notes(news: NotesNews) {
            for (computer in listOf(ComputerName("studio", null), null)) {
                ours(NoteWords.opened(news.opened, computer))
                ours(NoteWords.about(news.about, computer, news.about.lastCopy != null))
                ours(NoteWords.sending(news.bar, null, computer))
            }
            ours(NoteWords.kept(news.about.kept))
            news.about.notBegun?.let { ours(NoteWords.notBegun(it.second)) }
            ours(NoteWords.bar(news.bar))
            ours(NoteWords.unfinished(news.bar))
            (news.bar.way as? Way.Waits)?.let { ours(NoteWords.wayOut(it)) }
            ours(NoteWords.send(null))
            ours(NoteWords.goesAlong(null))
            for (note in news.rows.map { it.row }) {
                ours(NoteWords.kind(note.kind))
                ours(NoteWords.mark(note))
                ours(NoteWords.status(note))
                ours(NoteWords.inList(note, null))
                ours(NoteWords.wording(note))
                ours(NoteWords.spot(note.place))
                ours(NoteWords.author(note, null))
                ours { NoteWords.author(NoteWords.author(note, "Juniper"), note.at, it, utc) }
                note.problem?.let { ours(NoteWords.problem(it, null)) }
                note.answers.forEach { ours(NoteWords.author(it, "Juniper")) }
            }
            news.versions?.forEach(::version)
        }

        private fun version(version: Version) {
            ours { NoteWords.version(version, it, utc) }
            version.notes.forEach { ours(NoteWords.where(it.place)) }
        }

        override fun version(version: OpenVersion) {
            version(version.version)
            ours(NoteWords.shows(version.shows))
            ours(NoteWords.version(version.state, null))
            (version.state as? VersionIs.Rows)?.window?.rows?.forEach { ours(NoteWords.folded(it.`is`)) }
        }

        override fun account(facts: AccountFacts) {
            for (row in facts.section.rows) {
                ours(DeviceWords.title(row))
                (row as? DeviceRow.Card)?.row?.let { card ->
                    ours(DeviceWords.name(card.name))
                    ours { DeviceWords.silence(card.silence, card.who, it, utc) }
                }
            }
            ours(DeviceWords.check(facts.section.check))
            facts.arrival?.let { ours(DeviceWords.arrival(it)) }
            ours(DeviceWords.key(facts.approvals))
            facts.approvals.line?.let { ours(DeviceWords.setUp(it)) }
            facts.card?.second?.let(::device)
        }

        private fun device(page: DevicePage) {
            ours(DeviceWords.title(page))
            ours(DeviceWords.meaning(page))
            ours(DeviceWords.replaces(page))
            ours(DeviceWords.signedIn(page.signIn))
            page.system?.let { ours(DeviceWords.system(it)) }
            ours { DeviceWords.asked(page, it, utc) }
            page.silence?.let { silence -> ours { DeviceWords.silence(silence, page.who, it, utc) } }
            Button.entries.forEach { ours(DeviceWords.button(it, page.about)) }
            ours(DeviceWords.typing(page))
            (page.state as? DeviceState.Typing)?.let { ours(DeviceWords.entry(it.entry, page)) }
            ours(DeviceWords.noYes(page))
            ours(DeviceWords.state(page))
            page.line?.let { ours(DeviceWords.line(it)) }
        }

        override fun permissions(facts: PermissionsFacts) {
            val rows = when (val shown = facts.shown) {
                is PermissionsShown.Holder -> shown.page.rows
                is PermissionsShown.Search -> shown.found.found.flatMap { it.rows }
                is PermissionsShown.Holders, PermissionsShown.Question -> emptyList()
            }
            for (row in rows) for (place in row.places) ours(PermissionWords.says(place, row))
            when (val asking = facts.asking) {
                is Asking.Ask -> {
                    ours(PermissionWords.scroll(asking.question))
                    ours(PermissionWords.press(asking.question))
                }
                is Asking.Sign -> sheet(asking.sheet)
                else -> {}
            }
        }

        /** Pages of other areas have such a sheet, too. */
        private fun sheet(sheet: Sheet) {
            ours(PermissionWords.title(sheet))
            ours(PermissionWords.some(sheet))
            ours(PermissionWords.notSigned(sheet))
            PermissionWords.afterwards(sheet).forEach(::ours)
            for (part in sheet.parts) ours { PermissionWords.where(part, it, utc) }
        }

        override fun share(facts: ShareFacts) {
            ours(facts.sent?.to?.let(ShareWords::whereItIs))
            facts.sent?.to?.forEach { (_, became) ->
                for (name in listOf("Juniper", null)) {
                    ours(ShareWords.became(became, name))
                    ours(ShareWords.row(became, name))
                    if (became is Became.Refused) ours(ShareWords.notSent(say(R.string.app_name)))
                }
            }
        }

        override fun prompt(prompt: Prompt) = ours(PromptWords.prompt(prompt))

        override fun question(page: io.cortexkit.alfonso.bridge.question.Page) {
            ours(QuestionWords.title(page))
            ours(QuestionWords.state(page))
            ours(QuestionWords.moving(page))
            ours(QuestionWords.askBackTitle(page))
            ours(QuestionWords.parking(page, isFormOpen = true))
            ours(QuestionWords.parking(page, isFormOpen = false))
            page.about?.let { about ->
                ours(QuestionWords.question(about))
                QuestionWords.marks(about).forEach(::ours)
                ours(QuestionWords.stops(page))
                ours { QuestionWords.age(about, it) }
                for (attachment in about.attachments) {
                    ours(QuestionWords.attachment(attachment))
                    ours(QuestionWords.cantOpen(attachment))
                }
            }
            page.kept?.let { kept -> ours { QuestionWords.kept(kept, it) } }
            page.silence?.let { silence ->
                ours { QuestionWords.silence(silence, it) }
                ours(QuestionWords.silenceOfAForm(silence))
            }
            page.answering?.let { answering ->
                ours(QuestionWords.cannot(answering))
                if (answering is Answering.Plain) for (option in answering.options) ours(QuestionWords.armed(option.leaves))
                if (answering is Answering.Form) {
                    ours(QuestionWords.earlier(answering))
                    answering.earlier.forEach(::round)
                    for (question in answering.questions) {
                        ours(QuestionWords.newer(question.field))
                        question.problem?.let { ours(QuestionWords.problem(it, page.computer)) }
                    }
                }
            }
            for (entry in page.thread) {
                ours(QuestionWords.speaker(entry.who, page.who?.fonso?.name))
                entry.way?.let { ours(QuestionWords.way(it, page.who?.fonso?.name, moment(), utc)) }
                QuestionWords.time(entry, utc)
            }
            What.entries.forEach { ours(QuestionWords.cant(it, page)) }
            page.armed?.let { ours(QuestionWords.armed(it)) }
            page.notice?.let {
                ours(QuestionWords.notice(it, isForm = true, page.computer, page.who?.fonso?.name))
                ours(QuestionWords.notice(it, isForm = false, page.computer, null))
            }
            page.sending?.let { ours(QuestionWords.sending(it, page.who?.fonso?.name)) }
            page.document?.let {
                QuestionWords.document(it).forEach(::ours)
                ours(QuestionWords.along(it.along))
                ours(QuestionWords.alongProblem(it.along, page.computer))
                ours(QuestionWords.send(it.along, isForm = false))
            }
            for (photos in listOfNotNull(page.answerPhotos, page.backPhotos)) {
                (photos.canAdd as? CanAdd.No)?.let { ours(QuestionWords.photo(it.why)) }
                photos.photos.forEach { photo -> photo.problem?.let { ours(QuestionWords.photo(it, page.computer)) } }
            }
            page.proposal?.let { proposal(it, page) }
            page.ownWords.forEach { ours(QuestionWords.ownWords(it.what)) }
            val settled = (page.state as? State.Settled)?.settled
            val answer = when (settled) {
                is Settled.Answered -> settled.answer
                is Settled.WentAhead -> settled.answer
                is Settled.Dismissed, is Settled.Canceled, null -> null
            }
            (answer as? RecordedWhole.Rounds)?.rounds?.forEach(::round)
        }

        private fun round(round: Round) = round.items.forEach { item ->
            QuestionWords.answer(item.answer).forEach(::ours)
            item.by?.let { ours(QuestionWords.chosenBy(it)) }
        }

        private fun proposal(page: ProposalPage, on: io.cortexkit.alfonso.bridge.question.Page) {
            val head = on.who?.fonso?.name
            ours(HiringWords.title(page.proposed, head))
            ours(HiringWords.reason(head))
            ours(HiringWords.yes(page.proposed))
            ours(HiringWords.tellWhy(head))
            ours(HiringWords.ended(page, on.computer))
            when (val proposed = page.proposed) {
                is Proposed.Hire -> {
                    val hire = proposed.toHire
                    ours(HiringWords.place(hire))
                    ours(HiringWords.reportsTo(hire.reportsTo?.name))
                    ours(HiringWords.knownAs(hire))
                    ours(HiringWords.changes(hire))
                    ours(HiringWords.changed(hire))
                    hire.changes.forEach { ours(HiringWords.change(it)) }
                    ours(HiringWords.runner(hire))
                    ours(HiringWords.model(hire))
                    ours(HiringWords.cannot(hire, on.computer))
                    hire.persona?.let { persona ->
                        ours(HiringWords.persona(persona, hire, head))
                        if (persona is PersonaShown.Written) {
                            ours(HiringWords.basedOn(persona.written))
                            ours(HiringWords.brings(persona.written.parts))
                        }
                    }
                }
                is Proposed.Retire -> {
                    ours(HiringWords.place(proposed.toRetire))
                    ours(HiringWords.retiring(proposed.toRetire))
                }
            }
        }

        /** The titles of a transfer and of a program that gets a password come from the shared rules alone. SharedApprovalTest checks them. */
        private fun onlySharedWordsNameIt(facts: Facts) = when (facts) {
            is Facts.RecoveryTransfer -> true
            is Facts.SecretUse -> facts.secretUse.requests.mapNotNull { it.says }.firstOrNull()?.wants is Wants.Program
            else -> false
        }

        private fun signed(signed: Signed) {
            val studio = ComputerName("studio", null)
            for (computer in listOf(studio, null)) {
                signed.facts?.takeUnless(::onlySharedWordsNameIt)?.let { ours(SignedWords.title(it, computer)) }
                signed.noYes?.let { ours(SignedWords.noYes(it, signed, computer)) }
            }
            signed.onlyNo.forEach { ours(SignedWords.onlyNo(it)) }
            signed.things.forEach { ours(SignedWords.switch(it)) }
            for (choice in signed.lengths) {
                choice.lasts?.let { lasts -> ours { SignedWords.lasts(lasts, it, utc) } }
                ours(SignedWords.reach(choice.reach, null, studio))
                ours(SignedWords.workers(choice))
            }
            signed.yes?.let { yes ->
                ours(SignedWords.yes(yes, signed))
                signed.facts?.let { ours(SignedWords.lastsLong(yes, it)) }
            }
            when (val facts = signed.facts) {
                null, is Facts.RecoveryTransfer -> {}
                is Facts.Permission -> permission(facts.permission)
                is Facts.Permissions -> facts.permissions.forEach(::permission)
                is Facts.Settings -> settings(facts.settings)
                is Facts.Install -> {
                    val install = facts.install
                    ours(SignedWords.explanation(facts))
                    ours(SignedWords.runsOn(install, null, studio))
                    ours(SignedWords.version(install))
                    install.permissions.forEach { permission(it.permission) }
                    for (request in install.requests) {
                        ours(SignedWords.wants(request.wants).label)
                        ours(SignedWords.methods(request.methods))
                        destination(request.goesTo)
                    }
                }
                is Facts.SecretUse -> {
                    ours(SignedWords.explanation(facts))
                    for (use in facts.secretUse.requests.mapNotNull { it.says }) {
                        ours(SignedWords.askerNote(use.asks))
                        ours(SignedWords.covers(use))
                        ours(SignedWords.askedFrom(use, null))
                        ours(SignedWords.why(use.asks))
                        ours(SignedWords.expects(use.asks))
                        when (val wants = use.wants) {
                            is Wants.Secret -> destination(wants.goesTo)
                            is Wants.Sudo -> ours(SignedWords.undoable(wants.undoable, use.asks))
                            is Wants.Program -> ours(SignedWords.undoable(wants.undoable, use.asks))
                            is Wants.Ssh -> {}
                        }
                    }
                }
                is Facts.VaultAccess -> {
                    ours(SignedWords.explanation(facts))
                    ours(SignedWords.askedName(facts.vaultAccess))
                    when (val change = facts.vaultAccess.change) {
                        is VaultChange.TakesIn -> change.gets.forEach { ours(SignedWords.grant(it)) }
                        is VaultChange.Gives -> ours(SignedWords.grant(change.grant))
                    }
                }
            }
        }

        private fun permission(permission: SignedPermission) {
            for (row in permission.rows) {
                ours(SignedWords.holder(row.holder))
                ours(SignedWords.subject(row.subject.kind))
                ours(SignedWords.name(row.subject.name))
                row.subject.destination?.let(::destination)
                row.resource?.let { ours(SignedWords.resource(it.kind)) }
                row.abilities.forEach { ours(SignedWords.effect(it.effect)) }
                ours(SignedWords.methods(row.methods))
            }
        }

        private fun destination(destination: Destination) {
            ours(SignedWords.destination(destination).label)
            ours(SignedWords.keyPlace(destination))
        }

        private fun settings(settings: Settings) {
            val studio = ComputerName("studio", null)
            for (change in settings.changes) {
                ours(partName(change.moduleId))
                SettingsWords.values(change).toList().forEach(::ours)
                ours(SettingsWords.source(change.oldSource))
                ours(SettingsWords.source(change.newSource))
                ours(SettingsWords.applies(change, studio))
            }
            settings.effect?.let { effect ->
                SettingsWords.effect(effect).forEach(::ours)
                for (one in effect.modules) SettingsWords.effect(one, studio).forEach(::ours)
                for (program in effect.programs) {
                    ours(SettingsWords.program(program.approvedThen))
                    ours(SettingsWords.program(program.onDiskNow))
                }
            }
            for (policy in settings.policies) {
                ours(SettingsWords.policy(policy))
                ours(SettingsWords.policyNote(policy))
                val entries = when (policy) {
                    is Policy.Declaration -> policy.entries
                    is Policy.OwnSettings -> policy.entries.orEmpty()
                    is Policy.ReviewedProgram, is Policy.LayerFile -> emptyList()
                }
                for (entry in entries) {
                    ours(SettingsWords.entry(entry))
                    SettingsWords.values(entry).toList().forEach(::ours)
                }
            }
            for (start in settings.starts) {
                ours(SettingsWords.start(start))
                for (program in start.programs) (SettingsWords.program(program.old) + SettingsWords.program(program.new)).forEach(::ours)
            }
            for (file in settings.files) {
                ours(SettingsWords.file(file))
                ours(SettingsWords.scope(file.scope))
            }
            settings.safetyLevel?.let { ours(SettingsWords.safetyLevel(it)) }
            settings.replaces?.let { ours(SettingsWords.replaces(it, studio)) }
        }

        override fun approval(page: io.cortexkit.alfonso.bridge.approval.Page) {
            ours(ApprovalWords.title(page.who))
            ours(ApprovalWords.work(page.who))
            ours(ApprovalWords.lookalikes(page))
            ours(ApprovalWords.place(page.place))
            ours(ApprovalWords.askedOn(page.place))
            ours(ApprovalWords.state(page))
            (page.state as? CardState.Settled)?.let { ours(ApprovalWords.replaced(it.settled)) }
            ours { ApprovalWords.end(page.end, it) }
            ours { ApprovalWords.continueUntil(page, it) }
            ours(ApprovalWords.silence(page.silence))
            for (choosing in page.sections) {
                ours(ApprovalWords.limit(choosing.section))
                ours(ApprovalWords.missing(choosing))
            }
            for (offer in page.options) {
                ours(ApprovalWords.hint(offer))
                offer.pale?.let { ours(ApprovalWords.pale(it, page)) }
                offer.signs?.choice?.let(::forGood)
            }
            page.ticksAllow?.let { ticks ->
                ours(ApprovalWords.ticks(ticks))
                (ticks as? TicksAllow.These)?.permissions?.forEach(::forGood)
            }
            page.onlyDecline?.let { ours(ApprovalWords.onlyDecline(it, page.who)) }
            page.line?.let { ours(ApprovalWords.line(it, page)) }
            page.text?.let {
                ours(ApprovalWords.textLabel(it))
                ours(ApprovalWords.text(it))
            }
            page.programs?.let { ours(ApprovalWords.programs(it.are)) }
            page.signed?.let(::signed)
            ours(ApprovalWords.signIn(page))
            page.what?.let { what ->
                ours(ApprovalWords.question(what.kind))
                ours(ApprovalWords.warning(what.kind))
                what.command?.let { ours(ApprovalWords.keepsRunning(it)) }
                what.source?.let { ours(ApprovalWords.source(it)) }
            }
        }

        private fun forGood(permission: ForGood) {
            ours { ApprovalWords.forGood(permission, it, utc) }
            for (areAll in listOf(true, false)) ours(ApprovalWords.computers(permission, areAll))
        }

        override fun checkFor(check: CheckFor) = ours(VerifyWords.check(check))
        override fun checkToRun(title: String) = ours(VerifyWords.checkToRun(title))

        override fun end(end: End) {
            ours(TapWords.end(end, null, null))
            ours(TapWords.end(end, ComputerName("studio", "4f1c"), "Juniper"))
        }

        override fun check(check: Check) {
            // The line of Android's own page can begin with a small letter when nobody is named.
            Finished.text(ApprovalWords.checkLine(check))
            ours(ApprovalWords.checkTitle(check))
        }

        override fun commands(facts: CommandsFacts) = on("commands") {
            val words = CommandWords("Juniper", ComputerName("studio", null))
            val page = facts.page
            page.list.forEach { ours(words.service(it.key)) }
            page.openRun?.let { ours(words.openRun(it)) }
            page.summary?.let { summary ->
                headed { words.summary(summary, it, utc) }
                ours { words.line(summary, it, utc) }
                ours(words.progress(summary))
                ours(words.closing(summary))
            }
            page.end?.let { end ->
                ours(words.ended(end))
                end.facts.forEach { ours(words.fact(it)) }
                end.opens?.let { ours(words.opens(it.kind)) }
            }
            page.card?.let { card ->
                ours(words.run(card))
                ours(words.runShort(card))
                ours(words.preview(card))
                ours(words.joins(card))
                card.rows.forEach { ours(words.value(it)) }
                card.notice?.let { ours(words.notice(it, card.key)) }
                card.doing?.let { doing ->
                    headed { words.doing(doing, it, utc) }
                    (doing as? Doing.Summarizes)?.summary?.let { ours(words.progress(it)) }
                }
                card.preview.shown?.let { shown ->
                    shown.facts.forEach { ours(words.fact(it)) }
                    shown.figure?.let { ours(words.figure(it)) }
                    shown.table?.rows?.forEach { row -> row.cells.forEach { ours(words.fact(it)) } }
                }
            }
        }

        override fun makeup(page: MakeupPage) = on("makeup") {
            for (words in listOf(MakeupWords(page.fonso.name, page.computer?.name), MakeupWords(null, null))) {
                ours(words.title())
                ours(words.persona(page.persona))
                ours(words.personaChange(page.personaChange))
                ours(words.available())
                ours(words.howItGetsIt())
                ours(words.noTool())
                Use.entries.forEach { ours(words.use(it)) }
                ToolWay.entries.forEach {
                    ours(words.way(it))
                    ours(words.meaning(it))
                }
                page.summary?.let { ours(words.summary(it)) }
                page.frame?.let { frame ->
                    frame.tabs.forEach { ours(words.tab(it)) }
                    ours { words.above(frame, it, utc) }
                }
                page.rows?.let { rows ->
                    ours(words.tab(rows.tab))
                    for (line in rows.lines) makeup(words, line.key, line.row, rows.tab)
                }
                page.tool?.page?.let { tool ->
                    words.tool(tool.row).forEach(::ours)
                    ours(words.how(tool))
                    tool.services.forEach { ours(words.servedBy(it.first)) }
                    tool.clash?.let { ours(words.clash(it)) }
                }
                page.bar?.let { bar ->
                    ours(words.changes(bar))
                    ours(words.save(bar))
                    ours(words.discard(bar))
                    bar.hold?.let { ours(words.hold(it)) }
                    bar.cantSave.forEach { ours(words.cantSave(it)) }
                    ours(words.endsElsewhere(bar))
                    bar.said.forEach { ours(words.said(it)) }
                }
            }
        }

        private fun makeup(words: MakeupWords, key: MakeupKey, row: MakeupRow, tab: io.cortexkit.alfonso.bridge.makeup.Tab) {
            if (key is MakeupKey.Group) {
                ours(words.heading(key.group))
                words.hints(key.group).forEach(::ours)
                if (row is MakeupRow.Group) ours(words.number(key.group, row))
            }
            when (row) {
                // Its name comes from its card, with the words of the automations.
                is MakeupRow.Running -> {}
                // It's looked at above, together with its key.
                is MakeupRow.Group -> {}
                is MakeupRow.Remark -> ours(words.remark(row.remark, tab))
                is MakeupRow.Source -> ours(words.source(row.silentSource))
                is MakeupRow.Tool -> words.tool(row.toolRow).forEach(::ours)
                is MakeupRow.Flow -> {
                    words.flow(row.flowRow).forEach(::ours)
                    ours(words.active(row.flowRow))
                }
                is MakeupRow.Skill -> {
                    for (persona in listOf("SWE head", null)) words.skill(row.skillRow, persona).forEach(::ours)
                    row.skillRow.confirm?.let { ours(words.confirm(it)) }
                    ours(words.reset(row.skillRow))
                }
                is MakeupRow.Role -> {
                    ours(words.job(row.role.job))
                    words.role(row.role).forEach(::ours)
                }
                is MakeupRow.Plugin -> words.plugin(row.pluginRow).forEach(::ours)
                is MakeupRow.Ability -> {
                    ours(words.about(row.abilityRow))
                    words.ability(row.abilityRow).forEach(::ours)
                }
                is MakeupRow.Section -> ours(words.limit(row.sectionRow))
                is MakeupRow.Choice -> {}
                is MakeupRow.Memory -> words.memory(row.memory).let { (name, text) ->
                    ours(name)
                    ours(text)
                }
            }
        }

        override fun shells(page: ShellsPage) = on("shells") {
            for (fonso in listOf("Juniper", null)) {
                ours(ShellsWords.note(page.list, page.computer, fonso))
                page.list?.let { list ->
                    ours(ShellsWords.choice(list.choice))
                    ours(ShellsWords.cut(list))
                    list.rows.forEach { shell(it, page, fonso) }
                }
            }
            page.shell?.let { shell ->
                shell(shell.row, page, "Juniper")
                ours { ShellsWords.head(shell.row, it, utc) }
                ours { ShellsWords.end(shell.row, it, utc) }
                ours(ShellsWords.commandCut(shell))
                ours(ShellsWords.noOutput(shell, page.computer))
                shell.output?.let {
                    ours(ShellsWords.output(it, shell.row.how))
                    ours(ShellsWords.earlier(it))
                }
                ours(ShellsWords.stop(shell.stop, page.computer, "Juniper"))
                shell.said?.let { ours(ShellsWords.said(it, page.computer)) }
            }
            page.lines?.lines?.lines?.forEach {
                ours(StepWords.line(it.what))
                ours(StepWords.cut(it))
            }
            (page.taken?.what as? WholeOutput.Copied)?.let { ours(StepWords.copied(it.copied)) }
        }

        private fun shell(row: ShellRow, page: ShellsPage, fonso: String?) {
            for (seconds in listOf(true, false)) ours { ShellsWords.how(row.how, it, seconds) }
            ours(ShellsWords.who(row.who, fonso, null))
            ours(ShellsWords.place(row.place, page.computer))
        }

        override fun context(page: ContextPage) = on("context") {
            ours(ContextWords.missing(page))
            when (val shown = page.shown) {
                is ContextShown.Panel -> ours(ContextWords.fills(shown.panelFills))
                is ContextShown.Tab -> {
                    val facts = shown.contextTab.facts
                    ours { ContextWords.steps(page, shown.contextTab, it, utc) }
                    ours(ContextWords.older(facts.older, page.on?.name))
                    ours(ContextWords.hole())
                    ContextWords.leftOut(facts).forEach(::ours)
                    ours(ContextWords.old(facts))
                    ours(ContextWords.cacheRead())
                    ours(ContextWords.busts(facts.cache))
                    ours(ContextWords.steps(facts.cache))
                    facts.cache.read?.let { ours(ContextWords.share(it)) }
                    facts.summary?.let { summary ->
                        headed { ContextWords.summary(summary, it, utc) }
                        ours(ContextWords.progress(summary))
                    }
                    ours(ContextWords.fills(facts.fills))
                    (facts.fills as? Fills.Measured)?.breakdown?.let { breakdown ->
                        ours(ContextWords.total(breakdown))
                        ours { ContextWords.note(breakdown, it, utc) }
                        ours(ContextWords.past(breakdown.isPastTheWindow))
                        breakdown.stretches.forEach { ours(ContextWords.part(it.part)) }
                        breakdown.parts.forEach {
                            ours(ContextWords.part(it))
                            ours(ContextWords.size(it))
                        }
                    }
                    shown.contextTab.steps.flatMap { it.steps }.forEach(::contextStep)
                }
            }
        }

        private fun contextStep(step: ContextStep) {
            ours(ContextWords.verdict(step.verdict))
            ours(ContextWords.kept(step))
            ours(ContextWords.figures(step))
            ContextWords.notes(step).forEach(::ours)
        }

        override fun project(page: ProjectPage) = Unit


        override fun profile(page: ProfilePage) = on("profile") {
            val words = ProfileWords(::computer)
            words.notes(page.its).forEach(::ours)
            page.its.lines?.let { lines ->
                for (line in listOf(lines.name, lines.called, lines.pronouns)) ours(words.value(line))
                ours(words.zone(lines.timeZone))
                ours(words.value(lines.technical))
                ours(words.value(lines.replyLength))
                ours(words.known(lines))
            }
            page.its.saved?.let {
                ours(words.row(it.what))
                ours(words.saved(it.end))
            }
            page.known?.let { known ->
                words.notes(known).forEach(::ours)
                for (place in known.places) {
                    ours(words.place(place))
                    ours(words.kind(place.scope.kind))
                    ours(words.value(place.text))
                    place.locked?.let { ours(words.locked(it)) }
                }
            }
        }

        /** The core has all of its sentences. */
        override fun folders(page: FoldersPage) = Unit

        override fun reach(page: ReachPage) = on("reach") {
            val words = ReachWords(page)
            ours(words.footer())
            ours(words.nothing())
            ours { words.reading(it, utc) }
            page.its.services?.forEach {
                ours(words.service(it))
                ours(words.stands(it.stands))
            }
            page.service?.let { service ->
                service.title?.let { ours(words.name(it)) }
                ours(words.gone(service.isGone))
                ours(words.unreadable(service.reading))
                service.groups.forEach { ours(words.stands(it.stands)) }
            }
            for (thing in page.service?.things.orEmpty() + page.group?.things.orEmpty()) {
                ours(words.name(thing.title))
                ours(words.stands(thing))
                ours(words.because(thing))
            }
        }

        override fun run(page: RunPage) = on("run") {
            ours(RunWords.note(page))
            page.shown?.let { shown ->
                ours(RunWords.title(shown))
                ours { RunWords.whole(shown.whole, page.stands, it) }
                ours(RunWords.cut(shown.whole))
                for (card in shown.picture.cards) {
                    ours(RunWords.name(card))
                    ours(RunWords.model(card))
                    ours { RunWords.status(card, it) }
                    ours { RunWords.spokenStatus(card, it, utc) }
                    ours(RunWords.detail(card))
                    ours(RunWords.why(card))
                    ours(RunWords.after(card, shown.picture))
                    ours(RunWords.opens(card))
                }
            }
        }

        override fun hiring(page: io.cortexkit.alfonso.bridge.features.HiringPage) = on("hiring") {
            LastPageSamples.hiring(sink, page)
        }

        override fun setup(page: io.cortexkit.alfonso.bridge.features.SetupPage) = on("setup") {
            LastPageSamples.setup(sink, page)
        }

        override fun recovery(page: io.cortexkit.alfonso.bridge.features.RecoveryPage) = on("recovery") {
            LastPageSamples.recovery(sink, page)
        }

        private val sink = object : LastPageSamples.Sink {
            override fun sentence(s: Sentence?) = ours(s)
            override fun line(l: Line?) = ours(l)
            override fun heading(h: Heading?) = ours(h)
            override fun timedFn(f: (Long) -> Timed?) = ours(f)
        }

        override fun programs(page: ProgramsPage) = on("programs") {
            val names = page.computers.toMap()
            for ((_, card) in page.cards) {
                val words = ProgramWords(names[card.line.computer])
                ours(words.card(card))
                ours(words.cardReason(card))
                program(card.line, words)
            }
            for (needs in page.signIns) needs.needs.lines.forEach { program(it, ProgramWords(names[it.computer])) }
            page.sheet?.let { sheet ->
                val words = ProgramWords(names[sheet.computer])
                ours(words.title(sheet))
                words.text(sheet).forEach(::ours)
                ours(words.termsApply(sheet.program))
                ours(words.terms(sheet.program))
                ours(words.reason(sheet))
                sheet.buttons.forEach { ours(words.button(it)) }
            }
        }

        private fun program(line: ProgramLine, words: ProgramWords) {
            ours(words.line(line))
            ours(words.lineReason(line))
            line.button?.let { ours(words.open(it)) }
            line.noInstall?.let { ours(words.noInstall(it, line.program)) }
        }

        override fun catalog(page: CatalogPage) = Unit

        override fun connections(page: ConnectionsPage) = on("connections") {
            ConnectionWords.titleAll().let(::ours)
            ConnectionWords.whatFonsosHeading().let(::ours)
            ConnectionWords.rulesHeading().let(::ours)
            ConnectionWords.addRuleLabel().let(::ours)
            ConnectionWords.doneHeading().let(::ours)
            ConnectionWords.seeAllLabel().let(::ours)
            ConnectionWords.usesFooter().let(::ours)
            ConnectionWords.sheetTitle().let(::ours)
            ConnectionWords.whoLabel().let(::ours)
            ConnectionWords.whatLabel().let(::ours)
            ConnectionWords.toLabel().let(::ours)
            ConnectionWords.ruleHeading().let(::ours)
            ConnectionWords.tryAgain().let(::ours)
            page.list.rows.forEach { row ->
                ours(ConnectionWords.titleLine(row.title))
                ours(ConnectionWords.state(row.state, row.computer))
                ours(ConnectionWords.startError(row.startError))
                ours(ConnectionWords.startErrorVariable(row.startError))
                ours(ConnectionWords.waitingTools(row.waitingTools))
                ours(ConnectionWords.needsAccessLine(row.needsAccess))
            }
            page.list.notes.forEach { ours(ConnectionWords.note(it)) }
            ours(ConnectionWords.empty(page.list))
            ours(ConnectionWords.reading(page.list))
            ConnectionWords.noComputersLabel().let(::ours)
            page.one?.let { one ->
                ours(ConnectionWords.standing(one.standing, one.computer))
                ours(ConnectionWords.onComputerLabel(one.computer, one.namesComputer))
                one.facts?.let { facts ->
                    ours(ConnectionWords.factsState(facts, one.computer))
                    ours(ConnectionWords.titleLine(facts.title))
                    ours(ConnectionWords.startError(facts.startError))
                    ours(ConnectionWords.problem(facts))
                    ours(ConnectionWords.toolCounts(facts.tools))
                    ours(ConnectionWords.askForAccessLabel(facts.askForAccess))
                    ours(ConnectionWords.askForAccessNote(facts.askForAccess))
                    ours(ConnectionWords.needsAccessTitle(facts.needsAccess))
                    facts.needsAccess?.let { na ->
                        ConnectionWords.needsAccessItems(na).forEach(::ours)
                        ours(ConnectionWords.signInOn(one.computer))
                    }
                    facts.lacksAccess?.let { lacks ->
                        ConnectionWords.lacksAccessLines(lacks, "Gmail", one.computer).forEach(::ours)
                        ConnectionWords.lacksAccessItems(lacks).forEach(::ours)
                    }
                    ours(ConnectionWords.enabledFor(facts.enabledFor))
                }
                ours(ConnectionWords.policiesPart(one.policies))
                (one.policies as? PartOfPolicies.Is)?.value?.let { policies ->
                    ConnectionWords.policiesNotes(policies).forEach(::ours)
                    policies.settings.forEach { setting ->
                        ours(ConnectionWords.settingName(setting.name))
                        ours(ConnectionWords.settingNow(setting.now))
                        ours(ConnectionWords.settingOrigin(setting))
                        setting.choices.forEach { choice ->
                            ours(ConnectionWords.settingChoiceLabel(choice))
                            ours(ConnectionWords.settingChoiceNote(choice))
                        }
                    }
                    policies.rules.forEach { rule -> ruleWords(rule) }
                }
                one.sandbox?.let { sandbox ->
                    ours(ConnectionWords.sandboxPart(sandbox))
                    (sandbox as? PartOfSandbox.Is)?.value?.let { sb ->
                        ours(ConnectionWords.sandboxHeading(one.computer))
                        ours(ConnectionWords.sandboxChangeNote(one.computer))
                        ours(ConnectionWords.accessTitle(sb.access))
                        ConnectionWords.accessDetails(sb, one.computer).forEach(::ours)
                        ConnectionWords.sandboxFolders(sb).forEach(::ours)
                        ours(ConnectionWords.workingFolderLine(sb))
                        ours(ConnectionWords.workingFolderLabel())
                        ours(ConnectionWords.serverState(sb.server, one.computer))
                    }
                }
                one.change?.let { change ->
                    ours(ConnectionWords.change(change, one.computer))
                    ours(ConnectionWords.changeKind(change.kind))
                    ours(ConnectionWords.changeState(change.state, computer = one.computer))
                }
                one.uses.forEach { useRow ->
                    ConnectionWords.useTitleLines(useRow).forEach(::ours)
                    ConnectionWords.useSubtitleLines(useRow).forEach(::ours)
                    ours(ConnectionWords.useVerdict(useRow))
                }
                ConnectionWords.usesNotes(one.usesState).forEach(::ours)
            }
            page.tools?.let { tp ->
                ours(ConnectionWords.toolsPart(tp.tools))
                (tp.tools as? PartOfTools.Is)?.value?.let { tools ->
                    ours(ConnectionWords.listing(tools.listing))
                    ours(ConnectionWords.toolsIntro(tools))
                    ours(ConnectionWords.toolsUnreadable(tools.unreadable))
                    tools.waiting.forEach(::toolRow)
                    tools.others.forEach(::toolRow)
                    ours(ConnectionWords.approveBlock(tools.approve))
                    ours(ConnectionWords.approveButton(tools.approve))
                }
                tp.change?.let { ours(ConnectionWords.change(it, null)) }
            }
            page.onlyHere?.let { only -> ours { now -> ConnectionWords.onlyHere(only, now, utc) } }
            page.sharing?.let { ours(ConnectionWords.sharing(it)) }
            page.ruleSheet?.let { asked ->
                ours(ConnectionWords.signButton())
                ours(ConnectionWords.signing(asked.takesATap))
            }
            page.draft?.let { draft ->
                ours(ConnectionWords.missing(draft.missing))
                ours(ConnectionWords.clearFirst(draft.clearFirst))
                ours(ConnectionWords.fieldTitle(draft.kind))
                draft.kind?.let { k -> ours(ConnectionWords.domainTitle(k)) }
                ours(ConnectionWords.draftEffect(draft.effect))
                draft.who?.let { w -> ours(ConnectionWords.whoLine(w)) }
                draft.whoChoices.forEach { w -> ours(ConnectionWords.whoLine(w)) }
                draft.actionChoices.forEach { ac -> ours(ConnectionWords.actionChoiceLine(ac)) }
                ours(ConnectionWords.draftPreview(draft, "Gmail"))
                draft.rule?.let { r -> behind(ConnectionWords.preview(r, "Gmail")) }
                ours(ConnectionWords.addRuleButton())
                draft.state?.let { cs -> ours(ConnectionWords.changeState(cs, addingRule = true, targetKind = draft.kind)) }
            }
            page.history?.let { hp ->
                ConnectionWords.historyNotes(hp).forEach(::ours)
                hp.items.forEach { item ->
                    ours(ConnectionWords.historyMore(item))
                    if (item is io.cortexkit.alfonso.bridge.connections.HistoryItem.Use) {
                        ConnectionWords.useTitleLines(item.useRow).forEach(::ours)
                        ConnectionWords.useSubtitleLines(item.useRow).forEach(::ours)
                    }
                }
            }
            page.oneUse?.let { use ->
                ours(ConnectionWords.useEnding(use))
                ours(ConnectionWords.ending(use.ending))
                ours(ConnectionWords.refusedBecause(use.row.because))
                use.targets.forEach { target ->
                    ours(ConnectionWords.targetLine(target))
                    ours(ConnectionWords.targetKindLabel(target.kind))
                    ConnectionWords.byRuleLines(target.byRule).forEach(::ours)
                }
                ConnectionWords.byRuleLines(use.byRule).forEach(::ours)
                ours(ConnectionWords.useCodeLine(use))
                ours(ConnectionWords.refusalCodeLabel())
            }
        }

        private fun ruleWords(rule: io.cortexkit.alfonso.bridge.connections.RuleRow) {
            ours(ConnectionWords.whoLine(rule.who))
            ours(ConnectionWords.actionLine(rule.action))
            ours(ConnectionWords.reachLine(rule.reach))
            ours(ConnectionWords.ruleReachLine(rule))
            ours(ConnectionWords.ruleEffect(rule.effect))
            ConnectionWords.ruleNotes(rule).forEach(::ours)
            ours(ConnectionWords.removalOffer(rule.removal))
            ours(ConnectionWords.removalNote(rule.removal))
        }

        private fun toolRow(row: io.cortexkit.alfonso.bridge.connections.ToolRow) {
            ours(ConnectionWords.toolLabel(row.label))
            ours(ConnectionWords.toolName(row))
            ours(ConnectionWords.toolDescription(row))
            ours(ConnectionWords.toolNote(row))
            ours(ConnectionWords.toolStanding(row.standing))
            ours(ConnectionWords.toolSwitch(row.switch))
            ours(ConnectionWords.toolSwitchNote(row))
        }

        override fun fields(facts: FieldsFacts) = on("voice") {
            VoiceWords.buttonLabel().let(::ours)
            VoiceWords.dictateLabel().let(::ours)
            VoiceWords.releaseToCancel().let(::ours)
            VoiceWords.micOff().let(::ours)
            VoiceWords.settingsLabel().let(::ours)
            VoiceWords.okLabel().let(::ours)
            VoiceWords.holdInCall().let(::ours)
            VoiceWords.holdMicBusy().let(::ours)
            VoiceWords.holdNoSpace().let(::ours)
            val rid = io.cortexkit.alfonso.bridge.voice.RecordingId("r1")
            listOf(NotBegun.Records(rid), NotBegun.StripStands(rid), NotBegun.IdInUse)
                .forEach { why -> ours(VoiceWords.notBegun(why)) }
            facts.fields.forEach { field ->
                ours(VoiceWords.stripText(field.strip))
                field.strip?.let { strip ->
                    ours { now -> VoiceWords.stripSpoken(strip, now) }
                    ours { now -> VoiceWords.time(strip, now) }
                }
                ours(VoiceWords.secondaryButton(field))
                ours(VoiceWords.primaryButton(field))
                ours(VoiceWords.openCard(field))
                val st = field.strip
                if (st is VoiceStrip.Failed) {
                    ours(VoiceWords.failure(st.failure))
                    ours(VoiceWords.failureSpoken(st.failure))
                }
            }
        }

        override fun calls(facts: CallsFacts) = on("calls") {
            CallWords.speakerLabelButton().let(::ours)
            CallWords.phoneLabel().let(::ours)
            CallWords.endLabel().let(::ours)
            CallWords.tryAgainLabel().let(::ours)
            CallWords.closeLabel().let(::ours)
            CallWords.resumeLabel().let(::ours)
            CallWords.hangUpLabel().let(::ours)
            facts.asks?.let { notice ->
                CallWords.consentTitle(notice).let(::ours)
                CallWords.consentBody(notice).flatten().forEach(::ours)
            }
            CallWords.consentNotNow().let(::ours)
            CallWords.consentAgree().let(::ours)
            val page = facts.call ?: return@on
            ours(CallWords.title(page))
            ours(CallWords.noticeTitle(page))
            ours { now -> CallWords.durationLine(page, now) }
            ours { now -> CallWords.bar(page, now) }
            ours(CallWords.noticeText(page))
            ours(CallWords.status(page))
            ours(CallWords.said(page))
            ours(CallWords.speakerLabel(page))
            ours(CallWords.muteButton(page.isMuted))
            ours(CallWords.mutedNote(page.isMuted))
            ours(CallWords.cameraButton(page.camera))
            ours(CallWords.cameraNote(page.camera))
            when (val camera = page.camera) {
                is CameraPage.On -> {
                    ours(CallWords.lensName(camera.lens))
                    ours(CallWords.turnCamera(camera.lens))
                }
                is CameraPage.Starting -> {
                    ours(CallWords.lensName(camera.lens))
                    ours(CallWords.turnCamera(camera.lens))
                }
                else -> Unit
            }
            ours(CallWords.why(page))
            page.doing?.let { doing -> ours(CallWords.doing(doing, page.name)) }
        }
    }

    @Test
    fun `everything that the core can give gets its words`() {
        val examples = Examples(1)
        repeat(150_000) { examples.next(taker) }
        for ((page, its) in texts) Written.file("every-$page", its.map { (key, text) -> "$key: $text" })
        assertEquals("", wrong.values.joinToString("\n"))
        assertTrue("only ${seen.size} different sentences", seen.size > 1_700)
    }
}
