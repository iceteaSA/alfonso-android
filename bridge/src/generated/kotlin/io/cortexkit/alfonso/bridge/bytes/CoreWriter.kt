// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.AlertsAre
import io.cortexkit.alfonso.bridge.Answer
import io.cortexkit.alfonso.bridge.ApprovalKeyIs
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallReport
import io.cortexkit.alfonso.bridge.Command
import io.cortexkit.alfonso.bridge.Config
import io.cortexkit.alfonso.bridge.ContentReport
import io.cortexkit.alfonso.bridge.Country
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.Layout
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnAdding
import io.cortexkit.alfonso.bridge.OnApproval
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.OnCard
import io.cortexkit.alfonso.bridge.OnChat
import io.cortexkit.alfonso.bridge.OnCommands
import io.cortexkit.alfonso.bridge.OnDeleting
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.OnJoining
import io.cortexkit.alfonso.bridge.OnLeaving
import io.cortexkit.alfonso.bridge.OnNotes
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.OnQuestion
import io.cortexkit.alfonso.bridge.OnRecord
import io.cortexkit.alfonso.bridge.OnRemoval
import io.cortexkit.alfonso.bridge.OnSearch
import io.cortexkit.alfonso.bridge.OnStep
import io.cortexkit.alfonso.bridge.OnVoice
import io.cortexkit.alfonso.bridge.OpenChat
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenNotes
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.OpenStep
import io.cortexkit.alfonso.bridge.OpenTranscript
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.PermissionsForm
import io.cortexkit.alfonso.bridge.PhoneAddress
import io.cortexkit.alfonso.bridge.PhoneNetwork
import io.cortexkit.alfonso.bridge.PhoneProxy
import io.cortexkit.alfonso.bridge.PhoneSpeech
import io.cortexkit.alfonso.bridge.Post
import io.cortexkit.alfonso.bridge.ProofAnswer
import io.cortexkit.alfonso.bridge.RowsFrom
import io.cortexkit.alfonso.bridge.Selected
import io.cortexkit.alfonso.bridge.ShareTo
import io.cortexkit.alfonso.bridge.Shared
import io.cortexkit.alfonso.bridge.Signal
import io.cortexkit.alfonso.bridge.ToFonso
import io.cortexkit.alfonso.bridge.ToShare
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.flat.AlertsAre as FlatAlertsAre
import io.cortexkit.alfonso.bridge.flat.AlertsAreVariant as FlatAlertsAreVariant
import io.cortexkit.alfonso.bridge.flat.Answer as FlatAnswer
import io.cortexkit.alfonso.bridge.flat.AnswerVariant as FlatAnswerVariant
import io.cortexkit.alfonso.bridge.flat.ApprovalKeyIs as FlatApprovalKeyIs
import io.cortexkit.alfonso.bridge.flat.ApprovalKeyIsVariant as FlatApprovalKeyIsVariant
import io.cortexkit.alfonso.bridge.flat.CallNumber as FlatCallNumber
import io.cortexkit.alfonso.bridge.flat.CallReport as FlatCallReport
import io.cortexkit.alfonso.bridge.flat.CallReportVariant as FlatCallReportVariant
import io.cortexkit.alfonso.bridge.flat.Command as FlatCommand
import io.cortexkit.alfonso.bridge.flat.Config as FlatConfig
import io.cortexkit.alfonso.bridge.flat.ContentReport as FlatContentReport
import io.cortexkit.alfonso.bridge.flat.Country as FlatCountry
import io.cortexkit.alfonso.bridge.flat.FileField as FlatFileField
import io.cortexkit.alfonso.bridge.flat.FileFieldVariant as FlatFileFieldVariant
import io.cortexkit.alfonso.bridge.flat.Kind as FlatKind
import io.cortexkit.alfonso.bridge.flat.KindVariant as FlatKindVariant
import io.cortexkit.alfonso.bridge.flat.Layout as FlatLayout
import io.cortexkit.alfonso.bridge.flat.LayoutVariant as FlatLayoutVariant
import io.cortexkit.alfonso.bridge.flat.LinkIn as FlatLinkIn
import io.cortexkit.alfonso.bridge.flat.LinkInVariant as FlatLinkInVariant
import io.cortexkit.alfonso.bridge.flat.OnAccount as FlatOnAccount
import io.cortexkit.alfonso.bridge.flat.OnAccountVariant as FlatOnAccountVariant
import io.cortexkit.alfonso.bridge.flat.OnAdding as FlatOnAdding
import io.cortexkit.alfonso.bridge.flat.OnAddingVariant as FlatOnAddingVariant
import io.cortexkit.alfonso.bridge.flat.OnApproval as FlatOnApproval
import io.cortexkit.alfonso.bridge.flat.OnApprovalVariant as FlatOnApprovalVariant
import io.cortexkit.alfonso.bridge.flat.OnCall as FlatOnCall
import io.cortexkit.alfonso.bridge.flat.OnCallVariant as FlatOnCallVariant
import io.cortexkit.alfonso.bridge.flat.OnCard as FlatOnCard
import io.cortexkit.alfonso.bridge.flat.OnCardVariant as FlatOnCardVariant
import io.cortexkit.alfonso.bridge.flat.OnChat as FlatOnChat
import io.cortexkit.alfonso.bridge.flat.OnChatVariant as FlatOnChatVariant
import io.cortexkit.alfonso.bridge.flat.OnCommands as FlatOnCommands
import io.cortexkit.alfonso.bridge.flat.OnCommandsVariant as FlatOnCommandsVariant
import io.cortexkit.alfonso.bridge.flat.OnDeleting as FlatOnDeleting
import io.cortexkit.alfonso.bridge.flat.OnDeletingVariant as FlatOnDeletingVariant
import io.cortexkit.alfonso.bridge.flat.OnDocument as FlatOnDocument
import io.cortexkit.alfonso.bridge.flat.OnDocumentVariant as FlatOnDocumentVariant
import io.cortexkit.alfonso.bridge.flat.OnJoining as FlatOnJoining
import io.cortexkit.alfonso.bridge.flat.OnJoiningVariant as FlatOnJoiningVariant
import io.cortexkit.alfonso.bridge.flat.OnLeaving as FlatOnLeaving
import io.cortexkit.alfonso.bridge.flat.OnLeavingVariant as FlatOnLeavingVariant
import io.cortexkit.alfonso.bridge.flat.OnNotes as FlatOnNotes
import io.cortexkit.alfonso.bridge.flat.OnNotesVariant as FlatOnNotesVariant
import io.cortexkit.alfonso.bridge.flat.OnPermissions as FlatOnPermissions
import io.cortexkit.alfonso.bridge.flat.OnPermissionsVariant as FlatOnPermissionsVariant
import io.cortexkit.alfonso.bridge.flat.OnQuestion as FlatOnQuestion
import io.cortexkit.alfonso.bridge.flat.OnQuestionVariant as FlatOnQuestionVariant
import io.cortexkit.alfonso.bridge.flat.OnRecord as FlatOnRecord
import io.cortexkit.alfonso.bridge.flat.OnRecordVariant as FlatOnRecordVariant
import io.cortexkit.alfonso.bridge.flat.OnRemoval as FlatOnRemoval
import io.cortexkit.alfonso.bridge.flat.OnRemovalVariant as FlatOnRemovalVariant
import io.cortexkit.alfonso.bridge.flat.OnSearch as FlatOnSearch
import io.cortexkit.alfonso.bridge.flat.OnSearchVariant as FlatOnSearchVariant
import io.cortexkit.alfonso.bridge.flat.OnStep as FlatOnStep
import io.cortexkit.alfonso.bridge.flat.OnStepVariant as FlatOnStepVariant
import io.cortexkit.alfonso.bridge.flat.OnVoice as FlatOnVoice
import io.cortexkit.alfonso.bridge.flat.OnVoiceVariant as FlatOnVoiceVariant
import io.cortexkit.alfonso.bridge.flat.OpenChat as FlatOpenChat
import io.cortexkit.alfonso.bridge.flat.OpenDocument as FlatOpenDocument
import io.cortexkit.alfonso.bridge.flat.OpenDocumentVariant as FlatOpenDocumentVariant
import io.cortexkit.alfonso.bridge.flat.OpenNotes as FlatOpenNotes
import io.cortexkit.alfonso.bridge.flat.OpenNotesVariant as FlatOpenNotesVariant
import io.cortexkit.alfonso.bridge.flat.OpenPage as FlatOpenPage
import io.cortexkit.alfonso.bridge.flat.OpenPageVariant as FlatOpenPageVariant
import io.cortexkit.alfonso.bridge.flat.OpenStep as FlatOpenStep
import io.cortexkit.alfonso.bridge.flat.OpenTranscript as FlatOpenTranscript
import io.cortexkit.alfonso.bridge.flat.PageInput as FlatPageInput
import io.cortexkit.alfonso.bridge.flat.PageInputVariant as FlatPageInputVariant
import io.cortexkit.alfonso.bridge.flat.PermissionsForm as FlatPermissionsForm
import io.cortexkit.alfonso.bridge.flat.PermissionsFormVariant as FlatPermissionsFormVariant
import io.cortexkit.alfonso.bridge.flat.PhoneAddress as FlatPhoneAddress
import io.cortexkit.alfonso.bridge.flat.PhoneNetwork as FlatPhoneNetwork
import io.cortexkit.alfonso.bridge.flat.PhoneProxy as FlatPhoneProxy
import io.cortexkit.alfonso.bridge.flat.PhoneSpeech as FlatPhoneSpeech
import io.cortexkit.alfonso.bridge.flat.Post as FlatPost
import io.cortexkit.alfonso.bridge.flat.ProofAnswer as FlatProofAnswer
import io.cortexkit.alfonso.bridge.flat.ProofAnswerVariant as FlatProofAnswerVariant
import io.cortexkit.alfonso.bridge.flat.RowsFrom as FlatRowsFrom
import io.cortexkit.alfonso.bridge.flat.RowsFromVariant as FlatRowsFromVariant
import io.cortexkit.alfonso.bridge.flat.Selected as FlatSelected
import io.cortexkit.alfonso.bridge.flat.SelectedVariant as FlatSelectedVariant
import io.cortexkit.alfonso.bridge.flat.ShareTo as FlatShareTo
import io.cortexkit.alfonso.bridge.flat.ShareToVariant as FlatShareToVariant
import io.cortexkit.alfonso.bridge.flat.Shared as FlatShared
import io.cortexkit.alfonso.bridge.flat.Signal as FlatSignal
import io.cortexkit.alfonso.bridge.flat.SignalVariant as FlatSignalVariant
import io.cortexkit.alfonso.bridge.flat.ToFonso as FlatToFonso
import io.cortexkit.alfonso.bridge.flat.ToShare as FlatToShare
import io.cortexkit.alfonso.bridge.flat.View as FlatView
import io.cortexkit.alfonso.bridge.flat.ViewVariant as FlatViewVariant
import io.cortexkit.alfonso.bridge.flat.WritingField as FlatWritingField
import io.cortexkit.alfonso.bridge.flat.WritingFieldVariant as FlatWritingFieldVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class CoreWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun view(from: View): Int = when (from) {
        View.App -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.App)
            FlatView.endView(to)
        }
        View.Home -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Home)
            FlatView.endView(to)
        }
        View.Bell -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Bell)
            FlatView.endView(to)
        }
        View.Filter -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Filter)
            FlatView.endView(to)
        }
        View.Rooms -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Rooms)
            FlatView.endView(to)
        }
        is View.Room -> {
            val room = text(from.room.text)
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Room)
            FlatView.addRoom(to, room)
            FlatView.endView(to)
        }
        is View.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Fonso)
            FlatView.addFonso(to, fonso)
            FlatView.endView(to)
        }
        is View.Details -> {
            val fonso = text(from.fonso.text)
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Details)
            FlatView.addFonso(to, fonso)
            FlatView.endView(to)
        }
        View.Question -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Question)
            FlatView.endView(to)
        }
        View.Approval -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Approval)
            FlatView.endView(to)
        }
        View.Notes -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Notes)
            FlatView.endView(to)
        }
        View.Version -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Version)
            FlatView.endView(to)
        }
        View.Document -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Document)
            FlatView.endView(to)
        }
        View.Account -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Account)
            FlatView.endView(to)
        }
        View.Chat -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Chat)
            FlatView.endView(to)
        }
        View.Commands -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Commands)
            FlatView.endView(to)
        }
        View.Step -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Step)
            FlatView.endView(to)
        }
        View.Search -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Search)
            FlatView.endView(to)
        }
        View.Permissions -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Permissions)
            FlatView.endView(to)
        }
        is View.Share -> {
            val query = text(from.query)
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Share)
            FlatView.addQuery(to, query)
            FlatView.endView(to)
        }
        View.Fields -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Fields)
            FlatView.endView(to)
        }
        View.Calls -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Calls)
            FlatView.endView(to)
        }
        View.Shortcuts -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Shortcuts)
            FlatView.endView(to)
        }
        View.Record -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Record)
            FlatView.endView(to)
        }
        View.Storage -> {
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Storage)
            FlatView.endView(to)
        }
        is View.Feature -> {
            val feature = text(from.feature)
            FlatView.startView(to)
            FlatView.addVariant(to, FlatViewVariant.Feature)
            FlatView.addFeature(to, feature)
            FlatView.endView(to)
        }
    }

    fun linkIn(from: LinkIn): Int = when (from) {
        is LinkIn.Chat -> {
            val chat = all.documents.inDocumentsChat(from.chat)
            FlatLinkIn.startLinkIn(to)
            FlatLinkIn.addVariant(to, FlatLinkInVariant.Chat)
            FlatLinkIn.addChat(to, chat)
            FlatLinkIn.endLinkIn(to)
        }
        is LinkIn.Board -> {
            val fonso = text(from.fonso.text)
            FlatLinkIn.startLinkIn(to)
            FlatLinkIn.addVariant(to, FlatLinkInVariant.Board)
            FlatLinkIn.addFonso(to, fonso)
            FlatLinkIn.endLinkIn(to)
        }
        LinkIn.Elsewhere -> {
            FlatLinkIn.startLinkIn(to)
            FlatLinkIn.addVariant(to, FlatLinkInVariant.Elsewhere)
            FlatLinkIn.endLinkIn(to)
        }
    }

    fun shareTo(from: ShareTo): Int = when (from) {
        is ShareTo.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatShareTo.startShareTo(to)
            FlatShareTo.addVariant(to, FlatShareToVariant.Fonso)
            FlatShareTo.addFonso(to, fonso)
            FlatShareTo.endShareTo(to)
        }
        is ShareTo.Room -> {
            val room = text(from.room.text)
            val on = text(from.on.text)
            FlatShareTo.startShareTo(to)
            FlatShareTo.addVariant(to, FlatShareToVariant.Room)
            FlatShareTo.addRoom(to, room)
            FlatShareTo.addOn(to, on)
            FlatShareTo.endShareTo(to)
        }
    }

    fun writingField(from: WritingField): Int = when (from) {
        is WritingField.Message -> {
            val field = all.store.field(from.field)
            FlatWritingField.startWritingField(to)
            FlatWritingField.addVariant(to, FlatWritingFieldVariant.Message)
            FlatWritingField.addField(to, field)
            FlatWritingField.endWritingField(to)
        }
        is WritingField.Question -> {
            val question = text(from.question.text)
            val questionField = all.question.inQuestionField(from.field)
            FlatWritingField.startWritingField(to)
            FlatWritingField.addVariant(to, FlatWritingFieldVariant.Question)
            FlatWritingField.addQuestion(to, question)
            FlatWritingField.addQuestionField(to, questionField)
            FlatWritingField.endWritingField(to)
        }
        is WritingField.Note -> {
            val document = all.notes.inNotesDocument(from.document)
            val noteField = all.notes.inNotesField(from.field)
            FlatWritingField.startWritingField(to)
            FlatWritingField.addVariant(to, FlatWritingFieldVariant.Note)
            FlatWritingField.addDocument(to, document)
            FlatWritingField.addNoteField(to, noteField)
            FlatWritingField.endWritingField(to)
        }
        is WritingField.Feature -> {
            val feature = text(from.feature)
            val form = text(from.form)
            val name = text(from.name)
            FlatWritingField.startWritingField(to)
            FlatWritingField.addVariant(to, FlatWritingFieldVariant.Feature)
            FlatWritingField.addFeature(to, feature)
            FlatWritingField.addForm(to, form)
            FlatWritingField.addName(to, name)
            FlatWritingField.endWritingField(to)
        }
    }

    fun callNumber(from: CallNumber): Int {
        FlatCallNumber.startCallNumber(to)
        FlatCallNumber.addHigh(to, from.high)
        FlatCallNumber.addLow(to, from.low)
        return FlatCallNumber.endCallNumber(to)
    }

    fun config(from: Config): Int {
        val phone = all.join.inJoinGivenNames(from.phone)
        val folder = text(from.folder)
        val cacheFolder = text(from.cacheFolder)
        val sizes = all.pictures.sizes(from.sizes)
        val appVersion = text(from.appVersion)
        val filesFolder = text(from.filesFolder)
        val voiceFolder = text(from.voiceFolder)
        val view = view(from.view)
        val open = from.open?.let { openPage(it) } ?: 0
        val network = from.network?.let { phoneNetwork(it) } ?: 0
        val onScreen = places(from.onScreen) { text(it) }
        FlatConfig.startConfig(to)
        FlatConfig.addStarts(to, from.starts)
        FlatConfig.addComputers(to, from.computers.ordinal)
        FlatConfig.addPhone(to, phone)
        FlatConfig.addFolder(to, folder)
        FlatConfig.addCacheFolder(to, cacheFolder)
        FlatConfig.addSizes(to, sizes)
        FlatConfig.addAppVersion(to, appVersion)
        FlatConfig.addFreshCache(to, from.freshCache)
        FlatConfig.addFront(to, from.front)
        FlatConfig.addFilesFolder(to, filesFolder)
        FlatConfig.addVoiceFolder(to, voiceFolder)
        FlatConfig.addView(to, view)
        FlatConfig.addOpen(to, open)
        FlatConfig.addDecimalMark(to, from.decimalMark.ordinal)
        FlatConfig.addHasMicrophone(to, from.hasMicrophone)
        FlatConfig.addNetwork(to, network)
        FlatConfig.addSeed(to, from.seed)
        FlatConfig.addOnScreen(to, onScreen)
        return FlatConfig.endConfig(to)
    }

    fun openPage(from: OpenPage): Int = when (from) {
        is OpenPage.Question -> {
            val question = text(from.question.text)
            val sender = from.sender?.let { text(it.text) } ?: 0
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Question)
            FlatOpenPage.addQuestion(to, question)
            FlatOpenPage.addSender(to, sender)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Approval -> {
            val approval = all.merge.approvalKey(from.approval)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Approval)
            FlatOpenPage.addApproval(to, approval)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Notes -> {
            val notes = openNotes(from.notes)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Notes)
            FlatOpenPage.addNotes(to, notes)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Document -> {
            val document = openDocument(from.document)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Document)
            FlatOpenPage.addDocument(to, document)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Card -> {
            val card = all.devices.inDevicesCardId(from.card)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Card)
            FlatOpenPage.addCard(to, card)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Chat -> {
            val chat = openChat(from.chat)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Chat)
            FlatOpenPage.addChat(to, chat)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Transcript -> {
            val transcript = openTranscript(from.transcript)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Transcript)
            FlatOpenPage.addTranscript(to, transcript)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Step -> {
            val step = openStep(from.step)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Step)
            FlatOpenPage.addStep(to, step)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Search -> {
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Search)
            FlatOpenPage.addSearchChat(to, from.chat)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.Permissions -> {
            val form = permissionsForm(from.form)
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.Permissions)
            FlatOpenPage.addForm(to, form)
            FlatOpenPage.endOpenPage(to)
        }
        is OpenPage.SetupRequest -> {
            FlatOpenPage.startOpenPage(to)
            FlatOpenPage.addVariant(to, FlatOpenPageVariant.SetupRequest)
            FlatOpenPage.addHandle(to, from.handle)
            FlatOpenPage.endOpenPage(to)
        }
    }

    fun openNotes(from: OpenNotes): Int = when (from) {
        is OpenNotes.On -> {
            val document = all.notes.inNotesDocument(from.document)
            FlatOpenNotes.startOpenNotes(to)
            FlatOpenNotes.addVariant(to, FlatOpenNotesVariant.On)
            FlatOpenNotes.addDocument(to, document)
            FlatOpenNotes.endOpenNotes(to)
        }
        is OpenNotes.Review -> {
            val review = text(from.review.text)
            val sender = from.sender?.let { text(it.text) } ?: 0
            FlatOpenNotes.startOpenNotes(to)
            FlatOpenNotes.addVariant(to, FlatOpenNotesVariant.Review)
            FlatOpenNotes.addReview(to, review)
            FlatOpenNotes.addSender(to, sender)
            FlatOpenNotes.endOpenNotes(to)
        }
    }

    fun openDocument(from: OpenDocument): Int = when (from) {
        is OpenDocument.Named -> {
            val opening = all.documents.inDocumentsOpening(from.opening)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.Named)
            FlatOpenDocument.addOpening(to, opening)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.Linked -> {
            val itsFrom = linkIn(from.from)
            val link = all.documents.inDocumentsOpens(from.link)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.Linked)
            FlatOpenDocument.addFrom(to, itsFrom)
            FlatOpenDocument.addLink(to, link)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.OnBoard -> {
            val fonso = text(from.fonso.text)
            val target = all.words.inWordsTarget(from.target)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.OnBoard)
            FlatOpenDocument.addFonso(to, fonso)
            FlatOpenDocument.addTarget(to, target)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.Attached -> {
            val question = text(from.question.text)
            val attachment = all.question.inQuestionAttachment(from.attachment)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.Attached)
            FlatOpenDocument.addQuestion(to, question)
            FlatOpenDocument.addAttachment(to, attachment)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.InChat -> {
            val file = all.chat.inChatFileOpens(from.file)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.InChat)
            FlatOpenDocument.addPage(to, from.page)
            FlatOpenDocument.addFile(to, file)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.InCall -> {
            val opens = all.display.inDisplayOpens(from.opens)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.InCall)
            FlatOpenDocument.addPage(to, from.page)
            FlatOpenDocument.addOpens(to, opens)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.Whole -> {
            val row = text(from.row)
            val what = all.chat.inChatAllOf(from.what)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.Whole)
            FlatOpenDocument.addPage(to, from.page)
            FlatOpenDocument.addRow(to, row)
            FlatOpenDocument.addWhat(to, what)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.QuestionWhole -> {
            val text = all.question.inQuestionQuestionText(from.text)
            val within = smallNumbers(from.within)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.QuestionWhole)
            FlatOpenDocument.addPage(to, from.page)
            FlatOpenDocument.addVersion(to, from.version)
            FlatOpenDocument.addText(to, text)
            FlatOpenDocument.addBlock(to, from.block)
            FlatOpenDocument.addWithin(to, within)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.RoomWhole -> {
            val room = text(from.room.text)
            val within = smallNumbers(from.within)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.RoomWhole)
            FlatOpenDocument.addRoom(to, room)
            FlatOpenDocument.addSeq(to, from.seq)
            FlatOpenDocument.addBlock(to, from.block)
            FlatOpenDocument.addWithin(to, within)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.SentWhole -> {
            val command = text(from.command.text)
            val within = smallNumbers(from.within)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.SentWhole)
            FlatOpenDocument.addCommand(to, command)
            FlatOpenDocument.addBlock(to, from.block)
            FlatOpenDocument.addWithin(to, within)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.ThreadWhole -> {
            val message = text(from.message)
            val within = smallNumbers(from.within)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.ThreadWhole)
            FlatOpenDocument.addPage(to, from.page)
            FlatOpenDocument.addMessage(to, message)
            FlatOpenDocument.addBlock(to, from.block)
            FlatOpenDocument.addWithin(to, within)
            FlatOpenDocument.endOpenDocument(to)
        }
        is OpenDocument.Noted -> {
            val document = all.notes.inNotesDocument(from.document)
            FlatOpenDocument.startOpenDocument(to)
            FlatOpenDocument.addVariant(to, FlatOpenDocumentVariant.Noted)
            FlatOpenDocument.addDocument(to, document)
            FlatOpenDocument.endOpenDocument(to)
        }
    }

    fun openChat(from: OpenChat): Int {
        val fonso = text(from.fonso.text)
        val aim = all.chat.inChatAim(from.aim)
        FlatOpenChat.startOpenChat(to)
        FlatOpenChat.addFonso(to, fonso)
        FlatOpenChat.addAim(to, aim)
        return FlatOpenChat.endOpenChat(to)
    }

    fun openTranscript(from: OpenTranscript): Int {
        val computer = text(from.computer.text)
        val harness = text(from.harness)
        val session = text(from.session)
        val title = text(from.title)
        val fonso = text(from.fonso.text)
        FlatOpenTranscript.startOpenTranscript(to)
        FlatOpenTranscript.addComputer(to, computer)
        FlatOpenTranscript.addHarness(to, harness)
        FlatOpenTranscript.addSession(to, session)
        FlatOpenTranscript.addTitle(to, title)
        FlatOpenTranscript.addFonso(to, fonso)
        return FlatOpenTranscript.endOpenTranscript(to)
    }

    fun openStep(from: OpenStep): Int {
        val call = text(from.call)
        FlatOpenStep.startOpenStep(to)
        FlatOpenStep.addChat(to, from.chat)
        FlatOpenStep.addCall(to, call)
        return FlatOpenStep.endOpenStep(to)
    }

    fun permissionsForm(from: PermissionsForm): Int = when (from) {
        PermissionsForm.Holders -> {
            FlatPermissionsForm.startPermissionsForm(to)
            FlatPermissionsForm.addVariant(to, FlatPermissionsFormVariant.Holders)
            FlatPermissionsForm.endPermissionsForm(to)
        }
        is PermissionsForm.Holder -> {
            val holder = all.permissions.inPermissionsHolderKey(from.holder)
            FlatPermissionsForm.startPermissionsForm(to)
            FlatPermissionsForm.addVariant(to, FlatPermissionsFormVariant.Holder)
            FlatPermissionsForm.addHolder(to, holder)
            FlatPermissionsForm.endPermissionsForm(to)
        }
        is PermissionsForm.Search -> {
            val text = text(from.text)
            FlatPermissionsForm.startPermissionsForm(to)
            FlatPermissionsForm.addVariant(to, FlatPermissionsFormVariant.Search)
            FlatPermissionsForm.addText(to, text)
            FlatPermissionsForm.endPermissionsForm(to)
        }
        is PermissionsForm.Removal -> {
            val computer = text(from.computer.text)
            val module = text(from.module)
            val id = text(from.id)
            FlatPermissionsForm.startPermissionsForm(to)
            FlatPermissionsForm.addVariant(to, FlatPermissionsFormVariant.Removal)
            FlatPermissionsForm.addComputer(to, computer)
            FlatPermissionsForm.addModule(to, module)
            FlatPermissionsForm.addId(to, id)
            FlatPermissionsForm.endPermissionsForm(to)
        }
    }

    fun phoneNetwork(from: PhoneNetwork): Int {
        val connections = numbers(from.connections)
        val addresses = places(from.addresses) { phoneAddress(it) }
        val proxy = from.proxy?.let { phoneProxy(it) } ?: 0
        FlatPhoneNetwork.startPhoneNetwork(to)
        FlatPhoneNetwork.addConnections(to, connections)
        FlatPhoneNetwork.addAddresses(to, addresses)
        FlatPhoneNetwork.addProxy(to, proxy)
        return FlatPhoneNetwork.endPhoneNetwork(to)
    }

    fun phoneAddress(from: PhoneAddress): Int {
        val address = bytes(from.address)
        FlatPhoneAddress.startPhoneAddress(to)
        FlatPhoneAddress.addAddress(to, address)
        FlatPhoneAddress.addPrefix(to, from.prefix)
        return FlatPhoneAddress.endPhoneAddress(to)
    }

    fun phoneProxy(from: PhoneProxy): Int {
        val host = text(from.host)
        val exceptions = places(from.exceptions) { text(it) }
        FlatPhoneProxy.startPhoneProxy(to)
        FlatPhoneProxy.addHost(to, host)
        FlatPhoneProxy.addPort(to, from.port)
        FlatPhoneProxy.addExceptions(to, exceptions)
        return FlatPhoneProxy.endPhoneProxy(to)
    }

    fun command(from: Command): Int {
        val computer = from.computer?.let { text(it.text) } ?: 0
        val kind = kind(from.kind)
        FlatCommand.startCommand(to)
        FlatCommand.addId(to, from.id)
        FlatCommand.addAgain(to, from.again)
        FlatCommand.addComputer(to, computer)
        from.seenRevision?.let { present { FlatCommand.addSeenRevision(to, it) } }
        FlatCommand.addKind(to, kind)
        return FlatCommand.endCommand(to)
    }

    fun kind(from: Kind): Int = when (from) {
        is Kind.Show -> {
            val view = view(from.view)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Show)
            FlatKind.addView(to, view)
            FlatKind.endKind(to)
        }
        Kind.CheckComputer -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.CheckComputer)
            FlatKind.endKind(to)
        }
        is Kind.Open -> {
            val page = openPage(from.page)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Open)
            FlatKind.addPage(to, page)
            FlatKind.endKind(to)
        }
        is Kind.OnPage -> {
            val input = pageInput(from.input)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.OnPage)
            FlatKind.addOnPagePage(to, from.page)
            FlatKind.addInput(to, input)
            FlatKind.endKind(to)
        }
        is Kind.OnDetails -> {
            val fonso = text(from.fonso.text)
            val what = all.views.onDetails(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.OnDetails)
            FlatKind.addFonso(to, fonso)
            FlatKind.addWhat(to, what)
            FlatKind.endKind(to)
        }
        is Kind.OnRoom -> {
            val room = text(from.room.text)
            val onRoomWhat = all.views.onRoom(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.OnRoom)
            FlatKind.addRoom(to, room)
            FlatKind.addOnRoomWhat(to, onRoomWhat)
            FlatKind.endKind(to)
        }
        is Kind.Tap -> {
            val tap = all.changes.inChangesTap(from.tap)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Tap)
            FlatKind.addTap(to, tap)
            FlatKind.endKind(to)
        }
        is Kind.Owe -> {
            val owed = all.changes.inChangesOwed(from.owed)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Owe)
            FlatKind.addOwed(to, owed)
            FlatKind.endKind(to)
        }
        is Kind.Account -> {
            val accountWhat = onAccount(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Account)
            FlatKind.addAccountWhat(to, accountWhat)
            FlatKind.endKind(to)
        }
        is Kind.Told -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Told)
            FlatKind.addCommand(to, from.command)
            FlatKind.endKind(to)
        }
        is Kind.Post -> {
            val post = post(from.post)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Post)
            FlatKind.addPost(to, post)
            FlatKind.endKind(to)
        }
        is Kind.Send -> {
            val message = toFonso(from.message)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Send)
            FlatKind.addMessage(to, message)
            FlatKind.endKind(to)
        }
        is Kind.OnMessage -> {
            val onMessageMessage = text(from.message.text)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.OnMessage)
            FlatKind.addOnMessageMessage(to, onMessageMessage)
            FlatKind.addOnMessageWhat(to, from.what.ordinal)
            FlatKind.endKind(to)
        }
        is Kind.Dock -> {
            val dockCommand = all.views.dockCommand(from.command)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Dock)
            FlatKind.addDockCommand(to, dockCommand)
            FlatKind.endKind(to)
        }
        is Kind.BellOrder -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.BellOrder)
            FlatKind.addOrder(to, from.order.ordinal)
            FlatKind.endKind(to)
        }
        is Kind.Clear -> {
            val rows = ordinals(from.rows) { it.ordinal }
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Clear)
            FlatKind.addRows(to, rows)
            FlatKind.endKind(to)
        }
        is Kind.OnRecord -> {
            val onRecordWhat = onRecord(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.OnRecord)
            FlatKind.addOnRecordPage(to, from.page)
            FlatKind.addOnRecordWhat(to, onRecordWhat)
            FlatKind.endKind(to)
        }
        is Kind.AlertsOf -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.AlertsOf)
            FlatKind.addIsOn(to, from.isOn)
            FlatKind.endKind(to)
        }
        is Kind.Draft -> {
            val field = all.store.field(from.field)
            val text = text(from.text)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Draft)
            FlatKind.addField(to, field)
            FlatKind.addText(to, text)
            FlatKind.addEdition(to, from.edition)
            from.cursor?.let { present { FlatKind.addCursor(to, it) } }
            from.answers?.let { present { FlatKind.addAnswers(to, it) } }
            FlatKind.addUrgent(to, from.urgent)
            FlatKind.endKind(to)
        }
        is Kind.AddFile -> {
            val addFileField = fileField(from.field)
            val file = all.files.inFilesFile(from.file)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.AddFile)
            FlatKind.addAddFileField(to, addFileField)
            FlatKind.addFile(to, file)
            FlatKind.endKind(to)
        }
        is Kind.RemoveFile -> {
            val removeFileField = fileField(from.field)
            val removeFileFile = text(from.file.text)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.RemoveFile)
            FlatKind.addRemoveFileField(to, removeFileField)
            FlatKind.addRemoveFileFile(to, removeFileFile)
            FlatKind.endKind(to)
        }
        is Kind.Stage -> {
            val file = all.files.inFilesFile(from.file)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Stage)
            FlatKind.addStaged(to, from.staged)
            FlatKind.addFile(to, file)
            FlatKind.endKind(to)
        }
        is Kind.Unstage -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Unstage)
            FlatKind.addStaged(to, from.staged)
            FlatKind.endKind(to)
        }
        is Kind.ReadStaged -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.ReadStaged)
            FlatKind.addStaged(to, from.staged)
            FlatKind.endKind(to)
        }
        is Kind.Share -> {
            val share = toShare(from.share)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Share)
            FlatKind.addShare(to, share)
            FlatKind.endKind(to)
        }
        is Kind.ReadDraft -> {
            val field = all.store.field(from.field)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.ReadDraft)
            FlatKind.addField(to, field)
            FlatKind.endKind(to)
        }
        is Kind.Voice -> {
            val voiceWhat = onVoice(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Voice)
            FlatKind.addVoiceWhat(to, voiceWhat)
            FlatKind.endKind(to)
        }
        is Kind.Call -> {
            val call = callNumber(from.call)
            val callWhat = onCall(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Call)
            FlatKind.addCall(to, call)
            FlatKind.addCallWhat(to, callWhat)
            FlatKind.endKind(to)
        }
        Kind.ForgetLost -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.ForgetLost)
            FlatKind.endKind(to)
        }
        is Kind.Joining -> {
            val joiningWhat = onJoining(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Joining)
            FlatKind.addJoiningWhat(to, joiningWhat)
            FlatKind.endKind(to)
        }
        is Kind.Leave -> {
            val step = onLeaving(from.step)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Leave)
            FlatKind.addStep(to, step)
            FlatKind.endKind(to)
        }
        is Kind.RemovePhone -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.RemovePhone)
            FlatKind.addReview(to, from.review)
            FlatKind.endKind(to)
        }
        is Kind.Unpair -> {
            val step = onLeaving(from.step)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Unpair)
            FlatKind.addStep(to, step)
            FlatKind.endKind(to)
        }
        is Kind.Removing -> {
            val onRemoval = onRemoval(from.onRemoval)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Removing)
            FlatKind.addOnRemoval(to, onRemoval)
            FlatKind.endKind(to)
        }
        is Kind.Adding -> {
            val onAdding = onAdding(from.onAdding)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Adding)
            FlatKind.addOnAdding(to, onAdding)
            FlatKind.endKind(to)
        }
        is Kind.Feature -> {
            val featureWhat = all.bytes.onFeature(from.what)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Feature)
            FlatKind.addFeatureWhat(to, featureWhat)
            FlatKind.endKind(to)
        }
        Kind.KeysAgain -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.KeysAgain)
            FlatKind.endKind(to)
        }
        Kind.SendWhatWaits -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.SendWhatWaits)
            FlatKind.endKind(to)
        }
        is Kind.Answer -> {
            val answer = answer(from.answer)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Answer)
            FlatKind.addQuestion(to, from.question)
            FlatKind.addAnswer(to, answer)
            FlatKind.endKind(to)
        }
        Kind.Malformed -> {
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Malformed)
            FlatKind.endKind(to)
        }
        is Kind.Layout -> {
            val layout = layout(from.layout)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.Layout)
            FlatKind.addLayout(to, layout)
            FlatKind.endKind(to)
        }
        is Kind.PhoneSpeech -> {
            val phoneSpeech = phoneSpeech(from.phoneSpeech)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.PhoneSpeech)
            FlatKind.addPhoneSpeech(to, phoneSpeech)
            FlatKind.endKind(to)
        }
        is Kind.ReportContent -> {
            val contentReport = contentReport(from.contentReport)
            FlatKind.startKind(to)
            FlatKind.addVariant(to, FlatKindVariant.ReportContent)
            FlatKind.addContentReport(to, contentReport)
            FlatKind.endKind(to)
        }
    }

    fun pageInput(from: PageInput): Int = when (from) {
        is PageInput.Question -> {
            val what = onQuestion(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Question)
            FlatPageInput.addWhat(to, what)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Approval -> {
            val approvalWhat = onApproval(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Approval)
            FlatPageInput.addApprovalWhat(to, approvalWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Notes -> {
            val notesWhat = onNotes(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Notes)
            FlatPageInput.addNotesWhat(to, notesWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Document -> {
            val documentWhat = onDocument(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Document)
            FlatPageInput.addDocumentWhat(to, documentWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Card -> {
            val cardWhat = onCard(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Card)
            FlatPageInput.addCardWhat(to, cardWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Chat -> {
            val chatWhat = onChat(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Chat)
            FlatPageInput.addChatWhat(to, chatWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Commands -> {
            val commandsWhat = onCommands(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Commands)
            FlatPageInput.addCommandsWhat(to, commandsWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Step -> {
            val stepWhat = onStep(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Step)
            FlatPageInput.addStepWhat(to, stepWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Search -> {
            val searchWhat = onSearch(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Search)
            FlatPageInput.addSearchWhat(to, searchWhat)
            FlatPageInput.endPageInput(to)
        }
        is PageInput.Permissions -> {
            val permissionsWhat = onPermissions(from.what)
            FlatPageInput.startPageInput(to)
            FlatPageInput.addVariant(to, FlatPageInputVariant.Permissions)
            FlatPageInput.addPermissionsWhat(to, permissionsWhat)
            FlatPageInput.endPageInput(to)
        }
    }

    fun onQuestion(from: OnQuestion): Int = when (from) {
        is OnQuestion.Typed -> {
            val field = all.question.inQuestionField(from.field)
            val text = text(from.text)
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Typed)
            FlatOnQuestion.addField(to, field)
            FlatOnQuestion.addNumber(to, from.number)
            FlatOnQuestion.addText(to, text)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Chose -> {
            val question = from.question?.let { text(it) } ?: 0
            val option = text(from.option)
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Chose)
            FlatOnQuestion.addQuestion(to, question)
            FlatOnQuestion.addOption(to, option)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Ticked -> {
            val tickedQuestion = text(from.question)
            val option = text(from.option)
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Ticked)
            FlatOnQuestion.addTickedQuestion(to, tickedQuestion)
            FlatOnQuestion.addOption(to, option)
            FlatOnQuestion.addOn(to, from.on)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.OwnWords -> {
            val question = from.question?.let { text(it) } ?: 0
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.OwnWords)
            FlatOnQuestion.addQuestion(to, question)
            FlatOnQuestion.addOn(to, from.on)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Stepped -> {
            val steppedQuestion = text(from.question)
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Stepped)
            FlatOnQuestion.addSteppedQuestion(to, steppedQuestion)
            FlatOnQuestion.addUp(to, from.up)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Send -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Send)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.SendWords -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.SendWords)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Approve -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Approve)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Decline -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Decline)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.AskBack -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.AskBack)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        OnQuestion.Keep -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Keep)
            FlatOnQuestion.endOnQuestion(to)
        }
        OnQuestion.TakeBack -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.TakeBack)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Again -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Again)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.addAction(to, from.action.ordinal)
            FlatOnQuestion.addConfirm(to, from.confirm)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.CancelAgain -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.CancelAgain)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.Dismiss -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Dismiss)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        OnQuestion.Recall -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.Recall)
            FlatOnQuestion.endOnQuestion(to)
        }
        is OnQuestion.DeleteWords -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.DeleteWords)
            FlatOnQuestion.addPage(to, from.page)
            FlatOnQuestion.endOnQuestion(to)
        }
        OnQuestion.WithoutNotes -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.WithoutNotes)
            FlatOnQuestion.endOnQuestion(to)
        }
        OnQuestion.TryNow -> {
            FlatOnQuestion.startOnQuestion(to)
            FlatOnQuestion.addVariant(to, FlatOnQuestionVariant.TryNow)
            FlatOnQuestion.endOnQuestion(to)
        }
    }

    fun onApproval(from: OnApproval): Int = when (from) {
        is OnApproval.Tap -> {
            val tap = all.approval.inApprovalTap(from.tap)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Tap)
            FlatOnApproval.addTap(to, tap)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.FieldChanged -> {
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.FieldChanged)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addBytes(to, from.bytes)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Send -> {
            val tap = all.approval.inApprovalTap(from.tap)
            val typed = bytes(from.typed.bytes)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Send)
            FlatOnApproval.addTap(to, tap)
            FlatOnApproval.addTyped(to, typed)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Pick -> {
            val section = text(from.section)
            val thing = text(from.thing)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Pick)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addSection(to, section)
            FlatOnApproval.addThing(to, thing)
            FlatOnApproval.addOn(to, from.on)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Allow -> {
            val allow = all.approval.inApprovalAllow(from.allow)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Allow)
            FlatOnApproval.addAllow(to, allow)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Switch -> {
            val thing = text(from.thing)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Switch)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addThing(to, thing)
            FlatOnApproval.addOn(to, from.on)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Length -> {
            val length = text(from.length)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Length)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addLength(to, length)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.Worktrees -> {
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.Worktrees)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addOn(to, from.on)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.TextWasRead -> {
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.TextWasRead)
            FlatOnApproval.addText(to, from.text.number)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.RowsWereRead -> {
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.RowsWereRead)
            FlatOnApproval.addRows(to, from.rows.number)
            FlatOnApproval.endOnApproval(to)
        }
        OnApproval.LookAgain -> {
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.LookAgain)
            FlatOnApproval.endOnApproval(to)
        }
        is OnApproval.ChooseFolder -> {
            val option = text(from.option)
            FlatOnApproval.startOnApproval(to)
            FlatOnApproval.addVariant(to, FlatOnApprovalVariant.ChooseFolder)
            FlatOnApproval.addVersion(to, from.version.number)
            FlatOnApproval.addOption(to, option)
            FlatOnApproval.endOnApproval(to)
        }
    }

    fun onNotes(from: OnNotes): Int = when (from) {
        is OnNotes.Begin -> {
            val id = text(from.id.text)
            val on = selected(from.on)
            val version = text(from.version)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Begin)
            FlatOnNotes.addId(to, id)
            FlatOnNotes.addKind(to, from.kind.ordinal)
            FlatOnNotes.addOn(to, on)
            FlatOnNotes.addVersion(to, version)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Kind -> {
            val note = text(from.note.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Kind)
            FlatOnNotes.addNote(to, note)
            FlatOnNotes.addKind(to, from.kind.ordinal)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Answer -> {
            val id = text(from.id.text)
            val note = text(from.note.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Answer)
            FlatOnNotes.addId(to, id)
            FlatOnNotes.addNote(to, note)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Mark -> {
            val note = text(from.note.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Mark)
            FlatOnNotes.addNote(to, note)
            FlatOnNotes.addMark(to, from.mark.ordinal)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Typed -> {
            val field = all.notes.inNotesField(from.field)
            val text = text(from.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Typed)
            FlatOnNotes.addField(to, field)
            FlatOnNotes.addEdition(to, from.edition)
            FlatOnNotes.addText(to, text)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Discard -> {
            val draft = all.notes.inNotesDraft(from.draft)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Discard)
            FlatOnNotes.addDraft(to, draft)
            FlatOnNotes.endOnNotes(to)
        }
        OnNotes.SheetClosed -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.SheetClosed)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Saw -> {
            val note = text(from.note.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Saw)
            FlatOnNotes.addNote(to, note)
            FlatOnNotes.endOnNotes(to)
        }
        OnNotes.Send -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Send)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.TakeBack -> {
            val set = text(from.set.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.TakeBack)
            FlatOnNotes.addSet(to, set)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.Delete -> {
            val set = text(from.set.text)
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.Delete)
            FlatOnNotes.addSet(to, set)
            FlatOnNotes.endOnNotes(to)
        }
        OnNotes.TryNow -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.TryNow)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.OpenVersion -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.OpenVersion)
            FlatOnNotes.addNumber(to, from.number)
            FlatOnNotes.addShows(to, from.shows.ordinal)
            from.line?.let { present { FlatOnNotes.addLine(to, it) } }
            FlatOnNotes.endOnNotes(to)
        }
        OnNotes.CloseVersion -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.CloseVersion)
            FlatOnNotes.endOnNotes(to)
        }
        is OnNotes.VersionRows -> {
            FlatOnNotes.startOnNotes(to)
            FlatOnNotes.addVariant(to, FlatOnNotesVariant.VersionRows)
            FlatOnNotes.addFirst(to, from.first)
            FlatOnNotes.endOnNotes(to)
        }
    }

    fun selected(from: Selected): Int = when (from) {
        is Selected.Between -> {
            val one = all.documents.inDocumentsSpot(from.one)
            val other = all.documents.inDocumentsSpot(from.other)
            FlatSelected.startSelected(to)
            FlatSelected.addVariant(to, FlatSelectedVariant.Between)
            FlatSelected.addOne(to, one)
            FlatSelected.addOther(to, other)
            FlatSelected.endSelected(to)
        }
        Selected.Whole -> {
            FlatSelected.startSelected(to)
            FlatSelected.addVariant(to, FlatSelectedVariant.Whole)
            FlatSelected.endSelected(to)
        }
    }

    fun onDocument(from: OnDocument): Int = when (from) {
        is OnDocument.Rows -> {
            val itsFrom = rowsFrom(from.from)
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.Rows)
            FlatOnDocument.addText(to, from.text)
            FlatOnDocument.addFrom(to, itsFrom)
            FlatOnDocument.endOnDocument(to)
        }
        is OnDocument.MoreAbove -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.MoreAbove)
            FlatOnDocument.addNumber(to, from.number)
            FlatOnDocument.endOnDocument(to)
        }
        is OnDocument.MoreBelow -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.MoreBelow)
            FlatOnDocument.addNumber(to, from.number)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.LoadAll -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.LoadAll)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.TryAgain -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.TryAgain)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.ShowNewer -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.ShowNewer)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.ShowWeb -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.ShowWeb)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.RunFully -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.RunFully)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.Copy -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.Copy)
            FlatOnDocument.endOnDocument(to)
        }
        OnDocument.CopyText -> {
            FlatOnDocument.startOnDocument(to)
            FlatOnDocument.addVariant(to, FlatOnDocumentVariant.CopyText)
            FlatOnDocument.endOnDocument(to)
        }
    }

    fun rowsFrom(from: RowsFrom): Int = when (from) {
        is RowsFrom.At -> {
            FlatRowsFrom.startRowsFrom(to)
            FlatRowsFrom.addVariant(to, FlatRowsFromVariant.At)
            FlatRowsFrom.addRow(to, from.row)
            FlatRowsFrom.endRowsFrom(to)
        }
        is RowsFrom.Before -> {
            FlatRowsFrom.startRowsFrom(to)
            FlatRowsFrom.addVariant(to, FlatRowsFromVariant.Before)
            FlatRowsFrom.addRow(to, from.row)
            FlatRowsFrom.endRowsFrom(to)
        }
    }

    fun onCard(from: OnCard): Int = when (from) {
        is OnCard.Tap -> {
            val tap = all.devices.inDevicesTap(from.tap)
            FlatOnCard.startOnCard(to)
            FlatOnCard.addVariant(to, FlatOnCardVariant.Tap)
            FlatOnCard.addTap(to, tap)
            FlatOnCard.endOnCard(to)
        }
        OnCard.CloseField -> {
            FlatOnCard.startOnCard(to)
            FlatOnCard.addVariant(to, FlatOnCardVariant.CloseField)
            FlatOnCard.endOnCard(to)
        }
        is OnCard.Typed -> {
            val text = text(from.text.text)
            FlatOnCard.startOnCard(to)
            FlatOnCard.addVariant(to, FlatOnCardVariant.Typed)
            FlatOnCard.addVersion(to, from.version.number)
            FlatOnCard.addText(to, text)
            FlatOnCard.endOnCard(to)
        }
        is OnCard.Confirm -> {
            FlatOnCard.startOnCard(to)
            FlatOnCard.addVariant(to, FlatOnCardVariant.Confirm)
            FlatOnCard.addVersion(to, from.version.number)
            FlatOnCard.endOnCard(to)
        }
    }

    fun onChat(from: OnChat): Int = when (from) {
        is OnChat.Sees -> {
            val window = all.chat.inChatWindow(from.window)
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.Sees)
            FlatOnChat.addWindow(to, window)
            FlatOnChat.endOnChat(to)
        }
        is OnChat.Near -> {
            val onScreen = places(from.onScreen) { text(it) }
            val beside = places(from.beside) { text(it) }
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.Near)
            FlatOnChat.addOnScreen(to, onScreen)
            FlatOnChat.addBeside(to, beside)
            FlatOnChat.endOnChat(to)
        }
        is OnChat.Folds -> {
            val line = text(from.line)
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.Folds)
            FlatOnChat.addLine(to, line)
            FlatOnChat.addOpen(to, from.open)
            FlatOnChat.endOnChat(to)
        }
        is OnChat.Shows -> {
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.Shows)
            FlatOnChat.addLevel(to, from.level.ordinal)
            FlatOnChat.endOnChat(to)
        }
        is OnChat.LookFor -> {
            val goal = all.chat.inChatGoal(from.goal)
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.LookFor)
            FlatOnChat.addGoal(to, goal)
            from.sent?.let { present { FlatOnChat.addSent(to, it) } }
            FlatOnChat.endOnChat(to)
        }
        OnChat.ToEnd -> {
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.ToEnd)
            FlatOnChat.endOnChat(to)
        }
        is OnChat.TakesBack -> {
            val key = text(from.key)
            FlatOnChat.startOnChat(to)
            FlatOnChat.addVariant(to, FlatOnChatVariant.TakesBack)
            FlatOnChat.addKey(to, key)
            FlatOnChat.endOnChat(to)
        }
    }

    fun onCommands(from: OnCommands): Int = when (from) {
        is OnCommands.Field -> {
            val text = text(from.text)
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Field)
            FlatOnCommands.addText(to, text)
            FlatOnCommands.addHasMore(to, from.hasMore)
            FlatOnCommands.endOnCommands(to)
        }
        is OnCommands.Pick -> {
            val command = all.commands.inCommandsCommandKey(from.command)
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Pick)
            FlatOnCommands.addCommand(to, command)
            FlatOnCommands.endOnCommands(to)
        }
        OnCommands.Drop -> {
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Drop)
            FlatOnCommands.endOnCommands(to)
        }
        is OnCommands.Set -> {
            val key = text(from.key)
            val given = all.commands.inCommandsGiven(from.given)
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Set)
            FlatOnCommands.addKey(to, key)
            FlatOnCommands.addGiven(to, given)
            FlatOnCommands.endOnCommands(to)
        }
        is OnCommands.Press -> {
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Press)
            FlatOnCommands.addSeen(to, from.seen.number)
            FlatOnCommands.addHeld(to, from.held)
            FlatOnCommands.endOnCommands(to)
        }
        OnCommands.Dismiss -> {
            FlatOnCommands.startOnCommands(to)
            FlatOnCommands.addVariant(to, FlatOnCommandsVariant.Dismiss)
            FlatOnCommands.endOnCommands(to)
        }
    }

    fun onStep(from: OnStep): Int = when (from) {
        OnStep.Next -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Next)
            FlatOnStep.endOnStep(to)
        }
        OnStep.Before -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Before)
            FlatOnStep.endOnStep(to)
        }
        OnStep.Again -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Again)
            FlatOnStep.endOnStep(to)
        }
        is OnStep.Lines -> {
            val itsFrom = rowsFrom(from.from)
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Lines)
            FlatOnStep.addText(to, from.text)
            FlatOnStep.addFrom(to, itsFrom)
            FlatOnStep.endOnStep(to)
        }
        is OnStep.Follows -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Follows)
            FlatOnStep.addOn(to, from.on)
            FlatOnStep.endOnStep(to)
        }
        is OnStep.Copy -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Copy)
            FlatOnStep.addNumber(to, from.number)
            FlatOnStep.endOnStep(to)
        }
        is OnStep.Share -> {
            FlatOnStep.startOnStep(to)
            FlatOnStep.addVariant(to, FlatOnStepVariant.Share)
            FlatOnStep.addNumber(to, from.number)
            FlatOnStep.endOnStep(to)
        }
    }

    fun onSearch(from: OnSearch): Int = when (from) {
        is OnSearch.Types -> {
            val text = text(from.text)
            FlatOnSearch.startOnSearch(to)
            FlatOnSearch.addVariant(to, FlatOnSearchVariant.Types)
            FlatOnSearch.addText(to, text)
            FlatOnSearch.endOnSearch(to)
        }
        OnSearch.More -> {
            FlatOnSearch.startOnSearch(to)
            FlatOnSearch.addVariant(to, FlatOnSearchVariant.More)
            FlatOnSearch.endOnSearch(to)
        }
        OnSearch.Again -> {
            FlatOnSearch.startOnSearch(to)
            FlatOnSearch.addVariant(to, FlatOnSearchVariant.Again)
            FlatOnSearch.endOnSearch(to)
        }
        is OnSearch.GoTo -> {
            val text = text(from.text)
            FlatOnSearch.startOnSearch(to)
            FlatOnSearch.addVariant(to, FlatOnSearchVariant.GoTo)
            FlatOnSearch.addText(to, text)
            FlatOnSearch.endOnSearch(to)
        }
    }

    fun onPermissions(from: OnPermissions): Int = when (from) {
        is OnPermissions.Look -> {
            val form = permissionsForm(from.form)
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Look)
            FlatOnPermissions.addForm(to, form)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.Press -> {
            val row = text(from.row.text)
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Press)
            FlatOnPermissions.addRow(to, row)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.PressConfirm -> {
            val row = text(from.row.text)
            val computer = text(from.computer.text)
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.PressConfirm)
            FlatOnPermissions.addRow(to, row)
            FlatOnPermissions.addComputer(to, computer)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.PressConfirmAll -> {
            val holder = all.permissions.inPermissionsHolderKey(from.holder)
            val computer = text(from.computer.text)
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.PressConfirmAll)
            FlatOnPermissions.addHolder(to, holder)
            FlatOnPermissions.addComputer(to, computer)
            FlatOnPermissions.endOnPermissions(to)
        }
        OnPermissions.Again -> {
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Again)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.Confirm -> {
            val confirmComputer = from.computer?.let { text(it.text) } ?: 0
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Confirm)
            FlatOnPermissions.addQuestion(to, from.question.number)
            FlatOnPermissions.addConfirmComputer(to, confirmComputer)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.Sign -> {
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Sign)
            FlatOnPermissions.addQuestion(to, from.question.number)
            FlatOnPermissions.endOnPermissions(to)
        }
        OnPermissions.Dismiss -> {
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.Dismiss)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.PutAway -> {
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.PutAway)
            FlatOnPermissions.addSaid(to, from.said)
            FlatOnPermissions.endOnPermissions(to)
        }
        is OnPermissions.DismissWentBack -> {
            val computer = text(from.computer.text)
            FlatOnPermissions.startOnPermissions(to)
            FlatOnPermissions.addVariant(to, FlatOnPermissionsVariant.DismissWentBack)
            FlatOnPermissions.addComputer(to, computer)
            FlatOnPermissions.addNumber(to, from.number)
            FlatOnPermissions.endOnPermissions(to)
        }
    }

    fun onAccount(from: OnAccount): Int = when (from) {
        OnAccount.AlertTapped -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.AlertTapped)
            FlatOnAccount.endOnAccount(to)
        }
        OnAccount.AdditionTapped -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.AdditionTapped)
            FlatOnAccount.endOnAccount(to)
        }
        OnAccount.LookAgain -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.LookAgain)
            FlatOnAccount.endOnAccount(to)
        }
        OnAccount.SetUp -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.SetUp)
            FlatOnAccount.endOnAccount(to)
        }
        OnAccount.LeaveSetUp -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.LeaveSetUp)
            FlatOnAccount.endOnAccount(to)
        }
        is OnAccount.CancelDeletion -> {
            val deletion = all.devices.inDevicesCardId(from.deletion)
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.CancelDeletion)
            FlatOnAccount.addDeletion(to, deletion)
            FlatOnAccount.endOnAccount(to)
        }
        is OnAccount.Delete -> {
            val what = onDeleting(from.what)
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.Delete)
            FlatOnAccount.addWhat(to, what)
            FlatOnAccount.endOnAccount(to)
        }
        OnAccount.SetupAlertTapped -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.SetupAlertTapped)
            FlatOnAccount.endOnAccount(to)
        }
        is OnAccount.SetupReturned -> {
            FlatOnAccount.startOnAccount(to)
            FlatOnAccount.addVariant(to, FlatOnAccountVariant.SetupReturned)
            FlatOnAccount.addVisit(to, from.visit)
            FlatOnAccount.endOnAccount(to)
        }
    }

    fun onDeleting(from: OnDeleting): Int = when (from) {
        OnDeleting.Open -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.Open)
            FlatOnDeleting.endOnDeleting(to)
        }
        OnDeleting.Continue -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.Continue)
            FlatOnDeleting.endOnDeleting(to)
        }
        is OnDeleting.SignIn -> {
            val way = all.join.inJoinSignInWith(from.way)
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.SignIn)
            FlatOnDeleting.addWay(to, way)
            FlatOnDeleting.endOnDeleting(to)
        }
        is OnDeleting.EnterCode -> {
            val code = text(from.code.text)
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.EnterCode)
            FlatOnDeleting.addCode(to, code)
            FlatOnDeleting.endOnDeleting(to)
        }
        OnDeleting.SendAgain -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.SendAgain)
            FlatOnDeleting.endOnDeleting(to)
        }
        is OnDeleting.Held -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.Held)
            FlatOnDeleting.addHold(to, from.hold.number)
            FlatOnDeleting.endOnDeleting(to)
        }
        OnDeleting.LookAgain -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.LookAgain)
            FlatOnDeleting.endOnDeleting(to)
        }
        OnDeleting.Back -> {
            FlatOnDeleting.startOnDeleting(to)
            FlatOnDeleting.addVariant(to, FlatOnDeletingVariant.Back)
            FlatOnDeleting.endOnDeleting(to)
        }
    }

    fun post(from: Post): Int {
        val room = text(from.room.text)
        val text = text(from.text)
        FlatPost.startPost(to)
        FlatPost.addRoom(to, room)
        FlatPost.addText(to, text)
        FlatPost.addEdition(to, from.edition)
        FlatPost.addUrgent(to, from.urgent)
        from.answers?.let { present { FlatPost.addAnswers(to, it) } }
        return FlatPost.endPost(to)
    }

    fun toFonso(from: ToFonso): Int {
        val fonso = text(from.fonso.text)
        val text = text(from.text)
        val files = places(from.files) { text(it.text) }
        FlatToFonso.startToFonso(to)
        FlatToFonso.addFonso(to, fonso)
        FlatToFonso.addText(to, text)
        FlatToFonso.addEdition(to, from.edition)
        FlatToFonso.addFiles(to, files)
        return FlatToFonso.endToFonso(to)
    }

    fun onRecord(from: OnRecord): Int = when (from) {
        is OnRecord.Piece -> {
            FlatOnRecord.startOnRecord(to)
            FlatOnRecord.addVariant(to, FlatOnRecordVariant.Piece)
            FlatOnRecord.addNumber(to, from.number)
            FlatOnRecord.endOnRecord(to)
        }
        OnRecord.Share -> {
            FlatOnRecord.startOnRecord(to)
            FlatOnRecord.addVariant(to, FlatOnRecordVariant.Share)
            FlatOnRecord.endOnRecord(to)
        }
    }

    fun fileField(from: FileField): Int = when (from) {
        is FileField.Draft -> {
            val field = all.store.field(from.field)
            FlatFileField.startFileField(to)
            FlatFileField.addVariant(to, FlatFileFieldVariant.Draft)
            FlatFileField.addField(to, field)
            FlatFileField.endFileField(to)
        }
        is FileField.Question -> {
            val question = text(from.question.text)
            FlatFileField.startFileField(to)
            FlatFileField.addVariant(to, FlatFileFieldVariant.Question)
            FlatFileField.addQuestion(to, question)
            FlatFileField.addOf(to, from.of.ordinal)
            FlatFileField.endFileField(to)
        }
    }

    fun toShare(from: ToShare): Int {
        val note = text(from.note)
        val given = shared(from.given)
        val itsTo = places(from.to) { shareTo(it) }
        FlatToShare.startToShare(to)
        FlatToShare.addStaged(to, from.staged)
        FlatToShare.addNote(to, note)
        FlatToShare.addGiven(to, given)
        FlatToShare.addTo(to, itsTo)
        return FlatToShare.endToShare(to)
    }

    fun shared(from: Shared): Int {
        val title = from.title?.let { text(it) } ?: 0
        val texts = places(from.texts) { text(it) }
        val files = places(from.files) { text(it.text) }
        FlatShared.startShared(to)
        FlatShared.addTitle(to, title)
        FlatShared.addTexts(to, texts)
        FlatShared.addFiles(to, files)
        return FlatShared.endShared(to)
    }

    fun onVoice(from: OnVoice): Int = when (from) {
        is OnVoice.Begin -> {
            val recording = text(from.recording.text)
            val field = writingField(from.field)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.Begin)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.addField(to, field)
            from.cursor?.let { present { FlatOnVoice.addCursor(to, it) } }
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.LetGo -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.LetGo)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.CutOff -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.CutOff)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.NoMicrophone -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.NoMicrophone)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.IsOff -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.IsOff)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.Discard -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.Discard)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
        is OnVoice.Use -> {
            val recording = text(from.recording.text)
            FlatOnVoice.startOnVoice(to)
            FlatOnVoice.addVariant(to, FlatOnVoiceVariant.Use)
            FlatOnVoice.addRecording(to, recording)
            FlatOnVoice.endOnVoice(to)
        }
    }

    fun onCall(from: OnCall): Int = when (from) {
        is OnCall.Begin -> {
            val fonso = text(from.fonso.text)
            val language = from.language?.let { text(it) } ?: 0
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Begin)
            FlatOnCall.addFonso(to, fonso)
            FlatOnCall.addLanguage(to, language)
            FlatOnCall.endOnCall(to)
        }
        is OnCall.Agree -> {
            val text = text(from.text)
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Agree)
            FlatOnCall.addText(to, text)
            FlatOnCall.endOnCall(to)
        }
        is OnCall.Decline -> {
            val text = text(from.text)
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Decline)
            FlatOnCall.addText(to, text)
            FlatOnCall.endOnCall(to)
        }
        OnCall.NotNow -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.NotNow)
            FlatOnCall.endOnCall(to)
        }
        OnCall.HangUp -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.HangUp)
            FlatOnCall.endOnCall(to)
        }
        is OnCall.Mute -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Mute)
            FlatOnCall.addOn(to, from.on)
            FlatOnCall.endOnCall(to)
        }
        OnCall.Resume -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Resume)
            FlatOnCall.endOnCall(to)
        }
        is OnCall.Camera -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Camera)
            FlatOnCall.addOn(to, from.on)
            FlatOnCall.endOnCall(to)
        }
        OnCall.TurnCamera -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.TurnCamera)
            FlatOnCall.endOnCall(to)
        }
        OnCall.Close -> {
            FlatOnCall.startOnCall(to)
            FlatOnCall.addVariant(to, FlatOnCallVariant.Close)
            FlatOnCall.endOnCall(to)
        }
    }

    fun onJoining(from: OnJoining): Int = when (from) {
        is OnJoining.SignIn -> {
            val way = all.join.inJoinSignInWith(from.way)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.SignIn)
            FlatOnJoining.addWay(to, way)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.SecondAccount -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.SecondAccount)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.EnterCode -> {
            val code = text(from.code.text)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.EnterCode)
            FlatOnJoining.addCode(to, code)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.SendAgain -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.SendAgain)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.TryAgain -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.TryAgain)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.StopWaiting -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.StopWaiting)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Scanned -> {
            val text = text(from.text.text)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Scanned)
            FlatOnJoining.addText(to, text)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.PairItToo -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.PairItToo)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Accepted -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Accepted)
            FlatOnJoining.addYes(to, from.yes)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Confirm -> {
            val computer = text(from.computer.text)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Confirm)
            FlatOnJoining.addComputer(to, computer)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Compared -> {
            val code = text(from.code)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Compared)
            FlatOnJoining.addCode(to, code)
            FlatOnJoining.addSame(to, from.same)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.Stop -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Stop)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.LookAgain -> {
            val computer = text(from.computer.text)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.LookAgain)
            FlatOnJoining.addComputer(to, computer)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Rename -> {
            val name = text(from.name)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Rename)
            FlatOnJoining.addName(to, name)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.AcceptOffer -> {
            val computers = places(from.computers) { text(it.text) }
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.AcceptOffer)
            FlatOnJoining.addOffer(to, from.offer.number)
            FlatOnJoining.addComputers(to, computers)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.CloseOffer -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.CloseOffer)
            FlatOnJoining.addOffer(to, from.offer.number)
            FlatOnJoining.endOnJoining(to)
        }
        OnJoining.Close -> {
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Close)
            FlatOnJoining.endOnJoining(to)
        }
        is OnJoining.Returned -> {
            val address = text(from.address.text)
            FlatOnJoining.startOnJoining(to)
            FlatOnJoining.addVariant(to, FlatOnJoiningVariant.Returned)
            FlatOnJoining.addAddress(to, address)
            FlatOnJoining.endOnJoining(to)
        }
    }

    fun onLeaving(from: OnLeaving): Int = when (from) {
        OnLeaving.Ask -> {
            FlatOnLeaving.startOnLeaving(to)
            FlatOnLeaving.addVariant(to, FlatOnLeavingVariant.Ask)
            FlatOnLeaving.endOnLeaving(to)
        }
        OnLeaving.Yes -> {
            FlatOnLeaving.startOnLeaving(to)
            FlatOnLeaving.addVariant(to, FlatOnLeavingVariant.Yes)
            FlatOnLeaving.endOnLeaving(to)
        }
        is OnLeaving.Anyway -> {
            FlatOnLeaving.startOnLeaving(to)
            FlatOnLeaving.addVariant(to, FlatOnLeavingVariant.Anyway)
            FlatOnLeaving.addReview(to, from.review)
            FlatOnLeaving.endOnLeaving(to)
        }
        OnLeaving.Keep -> {
            FlatOnLeaving.startOnLeaving(to)
            FlatOnLeaving.addVariant(to, FlatOnLeavingVariant.Keep)
            FlatOnLeaving.endOnLeaving(to)
        }
    }

    fun onRemoval(from: OnRemoval): Int = when (from) {
        OnRemoval.SeesTheLine -> {
            FlatOnRemoval.startOnRemoval(to)
            FlatOnRemoval.addVariant(to, FlatOnRemovalVariant.SeesTheLine)
            FlatOnRemoval.endOnRemoval(to)
        }
        is OnRemoval.Open -> {
            FlatOnRemoval.startOnRemoval(to)
            FlatOnRemoval.addVariant(to, FlatOnRemovalVariant.Open)
            FlatOnRemoval.addNumber(to, from.number)
            FlatOnRemoval.endOnRemoval(to)
        }
        is OnRemoval.Dismiss -> {
            val sheet = all.devices.inDevicesSheet(from.sheet)
            FlatOnRemoval.startOnRemoval(to)
            FlatOnRemoval.addVariant(to, FlatOnRemovalVariant.Dismiss)
            FlatOnRemoval.addSheet(to, sheet)
            FlatOnRemoval.endOnRemoval(to)
        }
        is OnRemoval.Remove -> {
            val displayedActions = all.devices.inDevicesDisplayedActions(from.displayedActions)
            FlatOnRemoval.startOnRemoval(to)
            FlatOnRemoval.addVariant(to, FlatOnRemovalVariant.Remove)
            FlatOnRemoval.addDisplayedActions(to, displayedActions)
            FlatOnRemoval.endOnRemoval(to)
        }
        is OnRemoval.TryAgain -> {
            val displayedActions = all.devices.inDevicesDisplayedActions(from.displayedActions)
            FlatOnRemoval.startOnRemoval(to)
            FlatOnRemoval.addVariant(to, FlatOnRemovalVariant.TryAgain)
            FlatOnRemoval.addDisplayedActions(to, displayedActions)
            FlatOnRemoval.endOnRemoval(to)
        }
        is OnRemoval.Done -> {
            val displayedActions = all.devices.inDevicesDisplayedActions(from.displayedActions)
            FlatOnRemoval.startOnRemoval(to)
            FlatOnRemoval.addVariant(to, FlatOnRemovalVariant.Done)
            FlatOnRemoval.addDisplayedActions(to, displayedActions)
            FlatOnRemoval.endOnRemoval(to)
        }
        is OnRemoval.OpenTheList -> {
            val displayedActions = all.devices.inDevicesDisplayedActions(from.displayedActions)
            FlatOnRemoval.startOnRemoval(to)
            FlatOnRemoval.addVariant(to, FlatOnRemovalVariant.OpenTheList)
            FlatOnRemoval.addDisplayedActions(to, displayedActions)
            FlatOnRemoval.endOnRemoval(to)
        }
        is OnRemoval.OtherConnection -> {
            val displayedActions = all.devices.inDevicesDisplayedActions(from.displayedActions)
            FlatOnRemoval.startOnRemoval(to)
            FlatOnRemoval.addVariant(to, FlatOnRemovalVariant.OtherConnection)
            FlatOnRemoval.addDisplayedActions(to, displayedActions)
            FlatOnRemoval.addNumber(to, from.number)
            FlatOnRemoval.endOnRemoval(to)
        }
        is OnRemoval.List -> {
            FlatOnRemoval.startOnRemoval(to)
            FlatOnRemoval.addVariant(to, FlatOnRemovalVariant.List)
            FlatOnRemoval.addNumber(to, from.number)
            FlatOnRemoval.endOnRemoval(to)
        }
    }

    fun onAdding(from: OnAdding): Int = when (from) {
        is OnAdding.Open -> {
            val countries = places(from.countries) { country(it) }
            FlatOnAdding.startOnAdding(to)
            FlatOnAdding.addVariant(to, FlatOnAddingVariant.Open)
            FlatOnAdding.addCamera(to, from.camera)
            FlatOnAdding.addCountries(to, countries)
            FlatOnAdding.endOnAdding(to)
        }
        is OnAdding.OpenPending -> {
            FlatOnAdding.startOnAdding(to)
            FlatOnAdding.addVariant(to, FlatOnAddingVariant.OpenPending)
            FlatOnAdding.addLife(to, from.life)
            FlatOnAdding.endOnAdding(to)
        }
        is OnAdding.Shown -> {
            FlatOnAdding.startOnAdding(to)
            FlatOnAdding.addVariant(to, FlatOnAddingVariant.Shown)
            FlatOnAdding.addLife(to, from.life)
            FlatOnAdding.addRemovalDrawn(to, from.removalDrawn)
            FlatOnAdding.endOnAdding(to)
        }
        is OnAdding.Scanned -> {
            val text = text(from.text.text)
            FlatOnAdding.startOnAdding(to)
            FlatOnAdding.addVariant(to, FlatOnAddingVariant.Scanned)
            FlatOnAdding.addLife(to, from.life)
            FlatOnAdding.addText(to, text)
            FlatOnAdding.endOnAdding(to)
        }
        is OnAdding.Typed -> {
            val text = text(from.text.text)
            FlatOnAdding.startOnAdding(to)
            FlatOnAdding.addVariant(to, FlatOnAddingVariant.Typed)
            FlatOnAdding.addLife(to, from.life)
            FlatOnAdding.addText(to, text)
            FlatOnAdding.endOnAdding(to)
        }
        is OnAdding.Camera -> {
            FlatOnAdding.startOnAdding(to)
            FlatOnAdding.addVariant(to, FlatOnAddingVariant.Camera)
            FlatOnAdding.addLife(to, from.life)
            FlatOnAdding.addAllowed(to, from.allowed)
            FlatOnAdding.endOnAdding(to)
        }
        is OnAdding.Press -> {
            FlatOnAdding.startOnAdding(to)
            FlatOnAdding.addVariant(to, FlatOnAddingVariant.Press)
            FlatOnAdding.addLife(to, from.life)
            FlatOnAdding.addButton(to, from.button)
            FlatOnAdding.endOnAdding(to)
        }
        is OnAdding.Close -> {
            FlatOnAdding.startOnAdding(to)
            FlatOnAdding.addVariant(to, FlatOnAddingVariant.Close)
            FlatOnAdding.addLife(to, from.life)
            FlatOnAdding.endOnAdding(to)
        }
    }

    fun country(from: Country): Int {
        val code = text(from.code)
        val name = text(from.name)
        FlatCountry.startCountry(to)
        FlatCountry.addCode(to, code)
        FlatCountry.addName(to, name)
        return FlatCountry.endCountry(to)
    }

    fun answer(from: Answer): Int = when (from) {
        is Answer.Key -> {
            val key = bytes(from.key)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Key)
            FlatAnswer.addKey(to, key)
            FlatAnswer.endAnswer(to)
        }
        Answer.Failed -> {
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Failed)
            FlatAnswer.endAnswer(to)
        }
        Answer.Gone -> {
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Gone)
            FlatAnswer.endAnswer(to)
        }
        is Answer.Checked -> {
            val checked = all.approval.inApprovalChecked(from.checked)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Checked)
            FlatAnswer.addChecked(to, checked)
            FlatAnswer.endAnswer(to)
        }
        is Answer.SignIn -> {
            val answer = all.join.inJoinAndroidAnswer(from.answer)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.SignIn)
            FlatAnswer.addAnswer(to, answer)
            FlatAnswer.endAnswer(to)
        }
        is Answer.Proof -> {
            val proofAnswer = proofAnswer(from.answer)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Proof)
            FlatAnswer.addProofAnswer(to, proofAnswer)
            FlatAnswer.endAnswer(to)
        }
        Answer.Deleted -> {
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Deleted)
            FlatAnswer.endAnswer(to)
        }
        is Answer.Smaller -> {
            val file = from.file?.let { all.files.inFilesFile(it) } ?: 0
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Smaller)
            FlatAnswer.addFile(to, file)
            FlatAnswer.endAnswer(to)
        }
        is Answer.ApprovalKey -> {
            val approvalKeyKey = approvalKeyIs(from.key)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.ApprovalKey)
            FlatAnswer.addApprovalKeyKey(to, approvalKeyKey)
            FlatAnswer.endAnswer(to)
        }
        is Answer.Signed -> {
            val signature = bytes(from.signature)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Signed)
            FlatAnswer.addSignature(to, signature)
            FlatAnswer.endAnswer(to)
        }
        Answer.Cancelled -> {
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.Cancelled)
            FlatAnswer.endAnswer(to)
        }
        is Answer.ForAFeature -> {
            val end = all.feature.androidEnd(from.end)
            FlatAnswer.startAnswer(to)
            FlatAnswer.addVariant(to, FlatAnswerVariant.ForAFeature)
            FlatAnswer.addEnd(to, end)
            FlatAnswer.endAnswer(to)
        }
    }

    fun proofAnswer(from: ProofAnswer): Int = when (from) {
        is ProofAnswer.Signature -> {
            val signature = bytes(from.signature)
            FlatProofAnswer.startProofAnswer(to)
            FlatProofAnswer.addVariant(to, FlatProofAnswerVariant.Signature)
            FlatProofAnswer.addSignature(to, signature)
            FlatProofAnswer.endProofAnswer(to)
        }
        is ProofAnswer.Chain -> {
            val certificates = places(from.certificates) { blob(it) }
            FlatProofAnswer.startProofAnswer(to)
            FlatProofAnswer.addVariant(to, FlatProofAnswerVariant.Chain)
            FlatProofAnswer.addCertificates(to, certificates)
            FlatProofAnswer.endProofAnswer(to)
        }
    }

    fun approvalKeyIs(from: ApprovalKeyIs): Int = when (from) {
        is ApprovalKeyIs.There -> {
            val key = bytes(from.key)
            val chain = places(from.chain) { blob(it) }
            FlatApprovalKeyIs.startApprovalKeyIs(to)
            FlatApprovalKeyIs.addVariant(to, FlatApprovalKeyIsVariant.There)
            FlatApprovalKeyIs.addKey(to, key)
            FlatApprovalKeyIs.addChain(to, chain)
            FlatApprovalKeyIs.endApprovalKeyIs(to)
        }
        ApprovalKeyIs.Missing -> {
            FlatApprovalKeyIs.startApprovalKeyIs(to)
            FlatApprovalKeyIs.addVariant(to, FlatApprovalKeyIsVariant.Missing)
            FlatApprovalKeyIs.endApprovalKeyIs(to)
        }
        ApprovalKeyIs.NoScreenLock -> {
            FlatApprovalKeyIs.startApprovalKeyIs(to)
            FlatApprovalKeyIs.addVariant(to, FlatApprovalKeyIsVariant.NoScreenLock)
            FlatApprovalKeyIs.endApprovalKeyIs(to)
        }
        ApprovalKeyIs.NoFinger -> {
            FlatApprovalKeyIs.startApprovalKeyIs(to)
            FlatApprovalKeyIs.addVariant(to, FlatApprovalKeyIsVariant.NoFinger)
            FlatApprovalKeyIs.endApprovalKeyIs(to)
        }
        ApprovalKeyIs.NoSensor -> {
            FlatApprovalKeyIs.startApprovalKeyIs(to)
            FlatApprovalKeyIs.addVariant(to, FlatApprovalKeyIsVariant.NoSensor)
            FlatApprovalKeyIs.endApprovalKeyIs(to)
        }
    }

    fun layout(from: Layout): Int = when (from) {
        Layout.One -> {
            FlatLayout.startLayout(to)
            FlatLayout.addVariant(to, FlatLayoutVariant.One)
            FlatLayout.endLayout(to)
        }
        is Layout.Desk -> {
            FlatLayout.startLayout(to)
            FlatLayout.addVariant(to, FlatLayoutVariant.Desk)
            FlatLayout.addAtChat(to, from.atChat)
            FlatLayout.endLayout(to)
        }
    }

    fun phoneSpeech(from: PhoneSpeech): Int {
        FlatPhoneSpeech.startPhoneSpeech(to)
        from.check?.let { present { FlatPhoneSpeech.addCheck(to, it.ordinal) } }
        return FlatPhoneSpeech.endPhoneSpeech(to)
    }

    fun contentReport(from: ContentReport): Int {
        val id = text(from.id)
        val words = text(from.words)
        val note = text(from.note)
        FlatContentReport.startContentReport(to)
        FlatContentReport.addId(to, id)
        FlatContentReport.addReason(to, from.reason.ordinal)
        FlatContentReport.addWords(to, words)
        FlatContentReport.addNote(to, note)
        return FlatContentReport.endContentReport(to)
    }

    fun signal(from: Signal): Int = when (from) {
        is Signal.Front -> {
            val onScreen = places(from.onScreen) { text(it) }
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Front)
            FlatSignal.addOnScreen(to, onScreen)
            FlatSignal.endSignal(to)
        }
        Signal.Back -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Back)
            FlatSignal.endSignal(to)
        }
        is Signal.Network -> {
            val network = from.network?.let { phoneNetwork(it) } ?: 0
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Network)
            FlatSignal.addNetwork(to, network)
            FlatSignal.endSignal(to)
        }
        is Signal.Metered -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Metered)
            FlatSignal.addIsMetered(to, from.isMetered)
            FlatSignal.endSignal(to)
        }
        Signal.TimeChanged -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.TimeChanged)
            FlatSignal.endSignal(to)
        }
        is Signal.AppLanguage -> {
            val code = text(from.code)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.AppLanguage)
            FlatSignal.addCode(to, code)
            FlatSignal.endSignal(to)
        }
        is Signal.LocalNetwork -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.LocalNetwork)
            FlatSignal.addIsAllowed(to, from.isAllowed)
            FlatSignal.endSignal(to)
        }
        is Signal.Alerts -> {
            val how = alertsAre(from.how)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Alerts)
            FlatSignal.addHow(to, how)
            FlatSignal.endSignal(to)
        }
        Signal.AccountAlert -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.AccountAlert)
            FlatSignal.endSignal(to)
        }
        Signal.AdditionAlert -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.AdditionAlert)
            FlatSignal.endSignal(to)
        }
        is Signal.ReviewAlert -> {
            val review = text(from.review.text)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.ReviewAlert)
            FlatSignal.addReview(to, review)
            FlatSignal.endSignal(to)
        }
        Signal.WorkEnds -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.WorkEnds)
            FlatSignal.endSignal(to)
        }
        Signal.LowMemory -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.LowMemory)
            FlatSignal.endSignal(to)
        }
        Signal.Locked -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Locked)
            FlatSignal.endSignal(to)
        }
        Signal.Unlocked -> {
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Unlocked)
            FlatSignal.endSignal(to)
        }
        is Signal.Sizes -> {
            val sizes = all.pictures.sizes(from.sizes)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Sizes)
            FlatSignal.addSizes(to, sizes)
            FlatSignal.endSignal(to)
        }
        is Signal.PictureGone -> {
            val file = text(from.file)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.PictureGone)
            FlatSignal.addFile(to, file)
            FlatSignal.endSignal(to)
        }
        is Signal.DocumentGone -> {
            val name = text(from.name)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.DocumentGone)
            FlatSignal.addName(to, name)
            FlatSignal.endSignal(to)
        }
        is Signal.Call -> {
            val report = callReport(from.report)
            FlatSignal.startSignal(to)
            FlatSignal.addVariant(to, FlatSignalVariant.Call)
            FlatSignal.addReport(to, report)
            FlatSignal.endSignal(to)
        }
    }

    fun alertsAre(from: AlertsAre): Int = when (from) {
        is AlertsAre.Address -> {
            val address = text(from.address.text)
            FlatAlertsAre.startAlertsAre(to)
            FlatAlertsAre.addVariant(to, FlatAlertsAreVariant.Address)
            FlatAlertsAre.addAddress(to, address)
            FlatAlertsAre.endAlertsAre(to)
        }
        AlertsAre.NotAllowed -> {
            FlatAlertsAre.startAlertsAre(to)
            FlatAlertsAre.addVariant(to, FlatAlertsAreVariant.NotAllowed)
            FlatAlertsAre.endAlertsAre(to)
        }
        AlertsAre.NotAvailable -> {
            FlatAlertsAre.startAlertsAre(to)
            FlatAlertsAre.addVariant(to, FlatAlertsAreVariant.NotAvailable)
            FlatAlertsAre.endAlertsAre(to)
        }
    }

    fun callReport(from: CallReport): Int = when (from) {
        is CallReport.Shown -> {
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Shown)
            FlatCallReport.addOn(to, from.on)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Ready -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Ready)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.NotReady -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.NotReady)
            FlatCallReport.addCall(to, call)
            FlatCallReport.addHindrance(to, from.hindrance.ordinal)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Offer -> {
            val call = callNumber(from.call)
            val sdp = from.sdp?.let { text(it.text) } ?: 0
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Offer)
            FlatCallReport.addCall(to, call)
            FlatCallReport.addSdp(to, sdp)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Active -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Active)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.OnHold -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.OnHold)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Lost -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Lost)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.SoundFailed -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.SoundFailed)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Provider -> {
            val call = callNumber(from.call)
            val message = bytes(from.message.bytes)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Provider)
            FlatCallReport.addCall(to, call)
            FlatCallReport.addMessage(to, message)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Closed -> {
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Closed)
            FlatCallReport.addClose(to, from.close.number)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Told -> {
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Told)
            FlatCallReport.addSay(to, from.say.number)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Heard -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Heard)
            FlatCallReport.addCall(to, call)
            FlatCallReport.addSide(to, from.side.ordinal)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.CameraOn -> {
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.CameraOn)
            FlatCallReport.addCamera(to, from.camera.number)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.CameraOff -> {
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.CameraOff)
            FlatCallReport.addCamera(to, from.camera.number)
            FlatCallReport.addWhy(to, from.why.ordinal)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.Mute -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.Mute)
            FlatCallReport.addCall(to, call)
            FlatCallReport.addOn(to, from.on)
            FlatCallReport.endCallReport(to)
        }
        is CallReport.HangUp -> {
            val call = callNumber(from.call)
            FlatCallReport.startCallReport(to)
            FlatCallReport.addVariant(to, FlatCallReportVariant.HangUp)
            FlatCallReport.addCall(to, call)
            FlatCallReport.endCallReport(to)
        }
    }
}
