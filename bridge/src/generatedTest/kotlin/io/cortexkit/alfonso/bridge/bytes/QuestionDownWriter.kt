// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Allowed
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
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32
import io.cortexkit.alfonso.bridge.question.About as AboutOfQuestion
import io.cortexkit.alfonso.bridge.question.Along as AlongOfQuestion
import io.cortexkit.alfonso.bridge.question.Answering as AnsweringOfQuestion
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
import io.cortexkit.alfonso.bridge.question.Who as WhoOfQuestion
import io.cortexkit.alfonso.bridge.question.Why as WhyOfQuestion

/** Each function puts one value into the buffer and returns its place there. */
internal class QuestionDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inQuestionNoPhoto(from: NoPhotoOfQuestion): Int = when (from) {
        NoPhotoOfQuestion.NotOpen -> {
            FlatInQuestionNoPhoto.startInQuestionNoPhoto(to)
            FlatInQuestionNoPhoto.addVariant(to, FlatInQuestionNoPhotoVariant.NotOpen)
            FlatInQuestionNoPhoto.endInQuestionNoPhoto(to)
        }
        NoPhotoOfQuestion.NotForThisQuestion -> {
            FlatInQuestionNoPhoto.startInQuestionNoPhoto(to)
            FlatInQuestionNoPhoto.addVariant(to, FlatInQuestionNoPhotoVariant.NotForThisQuestion)
            FlatInQuestionNoPhoto.endInQuestionNoPhoto(to)
        }
        NoPhotoOfQuestion.Enough -> {
            FlatInQuestionNoPhoto.startInQuestionNoPhoto(to)
            FlatInQuestionNoPhoto.addVariant(to, FlatInQuestionNoPhotoVariant.Enough)
            FlatInQuestionNoPhoto.endInQuestionNoPhoto(to)
        }
        NoPhotoOfQuestion.OnItsWay -> {
            FlatInQuestionNoPhoto.startInQuestionNoPhoto(to)
            FlatInQuestionNoPhoto.addVariant(to, FlatInQuestionNoPhotoVariant.OnItsWay)
            FlatInQuestionNoPhoto.endInQuestionNoPhoto(to)
        }
        NoPhotoOfQuestion.NotAPhoto -> {
            FlatInQuestionNoPhoto.startInQuestionNoPhoto(to)
            FlatInQuestionNoPhoto.addVariant(to, FlatInQuestionNoPhotoVariant.NotAPhoto)
            FlatInQuestionNoPhoto.endInQuestionNoPhoto(to)
        }
        is NoPhotoOfQuestion.TooLarge -> {
            FlatInQuestionNoPhoto.startInQuestionNoPhoto(to)
            FlatInQuestionNoPhoto.addVariant(to, FlatInQuestionNoPhotoVariant.TooLarge)
            FlatInQuestionNoPhoto.addLimit(to, from.limit)
            FlatInQuestionNoPhoto.endInQuestionNoPhoto(to)
        }
    }

    fun inQuestionPage(from: PageOfQuestion): Int {
        val question = text(from.question.text)
        val who = from.who?.let { inQuestionWho(it) } ?: 0
        val recipient = from.recipient?.let { inQuestionRecipient(it) } ?: 0
        val computer = from.computer?.let { all.views.computerName(it) } ?: 0
        val about = from.about?.let { inQuestionAbout(it) } ?: 0
        val kept = from.kept?.let { inQuestionKept(it) } ?: 0
        val closedActions = from.closedActions?.let { inQuestionClosedActions(it) } ?: 0
        val previous = from.previous?.let { inQuestionPrevious(it) } ?: 0
        val silence = from.silence?.let { inQuestionSilence(it) } ?: 0
        val document = from.document?.let { inQuestionReviewedDocument(it) } ?: 0
        val reviewNews = from.reviewNews?.let { inQuestionQuestionReviewNews(it) } ?: 0
        val waiting = inQuestionWaitingNotes(from.waiting)
        val proposal = from.proposal?.let { all.hiring.inHiringProposalPage(it) } ?: 0
        val answering = from.answering?.let { inQuestionAnswering(it) } ?: 0
        val answerPhotos = from.answerPhotos?.let { inQuestionPhotos(it) } ?: 0
        val thread = places(from.thread) { inQuestionEntry(it) }
        val back = from.back?.let { inQuestionTextField(it) } ?: 0
        val backPhotos = from.backPhotos?.let { inQuestionPhotos(it) } ?: 0
        val note = from.note?.let { inQuestionTextField(it) } ?: 0
        val can = inQuestionCan(from.can)
        val state = inQuestionState(from.state)
        val sending = from.sending?.let { inQuestionSending(it) } ?: 0
        val notice = from.notice?.let { inQuestionNotice(it) } ?: 0
        val ownWords = places(from.ownWords) { inQuestionOwnWords(it) }
        FlatInQuestionPage.startInQuestionPage(to)
        FlatInQuestionPage.addNumber(to, from.number)
        FlatInQuestionPage.addQuestion(to, question)
        FlatInQuestionPage.addWho(to, who)
        FlatInQuestionPage.addRecipient(to, recipient)
        FlatInQuestionPage.addComputer(to, computer)
        FlatInQuestionPage.addAbout(to, about)
        FlatInQuestionPage.addKept(to, kept)
        FlatInQuestionPage.addClosedActions(to, closedActions)
        FlatInQuestionPage.addPrevious(to, previous)
        FlatInQuestionPage.addSilence(to, silence)
        FlatInQuestionPage.addDocument(to, document)
        FlatInQuestionPage.addReviewNews(to, reviewNews)
        FlatInQuestionPage.addWaiting(to, waiting)
        FlatInQuestionPage.addProposal(to, proposal)
        FlatInQuestionPage.addAnswering(to, answering)
        FlatInQuestionPage.addAnswerPhotos(to, answerPhotos)
        FlatInQuestionPage.addThread(to, thread)
        FlatInQuestionPage.addBack(to, back)
        FlatInQuestionPage.addBackPhotos(to, backPhotos)
        FlatInQuestionPage.addNote(to, note)
        FlatInQuestionPage.addCan(to, can)
        FlatInQuestionPage.addState(to, state)
        FlatInQuestionPage.addSending(to, sending)
        FlatInQuestionPage.addMoving(to, from.moving)
        from.armed?.let { present { FlatInQuestionPage.addArmed(to, it.ordinal) } }
        FlatInQuestionPage.addNotice(to, notice)
        FlatInQuestionPage.addOwnWords(to, ownWords)
        return FlatInQuestionPage.endInQuestionPage(to)
    }

    fun inQuestionWho(from: WhoOfQuestion): Int {
        val fonso = from.fonso?.let { all.views.asker(it) } ?: 0
        FlatInQuestionWho.startInQuestionWho(to)
        FlatInQuestionWho.addFonso(to, fonso)
        FlatInQuestionWho.addIsWorker(to, from.isWorker)
        return FlatInQuestionWho.endInQuestionWho(to)
    }

    fun inQuestionRecipient(from: RecipientOfQuestion): Int {
        val fonso = from.fonso?.let { all.views.asker(it) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        FlatInQuestionRecipient.startInQuestionRecipient(to)
        FlatInQuestionRecipient.addFonso(to, fonso)
        FlatInQuestionRecipient.addName(to, name)
        return FlatInQuestionRecipient.endInQuestionRecipient(to)
    }

    fun inQuestionAbout(from: AboutOfQuestion): Int {
        val question = from.question?.let { all.words.inWordsWritten(it) } ?: 0
        val context = from.context?.let { all.words.inWordsWritten(it) } ?: 0
        val why = from.why?.let { all.words.inWordsWritten(it) } ?: 0
        val scope = from.scope?.let { all.words.inWordsWritten(it) } ?: 0
        val urgency = from.urgency?.let { text(it) } ?: 0
        val defaultDecision = from.defaultDecision?.let { text(it) } ?: 0
        val attachments = places(from.attachments) { inQuestionAttachment(it) }
        FlatInQuestionAbout.startInQuestionAbout(to)
        FlatInQuestionAbout.addQuestion(to, question)
        FlatInQuestionAbout.addContext(to, context)
        FlatInQuestionAbout.addWhy(to, why)
        FlatInQuestionAbout.addScope(to, scope)
        FlatInQuestionAbout.addStops(to, from.stops)
        FlatInQuestionAbout.addDamage(to, from.damage)
        FlatInQuestionAbout.addHardToUndo(to, from.hardToUndo)
        FlatInQuestionAbout.addUrgency(to, urgency)
        from.askedAt?.let { present { FlatInQuestionAbout.addAskedAt(to, it) } }
        FlatInQuestionAbout.addDefaultDecision(to, defaultDecision)
        FlatInQuestionAbout.addAttachments(to, attachments)
        return FlatInQuestionAbout.endInQuestionAbout(to)
    }

    fun inQuestionAttachment(from: AttachmentOfQuestion): Int {
        val title = from.title?.let { text(it) } ?: 0
        val kind = inQuestionAttachmentKind(from.kind)
        val mime = from.mime?.let { text(it) } ?: 0
        val pixels = from.pixels?.let { pairOfU32AndU32(it) } ?: 0
        val opens = from.opens?.let { inQuestionOpens(it) } ?: 0
        val reviewNews = from.reviewNews?.let { inQuestionAttachmentNews(it) } ?: 0
        FlatInQuestionAttachment.startInQuestionAttachment(to)
        FlatInQuestionAttachment.addTitle(to, title)
        FlatInQuestionAttachment.addKind(to, kind)
        FlatInQuestionAttachment.addMime(to, mime)
        from.bytes?.let { present { FlatInQuestionAttachment.addBytes(to, it) } }
        FlatInQuestionAttachment.addPixels(to, pixels)
        FlatInQuestionAttachment.addOpens(to, opens)
        FlatInQuestionAttachment.addReviewNews(to, reviewNews)
        return FlatInQuestionAttachment.endInQuestionAttachment(to)
    }

    fun inQuestionAttachmentKind(from: AttachmentKindOfQuestion): Int = when (from) {
        AttachmentKindOfQuestion.File -> {
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.File)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
        AttachmentKindOfQuestion.Artifact -> {
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.Artifact)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
        AttachmentKindOfQuestion.Link -> {
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.Link)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
        is AttachmentKindOfQuestion.Other -> {
            val word = text(from.word)
            FlatInQuestionAttachmentKind.startInQuestionAttachmentKind(to)
            FlatInQuestionAttachmentKind.addVariant(to, FlatInQuestionAttachmentKindVariant.Other)
            FlatInQuestionAttachmentKind.addWord(to, word)
            FlatInQuestionAttachmentKind.endInQuestionAttachmentKind(to)
        }
    }

    fun inQuestionOpens(from: OpensOfQuestion): Int = when (from) {
        is OpensOfQuestion.Artifact -> {
            val text = text(from.text)
            FlatInQuestionOpens.startInQuestionOpens(to)
            FlatInQuestionOpens.addVariant(to, FlatInQuestionOpensVariant.Artifact)
            FlatInQuestionOpens.addText(to, text)
            FlatInQuestionOpens.endInQuestionOpens(to)
        }
        is OpensOfQuestion.Inline -> {
            FlatInQuestionOpens.startInQuestionOpens(to)
            FlatInQuestionOpens.addVariant(to, FlatInQuestionOpensVariant.Inline)
            FlatInQuestionOpens.addNumber(to, from.number)
            FlatInQuestionOpens.endInQuestionOpens(to)
        }
        is OpensOfQuestion.Web -> {
            val text = text(from.text)
            FlatInQuestionOpens.startInQuestionOpens(to)
            FlatInQuestionOpens.addVariant(to, FlatInQuestionOpensVariant.Web)
            FlatInQuestionOpens.addText(to, text)
            FlatInQuestionOpens.endInQuestionOpens(to)
        }
    }

    fun inQuestionAttachmentNews(from: AttachmentNewsOfQuestion): Int {
        val sentence = all.sentences.inSentencesSentence(from.sentence)
        val opens = text(from.opens)
        FlatInQuestionAttachmentNews.startInQuestionAttachmentNews(to)
        FlatInQuestionAttachmentNews.addSentence(to, sentence)
        FlatInQuestionAttachmentNews.addOpens(to, opens)
        return FlatInQuestionAttachmentNews.endInQuestionAttachmentNews(to)
    }

    fun inQuestionKept(from: KeptOfQuestion): Int {
        val note = from.note?.let { text(it) } ?: 0
        FlatInQuestionKept.startInQuestionKept(to)
        from.at?.let { present { FlatInQuestionKept.addAt(to, it) } }
        FlatInQuestionKept.addNote(to, note)
        return FlatInQuestionKept.endInQuestionKept(to)
    }

    fun inQuestionClosedActions(from: ClosedActionsOfQuestion): Int = when (from) {
        is ClosedActionsOfQuestion.Blocked -> {
            FlatInQuestionClosedActions.startInQuestionClosedActions(to)
            FlatInQuestionClosedActions.addVariant(to, FlatInQuestionClosedActionsVariant.Blocked)
            FlatInQuestionClosedActions.addReason(to, from.reason.ordinal)
            FlatInQuestionClosedActions.endInQuestionClosedActions(to)
        }
        is ClosedActionsOfQuestion.Offered -> {
            val note = from.note?.let { inQuestionTextField(it) } ?: 0
            FlatInQuestionClosedActions.startInQuestionClosedActions(to)
            FlatInQuestionClosedActions.addVariant(to, FlatInQuestionClosedActionsVariant.Offered)
            FlatInQuestionClosedActions.addOpen(to, from.open)
            FlatInQuestionClosedActions.addPark(to, from.park)
            FlatInQuestionClosedActions.addReady(to, from.ready)
            FlatInQuestionClosedActions.addNoteFits(to, from.noteFits)
            from.editing?.let { present { FlatInQuestionClosedActions.addEditing(to, it.ordinal) } }
            FlatInQuestionClosedActions.addNote(to, note)
            FlatInQuestionClosedActions.endInQuestionClosedActions(to)
        }
    }

    fun inQuestionTextField(from: TextFieldOfQuestion): Int {
        val text = text(from.text)
        FlatInQuestionTextField.startInQuestionTextField(to)
        FlatInQuestionTextField.addNumber(to, from.number)
        FlatInQuestionTextField.addText(to, text)
        FlatInQuestionTextField.addLocked(to, from.locked)
        return FlatInQuestionTextField.endInQuestionTextField(to)
    }

    fun inQuestionPrevious(from: PreviousOfQuestion): Int {
        val note = from.note?.let { text(it) } ?: 0
        val outcome = inQuestionEarlierOutcome(from.outcome)
        FlatInQuestionPrevious.startInQuestionPrevious(to)
        from.by?.let { present { FlatInQuestionPrevious.addBy(to, it.ordinal) } }
        from.at?.let { present { FlatInQuestionPrevious.addAt(to, it) } }
        FlatInQuestionPrevious.addNote(to, note)
        FlatInQuestionPrevious.addOutcome(to, outcome)
        return FlatInQuestionPrevious.endInQuestionPrevious(to)
    }

    fun inQuestionEarlierOutcome(from: EarlierOutcomeOfQuestion): Int = when (from) {
        is EarlierOutcomeOfQuestion.Answered -> {
            val answer = from.answer?.let { inQuestionRecordedWhole(it) } ?: 0
            FlatInQuestionEarlierOutcome.startInQuestionEarlierOutcome(to)
            FlatInQuestionEarlierOutcome.addVariant(to, FlatInQuestionEarlierOutcomeVariant.Answered)
            FlatInQuestionEarlierOutcome.addAnswer(to, answer)
            FlatInQuestionEarlierOutcome.endInQuestionEarlierOutcome(to)
        }
        is EarlierOutcomeOfQuestion.Defaulted -> {
            val answer = from.answer?.let { inQuestionRecordedWhole(it) } ?: 0
            FlatInQuestionEarlierOutcome.startInQuestionEarlierOutcome(to)
            FlatInQuestionEarlierOutcome.addVariant(to, FlatInQuestionEarlierOutcomeVariant.Defaulted)
            FlatInQuestionEarlierOutcome.addAnswer(to, answer)
            FlatInQuestionEarlierOutcome.endInQuestionEarlierOutcome(to)
        }
        EarlierOutcomeOfQuestion.Dismissed -> {
            FlatInQuestionEarlierOutcome.startInQuestionEarlierOutcome(to)
            FlatInQuestionEarlierOutcome.addVariant(to, FlatInQuestionEarlierOutcomeVariant.Dismissed)
            FlatInQuestionEarlierOutcome.endInQuestionEarlierOutcome(to)
        }
        EarlierOutcomeOfQuestion.Unknown -> {
            FlatInQuestionEarlierOutcome.startInQuestionEarlierOutcome(to)
            FlatInQuestionEarlierOutcome.addVariant(to, FlatInQuestionEarlierOutcomeVariant.Unknown)
            FlatInQuestionEarlierOutcome.endInQuestionEarlierOutcome(to)
        }
    }

    fun inQuestionRecordedWhole(from: RecordedWholeOfQuestion): Int = when (from) {
        is RecordedWholeOfQuestion.Words -> {
            val text = text(from.text)
            FlatInQuestionRecordedWhole.startInQuestionRecordedWhole(to)
            FlatInQuestionRecordedWhole.addVariant(to, FlatInQuestionRecordedWholeVariant.Words)
            FlatInQuestionRecordedWhole.addText(to, text)
            FlatInQuestionRecordedWhole.endInQuestionRecordedWhole(to)
        }
        is RecordedWholeOfQuestion.Rounds -> {
            val rounds = places(from.rounds) { inQuestionRound(it) }
            FlatInQuestionRecordedWhole.startInQuestionRecordedWhole(to)
            FlatInQuestionRecordedWhole.addVariant(to, FlatInQuestionRecordedWholeVariant.Rounds)
            FlatInQuestionRecordedWhole.addRounds(to, rounds)
            FlatInQuestionRecordedWhole.endInQuestionRecordedWhole(to)
        }
    }

    fun inQuestionRound(from: RoundOfQuestion): Int {
        val items = places(from.items) { inQuestionRecordedItem(it) }
        FlatInQuestionRound.startInQuestionRound(to)
        FlatInQuestionRound.addRound(to, from.round)
        FlatInQuestionRound.addItems(to, items)
        return FlatInQuestionRound.endInQuestionRound(to)
    }

    fun inQuestionRecordedItem(from: RecordedItemOfQuestion): Int {
        val title = text(from.title)
        val answer = from.answer?.let { inQuestionRecordedAnswer(it) } ?: 0
        val by = from.by?.let { inQuestionChosenBy(it) } ?: 0
        FlatInQuestionRecordedItem.startInQuestionRecordedItem(to)
        FlatInQuestionRecordedItem.addTitle(to, title)
        FlatInQuestionRecordedItem.addAnswer(to, answer)
        FlatInQuestionRecordedItem.addBy(to, by)
        return FlatInQuestionRecordedItem.endInQuestionRecordedItem(to)
    }

    fun inQuestionRecordedAnswer(from: RecordedAnswerOfQuestion): Int = when (from) {
        is RecordedAnswerOfQuestion.Options -> {
            val labels = places(from.labels) { text(it) }
            val own = from.own?.let { text(it) } ?: 0
            FlatInQuestionRecordedAnswer.startInQuestionRecordedAnswer(to)
            FlatInQuestionRecordedAnswer.addVariant(to, FlatInQuestionRecordedAnswerVariant.Options)
            FlatInQuestionRecordedAnswer.addLabels(to, labels)
            FlatInQuestionRecordedAnswer.addOwn(to, own)
            FlatInQuestionRecordedAnswer.endInQuestionRecordedAnswer(to)
        }
        is RecordedAnswerOfQuestion.Text -> {
            val text = text(from.text)
            FlatInQuestionRecordedAnswer.startInQuestionRecordedAnswer(to)
            FlatInQuestionRecordedAnswer.addVariant(to, FlatInQuestionRecordedAnswerVariant.Text)
            FlatInQuestionRecordedAnswer.addText(to, text)
            FlatInQuestionRecordedAnswer.endInQuestionRecordedAnswer(to)
        }
        is RecordedAnswerOfQuestion.Number -> {
            val number = text(from.number)
            val unit = from.unit?.let { text(it) } ?: 0
            FlatInQuestionRecordedAnswer.startInQuestionRecordedAnswer(to)
            FlatInQuestionRecordedAnswer.addVariant(to, FlatInQuestionRecordedAnswerVariant.Number)
            FlatInQuestionRecordedAnswer.addNumber(to, number)
            FlatInQuestionRecordedAnswer.addUnit(to, unit)
            FlatInQuestionRecordedAnswer.endInQuestionRecordedAnswer(to)
        }
        is RecordedAnswerOfQuestion.Other -> {
            val word = text(from.word)
            FlatInQuestionRecordedAnswer.startInQuestionRecordedAnswer(to)
            FlatInQuestionRecordedAnswer.addVariant(to, FlatInQuestionRecordedAnswerVariant.Other)
            FlatInQuestionRecordedAnswer.addWord(to, word)
            FlatInQuestionRecordedAnswer.endInQuestionRecordedAnswer(to)
        }
    }

    fun inQuestionChosenBy(from: ChosenByOfQuestion): Int = when (from) {
        ChosenByOfQuestion.Person -> {
            FlatInQuestionChosenBy.startInQuestionChosenBy(to)
            FlatInQuestionChosenBy.addVariant(to, FlatInQuestionChosenByVariant.Person)
            FlatInQuestionChosenBy.endInQuestionChosenBy(to)
        }
        ChosenByOfQuestion.Recommended -> {
            FlatInQuestionChosenBy.startInQuestionChosenBy(to)
            FlatInQuestionChosenBy.addVariant(to, FlatInQuestionChosenByVariant.Recommended)
            FlatInQuestionChosenBy.endInQuestionChosenBy(to)
        }
        is ChosenByOfQuestion.Other -> {
            val word = text(from.word)
            FlatInQuestionChosenBy.startInQuestionChosenBy(to)
            FlatInQuestionChosenBy.addVariant(to, FlatInQuestionChosenByVariant.Other)
            FlatInQuestionChosenBy.addWord(to, word)
            FlatInQuestionChosenBy.endInQuestionChosenBy(to)
        }
    }

    fun inQuestionSilence(from: SilenceOfQuestion): Int = when (from) {
        SilenceOfQuestion.Waits -> {
            FlatInQuestionSilence.startInQuestionSilence(to)
            FlatInQuestionSilence.addVariant(to, FlatInQuestionSilenceVariant.Waits)
            FlatInQuestionSilence.endInQuestionSilence(to)
        }
        SilenceOfQuestion.NeverAhead -> {
            FlatInQuestionSilence.startInQuestionSilence(to)
            FlatInQuestionSilence.addVariant(to, FlatInQuestionSilenceVariant.NeverAhead)
            FlatInQuestionSilence.endInQuestionSilence(to)
        }
        is SilenceOfQuestion.AheadAt -> {
            FlatInQuestionSilence.startInQuestionSilence(to)
            FlatInQuestionSilence.addVariant(to, FlatInQuestionSilenceVariant.AheadAt)
            FlatInQuestionSilence.addAt(to, from.at)
            FlatInQuestionSilence.endInQuestionSilence(to)
        }
        SilenceOfQuestion.AheadAnyTime -> {
            FlatInQuestionSilence.startInQuestionSilence(to)
            FlatInQuestionSilence.addVariant(to, FlatInQuestionSilenceVariant.AheadAnyTime)
            FlatInQuestionSilence.endInQuestionSilence(to)
        }
    }

    fun inQuestionReviewedDocument(from: ReviewedDocumentOfQuestion): Int {
        val review = text(from.review.text)
        val unsent = all.notes.inNotesCount(from.unsent)
        val along = inQuestionAlong(from.along)
        FlatInQuestionReviewedDocument.startInQuestionReviewedDocument(to)
        FlatInQuestionReviewedDocument.addReview(to, review)
        FlatInQuestionReviewedDocument.addUnsent(to, unsent)
        FlatInQuestionReviewedDocument.addCannot(to, from.cannot)
        FlatInQuestionReviewedDocument.addNewAnswers(to, from.newAnswers)
        FlatInQuestionReviewedDocument.addAlong(to, along)
        return FlatInQuestionReviewedDocument.endInQuestionReviewedDocument(to)
    }

    fun inQuestionAlong(from: AlongOfQuestion): Int = when (from) {
        AlongOfQuestion.Nothing -> {
            FlatInQuestionAlong.startInQuestionAlong(to)
            FlatInQuestionAlong.addVariant(to, FlatInQuestionAlongVariant.Nothing)
            FlatInQuestionAlong.endInQuestionAlong(to)
        }
        is AlongOfQuestion.Go -> {
            val count = all.notes.inNotesCount(from.count)
            FlatInQuestionAlong.startInQuestionAlong(to)
            FlatInQuestionAlong.addVariant(to, FlatInQuestionAlongVariant.Go)
            FlatInQuestionAlong.addCount(to, count)
            FlatInQuestionAlong.endInQuestionAlong(to)
        }
        is AlongOfQuestion.NotSent -> {
            val count = all.notes.inNotesCount(from.count)
            val problem = from.problem?.let { all.notes.inNotesProblem(it) } ?: 0
            FlatInQuestionAlong.startInQuestionAlong(to)
            FlatInQuestionAlong.addVariant(to, FlatInQuestionAlongVariant.NotSent)
            FlatInQuestionAlong.addCount(to, count)
            FlatInQuestionAlong.addProblem(to, problem)
            FlatInQuestionAlong.endInQuestionAlong(to)
        }
        is AlongOfQuestion.Stay -> {
            val count = all.notes.inNotesCount(from.count)
            FlatInQuestionAlong.startInQuestionAlong(to)
            FlatInQuestionAlong.addVariant(to, FlatInQuestionAlongVariant.Stay)
            FlatInQuestionAlong.addCount(to, count)
            FlatInQuestionAlong.endInQuestionAlong(to)
        }
        AlongOfQuestion.Sent -> {
            FlatInQuestionAlong.startInQuestionAlong(to)
            FlatInQuestionAlong.addVariant(to, FlatInQuestionAlongVariant.Sent)
            FlatInQuestionAlong.endInQuestionAlong(to)
        }
    }

    fun inQuestionQuestionReviewNews(from: QuestionReviewNewsOfQuestion): Int {
        val sentence = all.sentences.inSentencesSentence(from.sentence)
        val review = from.review?.let { text(it.text) } ?: 0
        FlatInQuestionQuestionReviewNews.startInQuestionQuestionReviewNews(to)
        FlatInQuestionQuestionReviewNews.addSentence(to, sentence)
        FlatInQuestionQuestionReviewNews.addReview(to, review)
        return FlatInQuestionQuestionReviewNews.endInQuestionQuestionReviewNews(to)
    }

    fun inQuestionWaitingNotes(from: WaitingNotesOfQuestion): Int {
        val documents = places(from.documents) { inQuestionDocumentNotes(it) }
        val onRemoved = all.notes.inNotesCount(from.onRemoved)
        FlatInQuestionWaitingNotes.startInQuestionWaitingNotes(to)
        FlatInQuestionWaitingNotes.addDocuments(to, documents)
        FlatInQuestionWaitingNotes.addOnRemoved(to, onRemoved)
        return FlatInQuestionWaitingNotes.endInQuestionWaitingNotes(to)
    }

    fun inQuestionDocumentNotes(from: DocumentNotesOfQuestion): Int {
        val artifact = text(from.artifact)
        val here = all.notes.inNotesCount(from.here)
        val earlier = from.earlier?.let { inQuestionEarlierNotes(it) } ?: 0
        FlatInQuestionDocumentNotes.startInQuestionDocumentNotes(to)
        FlatInQuestionDocumentNotes.addArtifact(to, artifact)
        FlatInQuestionDocumentNotes.addHere(to, here)
        FlatInQuestionDocumentNotes.addEarlier(to, earlier)
        return FlatInQuestionDocumentNotes.endInQuestionDocumentNotes(to)
    }

    fun inQuestionEarlierNotes(from: EarlierNotesOfQuestion): Int {
        val count = all.notes.inNotesCount(from.count)
        val opens = text(from.opens)
        FlatInQuestionEarlierNotes.startInQuestionEarlierNotes(to)
        FlatInQuestionEarlierNotes.addCount(to, count)
        FlatInQuestionEarlierNotes.addOpens(to, opens)
        return FlatInQuestionEarlierNotes.endInQuestionEarlierNotes(to)
    }

    fun inQuestionAnswering(from: AnsweringOfQuestion): Int = when (from) {
        is AnsweringOfQuestion.Plain -> {
            val options = places(from.options) { inQuestionOptionRow(it) }
            val words = inQuestionTextField(from.words)
            FlatInQuestionAnswering.startInQuestionAnswering(to)
            FlatInQuestionAnswering.addVariant(to, FlatInQuestionAnsweringVariant.Plain)
            FlatInQuestionAnswering.addOptions(to, options)
            FlatInQuestionAnswering.addWords(to, words)
            FlatInQuestionAnswering.endInQuestionAnswering(to)
        }
        is AnsweringOfQuestion.Form -> {
            val questions = places(from.questions) { inQuestionFormRow(it) }
            val earlier = places(from.earlier) { inQuestionRound(it) }
            FlatInQuestionAnswering.startInQuestionAnswering(to)
            FlatInQuestionAnswering.addVariant(to, FlatInQuestionAnsweringVariant.Form)
            FlatInQuestionAnswering.addQuestions(to, questions)
            FlatInQuestionAnswering.addEarlier(to, earlier)
            FlatInQuestionAnswering.endInQuestionAnswering(to)
        }
        is AnsweringOfQuestion.Proposal -> {
            val reply = inQuestionTextField(from.reply)
            FlatInQuestionAnswering.startInQuestionAnswering(to)
            FlatInQuestionAnswering.addVariant(to, FlatInQuestionAnsweringVariant.Proposal)
            FlatInQuestionAnswering.addReply(to, reply)
            FlatInQuestionAnswering.addReplyLimit(to, from.replyLimit)
            FlatInQuestionAnswering.addReplyIsTooLong(to, from.replyIsTooLong)
            FlatInQuestionAnswering.endInQuestionAnswering(to)
        }
        is AnsweringOfQuestion.Cannot -> {
            val cannotAnswer = inQuestionCannotAnswer(from.cannotAnswer)
            FlatInQuestionAnswering.startInQuestionAnswering(to)
            FlatInQuestionAnswering.addVariant(to, FlatInQuestionAnsweringVariant.Cannot)
            FlatInQuestionAnswering.addCannotAnswer(to, cannotAnswer)
            FlatInQuestionAnswering.endInQuestionAnswering(to)
        }
    }

    fun inQuestionOptionRow(from: OptionRowOfQuestion): Int {
        val label = text(from.label)
        val description = from.description?.let { text(it) } ?: 0
        val tradeoff = from.tradeoff?.let { text(it) } ?: 0
        val leaves = from.leaves?.let { inQuestionLeaves(it) } ?: 0
        FlatInQuestionOptionRow.startInQuestionOptionRow(to)
        FlatInQuestionOptionRow.addLabel(to, label)
        FlatInQuestionOptionRow.addDescription(to, description)
        FlatInQuestionOptionRow.addTradeoff(to, tradeoff)
        FlatInQuestionOptionRow.addIsRecommended(to, from.isRecommended)
        FlatInQuestionOptionRow.addIsChosen(to, from.isChosen)
        FlatInQuestionOptionRow.addLeaves(to, leaves)
        return FlatInQuestionOptionRow.endInQuestionOptionRow(to)
    }

    fun inQuestionLeaves(from: LeavesOfQuestion): Int {
        val notes = all.notes.inNotesCount(from.notes)
        FlatInQuestionLeaves.startInQuestionLeaves(to)
        FlatInQuestionLeaves.addText(to, from.text)
        FlatInQuestionLeaves.addNotes(to, notes)
        return FlatInQuestionLeaves.endInQuestionLeaves(to)
    }

    fun inQuestionFormRow(from: FormRowOfQuestion): Int {
        val id = text(from.id)
        val title = text(from.title)
        val subtitle = from.subtitle?.let { text(it) } ?: 0
        val field = inQuestionFormField(from.field)
        val problem = from.problem?.let { inQuestionProblem(it) } ?: 0
        FlatInQuestionFormRow.startInQuestionFormRow(to)
        FlatInQuestionFormRow.addId(to, id)
        FlatInQuestionFormRow.addTitle(to, title)
        FlatInQuestionFormRow.addSubtitle(to, subtitle)
        FlatInQuestionFormRow.addField(to, field)
        FlatInQuestionFormRow.addProblem(to, problem)
        return FlatInQuestionFormRow.endInQuestionFormRow(to)
    }

    fun inQuestionFormField(from: FormFieldOfQuestion): Int = when (from) {
        is FormFieldOfQuestion.Options -> {
            val options = places(from.options) { inQuestionFormOption(it) }
            val own = inQuestionTextField(from.own)
            FlatInQuestionFormField.startInQuestionFormField(to)
            FlatInQuestionFormField.addVariant(to, FlatInQuestionFormFieldVariant.Options)
            FlatInQuestionFormField.addOptions(to, options)
            FlatInQuestionFormField.addSeveral(to, from.several)
            FlatInQuestionFormField.addOwnIsOn(to, from.ownIsOn)
            FlatInQuestionFormField.addOwn(to, own)
            FlatInQuestionFormField.endInQuestionFormField(to)
        }
        is FormFieldOfQuestion.Text -> {
            val field = inQuestionTextField(from.field)
            FlatInQuestionFormField.startInQuestionFormField(to)
            FlatInQuestionFormField.addVariant(to, FlatInQuestionFormFieldVariant.Text)
            FlatInQuestionFormField.addField(to, field)
            FlatInQuestionFormField.addLimit(to, from.limit)
            FlatInQuestionFormField.endInQuestionFormField(to)
        }
        is FormFieldOfQuestion.Number -> {
            val field = inQuestionTextField(from.field)
            val unit = from.unit?.let { text(it) } ?: 0
            FlatInQuestionFormField.startInQuestionFormField(to)
            FlatInQuestionFormField.addVariant(to, FlatInQuestionFormFieldVariant.Number)
            FlatInQuestionFormField.addField(to, field)
            FlatInQuestionFormField.addUnit(to, unit)
            FlatInQuestionFormField.addCanGoUp(to, from.canGoUp)
            FlatInQuestionFormField.addCanGoDown(to, from.canGoDown)
            FlatInQuestionFormField.endInQuestionFormField(to)
        }
        is FormFieldOfQuestion.Recommended -> {
            val text = text(from.text)
            FlatInQuestionFormField.startInQuestionFormField(to)
            FlatInQuestionFormField.addVariant(to, FlatInQuestionFormFieldVariant.Recommended)
            FlatInQuestionFormField.addText(to, text)
            FlatInQuestionFormField.endInQuestionFormField(to)
        }
    }

    fun inQuestionFormOption(from: FormOptionOfQuestion): Int {
        val id = text(from.id)
        val label = text(from.label)
        val detail = from.detail?.let { text(it) } ?: 0
        FlatInQuestionFormOption.startInQuestionFormOption(to)
        FlatInQuestionFormOption.addId(to, id)
        FlatInQuestionFormOption.addLabel(to, label)
        FlatInQuestionFormOption.addDetail(to, detail)
        FlatInQuestionFormOption.addIsChosen(to, from.isChosen)
        return FlatInQuestionFormOption.endInQuestionFormOption(to)
    }

    fun inQuestionProblem(from: ProblemOfQuestion): Int = when (from) {
        ProblemOfQuestion.ChooseOne -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.ChooseOne)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        is ProblemOfQuestion.TooLong -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.TooLong)
            FlatInQuestionProblem.addLimit(to, from.limit)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        ProblemOfQuestion.NotANumber -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.NotANumber)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        is ProblemOfQuestion.OutOfRange -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.OutOfRange)
            from.min?.let { present { FlatInQuestionProblem.addMin(to, it) } }
            from.max?.let { present { FlatInQuestionProblem.addMax(to, it) } }
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        is ProblemOfQuestion.OffStep -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.OffStep)
            FlatInQuestionProblem.addStep(to, from.step)
            FlatInQuestionProblem.addFrom(to, from.from)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        ProblemOfQuestion.NotWhole -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.NotWhole)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        ProblemOfQuestion.OwnEmpty -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.OwnEmpty)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        is ProblemOfQuestion.OwnTooLong -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.OwnTooLong)
            FlatInQuestionProblem.addLimit(to, from.limit)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        ProblemOfQuestion.OwnRepeated -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.OwnRepeated)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        ProblemOfQuestion.OwnNotTaken -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.OwnNotTaken)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        ProblemOfQuestion.NotAnOption -> {
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.NotAnOption)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
        is ProblemOfQuestion.Refused -> {
            val code = text(from.code)
            FlatInQuestionProblem.startInQuestionProblem(to)
            FlatInQuestionProblem.addVariant(to, FlatInQuestionProblemVariant.Refused)
            FlatInQuestionProblem.addCode(to, code)
            FlatInQuestionProblem.endInQuestionProblem(to)
        }
    }

    fun inQuestionCannotAnswer(from: CannotAnswerOfQuestion): Int = when (from) {
        CannotAnswerOfQuestion.Unreadable -> {
            FlatInQuestionCannotAnswer.startInQuestionCannotAnswer(to)
            FlatInQuestionCannotAnswer.addVariant(to, FlatInQuestionCannotAnswerVariant.Unreadable)
            FlatInQuestionCannotAnswer.endInQuestionCannotAnswer(to)
        }
        CannotAnswerOfQuestion.Hiring -> {
            FlatInQuestionCannotAnswer.startInQuestionCannotAnswer(to)
            FlatInQuestionCannotAnswer.addVariant(to, FlatInQuestionCannotAnswerVariant.Hiring)
            FlatInQuestionCannotAnswer.endInQuestionCannotAnswer(to)
        }
        is CannotAnswerOfQuestion.OtherPurpose -> {
            val text = text(from.text)
            FlatInQuestionCannotAnswer.startInQuestionCannotAnswer(to)
            FlatInQuestionCannotAnswer.addVariant(to, FlatInQuestionCannotAnswerVariant.OtherPurpose)
            FlatInQuestionCannotAnswer.addText(to, text)
            FlatInQuestionCannotAnswer.endInQuestionCannotAnswer(to)
        }
    }

    fun inQuestionPhotos(from: PhotosOfQuestion): Int {
        val photos = places(from.photos) { inQuestionPhotoRow(it) }
        val canAdd = all.bytes.canAdd(from.canAdd)
        FlatInQuestionPhotos.startInQuestionPhotos(to)
        FlatInQuestionPhotos.addPhotos(to, photos)
        FlatInQuestionPhotos.addCanAdd(to, canAdd)
        FlatInQuestionPhotos.addCanRemove(to, from.canRemove)
        return FlatInQuestionPhotos.endInQuestionPhotos(to)
    }

    fun inQuestionPhotoRow(from: PhotoRowOfQuestion): Int {
        val id = text(from.id)
        val name = text(from.name)
        val storedAs = text(from.storedAs)
        val problem = from.problem?.let { inQuestionPhotoProblem(it) } ?: 0
        FlatInQuestionPhotoRow.startInQuestionPhotoRow(to)
        FlatInQuestionPhotoRow.addId(to, id)
        FlatInQuestionPhotoRow.addName(to, name)
        FlatInQuestionPhotoRow.addStoredAs(to, storedAs)
        FlatInQuestionPhotoRow.addProblem(to, problem)
        return FlatInQuestionPhotoRow.endInQuestionPhotoRow(to)
    }

    fun inQuestionPhotoProblem(from: PhotoProblemOfQuestion): Int = when (from) {
        PhotoProblemOfQuestion.NotOnThePhone -> {
            FlatInQuestionPhotoProblem.startInQuestionPhotoProblem(to)
            FlatInQuestionPhotoProblem.addVariant(to, FlatInQuestionPhotoProblemVariant.NotOnThePhone)
            FlatInQuestionPhotoProblem.endInQuestionPhotoProblem(to)
        }
        PhotoProblemOfQuestion.Damaged -> {
            FlatInQuestionPhotoProblem.startInQuestionPhotoProblem(to)
            FlatInQuestionPhotoProblem.addVariant(to, FlatInQuestionPhotoProblemVariant.Damaged)
            FlatInQuestionPhotoProblem.endInQuestionPhotoProblem(to)
        }
        PhotoProblemOfQuestion.TooLarge -> {
            FlatInQuestionPhotoProblem.startInQuestionPhotoProblem(to)
            FlatInQuestionPhotoProblem.addVariant(to, FlatInQuestionPhotoProblemVariant.TooLarge)
            FlatInQuestionPhotoProblem.endInQuestionPhotoProblem(to)
        }
        PhotoProblemOfQuestion.NotTaken -> {
            FlatInQuestionPhotoProblem.startInQuestionPhotoProblem(to)
            FlatInQuestionPhotoProblem.addVariant(to, FlatInQuestionPhotoProblemVariant.NotTaken)
            FlatInQuestionPhotoProblem.endInQuestionPhotoProblem(to)
        }
        is PhotoProblemOfQuestion.Refused -> {
            val code = text(from.code)
            FlatInQuestionPhotoProblem.startInQuestionPhotoProblem(to)
            FlatInQuestionPhotoProblem.addVariant(to, FlatInQuestionPhotoProblemVariant.Refused)
            FlatInQuestionPhotoProblem.addCode(to, code)
            FlatInQuestionPhotoProblem.endInQuestionPhotoProblem(to)
        }
    }

    fun inQuestionEntry(from: EntryOfQuestion): Int {
        val who = inQuestionSpeaker(from.who)
        val says = inQuestionSays(from.says)
        val attachments = places(from.attachments) { inQuestionAttachment(it) }
        val way = from.way?.let { inQuestionWay(it) } ?: 0
        FlatInQuestionEntry.startInQuestionEntry(to)
        FlatInQuestionEntry.addWho(to, who)
        FlatInQuestionEntry.addSays(to, says)
        from.at?.let { present { FlatInQuestionEntry.addAt(to, it) } }
        FlatInQuestionEntry.addAttachments(to, attachments)
        FlatInQuestionEntry.addWay(to, way)
        return FlatInQuestionEntry.endInQuestionEntry(to)
    }

    fun inQuestionSpeaker(from: SpeakerOfQuestion): Int = when (from) {
        SpeakerOfQuestion.Person -> {
            FlatInQuestionSpeaker.startInQuestionSpeaker(to)
            FlatInQuestionSpeaker.addVariant(to, FlatInQuestionSpeakerVariant.Person)
            FlatInQuestionSpeaker.endInQuestionSpeaker(to)
        }
        SpeakerOfQuestion.Fonso -> {
            FlatInQuestionSpeaker.startInQuestionSpeaker(to)
            FlatInQuestionSpeaker.addVariant(to, FlatInQuestionSpeakerVariant.Fonso)
            FlatInQuestionSpeaker.endInQuestionSpeaker(to)
        }
        is SpeakerOfQuestion.Other -> {
            val word = text(from.word)
            FlatInQuestionSpeaker.startInQuestionSpeaker(to)
            FlatInQuestionSpeaker.addVariant(to, FlatInQuestionSpeakerVariant.Other)
            FlatInQuestionSpeaker.addWord(to, word)
            FlatInQuestionSpeaker.endInQuestionSpeaker(to)
        }
    }

    fun inQuestionSays(from: SaysOfQuestion): Int = when (from) {
        is SaysOfQuestion.Typed -> {
            val text = text(from.text)
            FlatInQuestionSays.startInQuestionSays(to)
            FlatInQuestionSays.addVariant(to, FlatInQuestionSaysVariant.Typed)
            FlatInQuestionSays.addText(to, text)
            FlatInQuestionSays.endInQuestionSays(to)
        }
        is SaysOfQuestion.Written -> {
            val written = all.words.inWordsWritten(from.written)
            FlatInQuestionSays.startInQuestionSays(to)
            FlatInQuestionSays.addVariant(to, FlatInQuestionSaysVariant.Written)
            FlatInQuestionSays.addWritten(to, written)
            FlatInQuestionSays.endInQuestionSays(to)
        }
    }

    fun inQuestionWay(from: WayOfQuestion): Int = when (from) {
        WayOfQuestion.OnItsWay -> {
            FlatInQuestionWay.startInQuestionWay(to)
            FlatInQuestionWay.addVariant(to, FlatInQuestionWayVariant.OnItsWay)
            FlatInQuestionWay.endInQuestionWay(to)
        }
        WayOfQuestion.Sent -> {
            FlatInQuestionWay.startInQuestionWay(to)
            FlatInQuestionWay.addVariant(to, FlatInQuestionWayVariant.Sent)
            FlatInQuestionWay.endInQuestionWay(to)
        }
        is WayOfQuestion.Reached -> {
            FlatInQuestionWay.startInQuestionWay(to)
            FlatInQuestionWay.addVariant(to, FlatInQuestionWayVariant.Reached)
            FlatInQuestionWay.addAt(to, from.at)
            FlatInQuestionWay.endInQuestionWay(to)
        }
    }

    fun inQuestionCan(from: CanOfQuestion): Int {
        FlatInQuestionCan.startInQuestionCan(to)
        (from.send as? Allowed.No)?.let { present { FlatInQuestionCan.addSend(to, it.why.ordinal) } }
        (from.sendWords as? Allowed.No)?.let { present { FlatInQuestionCan.addSendWords(to, it.why.ordinal) } }
        (from.askBack as? Allowed.No)?.let { present { FlatInQuestionCan.addAskBack(to, it.why.ordinal) } }
        (from.keep as? Allowed.No)?.let { present { FlatInQuestionCan.addKeep(to, it.why.ordinal) } }
        (from.dismiss as? Allowed.No)?.let { present { FlatInQuestionCan.addDismiss(to, it.why.ordinal) } }
        return FlatInQuestionCan.endInQuestionCan(to)
    }

    fun inQuestionState(from: StateOfQuestion): Int = when (from) {
        StateOfQuestion.Looking -> {
            FlatInQuestionState.startInQuestionState(to)
            FlatInQuestionState.addVariant(to, FlatInQuestionStateVariant.Looking)
            FlatInQuestionState.endInQuestionState(to)
        }
        is StateOfQuestion.Away -> {
            val computer = from.computer?.let { all.views.computerName(it) } ?: 0
            FlatInQuestionState.startInQuestionState(to)
            FlatInQuestionState.addVariant(to, FlatInQuestionStateVariant.Away)
            FlatInQuestionState.addComputer(to, computer)
            FlatInQuestionState.endInQuestionState(to)
        }
        is StateOfQuestion.Gone -> {
            val computer = from.computer?.let { all.views.computerName(it) } ?: 0
            FlatInQuestionState.startInQuestionState(to)
            FlatInQuestionState.addVariant(to, FlatInQuestionStateVariant.Gone)
            FlatInQuestionState.addComputer(to, computer)
            FlatInQuestionState.endInQuestionState(to)
        }
        StateOfQuestion.Open -> {
            FlatInQuestionState.startInQuestionState(to)
            FlatInQuestionState.addVariant(to, FlatInQuestionStateVariant.Open)
            FlatInQuestionState.endInQuestionState(to)
        }
        StateOfQuestion.Sending -> {
            FlatInQuestionState.startInQuestionState(to)
            FlatInQuestionState.addVariant(to, FlatInQuestionStateVariant.Sending)
            FlatInQuestionState.endInQuestionState(to)
        }
        StateOfQuestion.Unsure -> {
            FlatInQuestionState.startInQuestionState(to)
            FlatInQuestionState.addVariant(to, FlatInQuestionStateVariant.Unsure)
            FlatInQuestionState.endInQuestionState(to)
        }
        is StateOfQuestion.Settled -> {
            val settled = inQuestionSettled(from.settled)
            FlatInQuestionState.startInQuestionState(to)
            FlatInQuestionState.addVariant(to, FlatInQuestionStateVariant.Settled)
            FlatInQuestionState.addSettled(to, settled)
            FlatInQuestionState.endInQuestionState(to)
        }
    }

    fun inQuestionSettled(from: SettledOfQuestion): Int = when (from) {
        is SettledOfQuestion.Answered -> {
            val answer = from.answer?.let { inQuestionRecordedWhole(it) } ?: 0
            FlatInQuestionSettled.startInQuestionSettled(to)
            FlatInQuestionSettled.addVariant(to, FlatInQuestionSettledVariant.Answered)
            from.by?.let { present { FlatInQuestionSettled.addBy(to, it.ordinal) } }
            FlatInQuestionSettled.addAnswer(to, answer)
            FlatInQuestionSettled.addIsDelivered(to, from.isDelivered)
            FlatInQuestionSettled.endInQuestionSettled(to)
        }
        is SettledOfQuestion.WentAhead -> {
            val answer = from.answer?.let { inQuestionRecordedWhole(it) } ?: 0
            FlatInQuestionSettled.startInQuestionSettled(to)
            FlatInQuestionSettled.addVariant(to, FlatInQuestionSettledVariant.WentAhead)
            FlatInQuestionSettled.addAnswer(to, answer)
            FlatInQuestionSettled.endInQuestionSettled(to)
        }
        is SettledOfQuestion.Dismissed -> {
            val note = from.note?.let { text(it) } ?: 0
            FlatInQuestionSettled.startInQuestionSettled(to)
            FlatInQuestionSettled.addVariant(to, FlatInQuestionSettledVariant.Dismissed)
            FlatInQuestionSettled.addNote(to, note)
            FlatInQuestionSettled.endInQuestionSettled(to)
        }
        is SettledOfQuestion.Canceled -> {
            val canceled = inQuestionCanceled(from.canceled)
            FlatInQuestionSettled.startInQuestionSettled(to)
            FlatInQuestionSettled.addVariant(to, FlatInQuestionSettledVariant.Canceled)
            FlatInQuestionSettled.addCanceled(to, canceled)
            FlatInQuestionSettled.endInQuestionSettled(to)
        }
    }

    fun inQuestionCanceled(from: CanceledOfQuestion): Int = when (from) {
        CanceledOfQuestion.WorkEnded -> {
            FlatInQuestionCanceled.startInQuestionCanceled(to)
            FlatInQuestionCanceled.addVariant(to, FlatInQuestionCanceledVariant.WorkEnded)
            FlatInQuestionCanceled.endInQuestionCanceled(to)
        }
        CanceledOfQuestion.Unsaid -> {
            FlatInQuestionCanceled.startInQuestionCanceled(to)
            FlatInQuestionCanceled.addVariant(to, FlatInQuestionCanceledVariant.Unsaid)
            FlatInQuestionCanceled.endInQuestionCanceled(to)
        }
        is CanceledOfQuestion.Other -> {
            val word = text(from.word)
            FlatInQuestionCanceled.startInQuestionCanceled(to)
            FlatInQuestionCanceled.addVariant(to, FlatInQuestionCanceledVariant.Other)
            FlatInQuestionCanceled.addWord(to, word)
            FlatInQuestionCanceled.endInQuestionCanceled(to)
        }
    }

    fun inQuestionSending(from: SendingOfQuestion): Int {
        val bringsPhotos = from.bringsPhotos?.let { inQuestionHowFar(it) } ?: 0
        FlatInQuestionSending.startInQuestionSending(to)
        FlatInQuestionSending.addWhat(to, from.what.ordinal)
        FlatInQuestionSending.addWaitsForAMove(to, from.waitsForAMove)
        FlatInQuestionSending.addBringsPhotos(to, bringsPhotos)
        FlatInQuestionSending.addCanBeTakenBack(to, from.canBeTakenBack)
        return FlatInQuestionSending.endInQuestionSending(to)
    }

    fun inQuestionHowFar(from: HowFarOfQuestion): Int {
        FlatInQuestionHowFar.startInQuestionHowFar(to)
        FlatInQuestionHowFar.addNumber(to, from.number)
        FlatInQuestionHowFar.addOf(to, from.of)
        FlatInQuestionHowFar.addPercent(to, from.percent)
        return FlatInQuestionHowFar.endInQuestionHowFar(to)
    }

    fun inQuestionNotice(from: NoticeOfQuestion): Int = when (from) {
        NoticeOfQuestion.AnswerSent -> {
            FlatInQuestionNotice.startInQuestionNotice(to)
            FlatInQuestionNotice.addVariant(to, FlatInQuestionNoticeVariant.AnswerSent)
            FlatInQuestionNotice.endInQuestionNotice(to)
        }
        NoticeOfQuestion.AlreadyAnswered -> {
            FlatInQuestionNotice.startInQuestionNotice(to)
            FlatInQuestionNotice.addVariant(to, FlatInQuestionNoticeVariant.AlreadyAnswered)
            FlatInQuestionNotice.endInQuestionNotice(to)
        }
        NoticeOfQuestion.Updated -> {
            FlatInQuestionNotice.startInQuestionNotice(to)
            FlatInQuestionNotice.addVariant(to, FlatInQuestionNoticeVariant.Updated)
            FlatInQuestionNotice.endInQuestionNotice(to)
        }
        NoticeOfQuestion.FormChanged -> {
            FlatInQuestionNotice.startInQuestionNotice(to)
            FlatInQuestionNotice.addVariant(to, FlatInQuestionNoticeVariant.FormChanged)
            FlatInQuestionNotice.endInQuestionNotice(to)
        }
        is NoticeOfQuestion.Settling -> {
            FlatInQuestionNotice.startInQuestionNotice(to)
            FlatInQuestionNotice.addVariant(to, FlatInQuestionNoticeVariant.Settling)
            FlatInQuestionNotice.addWhat(to, from.what.ordinal)
            FlatInQuestionNotice.endInQuestionNotice(to)
        }
        is NoticeOfQuestion.NotDone -> {
            val why = inQuestionWhy(from.why)
            FlatInQuestionNotice.startInQuestionNotice(to)
            FlatInQuestionNotice.addVariant(to, FlatInQuestionNoticeVariant.NotDone)
            FlatInQuestionNotice.addWhat(to, from.what.ordinal)
            FlatInQuestionNotice.addWhy(to, why)
            FlatInQuestionNotice.endInQuestionNotice(to)
        }
    }

    fun inQuestionWhy(from: WhyOfQuestion): Int = when (from) {
        is WhyOfQuestion.AgainBlocked -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.AgainBlocked)
            FlatInQuestionWhy.addReason(to, from.reason.ordinal)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.Unreachable -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.Unreachable)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.NotPaired -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.NotPaired)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.Updating -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.Updating)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.Restoring -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.Restoring)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.NotStored -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.NotStored)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.Moving -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.Moving)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.MovedAway -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.MovedAway)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.WithoutPhotos -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.WithoutPhotos)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.OnlyPhotos -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.OnlyPhotos)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.TakesNoPhotos -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.TakesNoPhotos)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.Unknown -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.Unknown)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.NeedsChanges -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.NeedsChanges)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.Ended -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.Ended)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.Notes -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.Notes)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        WhyOfQuestion.NewNotes -> {
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.NewNotes)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
        is WhyOfQuestion.Refused -> {
            val code = text(from.code)
            FlatInQuestionWhy.startInQuestionWhy(to)
            FlatInQuestionWhy.addVariant(to, FlatInQuestionWhyVariant.Refused)
            FlatInQuestionWhy.addCode(to, code)
            FlatInQuestionWhy.endInQuestionWhy(to)
        }
    }

    fun inQuestionOwnWords(from: OwnWordsOfQuestion): Int {
        val what = inQuestionOwnWordsFor(from.what)
        val text = text(from.text)
        FlatInQuestionOwnWords.startInQuestionOwnWords(to)
        FlatInQuestionOwnWords.addWhat(to, what)
        FlatInQuestionOwnWords.addText(to, text)
        return FlatInQuestionOwnWords.endInQuestionOwnWords(to)
    }

    fun inQuestionOwnWordsFor(from: OwnWordsForOfQuestion): Int = when (from) {
        OwnWordsForOfQuestion.Answer -> {
            FlatInQuestionOwnWordsFor.startInQuestionOwnWordsFor(to)
            FlatInQuestionOwnWordsFor.addVariant(to, FlatInQuestionOwnWordsForVariant.Answer)
            FlatInQuestionOwnWordsFor.endInQuestionOwnWordsFor(to)
        }
        OwnWordsForOfQuestion.Reply -> {
            FlatInQuestionOwnWordsFor.startInQuestionOwnWordsFor(to)
            FlatInQuestionOwnWordsFor.addVariant(to, FlatInQuestionOwnWordsForVariant.Reply)
            FlatInQuestionOwnWordsFor.endInQuestionOwnWordsFor(to)
        }
        is OwnWordsForOfQuestion.Question -> {
            val title = from.title?.let { text(it) } ?: 0
            FlatInQuestionOwnWordsFor.startInQuestionOwnWordsFor(to)
            FlatInQuestionOwnWordsFor.addVariant(to, FlatInQuestionOwnWordsForVariant.Question)
            FlatInQuestionOwnWordsFor.addTitle(to, title)
            FlatInQuestionOwnWordsFor.endInQuestionOwnWordsFor(to)
        }
        OwnWordsForOfQuestion.Back -> {
            FlatInQuestionOwnWordsFor.startInQuestionOwnWordsFor(to)
            FlatInQuestionOwnWordsFor.addVariant(to, FlatInQuestionOwnWordsForVariant.Back)
            FlatInQuestionOwnWordsFor.endInQuestionOwnWordsFor(to)
        }
        OwnWordsForOfQuestion.Note -> {
            FlatInQuestionOwnWordsFor.startInQuestionOwnWordsFor(to)
            FlatInQuestionOwnWordsFor.addVariant(to, FlatInQuestionOwnWordsForVariant.Note)
            FlatInQuestionOwnWordsFor.endInQuestionOwnWordsFor(to)
        }
    }

    fun inQuestionField(from: FieldOfQuestion): Int = when (from) {
        FieldOfQuestion.Words -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Words)
            FlatInQuestionField.endInQuestionField(to)
        }
        is FieldOfQuestion.Question -> {
            val question = text(from.question)
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Question)
            FlatInQuestionField.addQuestion(to, question)
            FlatInQuestionField.endInQuestionField(to)
        }
        is FieldOfQuestion.Own -> {
            val question = text(from.question)
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Own)
            FlatInQuestionField.addQuestion(to, question)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.Reply -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Reply)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.Back -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Back)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.Note -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.Note)
            FlatInQuestionField.endInQuestionField(to)
        }
        FieldOfQuestion.AgainNote -> {
            FlatInQuestionField.startInQuestionField(to)
            FlatInQuestionField.addVariant(to, FlatInQuestionFieldVariant.AgainNote)
            FlatInQuestionField.endInQuestionField(to)
        }
    }

    private fun pairOfU32AndU32(from: Pair<Long, Long>): Int {
        FlatPairOfU32AndU32.startPairOfU32AndU32(to)
        FlatPairOfU32AndU32.addFirst(to, from.first)
        FlatPairOfU32AndU32.addSecond(to, from.second)
        return FlatPairOfU32AndU32.endPairOfU32AndU32(to)
    }
}
