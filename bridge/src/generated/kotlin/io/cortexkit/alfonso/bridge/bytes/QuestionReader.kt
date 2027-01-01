// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.flat.Asker as FlatAsker
import io.cortexkit.alfonso.bridge.flat.CanAdd as FlatCanAdd
import io.cortexkit.alfonso.bridge.flat.ComputerName as FlatComputerName
import io.cortexkit.alfonso.bridge.flat.InHiringProposalPage as FlatInHiringProposalPage
import io.cortexkit.alfonso.bridge.flat.InNotesCount as FlatInNotesCount
import io.cortexkit.alfonso.bridge.flat.InNotesProblem as FlatInNotesProblem
import io.cortexkit.alfonso.bridge.flat.InQuestionAbout as FlatInQuestionAbout
import io.cortexkit.alfonso.bridge.flat.InQuestionAlong as FlatInQuestionAlong
import io.cortexkit.alfonso.bridge.flat.InQuestionAlongVariant as FlatInQuestionAlongVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionAnswering as FlatInQuestionAnswering
import io.cortexkit.alfonso.bridge.flat.InQuestionAnsweringVariant as FlatInQuestionAnsweringVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachment as FlatInQuestionAttachment
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachmentKind as FlatInQuestionAttachmentKind
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachmentKindVariant as FlatInQuestionAttachmentKindVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachmentNews as FlatInQuestionAttachmentNews
import io.cortexkit.alfonso.bridge.flat.InQuestionCan as FlatInQuestionCan
import io.cortexkit.alfonso.bridge.flat.InQuestionCanceled as FlatInQuestionCanceled
import io.cortexkit.alfonso.bridge.flat.InQuestionCanceledVariant as FlatInQuestionCanceledVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionCannotAnswer as FlatInQuestionCannotAnswer
import io.cortexkit.alfonso.bridge.flat.InQuestionCannotAnswerVariant as FlatInQuestionCannotAnswerVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionChosenBy as FlatInQuestionChosenBy
import io.cortexkit.alfonso.bridge.flat.InQuestionChosenByVariant as FlatInQuestionChosenByVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionClosedActions as FlatInQuestionClosedActions
import io.cortexkit.alfonso.bridge.flat.InQuestionClosedActionsVariant as FlatInQuestionClosedActionsVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionDocumentNotes as FlatInQuestionDocumentNotes
import io.cortexkit.alfonso.bridge.flat.InQuestionEarlierNotes as FlatInQuestionEarlierNotes
import io.cortexkit.alfonso.bridge.flat.InQuestionEarlierOutcome as FlatInQuestionEarlierOutcome
import io.cortexkit.alfonso.bridge.flat.InQuestionEarlierOutcomeVariant as FlatInQuestionEarlierOutcomeVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionEntry as FlatInQuestionEntry
import io.cortexkit.alfonso.bridge.flat.InQuestionField as FlatInQuestionField
import io.cortexkit.alfonso.bridge.flat.InQuestionFieldVariant as FlatInQuestionFieldVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionFormField as FlatInQuestionFormField
import io.cortexkit.alfonso.bridge.flat.InQuestionFormFieldVariant as FlatInQuestionFormFieldVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionFormOption as FlatInQuestionFormOption
import io.cortexkit.alfonso.bridge.flat.InQuestionFormRow as FlatInQuestionFormRow
import io.cortexkit.alfonso.bridge.flat.InQuestionHowFar as FlatInQuestionHowFar
import io.cortexkit.alfonso.bridge.flat.InQuestionKept as FlatInQuestionKept
import io.cortexkit.alfonso.bridge.flat.InQuestionLeaves as FlatInQuestionLeaves
import io.cortexkit.alfonso.bridge.flat.InQuestionNoPhoto as FlatInQuestionNoPhoto
import io.cortexkit.alfonso.bridge.flat.InQuestionNoPhotoVariant as FlatInQuestionNoPhotoVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionNotice as FlatInQuestionNotice
import io.cortexkit.alfonso.bridge.flat.InQuestionNoticeVariant as FlatInQuestionNoticeVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionOpens as FlatInQuestionOpens
import io.cortexkit.alfonso.bridge.flat.InQuestionOpensVariant as FlatInQuestionOpensVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionOptionRow as FlatInQuestionOptionRow
import io.cortexkit.alfonso.bridge.flat.InQuestionOwnWords as FlatInQuestionOwnWords
import io.cortexkit.alfonso.bridge.flat.InQuestionOwnWordsFor as FlatInQuestionOwnWordsFor
import io.cortexkit.alfonso.bridge.flat.InQuestionOwnWordsForVariant as FlatInQuestionOwnWordsForVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionPage as FlatInQuestionPage
import io.cortexkit.alfonso.bridge.flat.InQuestionPhotoProblem as FlatInQuestionPhotoProblem
import io.cortexkit.alfonso.bridge.flat.InQuestionPhotoProblemVariant as FlatInQuestionPhotoProblemVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionPhotoRow as FlatInQuestionPhotoRow
import io.cortexkit.alfonso.bridge.flat.InQuestionPhotos as FlatInQuestionPhotos
import io.cortexkit.alfonso.bridge.flat.InQuestionPrevious as FlatInQuestionPrevious
import io.cortexkit.alfonso.bridge.flat.InQuestionProblem as FlatInQuestionProblem
import io.cortexkit.alfonso.bridge.flat.InQuestionProblemVariant as FlatInQuestionProblemVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionQuestionReviewNews as FlatInQuestionQuestionReviewNews
import io.cortexkit.alfonso.bridge.flat.InQuestionRecipient as FlatInQuestionRecipient
import io.cortexkit.alfonso.bridge.flat.InQuestionRecordedAnswer as FlatInQuestionRecordedAnswer
import io.cortexkit.alfonso.bridge.flat.InQuestionRecordedAnswerVariant as FlatInQuestionRecordedAnswerVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionRecordedItem as FlatInQuestionRecordedItem
import io.cortexkit.alfonso.bridge.flat.InQuestionRecordedWhole as FlatInQuestionRecordedWhole
import io.cortexkit.alfonso.bridge.flat.InQuestionRecordedWholeVariant as FlatInQuestionRecordedWholeVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionReviewedDocument as FlatInQuestionReviewedDocument
import io.cortexkit.alfonso.bridge.flat.InQuestionRound as FlatInQuestionRound
import io.cortexkit.alfonso.bridge.flat.InQuestionSays as FlatInQuestionSays
import io.cortexkit.alfonso.bridge.flat.InQuestionSaysVariant as FlatInQuestionSaysVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionSending as FlatInQuestionSending
import io.cortexkit.alfonso.bridge.flat.InQuestionSettled as FlatInQuestionSettled
import io.cortexkit.alfonso.bridge.flat.InQuestionSettledVariant as FlatInQuestionSettledVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionSilence as FlatInQuestionSilence
import io.cortexkit.alfonso.bridge.flat.InQuestionSilenceVariant as FlatInQuestionSilenceVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionSpeaker as FlatInQuestionSpeaker
import io.cortexkit.alfonso.bridge.flat.InQuestionSpeakerVariant as FlatInQuestionSpeakerVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionState as FlatInQuestionState
import io.cortexkit.alfonso.bridge.flat.InQuestionStateVariant as FlatInQuestionStateVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionTextField as FlatInQuestionTextField
import io.cortexkit.alfonso.bridge.flat.InQuestionWaitingNotes as FlatInQuestionWaitingNotes
import io.cortexkit.alfonso.bridge.flat.InQuestionWay as FlatInQuestionWay
import io.cortexkit.alfonso.bridge.flat.InQuestionWayVariant as FlatInQuestionWayVariant
import io.cortexkit.alfonso.bridge.flat.InQuestionWho as FlatInQuestionWho
import io.cortexkit.alfonso.bridge.flat.InQuestionWhy as FlatInQuestionWhy
import io.cortexkit.alfonso.bridge.flat.InQuestionWhyVariant as FlatInQuestionWhyVariant
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.InWordsWritten as FlatInWordsWritten
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32
import io.cortexkit.alfonso.bridge.notes.ReviewId as ReviewIdOfNotes
import io.cortexkit.alfonso.bridge.question.About as AboutOfQuestion
import io.cortexkit.alfonso.bridge.question.AgainAction as AgainActionOfQuestion
import io.cortexkit.alfonso.bridge.question.AgainBlocked as AgainBlockedOfQuestion
import io.cortexkit.alfonso.bridge.question.Along as AlongOfQuestion
import io.cortexkit.alfonso.bridge.question.AnsweredBy as AnsweredByOfQuestion
import io.cortexkit.alfonso.bridge.question.Answering as AnsweringOfQuestion
import io.cortexkit.alfonso.bridge.question.Armed as ArmedOfQuestion
import io.cortexkit.alfonso.bridge.question.Attachment as AttachmentOfQuestion
import io.cortexkit.alfonso.bridge.question.AttachmentKind as AttachmentKindOfQuestion
import io.cortexkit.alfonso.bridge.question.AttachmentNews as AttachmentNewsOfQuestion
import io.cortexkit.alfonso.bridge.question.Can as CanOfQuestion
import io.cortexkit.alfonso.bridge.question.Canceled as CanceledOfQuestion
import io.cortexkit.alfonso.bridge.question.CannotAnswer as CannotAnswerOfQuestion
import io.cortexkit.alfonso.bridge.question.ChosenBy as ChosenByOfQuestion
import io.cortexkit.alfonso.bridge.question.ClosedActions as ClosedActionsOfQuestion
import io.cortexkit.alfonso.bridge.question.DocumentNotes as DocumentNotesOfQuestion
import io.cortexkit.alfonso.bridge.question.EarlierNotes as EarlierNotesOfQuestion
import io.cortexkit.alfonso.bridge.question.EarlierOutcome as EarlierOutcomeOfQuestion
import io.cortexkit.alfonso.bridge.question.Entry as EntryOfQuestion
import io.cortexkit.alfonso.bridge.question.Field as FieldOfQuestion
import io.cortexkit.alfonso.bridge.question.FormField as FormFieldOfQuestion
import io.cortexkit.alfonso.bridge.question.FormOption as FormOptionOfQuestion
import io.cortexkit.alfonso.bridge.question.FormRow as FormRowOfQuestion
import io.cortexkit.alfonso.bridge.question.HowFar as HowFarOfQuestion
import io.cortexkit.alfonso.bridge.question.Kept as KeptOfQuestion
import io.cortexkit.alfonso.bridge.question.Leaves as LeavesOfQuestion
import io.cortexkit.alfonso.bridge.question.NoPhoto as NoPhotoOfQuestion
import io.cortexkit.alfonso.bridge.question.NotYet as NotYetOfQuestion
import io.cortexkit.alfonso.bridge.question.Notice as NoticeOfQuestion
import io.cortexkit.alfonso.bridge.question.Opens as OpensOfQuestion
import io.cortexkit.alfonso.bridge.question.OptionRow as OptionRowOfQuestion
import io.cortexkit.alfonso.bridge.question.OwnWords as OwnWordsOfQuestion
import io.cortexkit.alfonso.bridge.question.OwnWordsFor as OwnWordsForOfQuestion
import io.cortexkit.alfonso.bridge.question.Page as PageOfQuestion
import io.cortexkit.alfonso.bridge.question.PhotoProblem as PhotoProblemOfQuestion
import io.cortexkit.alfonso.bridge.question.PhotoRow as PhotoRowOfQuestion
import io.cortexkit.alfonso.bridge.question.Photos as PhotosOfQuestion
import io.cortexkit.alfonso.bridge.question.Previous as PreviousOfQuestion
import io.cortexkit.alfonso.bridge.question.Problem as ProblemOfQuestion
import io.cortexkit.alfonso.bridge.question.QuestionReviewNews as QuestionReviewNewsOfQuestion
import io.cortexkit.alfonso.bridge.question.Recipient as RecipientOfQuestion
import io.cortexkit.alfonso.bridge.question.RecordedAnswer as RecordedAnswerOfQuestion
import io.cortexkit.alfonso.bridge.question.RecordedItem as RecordedItemOfQuestion
import io.cortexkit.alfonso.bridge.question.RecordedWhole as RecordedWholeOfQuestion
import io.cortexkit.alfonso.bridge.question.ReopenedBy as ReopenedByOfQuestion
import io.cortexkit.alfonso.bridge.question.ReviewedDocument as ReviewedDocumentOfQuestion
import io.cortexkit.alfonso.bridge.question.Round as RoundOfQuestion
import io.cortexkit.alfonso.bridge.question.Says as SaysOfQuestion
import io.cortexkit.alfonso.bridge.question.Sending as SendingOfQuestion
import io.cortexkit.alfonso.bridge.question.Settled as SettledOfQuestion
import io.cortexkit.alfonso.bridge.question.Silence as SilenceOfQuestion
import io.cortexkit.alfonso.bridge.question.Speaker as SpeakerOfQuestion
import io.cortexkit.alfonso.bridge.question.State as StateOfQuestion
import io.cortexkit.alfonso.bridge.question.TextField as TextFieldOfQuestion
import io.cortexkit.alfonso.bridge.question.WaitingNotes as WaitingNotesOfQuestion
import io.cortexkit.alfonso.bridge.question.Way as WayOfQuestion
import io.cortexkit.alfonso.bridge.question.What as WhatOfQuestion
import io.cortexkit.alfonso.bridge.question.Who as WhoOfQuestion
import io.cortexkit.alfonso.bridge.question.Why as WhyOfQuestion

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class QuestionReader(private val all: DownReader) {
    private val inQuestionAboutAttachments = FlatInQuestionAttachment()
    private val inQuestionAboutContext = FlatInWordsWritten()
    private val inQuestionAboutQuestion = FlatInWordsWritten()
    private val inQuestionAboutScope = FlatInWordsWritten()
    private val inQuestionAboutWhy = FlatInWordsWritten()
    private val inQuestionAlongGoCount = FlatInNotesCount()
    private val inQuestionAlongNotSentCount = FlatInNotesCount()
    private val inQuestionAlongNotSentProblem = FlatInNotesProblem()
    private val inQuestionAlongStayCount = FlatInNotesCount()
    private val inQuestionAnsweringCannotCannotAnswer = FlatInQuestionCannotAnswer()
    private val inQuestionAnsweringFormEarlier = FlatInQuestionRound()
    private val inQuestionAnsweringFormQuestions = FlatInQuestionFormRow()
    private val inQuestionAnsweringPlainOptions = FlatInQuestionOptionRow()
    private val inQuestionAnsweringPlainWords = FlatInQuestionTextField()
    private val inQuestionAnsweringProposalReply = FlatInQuestionTextField()
    private val inQuestionAttachmentKind = FlatInQuestionAttachmentKind()
    private val inQuestionAttachmentNewsSentence = FlatInSentencesSentence()
    private val inQuestionAttachmentOpens = FlatInQuestionOpens()
    private val inQuestionAttachmentPixels = FlatPairOfU32AndU32()
    private val inQuestionAttachmentReviewNews = FlatInQuestionAttachmentNews()
    private val inQuestionClosedActionsOfferedNote = FlatInQuestionTextField()
    private val inQuestionDocumentNotesEarlier = FlatInQuestionEarlierNotes()
    private val inQuestionDocumentNotesHere = FlatInNotesCount()
    private val inQuestionEarlierNotesCount = FlatInNotesCount()
    private val inQuestionEarlierOutcomeAnsweredAnswer = FlatInQuestionRecordedWhole()
    private val inQuestionEarlierOutcomeDefaultedAnswer = FlatInQuestionRecordedWhole()
    private val inQuestionEntryAttachments = FlatInQuestionAttachment()
    private val inQuestionEntrySays = FlatInQuestionSays()
    private val inQuestionEntryWay = FlatInQuestionWay()
    private val inQuestionEntryWho = FlatInQuestionSpeaker()
    private val inQuestionFormFieldNumberField = FlatInQuestionTextField()
    private val inQuestionFormFieldOptionsOptions = FlatInQuestionFormOption()
    private val inQuestionFormFieldOptionsOwn = FlatInQuestionTextField()
    private val inQuestionFormFieldTextField = FlatInQuestionTextField()
    private val inQuestionFormRowField = FlatInQuestionFormField()
    private val inQuestionFormRowProblem = FlatInQuestionProblem()
    private val inQuestionLeavesNotes = FlatInNotesCount()
    private val inQuestionNoticeNotDoneWhy = FlatInQuestionWhy()
    private val inQuestionOptionRowLeaves = FlatInQuestionLeaves()
    private val inQuestionOwnWordsWhat = FlatInQuestionOwnWordsFor()
    private val inQuestionPageAbout = FlatInQuestionAbout()
    private val inQuestionPageAnswerPhotos = FlatInQuestionPhotos()
    private val inQuestionPageAnswering = FlatInQuestionAnswering()
    private val inQuestionPageBack = FlatInQuestionTextField()
    private val inQuestionPageBackPhotos = FlatInQuestionPhotos()
    private val inQuestionPageCan = FlatInQuestionCan()
    private val inQuestionPageClosedActions = FlatInQuestionClosedActions()
    private val inQuestionPageComputer = FlatComputerName()
    private val inQuestionPageDocument = FlatInQuestionReviewedDocument()
    private val inQuestionPageKept = FlatInQuestionKept()
    private val inQuestionPageNote = FlatInQuestionTextField()
    private val inQuestionPageNotice = FlatInQuestionNotice()
    private val inQuestionPageOwnWords = FlatInQuestionOwnWords()
    private val inQuestionPagePrevious = FlatInQuestionPrevious()
    private val inQuestionPageProposal = FlatInHiringProposalPage()
    private val inQuestionPageRecipient = FlatInQuestionRecipient()
    private val inQuestionPageReviewNews = FlatInQuestionQuestionReviewNews()
    private val inQuestionPageSending = FlatInQuestionSending()
    private val inQuestionPageSilence = FlatInQuestionSilence()
    private val inQuestionPageState = FlatInQuestionState()
    private val inQuestionPageThread = FlatInQuestionEntry()
    private val inQuestionPageWaiting = FlatInQuestionWaitingNotes()
    private val inQuestionPageWho = FlatInQuestionWho()
    private val inQuestionPhotoRowProblem = FlatInQuestionPhotoProblem()
    private val inQuestionPhotosCanAdd = FlatCanAdd()
    private val inQuestionPhotosPhotos = FlatInQuestionPhotoRow()
    private val inQuestionPreviousOutcome = FlatInQuestionEarlierOutcome()
    private val inQuestionQuestionReviewNewsSentence = FlatInSentencesSentence()
    private val inQuestionRecipientFonso = FlatAsker()
    private val inQuestionRecordedItemAnswer = FlatInQuestionRecordedAnswer()
    private val inQuestionRecordedItemBy = FlatInQuestionChosenBy()
    private val inQuestionRecordedWholeRoundsRounds = FlatInQuestionRound()
    private val inQuestionReviewedDocumentAlong = FlatInQuestionAlong()
    private val inQuestionReviewedDocumentUnsent = FlatInNotesCount()
    private val inQuestionRoundItems = FlatInQuestionRecordedItem()
    private val inQuestionSaysWrittenWritten = FlatInWordsWritten()
    private val inQuestionSendingBringsPhotos = FlatInQuestionHowFar()
    private val inQuestionSettledAnsweredAnswer = FlatInQuestionRecordedWhole()
    private val inQuestionSettledCanceledCanceled = FlatInQuestionCanceled()
    private val inQuestionSettledWentAheadAnswer = FlatInQuestionRecordedWhole()
    private val inQuestionStateAwayComputer = FlatComputerName()
    private val inQuestionStateGoneComputer = FlatComputerName()
    private val inQuestionStateSettledSettled = FlatInQuestionSettled()
    private val inQuestionWaitingNotesDocuments = FlatInQuestionDocumentNotes()
    private val inQuestionWaitingNotesOnRemoved = FlatInNotesCount()
    private val inQuestionWhoFonso = FlatAsker()

    fun inQuestionNoPhoto(from: FlatInQuestionNoPhoto): NoPhotoOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionNoPhotoVariant.NotOpen -> NoPhotoOfQuestion.NotOpen
        FlatInQuestionNoPhotoVariant.NotForThisQuestion -> NoPhotoOfQuestion.NotForThisQuestion
        FlatInQuestionNoPhotoVariant.Enough -> NoPhotoOfQuestion.Enough
        FlatInQuestionNoPhotoVariant.OnItsWay -> NoPhotoOfQuestion.OnItsWay
        FlatInQuestionNoPhotoVariant.NotAPhoto -> NoPhotoOfQuestion.NotAPhoto
        FlatInQuestionNoPhotoVariant.TooLarge -> NoPhotoOfQuestion.TooLarge(limit = from.limit())
        else -> throw BadBytes("NoPhotoOfQuestion $variant")
    }

    fun inQuestionPage(from: FlatInQuestionPage): PageOfQuestion = PageOfQuestion(
        number = from.number(),
        question = QuestionId(from.question()),
        who = from.who(inQuestionPageWho)?.let { inQuestionWho(it) },
        recipient = from.recipient(inQuestionPageRecipient)?.let { inQuestionRecipient(it) },
        computer = from.computer(inQuestionPageComputer)?.let { all.views.computerName(it) },
        about = from.about(inQuestionPageAbout)?.let { inQuestionAbout(it) },
        kept = from.kept(inQuestionPageKept)?.let { inQuestionKept(it) },
        closedActions = from.closedActions(inQuestionPageClosedActions)?.let { inQuestionClosedActions(it) },
        previous = from.previous(inQuestionPagePrevious)?.let { inQuestionPrevious(it) },
        silence = from.silence(inQuestionPageSilence)?.let { inQuestionSilence(it) },
        document = from.document(inQuestionPageDocument)?.let { inQuestionReviewedDocument(it) },
        reviewNews = from.reviewNews(inQuestionPageReviewNews)?.let { inQuestionQuestionReviewNews(it) },
        waiting = inQuestionWaitingNotes(from.waiting(inQuestionPageWaiting)),
        proposal = from.proposal(inQuestionPageProposal)?.let { all.hiring.inHiringProposalPage(it) },
        answering = from.answering(inQuestionPageAnswering)?.let { inQuestionAnswering(it) },
        answerPhotos = from.answerPhotos(inQuestionPageAnswerPhotos)?.let { inQuestionPhotos(it) },
        thread = list(from.threadLength()) { inQuestionEntry(from.thread(inQuestionPageThread, it)) },
        back = from.back(inQuestionPageBack)?.let { inQuestionTextField(it) },
        backPhotos = from.backPhotos(inQuestionPageBackPhotos)?.let { inQuestionPhotos(it) },
        note = from.note(inQuestionPageNote)?.let { inQuestionTextField(it) },
        can = inQuestionCan(from.can(inQuestionPageCan)),
        state = inQuestionState(from.state(inQuestionPageState)),
        sending = from.sending(inQuestionPageSending)?.let { inQuestionSending(it) },
        moving = from.moving(),
        armed = if (from.hasArmed()) inQuestionArmed(from.armed()) else null,
        notice = from.notice(inQuestionPageNotice)?.let { inQuestionNotice(it) },
        ownWords = list(from.ownWordsLength()) { inQuestionOwnWords(from.ownWords(inQuestionPageOwnWords, it)) },
    )

    fun inQuestionWho(from: FlatInQuestionWho): WhoOfQuestion = WhoOfQuestion(
        fonso = from.fonso(inQuestionWhoFonso)?.let { all.views.asker(it) },
        isWorker = from.isWorker(),
    )

    fun inQuestionRecipient(from: FlatInQuestionRecipient): RecipientOfQuestion = RecipientOfQuestion(
        fonso = from.fonso(inQuestionRecipientFonso)?.let { all.views.asker(it) },
        name = from.name(),
    )

    fun inQuestionAbout(from: FlatInQuestionAbout): AboutOfQuestion = AboutOfQuestion(
        question = from.question(inQuestionAboutQuestion)?.let { all.words.inWordsWritten(it) },
        context = from.context(inQuestionAboutContext)?.let { all.words.inWordsWritten(it) },
        why = from.why(inQuestionAboutWhy)?.let { all.words.inWordsWritten(it) },
        scope = from.scope(inQuestionAboutScope)?.let { all.words.inWordsWritten(it) },
        stops = from.stops(),
        damage = from.damage(),
        hardToUndo = from.hardToUndo(),
        urgency = from.urgency(),
        askedAt = if (from.hasAskedAt()) from.askedAt() else null,
        defaultDecision = from.defaultDecision(),
        attachments = list(from.attachmentsLength()) { inQuestionAttachment(from.attachments(inQuestionAboutAttachments, it)) },
    )

    fun inQuestionAttachment(from: FlatInQuestionAttachment): AttachmentOfQuestion = AttachmentOfQuestion(
        title = from.title(),
        kind = inQuestionAttachmentKind(from.kind(inQuestionAttachmentKind)),
        mime = from.mime(),
        bytes = if (from.hasBytes()) from.bytes() else null,
        pixels = from.pixels(inQuestionAttachmentPixels)?.let { pairOfU32AndU32(it) },
        opens = from.opens(inQuestionAttachmentOpens)?.let { inQuestionOpens(it) },
        reviewNews = from.reviewNews(inQuestionAttachmentReviewNews)?.let { inQuestionAttachmentNews(it) },
    )

    fun inQuestionAttachmentKind(from: FlatInQuestionAttachmentKind): AttachmentKindOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionAttachmentKindVariant.File -> AttachmentKindOfQuestion.File
        FlatInQuestionAttachmentKindVariant.Artifact -> AttachmentKindOfQuestion.Artifact
        FlatInQuestionAttachmentKindVariant.Link -> AttachmentKindOfQuestion.Link
        FlatInQuestionAttachmentKindVariant.Other -> AttachmentKindOfQuestion.Other(word = from.word())
        else -> throw BadBytes("AttachmentKindOfQuestion $variant")
    }

    fun inQuestionOpens(from: FlatInQuestionOpens): OpensOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionOpensVariant.Artifact -> OpensOfQuestion.Artifact(text = from.text())
        FlatInQuestionOpensVariant.Inline -> OpensOfQuestion.Inline(number = from.number())
        FlatInQuestionOpensVariant.Web -> OpensOfQuestion.Web(text = from.text())
        else -> throw BadBytes("OpensOfQuestion $variant")
    }

    fun inQuestionAttachmentNews(from: FlatInQuestionAttachmentNews): AttachmentNewsOfQuestion = AttachmentNewsOfQuestion(
        sentence = all.sentences.inSentencesSentence(from.sentence(inQuestionAttachmentNewsSentence)),
        opens = from.opens(),
    )

    fun inQuestionKept(from: FlatInQuestionKept): KeptOfQuestion = KeptOfQuestion(
        at = if (from.hasAt()) from.at() else null,
        note = from.note(),
    )

    fun inQuestionClosedActions(from: FlatInQuestionClosedActions): ClosedActionsOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionClosedActionsVariant.Blocked -> ClosedActionsOfQuestion.Blocked(reason = inQuestionAgainBlocked(from.reason()))
        FlatInQuestionClosedActionsVariant.Offered -> ClosedActionsOfQuestion.Offered(
            open = from.open(),
            park = from.park(),
            ready = from.ready(),
            noteFits = from.noteFits(),
            editing = if (from.hasEditing()) inQuestionAgainAction(from.editing()) else null,
            note = from.note(inQuestionClosedActionsOfferedNote)?.let { inQuestionTextField(it) },
        )
        else -> throw BadBytes("ClosedActionsOfQuestion $variant")
    }

    fun inQuestionAgainBlocked(number: Int): AgainBlockedOfQuestion = AgainBlockedOfQuestion.entries[number]

    fun inQuestionAgainAction(number: Int): AgainActionOfQuestion = AgainActionOfQuestion.entries[number]

    fun inQuestionTextField(from: FlatInQuestionTextField): TextFieldOfQuestion = TextFieldOfQuestion(
        number = from.number(),
        text = from.text(),
        locked = from.locked(),
    )

    fun inQuestionPrevious(from: FlatInQuestionPrevious): PreviousOfQuestion = PreviousOfQuestion(
        by = if (from.hasBy()) inQuestionReopenedBy(from.by()) else null,
        at = if (from.hasAt()) from.at() else null,
        note = from.note(),
        outcome = inQuestionEarlierOutcome(from.outcome(inQuestionPreviousOutcome)),
    )

    fun inQuestionReopenedBy(number: Int): ReopenedByOfQuestion = ReopenedByOfQuestion.entries[number]

    fun inQuestionEarlierOutcome(from: FlatInQuestionEarlierOutcome): EarlierOutcomeOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionEarlierOutcomeVariant.Answered -> EarlierOutcomeOfQuestion.Answered(
            answer = from.answer(inQuestionEarlierOutcomeAnsweredAnswer)?.let { inQuestionRecordedWhole(it) },
        )
        FlatInQuestionEarlierOutcomeVariant.Defaulted -> EarlierOutcomeOfQuestion.Defaulted(
            answer = from.answer(inQuestionEarlierOutcomeDefaultedAnswer)?.let { inQuestionRecordedWhole(it) },
        )
        FlatInQuestionEarlierOutcomeVariant.Dismissed -> EarlierOutcomeOfQuestion.Dismissed
        FlatInQuestionEarlierOutcomeVariant.Unknown -> EarlierOutcomeOfQuestion.Unknown
        else -> throw BadBytes("EarlierOutcomeOfQuestion $variant")
    }

    fun inQuestionRecordedWhole(from: FlatInQuestionRecordedWhole): RecordedWholeOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionRecordedWholeVariant.Words -> RecordedWholeOfQuestion.Words(text = from.text())
        FlatInQuestionRecordedWholeVariant.Rounds -> RecordedWholeOfQuestion.Rounds(
            rounds = list(from.roundsLength()) { inQuestionRound(from.rounds(inQuestionRecordedWholeRoundsRounds, it)) },
        )
        else -> throw BadBytes("RecordedWholeOfQuestion $variant")
    }

    fun inQuestionRound(from: FlatInQuestionRound): RoundOfQuestion = RoundOfQuestion(
        round = from.round(),
        items = list(from.itemsLength()) { inQuestionRecordedItem(from.items(inQuestionRoundItems, it)) },
    )

    fun inQuestionRecordedItem(from: FlatInQuestionRecordedItem): RecordedItemOfQuestion = RecordedItemOfQuestion(
        title = from.title(),
        answer = from.answer(inQuestionRecordedItemAnswer)?.let { inQuestionRecordedAnswer(it) },
        by = from.by(inQuestionRecordedItemBy)?.let { inQuestionChosenBy(it) },
    )

    fun inQuestionRecordedAnswer(from: FlatInQuestionRecordedAnswer): RecordedAnswerOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionRecordedAnswerVariant.Options -> RecordedAnswerOfQuestion.Options(
            labels = list(from.labelsLength()) { from.labels(it) },
            own = from.own(),
        )
        FlatInQuestionRecordedAnswerVariant.Text -> RecordedAnswerOfQuestion.Text(text = from.text())
        FlatInQuestionRecordedAnswerVariant.Number -> RecordedAnswerOfQuestion.Number(number = from.number(), unit = from.unit())
        FlatInQuestionRecordedAnswerVariant.Other -> RecordedAnswerOfQuestion.Other(word = from.word())
        else -> throw BadBytes("RecordedAnswerOfQuestion $variant")
    }

    fun inQuestionChosenBy(from: FlatInQuestionChosenBy): ChosenByOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionChosenByVariant.Person -> ChosenByOfQuestion.Person
        FlatInQuestionChosenByVariant.Recommended -> ChosenByOfQuestion.Recommended
        FlatInQuestionChosenByVariant.Other -> ChosenByOfQuestion.Other(word = from.word())
        else -> throw BadBytes("ChosenByOfQuestion $variant")
    }

    fun inQuestionSilence(from: FlatInQuestionSilence): SilenceOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionSilenceVariant.Waits -> SilenceOfQuestion.Waits
        FlatInQuestionSilenceVariant.NeverAhead -> SilenceOfQuestion.NeverAhead
        FlatInQuestionSilenceVariant.AheadAt -> SilenceOfQuestion.AheadAt(at = from.at())
        FlatInQuestionSilenceVariant.AheadAnyTime -> SilenceOfQuestion.AheadAnyTime
        else -> throw BadBytes("SilenceOfQuestion $variant")
    }

    fun inQuestionReviewedDocument(from: FlatInQuestionReviewedDocument): ReviewedDocumentOfQuestion = ReviewedDocumentOfQuestion(
        review = ReviewIdOfNotes(from.review()),
        unsent = all.notes.inNotesCount(from.unsent(inQuestionReviewedDocumentUnsent)),
        cannot = from.cannot(),
        newAnswers = from.newAnswers(),
        along = inQuestionAlong(from.along(inQuestionReviewedDocumentAlong)),
    )

    fun inQuestionAlong(from: FlatInQuestionAlong): AlongOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionAlongVariant.Nothing -> AlongOfQuestion.Nothing
        FlatInQuestionAlongVariant.Go -> AlongOfQuestion.Go(count = all.notes.inNotesCount(from.count(inQuestionAlongGoCount)))
        FlatInQuestionAlongVariant.NotSent -> AlongOfQuestion.NotSent(
            count = all.notes.inNotesCount(from.count(inQuestionAlongNotSentCount)),
            problem = from.problem(inQuestionAlongNotSentProblem)?.let { all.notes.inNotesProblem(it) },
        )
        FlatInQuestionAlongVariant.Stay -> AlongOfQuestion.Stay(count = all.notes.inNotesCount(from.count(inQuestionAlongStayCount)))
        FlatInQuestionAlongVariant.Sent -> AlongOfQuestion.Sent
        else -> throw BadBytes("AlongOfQuestion $variant")
    }

    fun inQuestionQuestionReviewNews(from: FlatInQuestionQuestionReviewNews): QuestionReviewNewsOfQuestion = QuestionReviewNewsOfQuestion(
        sentence = all.sentences.inSentencesSentence(from.sentence(inQuestionQuestionReviewNewsSentence)),
        review = from.review()?.let { ReviewIdOfNotes(it) },
    )

    fun inQuestionWaitingNotes(from: FlatInQuestionWaitingNotes): WaitingNotesOfQuestion = WaitingNotesOfQuestion(
        documents = list(from.documentsLength()) { inQuestionDocumentNotes(from.documents(inQuestionWaitingNotesDocuments, it)) },
        onRemoved = all.notes.inNotesCount(from.onRemoved(inQuestionWaitingNotesOnRemoved)),
    )

    fun inQuestionDocumentNotes(from: FlatInQuestionDocumentNotes): DocumentNotesOfQuestion = DocumentNotesOfQuestion(
        artifact = from.artifact(),
        here = all.notes.inNotesCount(from.here(inQuestionDocumentNotesHere)),
        earlier = from.earlier(inQuestionDocumentNotesEarlier)?.let { inQuestionEarlierNotes(it) },
    )

    fun inQuestionEarlierNotes(from: FlatInQuestionEarlierNotes): EarlierNotesOfQuestion = EarlierNotesOfQuestion(
        count = all.notes.inNotesCount(from.count(inQuestionEarlierNotesCount)),
        opens = from.opens(),
    )

    fun inQuestionAnswering(from: FlatInQuestionAnswering): AnsweringOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionAnsweringVariant.Plain -> AnsweringOfQuestion.Plain(
            options = list(from.optionsLength()) { inQuestionOptionRow(from.options(inQuestionAnsweringPlainOptions, it)) },
            words = inQuestionTextField(from.words(inQuestionAnsweringPlainWords)),
        )
        FlatInQuestionAnsweringVariant.Form -> AnsweringOfQuestion.Form(
            questions = list(from.questionsLength()) { inQuestionFormRow(from.questions(inQuestionAnsweringFormQuestions, it)) },
            earlier = list(from.earlierLength()) { inQuestionRound(from.earlier(inQuestionAnsweringFormEarlier, it)) },
        )
        FlatInQuestionAnsweringVariant.Proposal -> AnsweringOfQuestion.Proposal(
            reply = inQuestionTextField(from.reply(inQuestionAnsweringProposalReply)),
            replyLimit = from.replyLimit(),
            replyIsTooLong = from.replyIsTooLong(),
        )
        FlatInQuestionAnsweringVariant.Cannot -> AnsweringOfQuestion.Cannot(
            cannotAnswer = inQuestionCannotAnswer(from.cannotAnswer(inQuestionAnsweringCannotCannotAnswer)),
        )
        else -> throw BadBytes("AnsweringOfQuestion $variant")
    }

    fun inQuestionOptionRow(from: FlatInQuestionOptionRow): OptionRowOfQuestion = OptionRowOfQuestion(
        label = from.label(),
        description = from.description(),
        tradeoff = from.tradeoff(),
        isRecommended = from.isRecommended(),
        isChosen = from.isChosen(),
        leaves = from.leaves(inQuestionOptionRowLeaves)?.let { inQuestionLeaves(it) },
    )

    fun inQuestionLeaves(from: FlatInQuestionLeaves): LeavesOfQuestion = LeavesOfQuestion(
        text = from.text(),
        notes = all.notes.inNotesCount(from.notes(inQuestionLeavesNotes)),
    )

    fun inQuestionFormRow(from: FlatInQuestionFormRow): FormRowOfQuestion = FormRowOfQuestion(
        id = from.id(),
        title = from.title(),
        subtitle = from.subtitle(),
        field = inQuestionFormField(from.field(inQuestionFormRowField)),
        problem = from.problem(inQuestionFormRowProblem)?.let { inQuestionProblem(it) },
    )

    fun inQuestionFormField(from: FlatInQuestionFormField): FormFieldOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionFormFieldVariant.Options -> FormFieldOfQuestion.Options(
            options = list(from.optionsLength()) { inQuestionFormOption(from.options(inQuestionFormFieldOptionsOptions, it)) },
            several = from.several(),
            ownIsOn = from.ownIsOn(),
            own = inQuestionTextField(from.own(inQuestionFormFieldOptionsOwn)),
        )
        FlatInQuestionFormFieldVariant.Text -> FormFieldOfQuestion.Text(
            field = inQuestionTextField(from.field(inQuestionFormFieldTextField)),
            limit = from.limit(),
        )
        FlatInQuestionFormFieldVariant.Number -> FormFieldOfQuestion.Number(
            field = inQuestionTextField(from.field(inQuestionFormFieldNumberField)),
            unit = from.unit(),
            canGoUp = from.canGoUp(),
            canGoDown = from.canGoDown(),
        )
        FlatInQuestionFormFieldVariant.Recommended -> FormFieldOfQuestion.Recommended(text = from.text())
        else -> throw BadBytes("FormFieldOfQuestion $variant")
    }

    fun inQuestionFormOption(from: FlatInQuestionFormOption): FormOptionOfQuestion = FormOptionOfQuestion(
        id = from.id(),
        label = from.label(),
        detail = from.detail(),
        isChosen = from.isChosen(),
    )

    fun inQuestionProblem(from: FlatInQuestionProblem): ProblemOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionProblemVariant.ChooseOne -> ProblemOfQuestion.ChooseOne
        FlatInQuestionProblemVariant.TooLong -> ProblemOfQuestion.TooLong(limit = from.limit())
        FlatInQuestionProblemVariant.NotANumber -> ProblemOfQuestion.NotANumber
        FlatInQuestionProblemVariant.OutOfRange -> ProblemOfQuestion.OutOfRange(
            min = if (from.hasMin()) from.min() else null,
            max = if (from.hasMax()) from.max() else null,
        )
        FlatInQuestionProblemVariant.OffStep -> ProblemOfQuestion.OffStep(step = from.step(), from = from.from())
        FlatInQuestionProblemVariant.NotWhole -> ProblemOfQuestion.NotWhole
        FlatInQuestionProblemVariant.OwnEmpty -> ProblemOfQuestion.OwnEmpty
        FlatInQuestionProblemVariant.OwnTooLong -> ProblemOfQuestion.OwnTooLong(limit = from.limit())
        FlatInQuestionProblemVariant.OwnRepeated -> ProblemOfQuestion.OwnRepeated
        FlatInQuestionProblemVariant.OwnNotTaken -> ProblemOfQuestion.OwnNotTaken
        FlatInQuestionProblemVariant.NotAnOption -> ProblemOfQuestion.NotAnOption
        FlatInQuestionProblemVariant.Refused -> ProblemOfQuestion.Refused(code = from.code())
        else -> throw BadBytes("ProblemOfQuestion $variant")
    }

    fun inQuestionCannotAnswer(from: FlatInQuestionCannotAnswer): CannotAnswerOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionCannotAnswerVariant.Unreadable -> CannotAnswerOfQuestion.Unreadable
        FlatInQuestionCannotAnswerVariant.Hiring -> CannotAnswerOfQuestion.Hiring
        FlatInQuestionCannotAnswerVariant.OtherPurpose -> CannotAnswerOfQuestion.OtherPurpose(text = from.text())
        else -> throw BadBytes("CannotAnswerOfQuestion $variant")
    }

    fun inQuestionPhotos(from: FlatInQuestionPhotos): PhotosOfQuestion = PhotosOfQuestion(
        photos = list(from.photosLength()) { inQuestionPhotoRow(from.photos(inQuestionPhotosPhotos, it)) },
        canAdd = all.bytes.canAdd(from.canAdd(inQuestionPhotosCanAdd)),
        canRemove = from.canRemove(),
    )

    fun inQuestionPhotoRow(from: FlatInQuestionPhotoRow): PhotoRowOfQuestion = PhotoRowOfQuestion(
        id = from.id(),
        name = from.name(),
        storedAs = from.storedAs(),
        problem = from.problem(inQuestionPhotoRowProblem)?.let { inQuestionPhotoProblem(it) },
    )

    fun inQuestionPhotoProblem(from: FlatInQuestionPhotoProblem): PhotoProblemOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionPhotoProblemVariant.NotOnThePhone -> PhotoProblemOfQuestion.NotOnThePhone
        FlatInQuestionPhotoProblemVariant.Damaged -> PhotoProblemOfQuestion.Damaged
        FlatInQuestionPhotoProblemVariant.TooLarge -> PhotoProblemOfQuestion.TooLarge
        FlatInQuestionPhotoProblemVariant.NotTaken -> PhotoProblemOfQuestion.NotTaken
        FlatInQuestionPhotoProblemVariant.Refused -> PhotoProblemOfQuestion.Refused(code = from.code())
        else -> throw BadBytes("PhotoProblemOfQuestion $variant")
    }

    fun inQuestionEntry(from: FlatInQuestionEntry): EntryOfQuestion = EntryOfQuestion(
        who = inQuestionSpeaker(from.who(inQuestionEntryWho)),
        says = inQuestionSays(from.says(inQuestionEntrySays)),
        at = if (from.hasAt()) from.at() else null,
        attachments = list(from.attachmentsLength()) { inQuestionAttachment(from.attachments(inQuestionEntryAttachments, it)) },
        way = from.way(inQuestionEntryWay)?.let { inQuestionWay(it) },
    )

    fun inQuestionSpeaker(from: FlatInQuestionSpeaker): SpeakerOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionSpeakerVariant.Person -> SpeakerOfQuestion.Person
        FlatInQuestionSpeakerVariant.Fonso -> SpeakerOfQuestion.Fonso
        FlatInQuestionSpeakerVariant.Other -> SpeakerOfQuestion.Other(word = from.word())
        else -> throw BadBytes("SpeakerOfQuestion $variant")
    }

    fun inQuestionSays(from: FlatInQuestionSays): SaysOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionSaysVariant.Typed -> SaysOfQuestion.Typed(text = from.text())
        FlatInQuestionSaysVariant.Written -> SaysOfQuestion.Written(
            written = all.words.inWordsWritten(from.written(inQuestionSaysWrittenWritten)),
        )
        else -> throw BadBytes("SaysOfQuestion $variant")
    }

    fun inQuestionWay(from: FlatInQuestionWay): WayOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionWayVariant.OnItsWay -> WayOfQuestion.OnItsWay
        FlatInQuestionWayVariant.Sent -> WayOfQuestion.Sent
        FlatInQuestionWayVariant.Reached -> WayOfQuestion.Reached(at = from.at())
        else -> throw BadBytes("WayOfQuestion $variant")
    }

    fun inQuestionCan(from: FlatInQuestionCan): CanOfQuestion = CanOfQuestion(
        send = (if (from.hasSend()) inQuestionNotYet(from.send()) else null)?.let { Allowed.No(it) } ?: Allowed.Yes,
        sendWords = (if (from.hasSendWords()) inQuestionNotYet(from.sendWords()) else null)?.let { Allowed.No(it) } ?: Allowed.Yes,
        askBack = (if (from.hasAskBack()) inQuestionNotYet(from.askBack()) else null)?.let { Allowed.No(it) } ?: Allowed.Yes,
        keep = (if (from.hasKeep()) inQuestionNotYet(from.keep()) else null)?.let { Allowed.No(it) } ?: Allowed.Yes,
        dismiss = (if (from.hasDismiss()) inQuestionNotYet(from.dismiss()) else null)?.let { Allowed.No(it) } ?: Allowed.Yes,
    )

    fun inQuestionNotYet(number: Int): NotYetOfQuestion = NotYetOfQuestion.entries[number]

    fun inQuestionState(from: FlatInQuestionState): StateOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionStateVariant.Looking -> StateOfQuestion.Looking
        FlatInQuestionStateVariant.Away -> StateOfQuestion.Away(
            computer = from.computer(inQuestionStateAwayComputer)?.let { all.views.computerName(it) },
        )
        FlatInQuestionStateVariant.Gone -> StateOfQuestion.Gone(
            computer = from.computer(inQuestionStateGoneComputer)?.let { all.views.computerName(it) },
        )
        FlatInQuestionStateVariant.Open -> StateOfQuestion.Open
        FlatInQuestionStateVariant.Sending -> StateOfQuestion.Sending
        FlatInQuestionStateVariant.Unsure -> StateOfQuestion.Unsure
        FlatInQuestionStateVariant.Settled -> StateOfQuestion.Settled(
            settled = inQuestionSettled(from.settled(inQuestionStateSettledSettled)),
        )
        else -> throw BadBytes("StateOfQuestion $variant")
    }

    fun inQuestionSettled(from: FlatInQuestionSettled): SettledOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionSettledVariant.Answered -> SettledOfQuestion.Answered(
            by = if (from.hasBy()) inQuestionAnsweredBy(from.by()) else null,
            answer = from.answer(inQuestionSettledAnsweredAnswer)?.let { inQuestionRecordedWhole(it) },
            isDelivered = from.isDelivered(),
        )
        FlatInQuestionSettledVariant.WentAhead -> SettledOfQuestion.WentAhead(
            answer = from.answer(inQuestionSettledWentAheadAnswer)?.let { inQuestionRecordedWhole(it) },
        )
        FlatInQuestionSettledVariant.Dismissed -> SettledOfQuestion.Dismissed(note = from.note())
        FlatInQuestionSettledVariant.Canceled -> SettledOfQuestion.Canceled(
            canceled = inQuestionCanceled(from.canceled(inQuestionSettledCanceledCanceled)),
        )
        else -> throw BadBytes("SettledOfQuestion $variant")
    }

    fun inQuestionAnsweredBy(number: Int): AnsweredByOfQuestion = AnsweredByOfQuestion.entries[number]

    fun inQuestionCanceled(from: FlatInQuestionCanceled): CanceledOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionCanceledVariant.WorkEnded -> CanceledOfQuestion.WorkEnded
        FlatInQuestionCanceledVariant.Unsaid -> CanceledOfQuestion.Unsaid
        FlatInQuestionCanceledVariant.Other -> CanceledOfQuestion.Other(word = from.word())
        else -> throw BadBytes("CanceledOfQuestion $variant")
    }

    fun inQuestionSending(from: FlatInQuestionSending): SendingOfQuestion = SendingOfQuestion(
        what = inQuestionWhat(from.what()),
        waitsForAMove = from.waitsForAMove(),
        bringsPhotos = from.bringsPhotos(inQuestionSendingBringsPhotos)?.let { inQuestionHowFar(it) },
        canBeTakenBack = from.canBeTakenBack(),
    )

    fun inQuestionWhat(number: Int): WhatOfQuestion = WhatOfQuestion.entries[number]

    fun inQuestionHowFar(from: FlatInQuestionHowFar): HowFarOfQuestion = HowFarOfQuestion(
        number = from.number(),
        of = from.of(),
        percent = from.percent(),
    )

    fun inQuestionArmed(number: Int): ArmedOfQuestion = ArmedOfQuestion.entries[number]

    fun inQuestionNotice(from: FlatInQuestionNotice): NoticeOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionNoticeVariant.AnswerSent -> NoticeOfQuestion.AnswerSent
        FlatInQuestionNoticeVariant.AlreadyAnswered -> NoticeOfQuestion.AlreadyAnswered
        FlatInQuestionNoticeVariant.Updated -> NoticeOfQuestion.Updated
        FlatInQuestionNoticeVariant.FormChanged -> NoticeOfQuestion.FormChanged
        FlatInQuestionNoticeVariant.Settling -> NoticeOfQuestion.Settling(what = inQuestionWhat(from.what()))
        FlatInQuestionNoticeVariant.NotDone -> NoticeOfQuestion.NotDone(
            what = inQuestionWhat(from.what()),
            why = inQuestionWhy(from.why(inQuestionNoticeNotDoneWhy)),
        )
        else -> throw BadBytes("NoticeOfQuestion $variant")
    }

    fun inQuestionWhy(from: FlatInQuestionWhy): WhyOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionWhyVariant.AgainBlocked -> WhyOfQuestion.AgainBlocked(reason = inQuestionAgainBlocked(from.reason()))
        FlatInQuestionWhyVariant.Unreachable -> WhyOfQuestion.Unreachable
        FlatInQuestionWhyVariant.NotPaired -> WhyOfQuestion.NotPaired
        FlatInQuestionWhyVariant.Updating -> WhyOfQuestion.Updating
        FlatInQuestionWhyVariant.Restoring -> WhyOfQuestion.Restoring
        FlatInQuestionWhyVariant.NotStored -> WhyOfQuestion.NotStored
        FlatInQuestionWhyVariant.Moving -> WhyOfQuestion.Moving
        FlatInQuestionWhyVariant.MovedAway -> WhyOfQuestion.MovedAway
        FlatInQuestionWhyVariant.WithoutPhotos -> WhyOfQuestion.WithoutPhotos
        FlatInQuestionWhyVariant.OnlyPhotos -> WhyOfQuestion.OnlyPhotos
        FlatInQuestionWhyVariant.TakesNoPhotos -> WhyOfQuestion.TakesNoPhotos
        FlatInQuestionWhyVariant.Unknown -> WhyOfQuestion.Unknown
        FlatInQuestionWhyVariant.NeedsChanges -> WhyOfQuestion.NeedsChanges
        FlatInQuestionWhyVariant.Ended -> WhyOfQuestion.Ended
        FlatInQuestionWhyVariant.Notes -> WhyOfQuestion.Notes
        FlatInQuestionWhyVariant.NewNotes -> WhyOfQuestion.NewNotes
        FlatInQuestionWhyVariant.Refused -> WhyOfQuestion.Refused(code = from.code())
        else -> throw BadBytes("WhyOfQuestion $variant")
    }

    fun inQuestionOwnWords(from: FlatInQuestionOwnWords): OwnWordsOfQuestion = OwnWordsOfQuestion(
        what = inQuestionOwnWordsFor(from.what(inQuestionOwnWordsWhat)),
        text = from.text(),
    )

    fun inQuestionOwnWordsFor(from: FlatInQuestionOwnWordsFor): OwnWordsForOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionOwnWordsForVariant.Answer -> OwnWordsForOfQuestion.Answer
        FlatInQuestionOwnWordsForVariant.Reply -> OwnWordsForOfQuestion.Reply
        FlatInQuestionOwnWordsForVariant.Question -> OwnWordsForOfQuestion.Question(title = from.title())
        FlatInQuestionOwnWordsForVariant.Back -> OwnWordsForOfQuestion.Back
        FlatInQuestionOwnWordsForVariant.Note -> OwnWordsForOfQuestion.Note
        else -> throw BadBytes("OwnWordsForOfQuestion $variant")
    }

    fun inQuestionField(from: FlatInQuestionField): FieldOfQuestion = when (val variant = from.variant()) {
        FlatInQuestionFieldVariant.Words -> FieldOfQuestion.Words
        FlatInQuestionFieldVariant.Question -> FieldOfQuestion.Question(question = from.question())
        FlatInQuestionFieldVariant.Own -> FieldOfQuestion.Own(question = from.question())
        FlatInQuestionFieldVariant.Reply -> FieldOfQuestion.Reply
        FlatInQuestionFieldVariant.Back -> FieldOfQuestion.Back
        FlatInQuestionFieldVariant.Note -> FieldOfQuestion.Note
        FlatInQuestionFieldVariant.AgainNote -> FieldOfQuestion.AgainNote
        else -> throw BadBytes("FieldOfQuestion $variant")
    }

    private fun pairOfU32AndU32(from: FlatPairOfU32AndU32) = Pair(from.first(), from.second())
}
