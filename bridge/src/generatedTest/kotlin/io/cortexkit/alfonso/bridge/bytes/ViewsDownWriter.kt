// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.BellFacts
import io.cortexkit.alfonso.bridge.BoardFacts
import io.cortexkit.alfonso.bridge.Change
import io.cortexkit.alfonso.bridge.ChatOf
import io.cortexkit.alfonso.bridge.ClosedLine
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.DetailsFacts
import io.cortexkit.alfonso.bridge.DetailsNews
import io.cortexkit.alfonso.bridge.EventLine
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FilterFacts
import io.cortexkit.alfonso.bridge.FilterNews
import io.cortexkit.alfonso.bridge.FilterRow
import io.cortexkit.alfonso.bridge.FilterValue
import io.cortexkit.alfonso.bridge.FonsoFacts
import io.cortexkit.alfonso.bridge.FonsoNews
import io.cortexkit.alfonso.bridge.Goal
import io.cortexkit.alfonso.bridge.HomeFacts
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Lane
import io.cortexkit.alfonso.bridge.LaneRow
import io.cortexkit.alfonso.bridge.Lanes
import io.cortexkit.alfonso.bridge.ListChange
import io.cortexkit.alfonso.bridge.ListFacts
import io.cortexkit.alfonso.bridge.NameInRoom
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.OnTheWay
import io.cortexkit.alfonso.bridge.PauseWords
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.RoomEntry
import io.cortexkit.alfonso.bridge.RoomLine
import io.cortexkit.alfonso.bridge.RoomListFacts
import io.cortexkit.alfonso.bridge.RoomNews
import io.cortexkit.alfonso.bridge.RoomPageFacts
import io.cortexkit.alfonso.bridge.RoomPageRow
import io.cortexkit.alfonso.bridge.RoomPost
import io.cortexkit.alfonso.bridge.ShareFonso
import io.cortexkit.alfonso.bridge.ShareRoom
import io.cortexkit.alfonso.bridge.SilentComputer
import io.cortexkit.alfonso.bridge.Speech
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.UnreadableComputer
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.WhereNow
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.bridge.WorkFacts
import io.cortexkit.alfonso.bridge.WorkLine
import io.cortexkit.alfonso.bridge.details.WorkKey
import io.cortexkit.alfonso.bridge.flat.Asker as FlatAsker
import io.cortexkit.alfonso.bridge.flat.BellFacts as FlatBellFacts
import io.cortexkit.alfonso.bridge.flat.BoardFacts as FlatBoardFacts
import io.cortexkit.alfonso.bridge.flat.ChatOf as FlatChatOf
import io.cortexkit.alfonso.bridge.flat.ChatOfVariant as FlatChatOfVariant
import io.cortexkit.alfonso.bridge.flat.ClosedLine as FlatClosedLine
import io.cortexkit.alfonso.bridge.flat.ClosedLineRows as FlatClosedLineRows
import io.cortexkit.alfonso.bridge.flat.ClosedLineStep as FlatClosedLineStep
import io.cortexkit.alfonso.bridge.flat.ComputerName as FlatComputerName
import io.cortexkit.alfonso.bridge.flat.DetailsFacts as FlatDetailsFacts
import io.cortexkit.alfonso.bridge.flat.DetailsNews as FlatDetailsNews
import io.cortexkit.alfonso.bridge.flat.EventLine as FlatEventLine
import io.cortexkit.alfonso.bridge.flat.EventLineRows as FlatEventLineRows
import io.cortexkit.alfonso.bridge.flat.EventLineStep as FlatEventLineStep
import io.cortexkit.alfonso.bridge.flat.Face as FlatFace
import io.cortexkit.alfonso.bridge.flat.FilterFacts as FlatFilterFacts
import io.cortexkit.alfonso.bridge.flat.FilterNews as FlatFilterNews
import io.cortexkit.alfonso.bridge.flat.FilterRow as FlatFilterRow
import io.cortexkit.alfonso.bridge.flat.FilterRowRows as FlatFilterRowRows
import io.cortexkit.alfonso.bridge.flat.FilterRowStep as FlatFilterRowStep
import io.cortexkit.alfonso.bridge.flat.FilterValue as FlatFilterValue
import io.cortexkit.alfonso.bridge.flat.FilterValueVariant as FlatFilterValueVariant
import io.cortexkit.alfonso.bridge.flat.FonsoFacts as FlatFonsoFacts
import io.cortexkit.alfonso.bridge.flat.FonsoNews as FlatFonsoNews
import io.cortexkit.alfonso.bridge.flat.Goal as FlatGoal
import io.cortexkit.alfonso.bridge.flat.HomeFacts as FlatHomeFacts
import io.cortexkit.alfonso.bridge.flat.HomeRow as FlatHomeRow
import io.cortexkit.alfonso.bridge.flat.Lane as FlatLane
import io.cortexkit.alfonso.bridge.flat.LaneRow as FlatLaneRow
import io.cortexkit.alfonso.bridge.flat.LaneRowRows as FlatLaneRowRows
import io.cortexkit.alfonso.bridge.flat.LaneRowStep as FlatLaneRowStep
import io.cortexkit.alfonso.bridge.flat.Lanes as FlatLanes
import io.cortexkit.alfonso.bridge.flat.LanesVariant as FlatLanesVariant
import io.cortexkit.alfonso.bridge.flat.ListFacts as FlatListFacts
import io.cortexkit.alfonso.bridge.flat.NameInRoom as FlatNameInRoom
import io.cortexkit.alfonso.bridge.flat.NeedsKey as FlatNeedsKey
import io.cortexkit.alfonso.bridge.flat.NeedsKeyVariant as FlatNeedsKeyVariant
import io.cortexkit.alfonso.bridge.flat.NeedsRow as FlatNeedsRow
import io.cortexkit.alfonso.bridge.flat.NeedsRowRows as FlatNeedsRowRows
import io.cortexkit.alfonso.bridge.flat.NeedsRowStep as FlatNeedsRowStep
import io.cortexkit.alfonso.bridge.flat.OnTheWay as FlatOnTheWay
import io.cortexkit.alfonso.bridge.flat.PauseWords as FlatPauseWords
import io.cortexkit.alfonso.bridge.flat.Reach as FlatReach
import io.cortexkit.alfonso.bridge.flat.ReachVariant as FlatReachVariant
import io.cortexkit.alfonso.bridge.flat.RoomEntry as FlatRoomEntry
import io.cortexkit.alfonso.bridge.flat.RoomEntryVariant as FlatRoomEntryVariant
import io.cortexkit.alfonso.bridge.flat.RoomLine as FlatRoomLine
import io.cortexkit.alfonso.bridge.flat.RoomListFacts as FlatRoomListFacts
import io.cortexkit.alfonso.bridge.flat.RoomNews as FlatRoomNews
import io.cortexkit.alfonso.bridge.flat.RoomPageFacts as FlatRoomPageFacts
import io.cortexkit.alfonso.bridge.flat.RoomPageRow as FlatRoomPageRow
import io.cortexkit.alfonso.bridge.flat.RoomPageRowRows as FlatRoomPageRowRows
import io.cortexkit.alfonso.bridge.flat.RoomPageRowStep as FlatRoomPageRowStep
import io.cortexkit.alfonso.bridge.flat.RoomPageRowVariant as FlatRoomPageRowVariant
import io.cortexkit.alfonso.bridge.flat.RoomPost as FlatRoomPost
import io.cortexkit.alfonso.bridge.flat.ShareFonso as FlatShareFonso
import io.cortexkit.alfonso.bridge.flat.ShareRoom as FlatShareRoom
import io.cortexkit.alfonso.bridge.flat.SilentComputer as FlatSilentComputer
import io.cortexkit.alfonso.bridge.flat.Speech as FlatSpeech
import io.cortexkit.alfonso.bridge.flat.SpeechVariant as FlatSpeechVariant
import io.cortexkit.alfonso.bridge.flat.Standing as FlatStanding
import io.cortexkit.alfonso.bridge.flat.StandingVariant as FlatStandingVariant
import io.cortexkit.alfonso.bridge.flat.Step as FlatStep
import io.cortexkit.alfonso.bridge.flat.UnreadableComputer as FlatUnreadableComputer
import io.cortexkit.alfonso.bridge.flat.WaitsKey as FlatWaitsKey
import io.cortexkit.alfonso.bridge.flat.WhereNow as FlatWhereNow
import io.cortexkit.alfonso.bridge.flat.Words as FlatWords
import io.cortexkit.alfonso.bridge.flat.WordsVariant as FlatWordsVariant
import io.cortexkit.alfonso.bridge.flat.WorkFacts as FlatWorkFacts
import io.cortexkit.alfonso.bridge.flat.WorkLine as FlatWorkLine
import io.cortexkit.alfonso.bridge.flat.WorkLineRows as FlatWorkLineRows
import io.cortexkit.alfonso.bridge.flat.WorkLineStep as FlatWorkLineStep
import io.cortexkit.alfonso.bridge.rooms.RowKey

