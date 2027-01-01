// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.BellFacts
import io.cortexkit.alfonso.bridge.BellOrder
import io.cortexkit.alfonso.bridge.BellPart
import io.cortexkit.alfonso.bridge.BoardFacts
import io.cortexkit.alfonso.bridge.BoardState
import io.cortexkit.alfonso.bridge.BoardTrouble
import io.cortexkit.alfonso.bridge.Change
import io.cortexkit.alfonso.bridge.ChatOf
import io.cortexkit.alfonso.bridge.ClosedLine
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.DetailsFacts
import io.cortexkit.alfonso.bridge.DetailsNews
import io.cortexkit.alfonso.bridge.DockFilter
import io.cortexkit.alfonso.bridge.EventLine
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FilterFacts
import io.cortexkit.alfonso.bridge.FilterNews
import io.cortexkit.alfonso.bridge.FilterRow
import io.cortexkit.alfonso.bridge.FilterValue
import io.cortexkit.alfonso.bridge.FonsoFacts
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.FonsoNews
import io.cortexkit.alfonso.bridge.Goal
import io.cortexkit.alfonso.bridge.HeldBack
import io.cortexkit.alfonso.bridge.HomeFacts
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Lane
import io.cortexkit.alfonso.bridge.LaneRow
import io.cortexkit.alfonso.bridge.Lanes
import io.cortexkit.alfonso.bridge.ListChange
import io.cortexkit.alfonso.bridge.ListFacts
import io.cortexkit.alfonso.bridge.Mood
import io.cortexkit.alfonso.bridge.NameInRoom
import io.cortexkit.alfonso.bridge.NeedsKey
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.Older
import io.cortexkit.alfonso.bridge.OnTheWay
import io.cortexkit.alfonso.bridge.OwnAgreement
import io.cortexkit.alfonso.bridge.PauseWords
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.Quiet
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.RoomEntry
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.RoomLine
import io.cortexkit.alfonso.bridge.RoomListFacts
import io.cortexkit.alfonso.bridge.RoomNews
import io.cortexkit.alfonso.bridge.RoomPageFacts
import io.cortexkit.alfonso.bridge.RoomPageRow
import io.cortexkit.alfonso.bridge.RoomPart
import io.cortexkit.alfonso.bridge.RoomPost
import io.cortexkit.alfonso.bridge.RowPart
import io.cortexkit.alfonso.bridge.ShareFonso
import io.cortexkit.alfonso.bridge.ShareRoom
import io.cortexkit.alfonso.bridge.SilentComputer
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.Speech
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.UnreadableComputer
import io.cortexkit.alfonso.bridge.Unsent
import io.cortexkit.alfonso.bridge.WaitsKey
import io.cortexkit.alfonso.bridge.WhereNow
import io.cortexkit.alfonso.bridge.Words
import io.cortexkit.alfonso.bridge.WorkFacts
import io.cortexkit.alfonso.bridge.WorkLine
import io.cortexkit.alfonso.bridge.WorkPart
import io.cortexkit.alfonso.bridge.flat.ApprovalKey as FlatApprovalKey
import io.cortexkit.alfonso.bridge.flat.Asker as FlatAsker
import io.cortexkit.alfonso.bridge.flat.Badge as FlatBadge
import io.cortexkit.alfonso.bridge.flat.BellFacts as FlatBellFacts
import io.cortexkit.alfonso.bridge.flat.BoardFacts as FlatBoardFacts
import io.cortexkit.alfonso.bridge.flat.BoardLane as FlatBoardLane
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
import io.cortexkit.alfonso.bridge.flat.InApprovalGlanceAsker as FlatInApprovalGlanceAsker
import io.cortexkit.alfonso.bridge.flat.InApprovalGlanceLine as FlatInApprovalGlanceLine
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsGlanceWords as FlatInApprovalwordsGlanceWords
import io.cortexkit.alfonso.bridge.flat.InCausesMessageStanding as FlatInCausesMessageStanding
import io.cortexkit.alfonso.bridge.flat.InDetailsCard as FlatInDetailsCard
import io.cortexkit.alfonso.bridge.flat.InDetailsClosedAsk as FlatInDetailsClosedAsk
import io.cortexkit.alfonso.bridge.flat.InDetailsEvent as FlatInDetailsEvent
import io.cortexkit.alfonso.bridge.flat.InDetailsKindChoice as FlatInDetailsKindChoice
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKey as FlatInDetailsWorkKey
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKind as FlatInDetailsWorkKind
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkRow as FlatInDetailsWorkRow
import io.cortexkit.alfonso.bridge.flat.InProgramsProgram as FlatInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.InRoomsAnswers as FlatInRoomsAnswers
import io.cortexkit.alfonso.bridge.flat.InRoomsListedRoom as FlatInRoomsListedRoom
import io.cortexkit.alfonso.bridge.flat.InRoomsMaking as FlatInRoomsMaking
import io.cortexkit.alfonso.bridge.flat.InRoomsRow as FlatInRoomsRow
import io.cortexkit.alfonso.bridge.flat.InRoomsRowKey as FlatInRoomsRowKey
import io.cortexkit.alfonso.bridge.flat.InRoomsWay as FlatInRoomsWay
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.InWordsStyledText as FlatInWordsStyledText
import io.cortexkit.alfonso.bridge.flat.InWordsWritten as FlatInWordsWritten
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
import io.cortexkit.alfonso.bridge.flat.Running as FlatRunning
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
import io.cortexkit.alfonso.bridge.outbox.MessageId as MessageIdOfOutbox

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ViewsReader(private val all: DownReader) {
    private val askerFace = FlatFace()
    private val bellFactsSilent = FlatSilentComputer()
    private val bellFactsUnreadable = FlatUnreadableComputer()
    private val boardFactsRunning = FlatRunning()
    private val closedLineAsk = FlatInDetailsClosedAsk()
    private val closedLineRowsRow = FlatClosedLine()
    private val closedLineRowsStep = FlatClosedLineStep()
    private val detailsFactsCard = FlatInDetailsCard()
    private val detailsFactsClosed = FlatListFacts()
    private val detailsFactsRow = FlatHomeRow()
    private val detailsFactsSilent = FlatComputerName()
    private val detailsFactsTimeline = FlatListFacts()
    private val detailsFactsWork = FlatWorkFacts()
    private val detailsNewsClosed = FlatClosedLineRows()
    private val detailsNewsFacts = FlatDetailsFacts()
    private val detailsNewsOpen = FlatNeedsRowRows()
    private val detailsNewsTimeline = FlatEventLineRows()
    private val detailsNewsWork = FlatWorkLineRows()
    private val eventLineEvent = FlatInDetailsEvent()
    private val eventLineRowsRow = FlatEventLine()
    private val eventLineRowsStep = FlatEventLineStep()
    private val filterNewsFacts = FlatFilterFacts()
    private val filterNewsRows = FlatFilterRowRows()
    private val filterRowProgram = FlatInProgramsProgram()
    private val filterRowRowsAfter = FlatFilterValue()
    private val filterRowRowsKey = FlatFilterValue()
    private val filterRowRowsRow = FlatFilterRow()
    private val filterRowRowsStep = FlatFilterRowStep()
    private val filterRowValue = FlatFilterValue()
    private val fonsoFactsBoard = FlatBoardFacts()
    private val fonsoFactsRow = FlatHomeRow()
    private val fonsoNewsFacts = FlatFonsoFacts()
    private val fonsoNewsLanes = FlatLaneRowRows()
    private val fonsoNewsNeeds = FlatNeedsRowRows()
    private val goalWay = FlatInRoomsWay()
    private val homeRowBadge = FlatBadge()
    private val homeRowComputer = FlatComputerName()
    private val homeRowFace = FlatFace()
    private val homeRowLanes = FlatLanes()
    private val homeRowReach = FlatReach()
    private val homeRowSpeech = FlatSpeech()
    private val homeRowStanding = FlatStanding()
    private val laneRowLane = FlatBoardLane()
    private val laneRowRowsRow = FlatLaneRow()
    private val laneRowRowsStep = FlatLaneRowStep()
    private val lanesListedLanes = FlatLane()
    private val nameInRoomFace = FlatFace()
    private val needsKeyApprovalApproval = FlatApprovalKey()
    private val needsKeyFeatureWaits = FlatWaitsKey()
    private val needsRowApprovalWords = FlatInApprovalwordsGlanceWords()
    private val needsRowComputerName = FlatComputerName()
    private val needsRowFonso = FlatAsker()
    private val needsRowKey = FlatNeedsKey()
    private val needsRowReach = FlatReach()
    private val needsRowReviewNews = FlatInSentencesSentence()
    private val needsRowRowsAfter = FlatNeedsKey()
    private val needsRowRowsKey = FlatNeedsKey()
    private val needsRowRowsRow = FlatNeedsRow()
    private val needsRowRowsStep = FlatNeedsRowStep()
    private val needsRowWords = FlatWords()
    private val onTheWayToName = FlatComputerName()
    private val roomEntryMakingMaking = FlatInRoomsMaking()
    private val roomEntryRoomRoom = FlatInRoomsListedRoom()
    private val roomLineComputer = FlatComputerName()
    private val roomLineRoom = FlatRoomEntry()
    private val roomNewsFacts = FlatRoomPageFacts()
    private val roomNewsRows = FlatRoomPageRowRows()
    private val roomPageFactsAnswers = FlatInRoomsAnswers()
    private val roomPageFactsComputerName = FlatComputerName()
    private val roomPageFactsGoal = FlatGoal()
    private val roomPageFactsNames = FlatNameInRoom()
    private val roomPageFactsReach = FlatReach()
    private val roomPageRowRowsAfter = FlatInRoomsRowKey()
    private val roomPageRowRowsKey = FlatInRoomsRowKey()
    private val roomPageRowRowsRow = FlatRoomPageRow()
    private val roomPageRowRowsStep = FlatRoomPageRowStep()
    private val roomPageRowThereRow = FlatInRoomsRow()
    private val roomPageRowWaitsAnswers = FlatInRoomsAnswers()
    private val roomPageRowWaitsPlace = FlatInRoomsRowKey()
    private val roomPageRowWaitsPost = FlatRoomPost()
    private val roomPageRowWaitsWritten = FlatInWordsWritten()
    private val roomPostStanding = FlatInCausesMessageStanding()
    private val shareFonsoComputer = FlatComputerName()
    private val shareFonsoFace = FlatFace()
    private val shareRoomComputer = FlatComputerName()
    private val silentComputerName = FlatComputerName()
    private val speechWordsStyledText = FlatInWordsStyledText()
    private val standingHeldCard = FlatApprovalKey()
    private val standingMovingToComputer = FlatComputerName()
    private val standingPausedWords = FlatPauseWords()
    private val standingSwitchStuckProgram = FlatInProgramsProgram()
    private val standingSwitchingToProgram = FlatInProgramsProgram()
    private val unreadableComputerName = FlatComputerName()
    private val whereNowMoves = FlatOnTheWay()
    private val wordsApprovalAsker = FlatInApprovalGlanceAsker()
    private val wordsApprovalLine = FlatInApprovalGlanceLine()
    private val workFactsChosen = FlatInDetailsWorkKind()
    private val workFactsKinds = FlatInDetailsKindChoice()
    private val workFactsList = FlatListFacts()
    private val workLineRow = FlatInDetailsWorkRow()
    private val workLineRowsAfter = FlatInDetailsWorkKey()
    private val workLineRowsKey = FlatInDetailsWorkKey()
    private val workLineRowsRow = FlatWorkLine()
    private val workLineRowsStep = FlatWorkLineStep()

    fun computerName(from: FlatComputerName): ComputerName = ComputerName(
        name = from.name(),
        mark = from.mark(),
    )

    fun reach(from: FlatReach): Reach = when (val variant = from.variant()) {
        FlatReachVariant.Answering -> Reach.Answering
        FlatReachVariant.Connecting -> Reach.Connecting(lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null)
        FlatReachVariant.Silent -> Reach.Silent(
            lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null,
            reason = silentReason(from.reason()),
        )
        FlatReachVariant.Updating -> Reach.Updating
        FlatReachVariant.Refused -> Reach.Refused(lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null)
        FlatReachVariant.NotPaired -> Reach.NotPaired(lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null)
        FlatReachVariant.TooOld -> Reach.TooOld(
            older = older(from.older()),
            lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null,
        )
        else -> throw BadBytes("Reach $variant")
    }

    fun silentReason(number: Int): SilentReason = SilentReason.entries[number]

    fun older(number: Int): Older = Older.entries[number]

    fun needsKey(from: FlatNeedsKey): NeedsKey = when (val variant = from.variant()) {
        FlatNeedsKeyVariant.Approval -> NeedsKey.Approval(
            approval = all.merge.approvalKey(from.approval(needsKeyApprovalApproval)),
        )
        FlatNeedsKeyVariant.Question -> NeedsKey.Question(question = QuestionId(from.question()))
        FlatNeedsKeyVariant.Feature -> NeedsKey.Feature(waits = waitsKey(from.waits(needsKeyFeatureWaits)))
        else -> throw BadBytes("NeedsKey $variant")
    }

    fun waitsKey(from: FlatWaitsKey): WaitsKey = WaitsKey(
        feature = from.feature(),
        code = from.code(),
        computer = ComputerKey(from.computer()),
        since = from.since(),
    )

    fun homeRow(from: FlatHomeRow): HomeRow = HomeRow(
        fonso = FonsoId(from.fonso()),
        name = from.name(),
        tag = from.tag(),
        labels = list(from.labelsLength()) { from.labels(it) },
        project = from.project(),
        face = face(from.face(homeRowFace)),
        mood = mood(from.mood()),
        badge = all.merge.badge(from.badge(homeRowBadge)),
        quiet = if (from.hasQuiet()) quiet(from.quiet()) else null,
        standing = standing(from.standing(homeRowStanding)),
        speech = speech(from.speech(homeRowSpeech)),
        lanes = lanes(from.lanes(homeRowLanes)),
        computer = from.computer(homeRowComputer)?.let { computerName(it) },
        on = from.on()?.let { ComputerKey(it) },
        reach = from.reach(homeRowReach)?.let { reach(it) },
        unreadableParts = list(from.unreadablePartsLength()) { rowPart(from.unreadableParts(it)) },
        unsent = if (from.hasUnsent()) unsent(from.unsent()) else null,
    )

    fun face(from: FlatFace): Face = Face(
        file = from.file(),
        color = if (from.hasColor()) Rgb(from.color().toInt()) else null,
    )

    fun mood(number: Int): Mood = Mood.entries[number]

    fun quiet(number: Int): Quiet = Quiet.entries[number]

    fun standing(from: FlatStanding): Standing = when (val variant = from.variant()) {
        FlatStandingVariant.Refused -> Standing.Refused(lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null)
        FlatStandingVariant.TooOld -> Standing.TooOld(
            older = older(from.older()),
            lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null,
        )
        FlatStandingVariant.NotAnswering -> Standing.NotAnswering(lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null)
        FlatStandingVariant.Connecting -> Standing.Connecting(lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null)
        FlatStandingVariant.Updating -> Standing.Updating
        FlatStandingVariant.Archived -> Standing.Archived
        FlatStandingVariant.SwitchingTo -> Standing.SwitchingTo(
            program = all.programs.inProgramsProgram(from.program(standingSwitchingToProgram)),
        )
        FlatStandingVariant.SwitchStuck -> Standing.SwitchStuck(
            program = all.programs.inProgramsProgram(from.program(standingSwitchStuckProgram)),
        )
        FlatStandingVariant.MovingTo -> Standing.MovingTo(
            computer = from.computer(standingMovingToComputer)?.let { computerName(it) },
            waiting = from.waiting(),
        )
        FlatStandingVariant.Elsewhere -> Standing.Elsewhere(name = from.name(), notPaired = from.notPaired())
        FlatStandingVariant.Unknown -> Standing.Unknown
        FlatStandingVariant.NotReadYet -> Standing.NotReadYet
        FlatStandingVariant.Unreadable -> Standing.Unreadable
        FlatStandingVariant.MovedAway -> Standing.MovedAway(at = from.at())
        FlatStandingVariant.NotRunning -> Standing.NotRunning(endedAt = if (from.hasEndedAt()) from.endedAt() else null)
        FlatStandingVariant.Admission -> Standing.Admission(temporary = from.temporary())
        FlatStandingVariant.Held -> Standing.Held(
            why = heldBack(from.why()),
            says = from.says(),
            card = from.card(standingHeldCard)?.let { all.merge.approvalKey(it) },
        )
        FlatStandingVariant.Paused -> Standing.Paused(words = pauseWords(from.words(standingPausedWords)))
        FlatStandingVariant.Working -> Standing.Working
        FlatStandingVariant.Blocked -> Standing.Blocked
        FlatStandingVariant.Failed -> Standing.Failed(at = from.at())
        FlatStandingVariant.Idle -> Standing.Idle(since = if (from.hasSince()) from.since() else null)
        else -> throw BadBytes("Standing $variant")
    }

    fun heldBack(number: Int): HeldBack = HeldBack.entries[number]

    fun pauseWords(from: FlatPauseWords): PauseWords = PauseWords(
        line = from.line(),
        sentence = from.sentence(),
    )

    fun speech(from: FlatSpeech): Speech = when (val variant = from.variant()) {
        FlatSpeechVariant.Words -> Speech.Words(
            styledText = all.words.inWordsStyledText(from.styledText(speechWordsStyledText)),
        )
        FlatSpeechVariant.NothingPosted -> Speech.NothingPosted
        FlatSpeechVariant.NotReadYet -> Speech.NotReadYet
        FlatSpeechVariant.CouldntBeRead -> Speech.CouldntBeRead
        else -> throw BadBytes("Speech $variant")
    }

    fun lanes(from: FlatLanes): Lanes = when (val variant = from.variant()) {
        FlatLanesVariant.Listed -> Lanes.Listed(
            lanes = list(from.lanesLength()) { lane(from.lanes(lanesListedLanes, it)) },
            more = from.more(),
        )
        FlatLanesVariant.NoBoard -> Lanes.NoBoard
        FlatLanesVariant.NotReadYet -> Lanes.NotReadYet
        FlatLanesVariant.CouldntBeRead -> Lanes.CouldntBeRead
        else -> throw BadBytes("Lanes $variant")
    }

    fun lane(from: FlatLane): Lane = Lane(
        id = from.id(),
        title = from.title(),
        done = from.done(),
        active = from.active(),
        waitingForOthers = from.waitingForOthers(),
        waitingForPerson = from.waitingForPerson(),
        pending = from.pending(),
    )

    fun rowPart(number: Int): RowPart = RowPart.entries[number]

    fun unsent(number: Int): Unsent = Unsent.entries[number]

    fun homeFacts(from: FlatHomeFacts): HomeFacts = HomeFacts(
        chosen = from.chosen()?.let { FonsoId(it) },
        namesRead = from.namesRead(),
        paired = from.paired(),
        offline = from.offline(),
        filter = dockFilter(from.filter()),
        roomsNameYou = from.roomsNameYou(),
    )

    fun dockFilter(number: Int): DockFilter = DockFilter.entries[number]

    fun needsRow(from: FlatNeedsRow): NeedsRow = NeedsRow(
        key = needsKey(from.key(needsRowKey)),
        computer = ComputerKey(from.computer()),
        answerTo = if (from.hasAnswerTo()) from.answerTo() else null,
        fonso = from.fonso(needsRowFonso)?.let { asker(it) },
        byWorker = from.byWorker(),
        words = words(from.words(needsRowWords)),
        approvalWords = from.approvalWords(needsRowApprovalWords)?.let { all.approvalwords.inApprovalwordsGlanceWords(it) },
        reviewNews = from.reviewNews(needsRowReviewNews)?.let { all.sentences.inSentencesSentence(it) },
        stops = from.stops(),
        hardToUndo = from.hardToUndo(),
        draft = from.draft(),
        kept = from.kept(),
        askedAt = if (from.hasAskedAt()) from.askedAt() else null,
        decidesAt = if (from.hasDecidesAt()) from.decidesAt() else null,
        endsAt = if (from.hasEndsAt()) from.endsAt() else null,
        ended = from.ended(),
        computerName = from.computerName(needsRowComputerName)?.let { computerName(it) },
        reach = reach(from.reach(needsRowReach)),
        readable = from.readable(),
        moving = from.moving(),
    )

    fun asker(from: FlatAsker): Asker = Asker(
        fonso = FonsoId(from.fonso()),
        name = from.name(),
        face = face(from.face(askerFace)),
    )

    fun words(from: FlatWords): Words = when (val variant = from.variant()) {
        FlatWordsVariant.Text -> Words.Text(text = from.text())
        FlatWordsVariant.Approval -> Words.Approval(
            line = all.approval.inApprovalGlanceLine(from.line(wordsApprovalLine)),
            asker = all.approval.inApprovalGlanceAsker(from.asker(wordsApprovalAsker)),
        )
        FlatWordsVariant.Missing -> Words.Missing
        else -> throw BadBytes("Words $variant")
    }

    fun bellFacts(from: FlatBellFacts): BellFacts = BellFacts(
        approvals = from.approvals(),
        questions = from.questions(),
        account = from.account(),
        features = from.features(),
        notices = from.notices(),
        order = bellOrder(from.order()),
        silent = list(from.silentLength()) { silentComputer(from.silent(bellFactsSilent, it)) },
        unreadable = list(from.unreadableLength()) { unreadableComputer(from.unreadable(bellFactsUnreadable, it)) },
        offline = from.offline(),
        nothingWaits = from.nothingWaits(),
    )

    fun bellOrder(number: Int): BellOrder = BellOrder.entries[number]

    fun silentComputer(from: FlatSilentComputer): SilentComputer = SilentComputer(
        computer = ComputerKey(from.computer()),
        name = computerName(from.name(silentComputerName)),
        lastAnswer = if (from.hasLastAnswer()) from.lastAnswer() else null,
        refused = from.refused(),
        tooOld = if (from.hasTooOld()) older(from.tooOld()) else null,
    )

    fun unreadableComputer(from: FlatUnreadableComputer): UnreadableComputer = UnreadableComputer(
        computer = ComputerKey(from.computer()),
        name = computerName(from.name(unreadableComputerName)),
        parts = list(from.partsLength()) { bellPart(from.parts(it)) },
    )

    fun bellPart(number: Int): BellPart = BellPart.entries[number]

    fun filterNews(from: FlatFilterNews): FilterNews = FilterNews(
        rows = filterRowRows(from.rows(filterNewsRows)),
        facts = filterFacts(from.facts(filterNewsFacts)),
    )

    fun filterRow(from: FlatFilterRow): FilterRow = FilterRow(
        value = filterValue(from.value(filterRowValue)),
        program = from.program(filterRowProgram)?.let { all.programs.inProgramsProgram(it) },
        name = from.name(),
        mark = from.mark(),
        isChosen = from.isChosen(),
        fonsos = from.fonsos(),
    )

    fun filterValue(from: FlatFilterValue): FilterValue = when (val variant = from.variant()) {
        FlatFilterValueVariant.Workspace -> FilterValue.Workspace(id = from.id())
        FlatFilterValueVariant.Program -> FilterValue.Program(word = from.word())
        FlatFilterValueVariant.Label -> FilterValue.Label(label = from.label())
        FlatFilterValueVariant.Computer -> FilterValue.Computer(computer = ComputerKey(from.computer()))
        FlatFilterValueVariant.Project -> FilterValue.Project(id = from.id())
        else -> throw BadBytes("FilterValue $variant")
    }

    fun filterFacts(from: FlatFilterFacts): FilterFacts = FilterFacts(
        fits = from.fits(),
        of = from.of(),
    )

    fun fonsoNews(from: FlatFonsoNews): FonsoNews = FonsoNews(
        needs = needsRowRows(from.needs(fonsoNewsNeeds)),
        lanes = laneRowRows(from.lanes(fonsoNewsLanes)),
        facts = fonsoFacts(from.facts(fonsoNewsFacts)),
    )

    fun laneRow(from: FlatLaneRow): LaneRow = LaneRow(
        lane = all.board.boardLane(from.lane(laneRowLane)),
        later = if (from.hasLater()) from.later() else null,
    )

    fun fonsoFacts(from: FlatFonsoFacts): FonsoFacts = FonsoFacts(
        row = from.row(fonsoFactsRow)?.let { homeRow(it) },
        board = boardFacts(from.board(fonsoFactsBoard)),
    )

    fun boardFacts(from: FlatBoardFacts): BoardFacts = BoardFacts(
        state = boardState(from.state()),
        asOf = if (from.hasAsOf()) from.asOf() else null,
        trouble = if (from.hasTrouble()) boardTrouble(from.trouble()) else null,
        unreadableLanes = from.unreadableLanes(),
        running = list(from.runningLength()) { all.board.running(from.running(boardFactsRunning, it)) },
    )

    fun boardState(number: Int): BoardState = BoardState.entries[number]

    fun boardTrouble(number: Int): BoardTrouble = BoardTrouble.entries[number]

    fun detailsNews(from: FlatDetailsNews): DetailsNews = DetailsNews(
        work = workLineRows(from.work(detailsNewsWork)),
        open = needsRowRows(from.open(detailsNewsOpen)),
        closed = closedLineRows(from.closed(detailsNewsClosed)),
        timeline = eventLineRows(from.timeline(detailsNewsTimeline)),
        facts = detailsFacts(from.facts(detailsNewsFacts)),
    )

    fun workLine(from: FlatWorkLine): WorkLine = WorkLine(
        part = workPart(from.part()),
        row = all.details.inDetailsWorkRow(from.row(workLineRow)),
    )

    fun workPart(number: Int): WorkPart = WorkPart.entries[number]

    fun closedLine(from: FlatClosedLine): ClosedLine = ClosedLine(
        ask = all.details.inDetailsClosedAsk(from.ask(closedLineAsk)),
    )

    fun eventLine(from: FlatEventLine): EventLine = EventLine(
        event = all.details.inDetailsEvent(from.event(eventLineEvent)),
    )

    fun detailsFacts(from: FlatDetailsFacts): DetailsFacts = DetailsFacts(
        row = from.row(detailsFactsRow)?.let { homeRow(it) },
        work = workFacts(from.work(detailsFactsWork)),
        closed = listFacts(from.closed(detailsFactsClosed)),
        timeline = listFacts(from.timeline(detailsFactsTimeline)),
        shellsOffered = if (from.hasShellsOffered()) from.shellsOffered() else null,
        asOf = if (from.hasAsOf()) from.asOf() else null,
        silent = from.silent(detailsFactsSilent)?.let { computerName(it) },
        trouble = if (from.hasTrouble()) boardTrouble(from.trouble()) else null,
        card = from.card(detailsFactsCard)?.let { all.details.inDetailsCard(it) },
    )

    fun workFacts(from: FlatWorkFacts): WorkFacts = WorkFacts(
        list = listFacts(from.list(workFactsList)),
        kinds = list(from.kindsLength()) { all.details.inDetailsKindChoice(from.kinds(workFactsKinds, it)) },
        chosen = from.chosen(workFactsChosen)?.let { all.details.inDetailsWorkKind(it) },
        active = if (from.hasActive()) from.active() else null,
        runningCount = if (from.hasRunningCount()) from.runningCount() else null,
        pausedCount = if (from.hasPausedCount()) from.pausedCount() else null,
        waitingCount = if (from.hasWaitingCount()) from.waitingCount() else null,
    )

    fun listFacts(from: FlatListFacts): ListFacts = ListFacts(
        first = all.details.inDetailsFirst(from.first()),
        older = all.details.inDetailsOlder(from.older()),
        unreadable = from.unreadable(),
    )

    fun roomLine(from: FlatRoomLine): RoomLine = RoomLine(
        part = roomPart(from.part()),
        room = roomEntry(from.room(roomLineRoom)),
        computer = from.computer(roomLineComputer)?.let { computerName(it) },
    )

    fun roomPart(number: Int): RoomPart = RoomPart.entries[number]

    fun roomEntry(from: FlatRoomEntry): RoomEntry = when (val variant = from.variant()) {
        FlatRoomEntryVariant.Making -> RoomEntry.Making(making = all.rooms.inRoomsMaking(from.making(roomEntryMakingMaking)))
        FlatRoomEntryVariant.Room -> RoomEntry.Room(room = all.rooms.inRoomsListedRoom(from.room(roomEntryRoomRoom)))
        else -> throw BadBytes("RoomEntry $variant")
    }

    fun roomListFacts(from: FlatRoomListFacts): RoomListFacts = RoomListFacts(
        isRead = from.isRead(),
        isWhole = from.isWhole(),
        mayCome = from.mayCome(),
    )

    fun roomPost(from: FlatRoomPost): RoomPost = RoomPost(
        id = MessageIdOfOutbox(from.id()),
        room = RoomId(from.room()),
        text = from.text(),
        written = from.written(),
        standing = all.causes.inCausesMessageStanding(from.standing(roomPostStanding)),
        helpOn = from.helpOn()?.let { ComputerKey(it) },
    )

    fun roomNews(from: FlatRoomNews): RoomNews = RoomNews(
        rows = roomPageRowRows(from.rows(roomNewsRows)),
        facts = roomPageFacts(from.facts(roomNewsFacts)),
    )

    fun roomPageRow(from: FlatRoomPageRow): RoomPageRow = when (val variant = from.variant()) {
        FlatRoomPageRowVariant.There -> RoomPageRow.There(
            row = all.rooms.inRoomsRow(from.row(roomPageRowThereRow)),
            agreement = ownAgreement(from.agreement()),
        )
        FlatRoomPageRowVariant.Waits -> RoomPageRow.Waits(
            place = all.rooms.inRoomsRowKey(from.place(roomPageRowWaitsPlace)),
            post = roomPost(from.post(roomPageRowWaitsPost)),
            written = all.words.inWordsWritten(from.written(roomPageRowWaitsWritten)),
            answers = from.answers(roomPageRowWaitsAnswers)?.let { all.rooms.inRoomsAnswers(it) },
        )
        else -> throw BadBytes("RoomPageRow $variant")
    }

    fun ownAgreement(number: Int): OwnAgreement = OwnAgreement.entries[number]

    fun roomPageFacts(from: FlatRoomPageFacts): RoomPageFacts = RoomPageFacts(
        title = from.title(),
        kind = all.rooms.inRoomsRoomKind(from.kind()),
        state = all.rooms.inRoomsRoomState(from.state()),
        fault = if (from.hasFault()) all.rooms.inRoomsFault(from.fault()) else null,
        hub = if (from.hasHub()) all.rooms.inRoomsHubTrouble(from.hub()) else null,
        person = from.person(),
        canPost = if (from.hasCanPost()) from.canPost() else null,
        isEmpty = from.isEmpty(),
        isBehind = from.isBehind(),
        computer = from.computer()?.let { ComputerKey(it) },
        computerName = from.computerName(roomPageFactsComputerName)?.let { computerName(it) },
        reach = from.reach(roomPageFactsReach)?.let { reach(it) },
        trouble = if (from.hasTrouble()) boardTrouble(from.trouble()) else null,
        goal = from.goal(roomPageFactsGoal)?.let { goal(it) },
        answers = from.answers(roomPageFactsAnswers)?.let { all.rooms.inRoomsAnswers(it) },
        names = list(from.namesLength()) { nameInRoom(from.names(roomPageFactsNames, it)) },
        offersAll = from.offersAll(),
    )

    fun goal(from: FlatGoal): Goal = Goal(
        number = from.number(),
        seq = from.seq(),
        way = all.rooms.inRoomsWay(from.way(goalWay)),
    )

    fun nameInRoom(from: FlatNameInRoom): NameInRoom = NameInRoom(
        name = from.name(),
        fonso = from.fonso()?.let { FonsoId(it) },
        face = face(from.face(nameInRoomFace)),
    )

    fun shareFonso(from: FlatShareFonso): ShareFonso = ShareFonso(
        fonso = FonsoId(from.fonso()),
        name = from.name(),
        tag = from.tag(),
        face = face(from.face(shareFonsoFace)),
        computer = from.computer(shareFonsoComputer)?.let { computerName(it) },
    )

    fun shareRoom(from: FlatShareRoom): ShareRoom = ShareRoom(
        room = RoomId(from.room()),
        on = ComputerKey(from.on()),
        title = from.title(),
        computer = from.computer(shareRoomComputer)?.let { computerName(it) },
    )

    fun whereNow(from: FlatWhereNow): WhereNow = WhereNow(
        on = from.on(),
        moves = from.moves(whereNowMoves)?.let { onTheWay(it) },
    )

    fun onTheWay(from: FlatOnTheWay): OnTheWay = OnTheWay(
        cut = from.cut(),
        from = from.from(),
        to = from.to(),
        toName = from.toName(onTheWayToName)?.let { computerName(it) },
    )

    fun chatOf(from: FlatChatOf): ChatOf = when (val variant = from.variant()) {
        FlatChatOfVariant.At -> ChatOf.At(
            computer = ComputerKey(from.computer()),
            harness = from.harness(),
            session = from.session(),
        )
        FlatChatOfVariant.Moving -> ChatOf.Moving
        FlatChatOfVariant.OutOfReach -> ChatOf.OutOfReach
        FlatChatOfVariant.Archived -> ChatOf.Archived
        FlatChatOfVariant.Unknown -> ChatOf.Unknown
        else -> throw BadBytes("ChatOf $variant")
    }

    private fun needsRowRows(from: FlatNeedsRowRows): ListChange<NeedsRow> {
        val count = from.stepsLength()
        if (from.fresh()) return ListChange.Fresh(list(count) { needsRow(from.steps(needsRowRowsStep, it).row(needsRowRowsRow)) })
        return ListChange.Changes(
            list(count) { place ->
                needsRowRowsStep(from.steps(needsRowRowsStep, place))
            },
        )
    }

    private fun needsRowRowsStep(from: FlatNeedsRowStep): Change<NeedsRow> = when (val step = from.step()) {
        FlatStep.Remove -> Change.Remove(needsKey(from.key(needsRowRowsKey)))
        FlatStep.Put -> Change.Put(from.after(needsRowRowsAfter)?.let { needsKey(it) }, needsRow(from.row(needsRowRowsRow)))
        FlatStep.Replace -> Change.Replace(needsRow(from.row(needsRowRowsRow)))
        else -> throw BadBytes("step $step")
    }

    private fun filterRowRows(from: FlatFilterRowRows): ListChange<FilterRow> {
        val count = from.stepsLength()
        if (from.fresh()) return ListChange.Fresh(list(count) { filterRow(from.steps(filterRowRowsStep, it).row(filterRowRowsRow)) })
        return ListChange.Changes(
            list(count) { place ->
                filterRowRowsStep(from.steps(filterRowRowsStep, place))
            },
        )
    }

    private fun filterRowRowsStep(from: FlatFilterRowStep): Change<FilterRow> = when (val step = from.step()) {
        FlatStep.Remove -> Change.Remove(filterValue(from.key(filterRowRowsKey)))
        FlatStep.Put -> Change.Put(from.after(filterRowRowsAfter)?.let { filterValue(it) }, filterRow(from.row(filterRowRowsRow)))
        FlatStep.Replace -> Change.Replace(filterRow(from.row(filterRowRowsRow)))
        else -> throw BadBytes("step $step")
    }

    private fun laneRowRows(from: FlatLaneRowRows): ListChange<LaneRow> {
        val count = from.stepsLength()
        if (from.fresh()) return ListChange.Fresh(list(count) { laneRow(from.steps(laneRowRowsStep, it).row(laneRowRowsRow)) })
        return ListChange.Changes(
            list(count) { place ->
                laneRowRowsStep(from.steps(laneRowRowsStep, place))
            },
        )
    }

    private fun laneRowRowsStep(from: FlatLaneRowStep): Change<LaneRow> = when (val step = from.step()) {
        FlatStep.Remove -> Change.Remove(from.key())
        FlatStep.Put -> Change.Put(from.after(), laneRow(from.row(laneRowRowsRow)))
        FlatStep.Replace -> Change.Replace(laneRow(from.row(laneRowRowsRow)))
        else -> throw BadBytes("step $step")
    }

    private fun workLineRows(from: FlatWorkLineRows): ListChange<WorkLine> {
        val count = from.stepsLength()
        if (from.fresh()) return ListChange.Fresh(list(count) { workLine(from.steps(workLineRowsStep, it).row(workLineRowsRow)) })
        return ListChange.Changes(
            list(count) { place ->
                workLineRowsStep(from.steps(workLineRowsStep, place))
            },
        )
    }

    private fun workLineRowsStep(from: FlatWorkLineStep): Change<WorkLine> = when (val step = from.step()) {
        FlatStep.Remove -> Change.Remove(all.details.inDetailsWorkKey(from.key(workLineRowsKey)))
        FlatStep.Put -> Change.Put(from.after(workLineRowsAfter)?.let { all.details.inDetailsWorkKey(it) }, workLine(from.row(workLineRowsRow)))
        FlatStep.Replace -> Change.Replace(workLine(from.row(workLineRowsRow)))
        else -> throw BadBytes("step $step")
    }

    private fun closedLineRows(from: FlatClosedLineRows): ListChange<ClosedLine> {
        val count = from.stepsLength()
        if (from.fresh()) return ListChange.Fresh(list(count) { closedLine(from.steps(closedLineRowsStep, it).row(closedLineRowsRow)) })
        return ListChange.Changes(
            list(count) { place ->
                closedLineRowsStep(from.steps(closedLineRowsStep, place))
            },
        )
    }

    private fun closedLineRowsStep(from: FlatClosedLineStep): Change<ClosedLine> = when (val step = from.step()) {
        FlatStep.Remove -> Change.Remove(QuestionId(from.key()))
        FlatStep.Put -> Change.Put(from.after()?.let { QuestionId(it) }, closedLine(from.row(closedLineRowsRow)))
        FlatStep.Replace -> Change.Replace(closedLine(from.row(closedLineRowsRow)))
        else -> throw BadBytes("step $step")
    }

    private fun eventLineRows(from: FlatEventLineRows): ListChange<EventLine> {
        val count = from.stepsLength()
        if (from.fresh()) return ListChange.Fresh(list(count) { eventLine(from.steps(eventLineRowsStep, it).row(eventLineRowsRow)) })
        return ListChange.Changes(
            list(count) { place ->
                eventLineRowsStep(from.steps(eventLineRowsStep, place))
            },
        )
    }

    private fun eventLineRowsStep(from: FlatEventLineStep): Change<EventLine> = when (val step = from.step()) {
        FlatStep.Remove -> Change.Remove(from.key())
        FlatStep.Put -> Change.Put(from.after(), eventLine(from.row(eventLineRowsRow)))
        FlatStep.Replace -> Change.Replace(eventLine(from.row(eventLineRowsRow)))
        else -> throw BadBytes("step $step")
    }

    private fun roomPageRowRows(from: FlatRoomPageRowRows): ListChange<RoomPageRow> {
        val count = from.stepsLength()
        if (from.fresh()) return ListChange.Fresh(list(count) { roomPageRow(from.steps(roomPageRowRowsStep, it).row(roomPageRowRowsRow)) })
        return ListChange.Changes(
            list(count) { place ->
                roomPageRowRowsStep(from.steps(roomPageRowRowsStep, place))
            },
        )
    }

    private fun roomPageRowRowsStep(from: FlatRoomPageRowStep): Change<RoomPageRow> = when (val step = from.step()) {
        FlatStep.Remove -> Change.Remove(all.rooms.inRoomsRowKey(from.key(roomPageRowRowsKey)))
        FlatStep.Put -> Change.Put(from.after(roomPageRowRowsAfter)?.let { all.rooms.inRoomsRowKey(it) }, roomPageRow(from.row(roomPageRowRowsRow)))
        FlatStep.Replace -> Change.Replace(roomPageRow(from.row(roomPageRowRowsRow)))
        else -> throw BadBytes("step $step")
    }
}