/** Each function puts one value into the buffer and returns its place there. */
internal class ViewsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun computerName(from: ComputerName): Int {
        val name = text(from.name)
        val mark = from.mark?.let { text(it) } ?: 0
        FlatComputerName.startComputerName(to)
        FlatComputerName.addName(to, name)
        FlatComputerName.addMark(to, mark)
        return FlatComputerName.endComputerName(to)
    }

    fun reach(from: Reach): Int = when (from) {
        Reach.Answering -> {
            FlatReach.startReach(to)
            FlatReach.addVariant(to, FlatReachVariant.Answering)
            FlatReach.endReach(to)
        }
        is Reach.Connecting -> {
            FlatReach.startReach(to)
            FlatReach.addVariant(to, FlatReachVariant.Connecting)
            from.lastAnswer?.let { present { FlatReach.addLastAnswer(to, it) } }
            FlatReach.endReach(to)
        }
        is Reach.Silent -> {
            FlatReach.startReach(to)
            FlatReach.addVariant(to, FlatReachVariant.Silent)
            from.lastAnswer?.let { present { FlatReach.addLastAnswer(to, it) } }
            FlatReach.addReason(to, from.reason.ordinal)
            FlatReach.endReach(to)
        }
        Reach.Updating -> {
            FlatReach.startReach(to)
            FlatReach.addVariant(to, FlatReachVariant.Updating)
            FlatReach.endReach(to)
        }
        is Reach.Refused -> {
            FlatReach.startReach(to)
            FlatReach.addVariant(to, FlatReachVariant.Refused)
            from.lastAnswer?.let { present { FlatReach.addLastAnswer(to, it) } }
            FlatReach.endReach(to)
        }
        is Reach.NotPaired -> {
            FlatReach.startReach(to)
            FlatReach.addVariant(to, FlatReachVariant.NotPaired)
            from.lastAnswer?.let { present { FlatReach.addLastAnswer(to, it) } }
            FlatReach.endReach(to)
        }
        is Reach.TooOld -> {
            FlatReach.startReach(to)
            FlatReach.addVariant(to, FlatReachVariant.TooOld)
            FlatReach.addOlder(to, from.older.ordinal)
            from.lastAnswer?.let { present { FlatReach.addLastAnswer(to, it) } }
            FlatReach.endReach(to)
        }
    }

    fun needsKey(from: NeedsKey): Int = when (from) {
        is NeedsKey.Approval -> {
            val approval = all.merge.approvalKey(from.approval)
            FlatNeedsKey.startNeedsKey(to)
            FlatNeedsKey.addVariant(to, FlatNeedsKeyVariant.Approval)
            FlatNeedsKey.addApproval(to, approval)
            FlatNeedsKey.endNeedsKey(to)
        }
        is NeedsKey.Question -> {
            val question = text(from.question.text)
            FlatNeedsKey.startNeedsKey(to)
            FlatNeedsKey.addVariant(to, FlatNeedsKeyVariant.Question)
            FlatNeedsKey.addQuestion(to, question)
            FlatNeedsKey.endNeedsKey(to)
        }
        is NeedsKey.Feature -> {
            val waits = waitsKey(from.waits)
            FlatNeedsKey.startNeedsKey(to)
            FlatNeedsKey.addVariant(to, FlatNeedsKeyVariant.Feature)
            FlatNeedsKey.addWaits(to, waits)
            FlatNeedsKey.endNeedsKey(to)
        }
    }

    fun waitsKey(from: WaitsKey): Int {
        val feature = text(from.feature)
        val code = text(from.code)
        val computer = text(from.computer.text)
        FlatWaitsKey.startWaitsKey(to)
        FlatWaitsKey.addFeature(to, feature)
        FlatWaitsKey.addCode(to, code)
        FlatWaitsKey.addComputer(to, computer)
        FlatWaitsKey.addSince(to, from.since)
        return FlatWaitsKey.endWaitsKey(to)
    }

    fun homeRow(from: HomeRow): Int {
        val fonso = text(from.fonso.text)
        val name = from.name?.let { text(it) } ?: 0
        val tag = from.tag?.let { text(it) } ?: 0
        val labels = places(from.labels) { text(it) }
        val project = from.project?.let { text(it) } ?: 0
        val face = face(from.face)
        val badge = all.merge.badge(from.badge)
        val standing = standing(from.standing)
        val speech = speech(from.speech)
        val lanes = lanes(from.lanes)
        val computer = from.computer?.let { computerName(it) } ?: 0
        val on = from.on?.let { text(it.text) } ?: 0
        val reach = from.reach?.let { reach(it) } ?: 0
        val unreadableParts = ordinals(from.unreadableParts) { it.ordinal }
        FlatHomeRow.startHomeRow(to)
        FlatHomeRow.addFonso(to, fonso)
        FlatHomeRow.addName(to, name)
        FlatHomeRow.addTag(to, tag)
        FlatHomeRow.addLabels(to, labels)
        FlatHomeRow.addProject(to, project)
        FlatHomeRow.addFace(to, face)
        FlatHomeRow.addMood(to, from.mood.ordinal)
        FlatHomeRow.addBadge(to, badge)
        from.quiet?.let { present { FlatHomeRow.addQuiet(to, it.ordinal) } }
        FlatHomeRow.addStanding(to, standing)
        FlatHomeRow.addSpeech(to, speech)
        FlatHomeRow.addLanes(to, lanes)
        FlatHomeRow.addComputer(to, computer)
        FlatHomeRow.addOn(to, on)
        FlatHomeRow.addReach(to, reach)
        FlatHomeRow.addUnreadableParts(to, unreadableParts)
        from.unsent?.let { present { FlatHomeRow.addUnsent(to, it.ordinal) } }
        return FlatHomeRow.endHomeRow(to)
    }

    fun face(from: Face): Int {
        val file = from.file?.let { text(it) } ?: 0
        FlatFace.startFace(to)
        FlatFace.addFile(to, file)
        from.color?.let { present { FlatFace.addColor(to, it.number.toLong()) } }
        return FlatFace.endFace(to)
    }

    fun standing(from: Standing): Int = when (from) {
        is Standing.Refused -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Refused)
            from.lastAnswer?.let { present { FlatStanding.addLastAnswer(to, it) } }
            FlatStanding.endStanding(to)
        }
        is Standing.TooOld -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.TooOld)
            FlatStanding.addOlder(to, from.older.ordinal)
            from.lastAnswer?.let { present { FlatStanding.addLastAnswer(to, it) } }
            FlatStanding.endStanding(to)
        }
        is Standing.NotAnswering -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.NotAnswering)
            from.lastAnswer?.let { present { FlatStanding.addLastAnswer(to, it) } }
            FlatStanding.endStanding(to)
        }
        is Standing.Connecting -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Connecting)
            from.lastAnswer?.let { present { FlatStanding.addLastAnswer(to, it) } }
            FlatStanding.endStanding(to)
        }
        Standing.Updating -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Updating)
            FlatStanding.endStanding(to)
        }
        Standing.Archived -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Archived)
            FlatStanding.endStanding(to)
        }
        is Standing.SwitchingTo -> {
            val program = all.programs.inProgramsProgram(from.program)
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.SwitchingTo)
            FlatStanding.addProgram(to, program)
            FlatStanding.endStanding(to)
        }
        is Standing.SwitchStuck -> {
            val program = all.programs.inProgramsProgram(from.program)
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.SwitchStuck)
            FlatStanding.addProgram(to, program)
            FlatStanding.endStanding(to)
        }
        is Standing.MovingTo -> {
            val computer = from.computer?.let { computerName(it) } ?: 0
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.MovingTo)
            FlatStanding.addComputer(to, computer)
            FlatStanding.addWaiting(to, from.waiting)
            FlatStanding.endStanding(to)
        }
        is Standing.Elsewhere -> {
            val name = from.name?.let { text(it) } ?: 0
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Elsewhere)
            FlatStanding.addName(to, name)
            FlatStanding.addNotPaired(to, from.notPaired)
            FlatStanding.endStanding(to)
        }
        Standing.Unknown -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Unknown)
            FlatStanding.endStanding(to)
        }
        Standing.NotReadYet -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.NotReadYet)
            FlatStanding.endStanding(to)
        }
        Standing.Unreadable -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Unreadable)
            FlatStanding.endStanding(to)
        }
        is Standing.MovedAway -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.MovedAway)
            FlatStanding.addAt(to, from.at)
            FlatStanding.endStanding(to)
        }
        is Standing.NotRunning -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.NotRunning)
            from.endedAt?.let { present { FlatStanding.addEndedAt(to, it) } }
            FlatStanding.endStanding(to)
        }
        is Standing.Admission -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Admission)
            FlatStanding.addTemporary(to, from.temporary)
            FlatStanding.endStanding(to)
        }
        is Standing.Held -> {
            val says = from.says?.let { text(it) } ?: 0
            val card = from.card?.let { all.merge.approvalKey(it) } ?: 0
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Held)
            FlatStanding.addWhy(to, from.why.ordinal)
            FlatStanding.addSays(to, says)
            FlatStanding.addCard(to, card)
            FlatStanding.endStanding(to)
        }
        is Standing.Paused -> {
            val words = pauseWords(from.words)
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Paused)
            FlatStanding.addWords(to, words)
            FlatStanding.endStanding(to)
        }
        Standing.Working -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Working)
            FlatStanding.endStanding(to)
        }
        Standing.Blocked -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Blocked)
            FlatStanding.endStanding(to)
        }
        is Standing.Failed -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Failed)
            FlatStanding.addAt(to, from.at)
            FlatStanding.endStanding(to)
        }
        is Standing.Idle -> {
            FlatStanding.startStanding(to)
            FlatStanding.addVariant(to, FlatStandingVariant.Idle)
            from.since?.let { present { FlatStanding.addSince(to, it) } }
            FlatStanding.endStanding(to)
        }
    }

    fun pauseWords(from: PauseWords): Int {
        val line = text(from.line)
        val sentence = text(from.sentence)
        FlatPauseWords.startPauseWords(to)
        FlatPauseWords.addLine(to, line)
        FlatPauseWords.addSentence(to, sentence)
        return FlatPauseWords.endPauseWords(to)
    }

    fun speech(from: Speech): Int = when (from) {
        is Speech.Words -> {
            val styledText = all.words.inWordsStyledText(from.styledText)
            FlatSpeech.startSpeech(to)
            FlatSpeech.addVariant(to, FlatSpeechVariant.Words)
            FlatSpeech.addStyledText(to, styledText)
            FlatSpeech.endSpeech(to)
        }
        Speech.NothingPosted -> {
            FlatSpeech.startSpeech(to)
            FlatSpeech.addVariant(to, FlatSpeechVariant.NothingPosted)
            FlatSpeech.endSpeech(to)
        }
        Speech.NotReadYet -> {
            FlatSpeech.startSpeech(to)
            FlatSpeech.addVariant(to, FlatSpeechVariant.NotReadYet)
            FlatSpeech.endSpeech(to)
        }
        Speech.CouldntBeRead -> {
            FlatSpeech.startSpeech(to)
            FlatSpeech.addVariant(to, FlatSpeechVariant.CouldntBeRead)
            FlatSpeech.endSpeech(to)
        }
    }

    fun lanes(from: Lanes): Int = when (from) {
        is Lanes.Listed -> {
            val lanes = places(from.lanes) { lane(it) }
            FlatLanes.startLanes(to)
            FlatLanes.addVariant(to, FlatLanesVariant.Listed)
            FlatLanes.addLanes(to, lanes)
            FlatLanes.addMore(to, from.more)
            FlatLanes.endLanes(to)
        }
        Lanes.NoBoard -> {
            FlatLanes.startLanes(to)
            FlatLanes.addVariant(to, FlatLanesVariant.NoBoard)
            FlatLanes.endLanes(to)
        }
        Lanes.NotReadYet -> {
            FlatLanes.startLanes(to)
            FlatLanes.addVariant(to, FlatLanesVariant.NotReadYet)
            FlatLanes.endLanes(to)
        }
        Lanes.CouldntBeRead -> {
            FlatLanes.startLanes(to)
            FlatLanes.addVariant(to, FlatLanesVariant.CouldntBeRead)
            FlatLanes.endLanes(to)
        }
    }

    fun lane(from: Lane): Int {
        val id = text(from.id)
        val title = text(from.title)
        FlatLane.startLane(to)
        FlatLane.addId(to, id)
        FlatLane.addTitle(to, title)
        FlatLane.addDone(to, from.done)
        FlatLane.addActive(to, from.active)
        FlatLane.addWaitingForOthers(to, from.waitingForOthers)
        FlatLane.addWaitingForPerson(to, from.waitingForPerson)
        FlatLane.addPending(to, from.pending)
        return FlatLane.endLane(to)
    }

    fun homeFacts(from: HomeFacts): Int {
        val chosen = from.chosen?.let { text(it.text) } ?: 0
        FlatHomeFacts.startHomeFacts(to)
        FlatHomeFacts.addChosen(to, chosen)
        FlatHomeFacts.addNamesRead(to, from.namesRead)
        FlatHomeFacts.addPaired(to, from.paired)
        FlatHomeFacts.addOffline(to, from.offline)
        FlatHomeFacts.addFilter(to, from.filter.ordinal)
        FlatHomeFacts.addRoomsNameYou(to, from.roomsNameYou)
        return FlatHomeFacts.endHomeFacts(to)
    }

    fun needsRow(from: NeedsRow): Int {
        val key = needsKey(from.key)
        val computer = text(from.computer.text)
        val fonso = from.fonso?.let { asker(it) } ?: 0
        val words = words(from.words)
        val approvalWords = from.approvalWords?.let { all.approvalwords.inApprovalwordsGlanceWords(it) } ?: 0
        val reviewNews = from.reviewNews?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val draft = from.draft?.let { text(it) } ?: 0
        val computerName = from.computerName?.let { computerName(it) } ?: 0
        val reach = reach(from.reach)
        FlatNeedsRow.startNeedsRow(to)
        FlatNeedsRow.addKey(to, key)
        FlatNeedsRow.addComputer(to, computer)
        from.answerTo?.let { present { FlatNeedsRow.addAnswerTo(to, it) } }
        FlatNeedsRow.addFonso(to, fonso)
        FlatNeedsRow.addByWorker(to, from.byWorker)
        FlatNeedsRow.addWords(to, words)
        FlatNeedsRow.addApprovalWords(to, approvalWords)
        FlatNeedsRow.addReviewNews(to, reviewNews)
        FlatNeedsRow.addStops(to, from.stops)
        FlatNeedsRow.addHardToUndo(to, from.hardToUndo)
        FlatNeedsRow.addDraft(to, draft)
        FlatNeedsRow.addKept(to, from.kept)
        from.askedAt?.let { present { FlatNeedsRow.addAskedAt(to, it) } }
        from.decidesAt?.let { present { FlatNeedsRow.addDecidesAt(to, it) } }
        from.endsAt?.let { present { FlatNeedsRow.addEndsAt(to, it) } }
        FlatNeedsRow.addEnded(to, from.ended)
        FlatNeedsRow.addComputerName(to, computerName)
        FlatNeedsRow.addReach(to, reach)
        FlatNeedsRow.addReadable(to, from.readable)
        FlatNeedsRow.addMoving(to, from.moving)
        return FlatNeedsRow.endNeedsRow(to)
    }

    fun asker(from: Asker): Int {
        val fonso = text(from.fonso.text)
        val name = from.name?.let { text(it) } ?: 0
        val face = face(from.face)
        FlatAsker.startAsker(to)
        FlatAsker.addFonso(to, fonso)
        FlatAsker.addName(to, name)
        FlatAsker.addFace(to, face)
        return FlatAsker.endAsker(to)
    }

    fun words(from: Words): Int = when (from) {
        is Words.Text -> {
            val text = text(from.text)
            FlatWords.startWords(to)
            FlatWords.addVariant(to, FlatWordsVariant.Text)
            FlatWords.addText(to, text)
            FlatWords.endWords(to)
        }
        is Words.Approval -> {
            val line = all.approval.inApprovalGlanceLine(from.line)
            val asker = all.approval.inApprovalGlanceAsker(from.asker)
            FlatWords.startWords(to)
            FlatWords.addVariant(to, FlatWordsVariant.Approval)
            FlatWords.addLine(to, line)
            FlatWords.addAsker(to, asker)
            FlatWords.endWords(to)
        }
        Words.Missing -> {
            FlatWords.startWords(to)
            FlatWords.addVariant(to, FlatWordsVariant.Missing)
            FlatWords.endWords(to)
        }
    }

    fun bellFacts(from: BellFacts): Int {
        val silent = places(from.silent) { silentComputer(it) }
        val unreadable = places(from.unreadable) { unreadableComputer(it) }
        FlatBellFacts.startBellFacts(to)
        FlatBellFacts.addApprovals(to, from.approvals)
        FlatBellFacts.addQuestions(to, from.questions)
        FlatBellFacts.addAccount(to, from.account)
        FlatBellFacts.addFeatures(to, from.features)
        FlatBellFacts.addNotices(to, from.notices)
        FlatBellFacts.addOrder(to, from.order.ordinal)
        FlatBellFacts.addSilent(to, silent)
        FlatBellFacts.addUnreadable(to, unreadable)
        FlatBellFacts.addOffline(to, from.offline)
        FlatBellFacts.addNothingWaits(to, from.nothingWaits)
        return FlatBellFacts.endBellFacts(to)
    }

    fun silentComputer(from: SilentComputer): Int {
        val computer = text(from.computer.text)
        val name = computerName(from.name)
        FlatSilentComputer.startSilentComputer(to)
        FlatSilentComputer.addComputer(to, computer)
        FlatSilentComputer.addName(to, name)
        from.lastAnswer?.let { present { FlatSilentComputer.addLastAnswer(to, it) } }
        FlatSilentComputer.addRefused(to, from.refused)
        from.tooOld?.let { present { FlatSilentComputer.addTooOld(to, it.ordinal) } }
        return FlatSilentComputer.endSilentComputer(to)
    }

    fun unreadableComputer(from: UnreadableComputer): Int {
        val computer = text(from.computer.text)
        val name = computerName(from.name)
        val parts = ordinals(from.parts) { it.ordinal }
        FlatUnreadableComputer.startUnreadableComputer(to)
        FlatUnreadableComputer.addComputer(to, computer)
        FlatUnreadableComputer.addName(to, name)
        FlatUnreadableComputer.addParts(to, parts)
        return FlatUnreadableComputer.endUnreadableComputer(to)
    }

    fun filterNews(from: FilterNews): Int {
        val rows = filterRowRows(from.rows)
        val facts = filterFacts(from.facts)
        FlatFilterNews.startFilterNews(to)
        FlatFilterNews.addRows(to, rows)
        FlatFilterNews.addFacts(to, facts)
        return FlatFilterNews.endFilterNews(to)
    }

    fun filterRow(from: FilterRow): Int {
        val value = filterValue(from.value)
        val program = from.program?.let { all.programs.inProgramsProgram(it) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        val mark = from.mark?.let { text(it) } ?: 0
        FlatFilterRow.startFilterRow(to)
        FlatFilterRow.addValue(to, value)
        FlatFilterRow.addProgram(to, program)
        FlatFilterRow.addName(to, name)
        FlatFilterRow.addMark(to, mark)
        FlatFilterRow.addIsChosen(to, from.isChosen)
        FlatFilterRow.addFonsos(to, from.fonsos)
        return FlatFilterRow.endFilterRow(to)
    }

    fun filterValue(from: FilterValue): Int = when (from) {
        is FilterValue.Workspace -> {
            val id = text(from.id)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Workspace)
            FlatFilterValue.addId(to, id)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Program -> {
            val word = text(from.word)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Program)
            FlatFilterValue.addWord(to, word)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Label -> {
            val label = text(from.label)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Label)
            FlatFilterValue.addLabel(to, label)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Computer -> {
            val computer = text(from.computer.text)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Computer)
            FlatFilterValue.addComputer(to, computer)
            FlatFilterValue.endFilterValue(to)
        }
        is FilterValue.Project -> {
            val id = text(from.id)
            FlatFilterValue.startFilterValue(to)
            FlatFilterValue.addVariant(to, FlatFilterValueVariant.Project)
            FlatFilterValue.addId(to, id)
            FlatFilterValue.endFilterValue(to)
        }
    }

    fun filterFacts(from: FilterFacts): Int {
        FlatFilterFacts.startFilterFacts(to)
        FlatFilterFacts.addFits(to, from.fits)
        FlatFilterFacts.addOf(to, from.of)
        return FlatFilterFacts.endFilterFacts(to)
    }

    fun fonsoNews(from: FonsoNews): Int {
        val needs = needsRowRows(from.needs)
        val lanes = laneRowRows(from.lanes)
        val facts = fonsoFacts(from.facts)
        FlatFonsoNews.startFonsoNews(to)
        FlatFonsoNews.addNeeds(to, needs)
        FlatFonsoNews.addLanes(to, lanes)
        FlatFonsoNews.addFacts(to, facts)
        return FlatFonsoNews.endFonsoNews(to)
    }

    fun laneRow(from: LaneRow): Int {
        val lane = all.board.boardLane(from.lane)
        FlatLaneRow.startLaneRow(to)
        FlatLaneRow.addLane(to, lane)
        from.later?.let { present { FlatLaneRow.addLater(to, it) } }
        return FlatLaneRow.endLaneRow(to)
    }

    fun fonsoFacts(from: FonsoFacts): Int {
        val row = from.row?.let { homeRow(it) } ?: 0
        val board = boardFacts(from.board)
        FlatFonsoFacts.startFonsoFacts(to)
        FlatFonsoFacts.addRow(to, row)
        FlatFonsoFacts.addBoard(to, board)
        return FlatFonsoFacts.endFonsoFacts(to)
    }

    fun boardFacts(from: BoardFacts): Int {
        val running = places(from.running) { all.board.running(it) }
        FlatBoardFacts.startBoardFacts(to)
        FlatBoardFacts.addState(to, from.state.ordinal)
        from.asOf?.let { present { FlatBoardFacts.addAsOf(to, it) } }
        from.trouble?.let { present { FlatBoardFacts.addTrouble(to, it.ordinal) } }
        FlatBoardFacts.addUnreadableLanes(to, from.unreadableLanes)
        FlatBoardFacts.addRunning(to, running)
        return FlatBoardFacts.endBoardFacts(to)
    }

    fun detailsNews(from: DetailsNews): Int {
        val work = workLineRows(from.work)
        val open = needsRowRows(from.open)
        val closed = closedLineRows(from.closed)
        val timeline = eventLineRows(from.timeline)
        val facts = detailsFacts(from.facts)
        FlatDetailsNews.startDetailsNews(to)
        FlatDetailsNews.addWork(to, work)
        FlatDetailsNews.addOpen(to, open)
        FlatDetailsNews.addClosed(to, closed)
        FlatDetailsNews.addTimeline(to, timeline)
        FlatDetailsNews.addFacts(to, facts)
        return FlatDetailsNews.endDetailsNews(to)
    }

    fun workLine(from: WorkLine): Int {
        val row = all.details.inDetailsWorkRow(from.row)
        FlatWorkLine.startWorkLine(to)
        FlatWorkLine.addPart(to, from.part.ordinal)
        FlatWorkLine.addRow(to, row)
        return FlatWorkLine.endWorkLine(to)
    }

    fun closedLine(from: ClosedLine): Int {
        val ask = all.details.inDetailsClosedAsk(from.ask)
        FlatClosedLine.startClosedLine(to)
        FlatClosedLine.addAsk(to, ask)
        return FlatClosedLine.endClosedLine(to)
    }

    fun eventLine(from: EventLine): Int {
        val event = all.details.inDetailsEvent(from.event)
        FlatEventLine.startEventLine(to)
        FlatEventLine.addEvent(to, event)
        return FlatEventLine.endEventLine(to)
    }

    fun detailsFacts(from: DetailsFacts): Int {
        val row = from.row?.let { homeRow(it) } ?: 0
        val work = workFacts(from.work)
        val closed = listFacts(from.closed)
        val timeline = listFacts(from.timeline)
        val silent = from.silent?.let { computerName(it) } ?: 0
        val card = from.card?.let { all.details.inDetailsCard(it) } ?: 0
        FlatDetailsFacts.startDetailsFacts(to)
        FlatDetailsFacts.addRow(to, row)
        FlatDetailsFacts.addWork(to, work)
        FlatDetailsFacts.addClosed(to, closed)
        FlatDetailsFacts.addTimeline(to, timeline)
        from.shellsOffered?.let { present { FlatDetailsFacts.addShellsOffered(to, it) } }
        from.asOf?.let { present { FlatDetailsFacts.addAsOf(to, it) } }
        FlatDetailsFacts.addSilent(to, silent)
        from.trouble?.let { present { FlatDetailsFacts.addTrouble(to, it.ordinal) } }
        FlatDetailsFacts.addCard(to, card)
        return FlatDetailsFacts.endDetailsFacts(to)
    }

    fun workFacts(from: WorkFacts): Int {
        val list = listFacts(from.list)
        val kinds = places(from.kinds) { all.details.inDetailsKindChoice(it) }
        val chosen = from.chosen?.let { all.details.inDetailsWorkKind(it) } ?: 0
        FlatWorkFacts.startWorkFacts(to)
        FlatWorkFacts.addList(to, list)
        FlatWorkFacts.addKinds(to, kinds)
        FlatWorkFacts.addChosen(to, chosen)
        from.active?.let { present { FlatWorkFacts.addActive(to, it) } }
        from.runningCount?.let { present { FlatWorkFacts.addRunningCount(to, it) } }
        from.pausedCount?.let { present { FlatWorkFacts.addPausedCount(to, it) } }
        from.waitingCount?.let { present { FlatWorkFacts.addWaitingCount(to, it) } }
        return FlatWorkFacts.endWorkFacts(to)
    }

    fun listFacts(from: ListFacts): Int {
        FlatListFacts.startListFacts(to)
        FlatListFacts.addFirst(to, from.first.ordinal)
        FlatListFacts.addOlder(to, from.older.ordinal)
        FlatListFacts.addUnreadable(to, from.unreadable)
        return FlatListFacts.endListFacts(to)
    }

    fun roomLine(from: RoomLine): Int {
        val room = roomEntry(from.room)
        val computer = from.computer?.let { computerName(it) } ?: 0
        FlatRoomLine.startRoomLine(to)
        FlatRoomLine.addPart(to, from.part.ordinal)
        FlatRoomLine.addRoom(to, room)
        FlatRoomLine.addComputer(to, computer)
        return FlatRoomLine.endRoomLine(to)
    }

    fun roomEntry(from: RoomEntry): Int = when (from) {
        is RoomEntry.Making -> {
            val making = all.rooms.inRoomsMaking(from.making)
            FlatRoomEntry.startRoomEntry(to)
            FlatRoomEntry.addVariant(to, FlatRoomEntryVariant.Making)
            FlatRoomEntry.addMaking(to, making)
            FlatRoomEntry.endRoomEntry(to)
        }
        is RoomEntry.Room -> {
            val room = all.rooms.inRoomsListedRoom(from.room)
            FlatRoomEntry.startRoomEntry(to)
            FlatRoomEntry.addVariant(to, FlatRoomEntryVariant.Room)
            FlatRoomEntry.addRoom(to, room)
            FlatRoomEntry.endRoomEntry(to)
        }
    }

    fun roomListFacts(from: RoomListFacts): Int {
        FlatRoomListFacts.startRoomListFacts(to)
        FlatRoomListFacts.addIsRead(to, from.isRead)
        FlatRoomListFacts.addIsWhole(to, from.isWhole)
        FlatRoomListFacts.addMayCome(to, from.mayCome)
        return FlatRoomListFacts.endRoomListFacts(to)
    }

    fun roomPost(from: RoomPost): Int {
        val id = text(from.id.text)
        val room = text(from.room.text)
        val text = text(from.text)
        val standing = all.causes.inCausesMessageStanding(from.standing)
        val helpOn = from.helpOn?.let { text(it.text) } ?: 0
        FlatRoomPost.startRoomPost(to)
        FlatRoomPost.addId(to, id)
        FlatRoomPost.addRoom(to, room)
        FlatRoomPost.addText(to, text)
        FlatRoomPost.addWritten(to, from.written)
        FlatRoomPost.addStanding(to, standing)
        FlatRoomPost.addHelpOn(to, helpOn)
        return FlatRoomPost.endRoomPost(to)
    }

    fun roomNews(from: RoomNews): Int {
        val rows = roomPageRowRows(from.rows)
        val facts = roomPageFacts(from.facts)
        FlatRoomNews.startRoomNews(to)
        FlatRoomNews.addRows(to, rows)
        FlatRoomNews.addFacts(to, facts)
        return FlatRoomNews.endRoomNews(to)
    }

    fun roomPageRow(from: RoomPageRow): Int = when (from) {
        is RoomPageRow.There -> {
            val row = all.rooms.inRoomsRow(from.row)
            FlatRoomPageRow.startRoomPageRow(to)
            FlatRoomPageRow.addVariant(to, FlatRoomPageRowVariant.There)
            FlatRoomPageRow.addRow(to, row)
            FlatRoomPageRow.addAgreement(to, from.agreement.ordinal)
            FlatRoomPageRow.endRoomPageRow(to)
        }
        is RoomPageRow.Waits -> {
            val place = all.rooms.inRoomsRowKey(from.place)
            val post = roomPost(from.post)
            val written = all.words.inWordsWritten(from.written)
            val answers = from.answers?.let { all.rooms.inRoomsAnswers(it) } ?: 0
            FlatRoomPageRow.startRoomPageRow(to)
            FlatRoomPageRow.addVariant(to, FlatRoomPageRowVariant.Waits)
            FlatRoomPageRow.addPlace(to, place)
            FlatRoomPageRow.addPost(to, post)
            FlatRoomPageRow.addWritten(to, written)
            FlatRoomPageRow.addAnswers(to, answers)
            FlatRoomPageRow.endRoomPageRow(to)
        }
    }

    fun roomPageFacts(from: RoomPageFacts): Int {
        val title = from.title?.let { text(it) } ?: 0
        val person = from.person?.let { text(it) } ?: 0
        val computer = from.computer?.let { text(it.text) } ?: 0
        val computerName = from.computerName?.let { computerName(it) } ?: 0
        val reach = from.reach?.let { reach(it) } ?: 0
        val goal = from.goal?.let { goal(it) } ?: 0
        val answers = from.answers?.let { all.rooms.inRoomsAnswers(it) } ?: 0
        val names = places(from.names) { nameInRoom(it) }
        FlatRoomPageFacts.startRoomPageFacts(to)
        FlatRoomPageFacts.addTitle(to, title)
        FlatRoomPageFacts.addKind(to, from.kind.ordinal)
        FlatRoomPageFacts.addState(to, from.state.ordinal)
        from.fault?.let { present { FlatRoomPageFacts.addFault(to, it.ordinal) } }
        from.hub?.let { present { FlatRoomPageFacts.addHub(to, it.ordinal) } }
        FlatRoomPageFacts.addPerson(to, person)
        from.canPost?.let { present { FlatRoomPageFacts.addCanPost(to, it) } }
        FlatRoomPageFacts.addIsEmpty(to, from.isEmpty)
        FlatRoomPageFacts.addIsBehind(to, from.isBehind)
        FlatRoomPageFacts.addComputer(to, computer)
        FlatRoomPageFacts.addComputerName(to, computerName)
        FlatRoomPageFacts.addReach(to, reach)
        from.trouble?.let { present { FlatRoomPageFacts.addTrouble(to, it.ordinal) } }
        FlatRoomPageFacts.addGoal(to, goal)
        FlatRoomPageFacts.addAnswers(to, answers)
        FlatRoomPageFacts.addNames(to, names)
        FlatRoomPageFacts.addOffersAll(to, from.offersAll)
        return FlatRoomPageFacts.endRoomPageFacts(to)
    }

    fun goal(from: Goal): Int {
        val way = all.rooms.inRoomsWay(from.way)
        FlatGoal.startGoal(to)
        FlatGoal.addNumber(to, from.number)
        FlatGoal.addSeq(to, from.seq)
        FlatGoal.addWay(to, way)
        return FlatGoal.endGoal(to)
    }

    fun nameInRoom(from: NameInRoom): Int {
        val name = text(from.name)
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        val face = face(from.face)
        FlatNameInRoom.startNameInRoom(to)
        FlatNameInRoom.addName(to, name)
        FlatNameInRoom.addFonso(to, fonso)
        FlatNameInRoom.addFace(to, face)
        return FlatNameInRoom.endNameInRoom(to)
    }

    fun shareFonso(from: ShareFonso): Int {
        val fonso = text(from.fonso.text)
        val name = text(from.name)
        val tag = from.tag?.let { text(it) } ?: 0
        val face = face(from.face)
        val computer = from.computer?.let { computerName(it) } ?: 0
        FlatShareFonso.startShareFonso(to)
        FlatShareFonso.addFonso(to, fonso)
        FlatShareFonso.addName(to, name)
        FlatShareFonso.addTag(to, tag)
        FlatShareFonso.addFace(to, face)
        FlatShareFonso.addComputer(to, computer)
        return FlatShareFonso.endShareFonso(to)
    }

    fun shareRoom(from: ShareRoom): Int {
        val room = text(from.room.text)
        val on = text(from.on.text)
        val title = from.title?.let { text(it) } ?: 0
        val computer = from.computer?.let { computerName(it) } ?: 0
        FlatShareRoom.startShareRoom(to)
        FlatShareRoom.addRoom(to, room)
        FlatShareRoom.addOn(to, on)
        FlatShareRoom.addTitle(to, title)
        FlatShareRoom.addComputer(to, computer)
        return FlatShareRoom.endShareRoom(to)
    }

    fun whereNow(from: WhereNow): Int {
        val on = from.on?.let { text(it) } ?: 0
        val moves = from.moves?.let { onTheWay(it) } ?: 0
        FlatWhereNow.startWhereNow(to)
        FlatWhereNow.addOn(to, on)
        FlatWhereNow.addMoves(to, moves)
        return FlatWhereNow.endWhereNow(to)
    }

    fun onTheWay(from: OnTheWay): Int {
        val cut = text(from.cut)
        val itsFrom = from.from?.let { text(it) } ?: 0
        val itsTo = from.to?.let { text(it) } ?: 0
        val toName = from.toName?.let { computerName(it) } ?: 0
        FlatOnTheWay.startOnTheWay(to)
        FlatOnTheWay.addCut(to, cut)
        FlatOnTheWay.addFrom(to, itsFrom)
        FlatOnTheWay.addTo(to, itsTo)
        FlatOnTheWay.addToName(to, toName)
        return FlatOnTheWay.endOnTheWay(to)
    }

    fun chatOf(from: ChatOf): Int = when (from) {
        is ChatOf.At -> {
            val computer = text(from.computer.text)
            val harness = text(from.harness)
            val session = text(from.session)
            FlatChatOf.startChatOf(to)
            FlatChatOf.addVariant(to, FlatChatOfVariant.At)
            FlatChatOf.addComputer(to, computer)
            FlatChatOf.addHarness(to, harness)
            FlatChatOf.addSession(to, session)
            FlatChatOf.endChatOf(to)
        }
        ChatOf.Moving -> {
            FlatChatOf.startChatOf(to)
            FlatChatOf.addVariant(to, FlatChatOfVariant.Moving)
            FlatChatOf.endChatOf(to)
        }
        ChatOf.OutOfReach -> {
            FlatChatOf.startChatOf(to)
            FlatChatOf.addVariant(to, FlatChatOfVariant.OutOfReach)
            FlatChatOf.endChatOf(to)
        }
        ChatOf.Archived -> {
            FlatChatOf.startChatOf(to)
            FlatChatOf.addVariant(to, FlatChatOfVariant.Archived)
            FlatChatOf.endChatOf(to)
        }
        ChatOf.Unknown -> {
            FlatChatOf.startChatOf(to)
            FlatChatOf.addVariant(to, FlatChatOfVariant.Unknown)
            FlatChatOf.endChatOf(to)
        }
    }

    private fun needsRowRows(from: ListChange<NeedsRow>): Int {
        val steps = when (from) {
            is ListChange.Fresh -> places(from.rows) { needsRowRowsStep(FlatStep.Put, null, null, it) }
            is ListChange.Changes -> places(from.steps) { needsRowRowsStep(it) }
        }
        FlatNeedsRowRows.startNeedsRowRows(to)
        FlatNeedsRowRows.addFresh(to, from is ListChange.Fresh)
        FlatNeedsRowRows.addSteps(to, steps)
        return FlatNeedsRowRows.endNeedsRowRows(to)
    }

    private fun needsRowRowsStep(from: Change<NeedsRow>): Int = when (from) {
        is Change.Remove -> needsRowRowsStep(FlatStep.Remove, from.key as NeedsKey, null, null)
        is Change.Put -> needsRowRowsStep(FlatStep.Put, null, from.after as NeedsKey?, from.row)
        is Change.Replace -> needsRowRowsStep(FlatStep.Replace, null, null, from.row)
    }

    private fun needsRowRowsStep(step: Int, key: NeedsKey?, after: NeedsKey?, row: NeedsRow?): Int {
        val itsKey = key?.let { needsKey(it) } ?: 0
        val itsAfter = after?.let { needsKey(it) } ?: 0
        val itsRow = row?.let { needsRow(it) } ?: 0
        FlatNeedsRowStep.startNeedsRowStep(to)
        FlatNeedsRowStep.addStep(to, step)
        FlatNeedsRowStep.addKey(to, itsKey)
        FlatNeedsRowStep.addAfter(to, itsAfter)
        FlatNeedsRowStep.addRow(to, itsRow)
        return FlatNeedsRowStep.endNeedsRowStep(to)
    }

    private fun filterRowRows(from: ListChange<FilterRow>): Int {
        val steps = when (from) {
            is ListChange.Fresh -> places(from.rows) { filterRowRowsStep(FlatStep.Put, null, null, it) }
            is ListChange.Changes -> places(from.steps) { filterRowRowsStep(it) }
        }
        FlatFilterRowRows.startFilterRowRows(to)
        FlatFilterRowRows.addFresh(to, from is ListChange.Fresh)
        FlatFilterRowRows.addSteps(to, steps)
        return FlatFilterRowRows.endFilterRowRows(to)
    }

    private fun filterRowRowsStep(from: Change<FilterRow>): Int = when (from) {
        is Change.Remove -> filterRowRowsStep(FlatStep.Remove, from.key as FilterValue, null, null)
        is Change.Put -> filterRowRowsStep(FlatStep.Put, null, from.after as FilterValue?, from.row)
        is Change.Replace -> filterRowRowsStep(FlatStep.Replace, null, null, from.row)
    }

    private fun filterRowRowsStep(step: Int, key: FilterValue?, after: FilterValue?, row: FilterRow?): Int {
        val itsKey = key?.let { filterValue(it) } ?: 0
        val itsAfter = after?.let { filterValue(it) } ?: 0
        val itsRow = row?.let { filterRow(it) } ?: 0
        FlatFilterRowStep.startFilterRowStep(to)
        FlatFilterRowStep.addStep(to, step)
        FlatFilterRowStep.addKey(to, itsKey)
        FlatFilterRowStep.addAfter(to, itsAfter)
        FlatFilterRowStep.addRow(to, itsRow)
        return FlatFilterRowStep.endFilterRowStep(to)
    }

    private fun laneRowRows(from: ListChange<LaneRow>): Int {
        val steps = when (from) {
            is ListChange.Fresh -> places(from.rows) { laneRowRowsStep(FlatStep.Put, null, null, it) }
            is ListChange.Changes -> places(from.steps) { laneRowRowsStep(it) }
        }
        FlatLaneRowRows.startLaneRowRows(to)
        FlatLaneRowRows.addFresh(to, from is ListChange.Fresh)
        FlatLaneRowRows.addSteps(to, steps)
        return FlatLaneRowRows.endLaneRowRows(to)
    }

    private fun laneRowRowsStep(from: Change<LaneRow>): Int = when (from) {
        is Change.Remove -> laneRowRowsStep(FlatStep.Remove, from.key as String, null, null)
        is Change.Put -> laneRowRowsStep(FlatStep.Put, null, from.after as String?, from.row)
        is Change.Replace -> laneRowRowsStep(FlatStep.Replace, null, null, from.row)
    }

    private fun laneRowRowsStep(step: Int, key: String?, after: String?, row: LaneRow?): Int {
        val itsKey = key?.let { text(it) } ?: 0
        val itsAfter = after?.let { text(it) } ?: 0
        val itsRow = row?.let { laneRow(it) } ?: 0
        FlatLaneRowStep.startLaneRowStep(to)
        FlatLaneRowStep.addStep(to, step)
        FlatLaneRowStep.addKey(to, itsKey)
        FlatLaneRowStep.addAfter(to, itsAfter)
        FlatLaneRowStep.addRow(to, itsRow)
        return FlatLaneRowStep.endLaneRowStep(to)
    }

    private fun workLineRows(from: ListChange<WorkLine>): Int {
        val steps = when (from) {
            is ListChange.Fresh -> places(from.rows) { workLineRowsStep(FlatStep.Put, null, null, it) }
            is ListChange.Changes -> places(from.steps) { workLineRowsStep(it) }
        }
        FlatWorkLineRows.startWorkLineRows(to)
        FlatWorkLineRows.addFresh(to, from is ListChange.Fresh)
        FlatWorkLineRows.addSteps(to, steps)
        return FlatWorkLineRows.endWorkLineRows(to)
    }

    private fun workLineRowsStep(from: Change<WorkLine>): Int = when (from) {
        is Change.Remove -> workLineRowsStep(FlatStep.Remove, from.key as WorkKey, null, null)
        is Change.Put -> workLineRowsStep(FlatStep.Put, null, from.after as WorkKey?, from.row)
        is Change.Replace -> workLineRowsStep(FlatStep.Replace, null, null, from.row)
    }

    private fun workLineRowsStep(step: Int, key: WorkKey?, after: WorkKey?, row: WorkLine?): Int {
        val itsKey = key?.let { all.details.inDetailsWorkKey(it) } ?: 0
        val itsAfter = after?.let { all.details.inDetailsWorkKey(it) } ?: 0
        val itsRow = row?.let { workLine(it) } ?: 0
        FlatWorkLineStep.startWorkLineStep(to)
        FlatWorkLineStep.addStep(to, step)
        FlatWorkLineStep.addKey(to, itsKey)
        FlatWorkLineStep.addAfter(to, itsAfter)
        FlatWorkLineStep.addRow(to, itsRow)
        return FlatWorkLineStep.endWorkLineStep(to)
    }

    private fun closedLineRows(from: ListChange<ClosedLine>): Int {
        val steps = when (from) {
            is ListChange.Fresh -> places(from.rows) { closedLineRowsStep(FlatStep.Put, null, null, it) }
            is ListChange.Changes -> places(from.steps) { closedLineRowsStep(it) }
        }
        FlatClosedLineRows.startClosedLineRows(to)
        FlatClosedLineRows.addFresh(to, from is ListChange.Fresh)
        FlatClosedLineRows.addSteps(to, steps)
        return FlatClosedLineRows.endClosedLineRows(to)
    }

    private fun closedLineRowsStep(from: Change<ClosedLine>): Int = when (from) {
        is Change.Remove -> closedLineRowsStep(FlatStep.Remove, from.key as QuestionId, null, null)
        is Change.Put -> closedLineRowsStep(FlatStep.Put, null, from.after as QuestionId?, from.row)
        is Change.Replace -> closedLineRowsStep(FlatStep.Replace, null, null, from.row)
    }

    private fun closedLineRowsStep(step: Int, key: QuestionId?, after: QuestionId?, row: ClosedLine?): Int {
        val itsKey = key?.let { text(it.text) } ?: 0
        val itsAfter = after?.let { text(it.text) } ?: 0
        val itsRow = row?.let { closedLine(it) } ?: 0
        FlatClosedLineStep.startClosedLineStep(to)
        FlatClosedLineStep.addStep(to, step)
        FlatClosedLineStep.addKey(to, itsKey)
        FlatClosedLineStep.addAfter(to, itsAfter)
        FlatClosedLineStep.addRow(to, itsRow)
        return FlatClosedLineStep.endClosedLineStep(to)
    }

    private fun eventLineRows(from: ListChange<EventLine>): Int {
        val steps = when (from) {
            is ListChange.Fresh -> places(from.rows) { eventLineRowsStep(FlatStep.Put, null, null, it) }
            is ListChange.Changes -> places(from.steps) { eventLineRowsStep(it) }
        }
        FlatEventLineRows.startEventLineRows(to)
        FlatEventLineRows.addFresh(to, from is ListChange.Fresh)
        FlatEventLineRows.addSteps(to, steps)
        return FlatEventLineRows.endEventLineRows(to)
    }

    private fun eventLineRowsStep(from: Change<EventLine>): Int = when (from) {
        is Change.Remove -> eventLineRowsStep(FlatStep.Remove, from.key as String, null, null)
        is Change.Put -> eventLineRowsStep(FlatStep.Put, null, from.after as String?, from.row)
        is Change.Replace -> eventLineRowsStep(FlatStep.Replace, null, null, from.row)
    }

    private fun eventLineRowsStep(step: Int, key: String?, after: String?, row: EventLine?): Int {
        val itsKey = key?.let { text(it) } ?: 0
        val itsAfter = after?.let { text(it) } ?: 0
        val itsRow = row?.let { eventLine(it) } ?: 0
        FlatEventLineStep.startEventLineStep(to)
        FlatEventLineStep.addStep(to, step)
        FlatEventLineStep.addKey(to, itsKey)
        FlatEventLineStep.addAfter(to, itsAfter)
        FlatEventLineStep.addRow(to, itsRow)
        return FlatEventLineStep.endEventLineStep(to)
    }

    private fun roomPageRowRows(from: ListChange<RoomPageRow>): Int {
        val steps = when (from) {
            is ListChange.Fresh -> places(from.rows) { roomPageRowRowsStep(FlatStep.Put, null, null, it) }
            is ListChange.Changes -> places(from.steps) { roomPageRowRowsStep(it) }
        }
        FlatRoomPageRowRows.startRoomPageRowRows(to)
        FlatRoomPageRowRows.addFresh(to, from is ListChange.Fresh)
        FlatRoomPageRowRows.addSteps(to, steps)
        return FlatRoomPageRowRows.endRoomPageRowRows(to)
    }

    private fun roomPageRowRowsStep(from: Change<RoomPageRow>): Int = when (from) {
        is Change.Remove -> roomPageRowRowsStep(FlatStep.Remove, from.key as RowKey, null, null)
        is Change.Put -> roomPageRowRowsStep(FlatStep.Put, null, from.after as RowKey?, from.row)
        is Change.Replace -> roomPageRowRowsStep(FlatStep.Replace, null, null, from.row)
    }

    private fun roomPageRowRowsStep(step: Int, key: RowKey?, after: RowKey?, row: RoomPageRow?): Int {
        val itsKey = key?.let { all.rooms.inRoomsRowKey(it) } ?: 0
        val itsAfter = after?.let { all.rooms.inRoomsRowKey(it) } ?: 0
        val itsRow = row?.let { roomPageRow(it) } ?: 0
        FlatRoomPageRowStep.startRoomPageRowStep(to)
        FlatRoomPageRowStep.addStep(to, step)
        FlatRoomPageRowStep.addKey(to, itsKey)
        FlatRoomPageRowStep.addAfter(to, itsAfter)
        FlatRoomPageRowStep.addRow(to, itsRow)
        return FlatRoomPageRowStep.endRoomPageRowStep(to)
    }
}
