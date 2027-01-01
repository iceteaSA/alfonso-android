// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.AlertsAre
import io.cortexkit.alfonso.bridge.Answer
import io.cortexkit.alfonso.bridge.ApprovalCheck
import io.cortexkit.alfonso.bridge.ApprovalKeyIs
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallReport
import io.cortexkit.alfonso.bridge.Command
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Computers
import io.cortexkit.alfonso.bridge.Config
import io.cortexkit.alfonso.bridge.ContentReport
import io.cortexkit.alfonso.bridge.Country
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.FonsoId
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
import io.cortexkit.alfonso.bridge.OnMessage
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
import io.cortexkit.alfonso.bridge.PushAddress
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.ReportReason
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.RowsFrom
import io.cortexkit.alfonso.bridge.Selected
import io.cortexkit.alfonso.bridge.ShareTo
import io.cortexkit.alfonso.bridge.Shared
import io.cortexkit.alfonso.bridge.Signal
import io.cortexkit.alfonso.bridge.StorageRow
import io.cortexkit.alfonso.bridge.ToFonso
import io.cortexkit.alfonso.bridge.ToShare
import io.cortexkit.alfonso.bridge.TypedSecret
import io.cortexkit.alfonso.bridge.VersionShows
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.approval.RowsId as RowsIdOfApproval
import io.cortexkit.alfonso.bridge.approval.TextId as TextIdOfApproval
import io.cortexkit.alfonso.bridge.approval.Version as VersionOfApproval
import io.cortexkit.alfonso.bridge.call.CameraId as CameraIdOfCall
import io.cortexkit.alfonso.bridge.call.CloseId as CloseIdOfCall
import io.cortexkit.alfonso.bridge.call.Message as MessageOfCall
import io.cortexkit.alfonso.bridge.call.SayId as SayIdOfCall
import io.cortexkit.alfonso.bridge.call.Sdp as SdpOfCall
import io.cortexkit.alfonso.bridge.commands.PreviewId as PreviewIdOfCommands
import io.cortexkit.alfonso.bridge.deletion.HoldId as HoldIdOfDeletion
import io.cortexkit.alfonso.bridge.devices.Typed as TypedOfDevices
import io.cortexkit.alfonso.bridge.devices.Version as VersionOfDevices
import io.cortexkit.alfonso.bridge.flat.AlertsAre as FlatAlertsAre
import io.cortexkit.alfonso.bridge.flat.AlertsAreVariant as FlatAlertsAreVariant
import io.cortexkit.alfonso.bridge.flat.AndroidEnd as FlatAndroidEnd
import io.cortexkit.alfonso.bridge.flat.Answer as FlatAnswer
import io.cortexkit.alfonso.bridge.flat.AnswerVariant as FlatAnswerVariant
import io.cortexkit.alfonso.bridge.flat.ApprovalKey as FlatApprovalKey
import io.cortexkit.alfonso.bridge.flat.ApprovalKeyIs as FlatApprovalKeyIs
import io.cortexkit.alfonso.bridge.flat.ApprovalKeyIsVariant as FlatApprovalKeyIsVariant
import io.cortexkit.alfonso.bridge.flat.Blob as FlatBlob
import io.cortexkit.alfonso.bridge.flat.CallNumber as FlatCallNumber
import io.cortexkit.alfonso.bridge.flat.CallReport as FlatCallReport
import io.cortexkit.alfonso.bridge.flat.CallReportVariant as FlatCallReportVariant
import io.cortexkit.alfonso.bridge.flat.Command as FlatCommand
import io.cortexkit.alfonso.bridge.flat.Config as FlatConfig
import io.cortexkit.alfonso.bridge.flat.ContentReport as FlatContentReport
import io.cortexkit.alfonso.bridge.flat.Country as FlatCountry
import io.cortexkit.alfonso.bridge.flat.DockCommand as FlatDockCommand
import io.cortexkit.alfonso.bridge.flat.Field as FlatField
import io.cortexkit.alfonso.bridge.flat.FileField as FlatFileField
import io.cortexkit.alfonso.bridge.flat.FileFieldVariant as FlatFileFieldVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalAllow as FlatInApprovalAllow
import io.cortexkit.alfonso.bridge.flat.InApprovalChecked as FlatInApprovalChecked
import io.cortexkit.alfonso.bridge.flat.InApprovalTap as FlatInApprovalTap
import io.cortexkit.alfonso.bridge.flat.InChangesOwed as FlatInChangesOwed
import io.cortexkit.alfonso.bridge.flat.InChangesTap as FlatInChangesTap
import io.cortexkit.alfonso.bridge.flat.InChatAim as FlatInChatAim
import io.cortexkit.alfonso.bridge.flat.InChatAllOf as FlatInChatAllOf
import io.cortexkit.alfonso.bridge.flat.InChatFileOpens as FlatInChatFileOpens
import io.cortexkit.alfonso.bridge.flat.InChatGoal as FlatInChatGoal
import io.cortexkit.alfonso.bridge.flat.InChatWindow as FlatInChatWindow
import io.cortexkit.alfonso.bridge.flat.InCommandsCommandKey as FlatInCommandsCommandKey
import io.cortexkit.alfonso.bridge.flat.InCommandsGiven as FlatInCommandsGiven
import io.cortexkit.alfonso.bridge.flat.InDevicesCardId as FlatInDevicesCardId
import io.cortexkit.alfonso.bridge.flat.InDevicesDisplayedActions as FlatInDevicesDisplayedActions
import io.cortexkit.alfonso.bridge.flat.InDevicesSheet as FlatInDevicesSheet
import io.cortexkit.alfonso.bridge.flat.InDevicesTap as FlatInDevicesTap
import io.cortexkit.alfonso.bridge.flat.InDisplayOpens as FlatInDisplayOpens
import io.cortexkit.alfonso.bridge.flat.InDocumentsChat as FlatInDocumentsChat
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpening as FlatInDocumentsOpening
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpens as FlatInDocumentsOpens
import io.cortexkit.alfonso.bridge.flat.InDocumentsSpot as FlatInDocumentsSpot
import io.cortexkit.alfonso.bridge.flat.InFilesFile as FlatInFilesFile
import io.cortexkit.alfonso.bridge.flat.InJoinAndroidAnswer as FlatInJoinAndroidAnswer
import io.cortexkit.alfonso.bridge.flat.InJoinGivenNames as FlatInJoinGivenNames
import io.cortexkit.alfonso.bridge.flat.InJoinSignInWith as FlatInJoinSignInWith
import io.cortexkit.alfonso.bridge.flat.InNotesDocument as FlatInNotesDocument
import io.cortexkit.alfonso.bridge.flat.InNotesDraft as FlatInNotesDraft
import io.cortexkit.alfonso.bridge.flat.InNotesField as FlatInNotesField
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKey as FlatInPermissionsHolderKey
import io.cortexkit.alfonso.bridge.flat.InQuestionAttachment as FlatInQuestionAttachment
import io.cortexkit.alfonso.bridge.flat.InQuestionField as FlatInQuestionField
import io.cortexkit.alfonso.bridge.flat.InQuestionQuestionText as FlatInQuestionQuestionText
import io.cortexkit.alfonso.bridge.flat.InWordsTarget as FlatInWordsTarget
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
import io.cortexkit.alfonso.bridge.flat.OnDetails as FlatOnDetails
import io.cortexkit.alfonso.bridge.flat.OnDocument as FlatOnDocument
import io.cortexkit.alfonso.bridge.flat.OnDocumentVariant as FlatOnDocumentVariant
import io.cortexkit.alfonso.bridge.flat.OnFeature as FlatOnFeature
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
import io.cortexkit.alfonso.bridge.flat.OnRoom as FlatOnRoom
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
import io.cortexkit.alfonso.bridge.flat.Sizes as FlatSizes
import io.cortexkit.alfonso.bridge.flat.ToFonso as FlatToFonso
import io.cortexkit.alfonso.bridge.flat.ToShare as FlatToShare
import io.cortexkit.alfonso.bridge.flat.View as FlatView
import io.cortexkit.alfonso.bridge.flat.ViewVariant as FlatViewVariant
import io.cortexkit.alfonso.bridge.flat.WritingField as FlatWritingField
import io.cortexkit.alfonso.bridge.flat.WritingFieldVariant as FlatWritingFieldVariant
import io.cortexkit.alfonso.bridge.join.OfferId as OfferIdOfJoin
import io.cortexkit.alfonso.bridge.join.Secret as SecretOfJoin
import io.cortexkit.alfonso.bridge.notes.DraftId as DraftIdOfNotes
import io.cortexkit.alfonso.bridge.notes.NoteKey as NoteKeyOfNotes
import io.cortexkit.alfonso.bridge.notes.ReviewId as ReviewIdOfNotes
import io.cortexkit.alfonso.bridge.notes.SetNumber as SetNumberOfNotes
import io.cortexkit.alfonso.bridge.outbox.FileId as FileIdOfOutbox
import io.cortexkit.alfonso.bridge.outbox.MessageId as MessageIdOfOutbox
import io.cortexkit.alfonso.bridge.permissions.QuestionId as QuestionIdOfPermissions
import io.cortexkit.alfonso.bridge.permissions.RowKey as RowKeyOfPermissions
import io.cortexkit.alfonso.bridge.voice.RecordingId as RecordingIdOfVoice

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CoreUpReader(private val all: UpReader) {
    private val answerApprovalKeyApprovalKeyKey = FlatApprovalKeyIs()
    private val answerCheckedChecked = FlatInApprovalChecked()
    private val answerForAFeatureEnd = FlatAndroidEnd()
    private val answerProofProofAnswer = FlatProofAnswer()
    private val answerSignInAnswer = FlatInJoinAndroidAnswer()
    private val answerSmallerFile = FlatInFilesFile()
    private val approvalKeyIsThereChain = FlatBlob()
    private val callReportActiveCall = FlatCallNumber()
    private val callReportHangUpCall = FlatCallNumber()
    private val callReportHeardCall = FlatCallNumber()
    private val callReportLostCall = FlatCallNumber()
    private val callReportMuteCall = FlatCallNumber()
    private val callReportNotReadyCall = FlatCallNumber()
    private val callReportOfferCall = FlatCallNumber()
    private val callReportOnHoldCall = FlatCallNumber()
    private val callReportProviderCall = FlatCallNumber()
    private val callReportReadyCall = FlatCallNumber()
    private val callReportSoundFailedCall = FlatCallNumber()
    private val commandKind = FlatKind()
    private val configNetwork = FlatPhoneNetwork()
    private val configOpen = FlatOpenPage()
    private val configPhone = FlatInJoinGivenNames()
    private val configSizes = FlatSizes()
    private val configView = FlatView()
    private val fileFieldDraftField = FlatField()
    private val kindAccountAccountWhat = FlatOnAccount()
    private val kindAddFileAddFileField = FlatFileField()
    private val kindAddFileFile = FlatInFilesFile()
    private val kindAddingOnAdding = FlatOnAdding()
    private val kindAnswerAnswer = FlatAnswer()
    private val kindCallCall = FlatCallNumber()
    private val kindCallCallWhat = FlatOnCall()
    private val kindDockDockCommand = FlatDockCommand()
    private val kindDraftField = FlatField()
    private val kindFeatureFeatureWhat = FlatOnFeature()
    private val kindJoiningJoiningWhat = FlatOnJoining()
    private val kindLayoutLayout = FlatLayout()
    private val kindLeaveStep = FlatOnLeaving()
    private val kindOnDetailsWhat = FlatOnDetails()
    private val kindOnPageInput = FlatPageInput()
    private val kindOnRecordOnRecordWhat = FlatOnRecord()
    private val kindOnRoomOnRoomWhat = FlatOnRoom()
    private val kindOpenPage = FlatOpenPage()
    private val kindOweOwed = FlatInChangesOwed()
    private val kindPhoneSpeechPhoneSpeech = FlatPhoneSpeech()
    private val kindPostPost = FlatPost()
    private val kindReadDraftField = FlatField()
    private val kindRemoveFileRemoveFileField = FlatFileField()
    private val kindRemovingOnRemoval = FlatOnRemoval()
    private val kindReportContentContentReport = FlatContentReport()
    private val kindSendMessage = FlatToFonso()
    private val kindShareShare = FlatToShare()
    private val kindShowView = FlatView()
    private val kindStageFile = FlatInFilesFile()
    private val kindTapTap = FlatInChangesTap()
    private val kindUnpairStep = FlatOnLeaving()
    private val kindVoiceVoiceWhat = FlatOnVoice()
    private val linkInChatChat = FlatInDocumentsChat()
    private val onAccountCancelDeletionDeletion = FlatInDevicesCardId()
    private val onAccountDeleteWhat = FlatOnDeleting()
    private val onAddingOpenCountries = FlatCountry()
    private val onApprovalAllowAllow = FlatInApprovalAllow()
    private val onApprovalSendTap = FlatInApprovalTap()
    private val onApprovalTapTap = FlatInApprovalTap()
    private val onCardTapTap = FlatInDevicesTap()
    private val onChatLookForGoal = FlatInChatGoal()
    private val onChatSeesWindow = FlatInChatWindow()
    private val onCommandsPickCommand = FlatInCommandsCommandKey()
    private val onCommandsSetGiven = FlatInCommandsGiven()
    private val onDeletingSignInWay = FlatInJoinSignInWith()
    private val onDocumentRowsFrom = FlatRowsFrom()
    private val onJoiningSignInWay = FlatInJoinSignInWith()
    private val onNotesBeginOn = FlatSelected()
    private val onNotesDiscardDraft = FlatInNotesDraft()
    private val onNotesTypedField = FlatInNotesField()
    private val onPermissionsLookForm = FlatPermissionsForm()
    private val onPermissionsPressConfirmAllHolder = FlatInPermissionsHolderKey()
    private val onQuestionTypedField = FlatInQuestionField()
    private val onRemovalDismissSheet = FlatInDevicesSheet()
    private val onRemovalDoneDisplayedActions = FlatInDevicesDisplayedActions()
    private val onRemovalOpenTheListDisplayedActions = FlatInDevicesDisplayedActions()
    private val onRemovalOtherConnectionDisplayedActions = FlatInDevicesDisplayedActions()
    private val onRemovalRemoveDisplayedActions = FlatInDevicesDisplayedActions()
    private val onRemovalTryAgainDisplayedActions = FlatInDevicesDisplayedActions()
    private val onStepLinesFrom = FlatRowsFrom()
    private val onVoiceBeginField = FlatWritingField()
    private val openChatAim = FlatInChatAim()
    private val openDocumentAttachedAttachment = FlatInQuestionAttachment()
    private val openDocumentInCallOpens = FlatInDisplayOpens()
    private val openDocumentInChatFile = FlatInChatFileOpens()
    private val openDocumentLinkedFrom = FlatLinkIn()
    private val openDocumentLinkedLink = FlatInDocumentsOpens()
    private val openDocumentNamedOpening = FlatInDocumentsOpening()
    private val openDocumentNotedDocument = FlatInNotesDocument()
    private val openDocumentOnBoardTarget = FlatInWordsTarget()
    private val openDocumentQuestionWholeText = FlatInQuestionQuestionText()
    private val openDocumentWholeWhat = FlatInChatAllOf()
    private val openNotesOnDocument = FlatInNotesDocument()
    private val openPageApprovalApproval = FlatApprovalKey()
    private val openPageCardCard = FlatInDevicesCardId()
    private val openPageChatChat = FlatOpenChat()
    private val openPageDocumentDocument = FlatOpenDocument()
    private val openPageNotesNotes = FlatOpenNotes()
    private val openPagePermissionsForm = FlatPermissionsForm()
    private val openPageStepStep = FlatOpenStep()
    private val openPageTranscriptTranscript = FlatOpenTranscript()
    private val pageInputApprovalApprovalWhat = FlatOnApproval()
    private val pageInputCardCardWhat = FlatOnCard()
    private val pageInputChatChatWhat = FlatOnChat()
    private val pageInputCommandsCommandsWhat = FlatOnCommands()
    private val pageInputDocumentDocumentWhat = FlatOnDocument()
    private val pageInputNotesNotesWhat = FlatOnNotes()
    private val pageInputPermissionsPermissionsWhat = FlatOnPermissions()
    private val pageInputQuestionWhat = FlatOnQuestion()
    private val pageInputSearchSearchWhat = FlatOnSearch()
    private val pageInputStepStepWhat = FlatOnStep()
    private val permissionsFormHolderHolder = FlatInPermissionsHolderKey()
    private val phoneNetworkAddresses = FlatPhoneAddress()
    private val phoneNetworkProxy = FlatPhoneProxy()
    private val proofAnswerChainCertificates = FlatBlob()
    private val selectedBetweenOne = FlatInDocumentsSpot()
    private val selectedBetweenOther = FlatInDocumentsSpot()
    private val signalAlertsHow = FlatAlertsAre()
    private val signalCallReport = FlatCallReport()
    private val signalNetworkNetwork = FlatPhoneNetwork()
    private val signalSizesSizes = FlatSizes()
    private val toShareGiven = FlatShared()
    private val toShareTo = FlatShareTo()
    private val writingFieldMessageField = FlatField()
    private val writingFieldNoteDocument = FlatInNotesDocument()
    private val writingFieldNoteNoteField = FlatInNotesField()
    private val writingFieldQuestionQuestionField = FlatInQuestionField()

    fun view(from: FlatView): View = when (val variant = from.variant()) {
        FlatViewVariant.App -> View.App
        FlatViewVariant.Home -> View.Home
        FlatViewVariant.Bell -> View.Bell
        FlatViewVariant.Filter -> View.Filter
        FlatViewVariant.Rooms -> View.Rooms
        FlatViewVariant.Room -> View.Room(room = RoomId(from.room()))
        FlatViewVariant.Fonso -> View.Fonso(fonso = FonsoId(from.fonso()))
        FlatViewVariant.Details -> View.Details(fonso = FonsoId(from.fonso()))
        FlatViewVariant.Question -> View.Question
        FlatViewVariant.Approval -> View.Approval
        FlatViewVariant.Notes -> View.Notes
        FlatViewVariant.Version -> View.Version
        FlatViewVariant.Document -> View.Document
        FlatViewVariant.Account -> View.Account
        FlatViewVariant.Chat -> View.Chat
        FlatViewVariant.Commands -> View.Commands
        FlatViewVariant.Step -> View.Step
        FlatViewVariant.Search -> View.Search
        FlatViewVariant.Permissions -> View.Permissions
        FlatViewVariant.Share -> View.Share(query = from.query())
        FlatViewVariant.Fields -> View.Fields
        FlatViewVariant.Calls -> View.Calls
        FlatViewVariant.Shortcuts -> View.Shortcuts
        FlatViewVariant.Record -> View.Record
        FlatViewVariant.Storage -> View.Storage
        FlatViewVariant.Feature -> View.Feature(feature = from.feature())
        else -> throw BadBytes("View $variant")
    }

    fun linkIn(from: FlatLinkIn): LinkIn = when (val variant = from.variant()) {
        FlatLinkInVariant.Chat -> LinkIn.Chat(chat = all.documents.inDocumentsChat(from.chat(linkInChatChat)))
        FlatLinkInVariant.Board -> LinkIn.Board(fonso = FonsoId(from.fonso()))
        FlatLinkInVariant.Elsewhere -> LinkIn.Elsewhere
        else -> throw BadBytes("LinkIn $variant")
    }

    fun versionShows(number: Int): VersionShows = VersionShows.entries[number]

    fun shareTo(from: FlatShareTo): ShareTo = when (val variant = from.variant()) {
        FlatShareToVariant.Fonso -> ShareTo.Fonso(fonso = FonsoId(from.fonso()))
        FlatShareToVariant.Room -> ShareTo.Room(room = RoomId(from.room()), on = ComputerKey(from.on()))
        else -> throw BadBytes("ShareTo $variant")
    }

    fun writingField(from: FlatWritingField): WritingField = when (val variant = from.variant()) {
        FlatWritingFieldVariant.Message -> WritingField.Message(field = all.store.field(from.field(writingFieldMessageField)))
        FlatWritingFieldVariant.Question -> WritingField.Question(
            question = QuestionId(from.question()),
            field = all.question.inQuestionField(from.questionField(writingFieldQuestionQuestionField)),
        )
        FlatWritingFieldVariant.Note -> WritingField.Note(
            document = all.notes.inNotesDocument(from.document(writingFieldNoteDocument)),
            field = all.notes.inNotesField(from.noteField(writingFieldNoteNoteField)),
        )
        FlatWritingFieldVariant.Feature -> WritingField.Feature(feature = from.feature(), form = from.form(), name = from.name())
        else -> throw BadBytes("WritingField $variant")
    }

    fun callNumber(from: FlatCallNumber): CallNumber = CallNumber(
        high = from.high(),
        low = from.low(),
    )

    fun storageRow(number: Int): StorageRow = StorageRow.entries[number]

    fun config(from: FlatConfig): Config = Config(
        starts = from.starts(),
        computers = computers(from.computers()),
        phone = all.join.inJoinGivenNames(from.phone(configPhone)),
        folder = from.folder(),
        cacheFolder = from.cacheFolder(),
        sizes = all.pictures.sizes(from.sizes(configSizes)),
        appVersion = from.appVersion(),
        freshCache = from.freshCache(),
        front = from.front(),
        filesFolder = from.filesFolder(),
        voiceFolder = from.voiceFolder(),
        view = view(from.view(configView)),
        open = from.open(configOpen)?.let { openPage(it) },
        decimalMark = all.question.inQuestionDecimalMark(from.decimalMark()),
        hasMicrophone = from.hasMicrophone(),
        network = from.network(configNetwork)?.let { phoneNetwork(it) },
        seed = from.seed(),
        onScreen = list(from.onScreenLength()) { from.onScreen(it) },
    )

    fun computers(number: Int): Computers = Computers.entries[number]

    fun openPage(from: FlatOpenPage): OpenPage = when (val variant = from.variant()) {
        FlatOpenPageVariant.Question -> OpenPage.Question(
            question = QuestionId(from.question()),
            sender = from.sender()?.let { ComputerKey(it) },
        )
        FlatOpenPageVariant.Approval -> OpenPage.Approval(
            approval = all.merge.approvalKey(from.approval(openPageApprovalApproval)),
        )
        FlatOpenPageVariant.Notes -> OpenPage.Notes(notes = openNotes(from.notes(openPageNotesNotes)))
        FlatOpenPageVariant.Document -> OpenPage.Document(document = openDocument(from.document(openPageDocumentDocument)))
        FlatOpenPageVariant.Card -> OpenPage.Card(card = all.devices.inDevicesCardId(from.card(openPageCardCard)))
        FlatOpenPageVariant.Chat -> OpenPage.Chat(chat = openChat(from.chat(openPageChatChat)))
        FlatOpenPageVariant.Transcript -> OpenPage.Transcript(
            transcript = openTranscript(from.transcript(openPageTranscriptTranscript)),
        )
        FlatOpenPageVariant.Step -> OpenPage.Step(step = openStep(from.step(openPageStepStep)))
        FlatOpenPageVariant.Search -> OpenPage.Search(chat = from.searchChat())
        FlatOpenPageVariant.Permissions -> OpenPage.Permissions(form = permissionsForm(from.form(openPagePermissionsForm)))
        FlatOpenPageVariant.SetupRequest -> OpenPage.SetupRequest(handle = from.handle())
        else -> throw BadBytes("OpenPage $variant")
    }

    fun openNotes(from: FlatOpenNotes): OpenNotes = when (val variant = from.variant()) {
        FlatOpenNotesVariant.On -> OpenNotes.On(
            document = all.notes.inNotesDocument(from.document(openNotesOnDocument)),
        )
        FlatOpenNotesVariant.Review -> OpenNotes.Review(
            review = ReviewIdOfNotes(from.review()),
            sender = from.sender()?.let { ComputerKey(it) },
        )
        else -> throw BadBytes("OpenNotes $variant")
    }

    fun openDocument(from: FlatOpenDocument): OpenDocument = when (val variant = from.variant()) {
        FlatOpenDocumentVariant.Named -> OpenDocument.Named(
            opening = all.documents.inDocumentsOpening(from.opening(openDocumentNamedOpening)),
        )
        FlatOpenDocumentVariant.Linked -> OpenDocument.Linked(
            from = linkIn(from.from(openDocumentLinkedFrom)),
            link = all.documents.inDocumentsOpens(from.link(openDocumentLinkedLink)),
        )
        FlatOpenDocumentVariant.OnBoard -> OpenDocument.OnBoard(
            fonso = FonsoId(from.fonso()),
            target = all.words.inWordsTarget(from.target(openDocumentOnBoardTarget)),
        )
        FlatOpenDocumentVariant.Attached -> OpenDocument.Attached(
            question = QuestionId(from.question()),
            attachment = all.question.inQuestionAttachment(from.attachment(openDocumentAttachedAttachment)),
        )
        FlatOpenDocumentVariant.InChat -> OpenDocument.InChat(
            page = from.page(),
            file = all.chat.inChatFileOpens(from.file(openDocumentInChatFile)),
        )
        FlatOpenDocumentVariant.InCall -> OpenDocument.InCall(
            page = from.page(),
            opens = all.display.inDisplayOpens(from.opens(openDocumentInCallOpens)),
        )
        FlatOpenDocumentVariant.Whole -> OpenDocument.Whole(
            page = from.page(),
            row = from.row(),
            what = all.chat.inChatAllOf(from.what(openDocumentWholeWhat)),
        )
        FlatOpenDocumentVariant.QuestionWhole -> OpenDocument.QuestionWhole(
            page = from.page(),
            version = from.version(),
            text = all.question.inQuestionQuestionText(from.text(openDocumentQuestionWholeText)),
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
        )
        FlatOpenDocumentVariant.RoomWhole -> OpenDocument.RoomWhole(
            room = RoomId(from.room()),
            seq = from.seq(),
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
        )
        FlatOpenDocumentVariant.SentWhole -> OpenDocument.SentWhole(
            command = MessageIdOfOutbox(from.command()),
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
        )
        FlatOpenDocumentVariant.ThreadWhole -> OpenDocument.ThreadWhole(
            page = from.page(),
            message = from.message(),
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
        )
        FlatOpenDocumentVariant.Noted -> OpenDocument.Noted(
            document = all.notes.inNotesDocument(from.document(openDocumentNotedDocument)),
        )
        else -> throw BadBytes("OpenDocument $variant")
    }

    fun openChat(from: FlatOpenChat): OpenChat = OpenChat(
        fonso = FonsoId(from.fonso()),
        aim = all.chat.inChatAim(from.aim(openChatAim)),
    )

    fun openTranscript(from: FlatOpenTranscript): OpenTranscript = OpenTranscript(
        computer = ComputerKey(from.computer()),
        harness = from.harness(),
        session = from.session(),
        title = from.title(),
        fonso = FonsoId(from.fonso()),
    )

    fun openStep(from: FlatOpenStep): OpenStep = OpenStep(
        chat = from.chat(),
        call = from.call(),
    )

    fun permissionsForm(from: FlatPermissionsForm): PermissionsForm = when (val variant = from.variant()) {
        FlatPermissionsFormVariant.Holders -> PermissionsForm.Holders
        FlatPermissionsFormVariant.Holder -> PermissionsForm.Holder(
            holder = all.permissions.inPermissionsHolderKey(from.holder(permissionsFormHolderHolder)),
        )
        FlatPermissionsFormVariant.Search -> PermissionsForm.Search(text = from.text())
        FlatPermissionsFormVariant.Removal -> PermissionsForm.Removal(
            computer = ComputerKey(from.computer()),
            module = from.module(),
            id = from.id(),
        )
        else -> throw BadBytes("PermissionsForm $variant")
    }

    fun phoneNetwork(from: FlatPhoneNetwork): PhoneNetwork = PhoneNetwork(
        connections = list(from.connectionsLength()) { from.connections(it) }.toSet(),
        addresses = list(from.addressesLength()) { phoneAddress(from.addresses(phoneNetworkAddresses, it)) },
        proxy = from.proxy(phoneNetworkProxy)?.let { phoneProxy(it) },
    )

    fun phoneAddress(from: FlatPhoneAddress): PhoneAddress = PhoneAddress(
        address = bytes(from.addressAsByteBuffer()),
        prefix = from.prefix(),
    )

    fun phoneProxy(from: FlatPhoneProxy): PhoneProxy = PhoneProxy(
        host = from.host(),
        port = from.port(),
        exceptions = list(from.exceptionsLength()) { from.exceptions(it) },
    )

    fun command(from: FlatCommand): Command = Command(
        id = from.id(),
        again = from.again(),
        computer = from.computer()?.let { ComputerKey(it) },
        seenRevision = if (from.hasSeenRevision()) from.seenRevision() else null,
        kind = kind(from.kind(commandKind)),
    )

    fun kind(from: FlatKind): Kind = when (val variant = from.variant()) {
        FlatKindVariant.Show -> Kind.Show(view = view(from.view(kindShowView)))
        FlatKindVariant.CheckComputer -> Kind.CheckComputer
        FlatKindVariant.Open -> Kind.Open(page = openPage(from.page(kindOpenPage)))
        FlatKindVariant.OnPage -> Kind.OnPage(
            page = from.onPagePage(),
            input = pageInput(from.input(kindOnPageInput)),
        )
        FlatKindVariant.OnDetails -> Kind.OnDetails(
            fonso = FonsoId(from.fonso()),
            what = all.views.onDetails(from.what(kindOnDetailsWhat)),
        )
        FlatKindVariant.OnRoom -> Kind.OnRoom(
            room = RoomId(from.room()),
            what = all.views.onRoom(from.onRoomWhat(kindOnRoomOnRoomWhat)),
        )
        FlatKindVariant.Tap -> Kind.Tap(tap = all.changes.inChangesTap(from.tap(kindTapTap)))
        FlatKindVariant.Owe -> Kind.Owe(owed = all.changes.inChangesOwed(from.owed(kindOweOwed)))
        FlatKindVariant.Account -> Kind.Account(what = onAccount(from.accountWhat(kindAccountAccountWhat)))
        FlatKindVariant.Told -> Kind.Told(command = from.command())
        FlatKindVariant.Post -> Kind.Post(post = post(from.post(kindPostPost)))
        FlatKindVariant.Send -> Kind.Send(message = toFonso(from.message(kindSendMessage)))
        FlatKindVariant.OnMessage -> Kind.OnMessage(
            message = MessageIdOfOutbox(from.onMessageMessage()),
            what = onMessage(from.onMessageWhat()),
        )
        FlatKindVariant.Dock -> Kind.Dock(
            command = all.views.dockCommand(from.dockCommand(kindDockDockCommand)),
        )
        FlatKindVariant.BellOrder -> Kind.BellOrder(order = all.views.bellOrder(from.order()))
        FlatKindVariant.Clear -> Kind.Clear(rows = list(from.rowsLength()) { storageRow(from.rows(it)) })
        FlatKindVariant.OnRecord -> Kind.OnRecord(
            page = from.onRecordPage(),
            what = onRecord(from.onRecordWhat(kindOnRecordOnRecordWhat)),
        )
        FlatKindVariant.AlertsOf -> Kind.AlertsOf(isOn = from.isOn())
        FlatKindVariant.Draft -> Kind.Draft(
            field = all.store.field(from.field(kindDraftField)),
            text = from.text(),
            edition = from.edition(),
            cursor = if (from.hasCursor()) from.cursor() else null,
            answers = if (from.hasAnswers()) from.answers() else null,
            urgent = from.urgent(),
        )
        FlatKindVariant.AddFile -> Kind.AddFile(
            field = fileField(from.addFileField(kindAddFileAddFileField)),
            file = all.files.inFilesFile(from.file(kindAddFileFile)),
        )
        FlatKindVariant.RemoveFile -> Kind.RemoveFile(
            field = fileField(from.removeFileField(kindRemoveFileRemoveFileField)),
            file = FileIdOfOutbox(from.removeFileFile()),
        )
        FlatKindVariant.Stage -> Kind.Stage(
            staged = from.staged(),
            file = all.files.inFilesFile(from.file(kindStageFile)),
        )
        FlatKindVariant.Unstage -> Kind.Unstage(staged = from.staged())
        FlatKindVariant.ReadStaged -> Kind.ReadStaged(staged = from.staged())
        FlatKindVariant.Share -> Kind.Share(share = toShare(from.share(kindShareShare)))
        FlatKindVariant.ReadDraft -> Kind.ReadDraft(field = all.store.field(from.field(kindReadDraftField)))
        FlatKindVariant.Voice -> Kind.Voice(what = onVoice(from.voiceWhat(kindVoiceVoiceWhat)))
        FlatKindVariant.Call -> Kind.Call(
            call = callNumber(from.call(kindCallCall)),
            what = onCall(from.callWhat(kindCallCallWhat)),
        )
        FlatKindVariant.ForgetLost -> Kind.ForgetLost
        FlatKindVariant.Joining -> Kind.Joining(what = onJoining(from.joiningWhat(kindJoiningJoiningWhat)))
        FlatKindVariant.Leave -> Kind.Leave(step = onLeaving(from.step(kindLeaveStep)))
        FlatKindVariant.RemovePhone -> Kind.RemovePhone(review = from.review())
        FlatKindVariant.Unpair -> Kind.Unpair(step = onLeaving(from.step(kindUnpairStep)))
        FlatKindVariant.Removing -> Kind.Removing(onRemoval = onRemoval(from.onRemoval(kindRemovingOnRemoval)))
        FlatKindVariant.Adding -> Kind.Adding(onAdding = onAdding(from.onAdding(kindAddingOnAdding)))
        FlatKindVariant.Feature -> Kind.Feature(what = all.bytes.onFeature(from.featureWhat(kindFeatureFeatureWhat)))
        FlatKindVariant.KeysAgain -> Kind.KeysAgain
        FlatKindVariant.SendWhatWaits -> Kind.SendWhatWaits
        FlatKindVariant.Answer -> Kind.Answer(
            question = from.question(),
            answer = answer(from.answer(kindAnswerAnswer)),
        )
        FlatKindVariant.Malformed -> Kind.Malformed
        FlatKindVariant.Layout -> Kind.Layout(layout = layout(from.layout(kindLayoutLayout)))
        FlatKindVariant.PhoneSpeech -> Kind.PhoneSpeech(
            phoneSpeech = phoneSpeech(from.phoneSpeech(kindPhoneSpeechPhoneSpeech)),
        )
        FlatKindVariant.ReportContent -> Kind.ReportContent(
            contentReport = contentReport(from.contentReport(kindReportContentContentReport)),
        )
        else -> throw BadBytes("Kind $variant")
    }

    fun pageInput(from: FlatPageInput): PageInput = when (val variant = from.variant()) {
        FlatPageInputVariant.Question -> PageInput.Question(what = onQuestion(from.what(pageInputQuestionWhat)))
        FlatPageInputVariant.Approval -> PageInput.Approval(what = onApproval(from.approvalWhat(pageInputApprovalApprovalWhat)))
        FlatPageInputVariant.Notes -> PageInput.Notes(what = onNotes(from.notesWhat(pageInputNotesNotesWhat)))
        FlatPageInputVariant.Document -> PageInput.Document(what = onDocument(from.documentWhat(pageInputDocumentDocumentWhat)))
        FlatPageInputVariant.Card -> PageInput.Card(what = onCard(from.cardWhat(pageInputCardCardWhat)))
        FlatPageInputVariant.Chat -> PageInput.Chat(what = onChat(from.chatWhat(pageInputChatChatWhat)))
        FlatPageInputVariant.Commands -> PageInput.Commands(what = onCommands(from.commandsWhat(pageInputCommandsCommandsWhat)))
        FlatPageInputVariant.Step -> PageInput.Step(what = onStep(from.stepWhat(pageInputStepStepWhat)))
        FlatPageInputVariant.Search -> PageInput.Search(what = onSearch(from.searchWhat(pageInputSearchSearchWhat)))
        FlatPageInputVariant.Permissions -> PageInput.Permissions(
            what = onPermissions(from.permissionsWhat(pageInputPermissionsPermissionsWhat)),
        )
        else -> throw BadBytes("PageInput $variant")
    }

    fun onQuestion(from: FlatOnQuestion): OnQuestion = when (val variant = from.variant()) {
        FlatOnQuestionVariant.Typed -> OnQuestion.Typed(
            field = all.question.inQuestionField(from.field(onQuestionTypedField)),
            number = from.number(),
            text = from.text(),
        )
        FlatOnQuestionVariant.Chose -> OnQuestion.Chose(question = from.question(), option = from.option())
        FlatOnQuestionVariant.Ticked -> OnQuestion.Ticked(
            question = from.tickedQuestion(),
            option = from.option(),
            on = from.on(),
        )
        FlatOnQuestionVariant.OwnWords -> OnQuestion.OwnWords(question = from.question(), on = from.on())
        FlatOnQuestionVariant.Stepped -> OnQuestion.Stepped(question = from.steppedQuestion(), up = from.up())
        FlatOnQuestionVariant.Send -> OnQuestion.Send(page = from.page())
        FlatOnQuestionVariant.SendWords -> OnQuestion.SendWords(page = from.page())
        FlatOnQuestionVariant.Approve -> OnQuestion.Approve(page = from.page())
        FlatOnQuestionVariant.Decline -> OnQuestion.Decline(page = from.page())
        FlatOnQuestionVariant.AskBack -> OnQuestion.AskBack(page = from.page())
        FlatOnQuestionVariant.Keep -> OnQuestion.Keep
        FlatOnQuestionVariant.TakeBack -> OnQuestion.TakeBack
        FlatOnQuestionVariant.Again -> OnQuestion.Again(
            page = from.page(),
            action = all.question.inQuestionAgainAction(from.action()),
            confirm = from.confirm(),
        )
        FlatOnQuestionVariant.CancelAgain -> OnQuestion.CancelAgain(page = from.page())
        FlatOnQuestionVariant.Dismiss -> OnQuestion.Dismiss(page = from.page())
        FlatOnQuestionVariant.Recall -> OnQuestion.Recall
        FlatOnQuestionVariant.DeleteWords -> OnQuestion.DeleteWords(page = from.page())
        FlatOnQuestionVariant.WithoutNotes -> OnQuestion.WithoutNotes
        FlatOnQuestionVariant.TryNow -> OnQuestion.TryNow
        else -> throw BadBytes("OnQuestion $variant")
    }

    fun onApproval(from: FlatOnApproval): OnApproval = when (val variant = from.variant()) {
        FlatOnApprovalVariant.Tap -> OnApproval.Tap(tap = all.approval.inApprovalTap(from.tap(onApprovalTapTap)))
        FlatOnApprovalVariant.FieldChanged -> OnApproval.FieldChanged(version = VersionOfApproval(from.version()), bytes = from.bytes())
        FlatOnApprovalVariant.Send -> OnApproval.Send(
            tap = all.approval.inApprovalTap(from.tap(onApprovalSendTap)),
            typed = TypedSecret(bytes(from.typedAsByteBuffer())),
        )
        FlatOnApprovalVariant.Pick -> OnApproval.Pick(
            version = VersionOfApproval(from.version()),
            section = from.section(),
            thing = from.thing(),
            on = from.on(),
        )
        FlatOnApprovalVariant.Allow -> OnApproval.Allow(
            allow = all.approval.inApprovalAllow(from.allow(onApprovalAllowAllow)),
        )
        FlatOnApprovalVariant.Switch -> OnApproval.Switch(
            version = VersionOfApproval(from.version()),
            thing = from.thing(),
            on = from.on(),
        )
        FlatOnApprovalVariant.Length -> OnApproval.Length(version = VersionOfApproval(from.version()), length = from.length())
        FlatOnApprovalVariant.Worktrees -> OnApproval.Worktrees(version = VersionOfApproval(from.version()), on = from.on())
        FlatOnApprovalVariant.TextWasRead -> OnApproval.TextWasRead(text = TextIdOfApproval(from.text()))
        FlatOnApprovalVariant.RowsWereRead -> OnApproval.RowsWereRead(rows = RowsIdOfApproval(from.rows()))
        FlatOnApprovalVariant.LookAgain -> OnApproval.LookAgain
        FlatOnApprovalVariant.ChooseFolder -> OnApproval.ChooseFolder(version = VersionOfApproval(from.version()), option = from.option())
        else -> throw BadBytes("OnApproval $variant")
    }

    fun onNotes(from: FlatOnNotes): OnNotes = when (val variant = from.variant()) {
        FlatOnNotesVariant.Begin -> OnNotes.Begin(
            id = DraftIdOfNotes(from.id()),
            kind = all.notes.inNotesWrites(from.kind()),
            on = selected(from.on(onNotesBeginOn)),
            version = from.version(),
        )
        FlatOnNotesVariant.Kind -> OnNotes.Kind(
            note = NoteKeyOfNotes(from.note()),
            kind = all.notes.inNotesWrites(from.kind()),
        )
        FlatOnNotesVariant.Answer -> OnNotes.Answer(id = DraftIdOfNotes(from.id()), note = NoteKeyOfNotes(from.note()))
        FlatOnNotesVariant.Mark -> OnNotes.Mark(
            note = NoteKeyOfNotes(from.note()),
            mark = all.notes.inNotesMarks(from.mark()),
        )
        FlatOnNotesVariant.Typed -> OnNotes.Typed(
            field = all.notes.inNotesField(from.field(onNotesTypedField)),
            edition = from.edition(),
            text = from.text(),
        )
        FlatOnNotesVariant.Discard -> OnNotes.Discard(draft = all.notes.inNotesDraft(from.draft(onNotesDiscardDraft)))
        FlatOnNotesVariant.SheetClosed -> OnNotes.SheetClosed
        FlatOnNotesVariant.Saw -> OnNotes.Saw(note = NoteKeyOfNotes(from.note()))
        FlatOnNotesVariant.Send -> OnNotes.Send
        FlatOnNotesVariant.TakeBack -> OnNotes.TakeBack(set = SetNumberOfNotes(from.set()))
        FlatOnNotesVariant.Delete -> OnNotes.Delete(set = SetNumberOfNotes(from.set()))
        FlatOnNotesVariant.TryNow -> OnNotes.TryNow
        FlatOnNotesVariant.OpenVersion -> OnNotes.OpenVersion(
            number = from.number(),
            shows = versionShows(from.shows()),
            line = if (from.hasLine()) from.line() else null,
        )
        FlatOnNotesVariant.CloseVersion -> OnNotes.CloseVersion
        FlatOnNotesVariant.VersionRows -> OnNotes.VersionRows(first = from.first())
        else -> throw BadBytes("OnNotes $variant")
    }

    fun selected(from: FlatSelected): Selected = when (val variant = from.variant()) {
        FlatSelectedVariant.Between -> Selected.Between(
            one = all.documents.inDocumentsSpot(from.one(selectedBetweenOne)),
            other = all.documents.inDocumentsSpot(from.other(selectedBetweenOther)),
        )
        FlatSelectedVariant.Whole -> Selected.Whole
        else -> throw BadBytes("Selected $variant")
    }

    fun onDocument(from: FlatOnDocument): OnDocument = when (val variant = from.variant()) {
        FlatOnDocumentVariant.Rows -> OnDocument.Rows(text = from.text(), from = rowsFrom(from.from(onDocumentRowsFrom)))
        FlatOnDocumentVariant.MoreAbove -> OnDocument.MoreAbove(number = from.number())
        FlatOnDocumentVariant.MoreBelow -> OnDocument.MoreBelow(number = from.number())
        FlatOnDocumentVariant.LoadAll -> OnDocument.LoadAll
        FlatOnDocumentVariant.TryAgain -> OnDocument.TryAgain
        FlatOnDocumentVariant.ShowNewer -> OnDocument.ShowNewer
        FlatOnDocumentVariant.ShowWeb -> OnDocument.ShowWeb
        FlatOnDocumentVariant.RunFully -> OnDocument.RunFully
        FlatOnDocumentVariant.Copy -> OnDocument.Copy
        FlatOnDocumentVariant.CopyText -> OnDocument.CopyText
        else -> throw BadBytes("OnDocument $variant")
    }

    fun rowsFrom(from: FlatRowsFrom): RowsFrom = when (val variant = from.variant()) {
        FlatRowsFromVariant.At -> RowsFrom.At(row = from.row())
        FlatRowsFromVariant.Before -> RowsFrom.Before(row = from.row())
        else -> throw BadBytes("RowsFrom $variant")
    }

    fun onCard(from: FlatOnCard): OnCard = when (val variant = from.variant()) {
        FlatOnCardVariant.Tap -> OnCard.Tap(tap = all.devices.inDevicesTap(from.tap(onCardTapTap)))
        FlatOnCardVariant.CloseField -> OnCard.CloseField
        FlatOnCardVariant.Typed -> OnCard.Typed(
            version = VersionOfDevices(from.version()),
            text = TypedOfDevices(from.text()),
        )
        FlatOnCardVariant.Confirm -> OnCard.Confirm(version = VersionOfDevices(from.version()))
        else -> throw BadBytes("OnCard $variant")
    }

    fun onChat(from: FlatOnChat): OnChat = when (val variant = from.variant()) {
        FlatOnChatVariant.Sees -> OnChat.Sees(window = all.chat.inChatWindow(from.window(onChatSeesWindow)))
        FlatOnChatVariant.Near -> OnChat.Near(
            onScreen = list(from.onScreenLength()) { from.onScreen(it) },
            beside = list(from.besideLength()) { from.beside(it) },
        )
        FlatOnChatVariant.Folds -> OnChat.Folds(line = from.line(), open = from.open())
        FlatOnChatVariant.Shows -> OnChat.Shows(level = all.chat.inChatLevel(from.level()))
        FlatOnChatVariant.LookFor -> OnChat.LookFor(
            goal = all.chat.inChatGoal(from.goal(onChatLookForGoal)),
            sent = if (from.hasSent()) from.sent() else null,
        )
        FlatOnChatVariant.ToEnd -> OnChat.ToEnd
        FlatOnChatVariant.TakesBack -> OnChat.TakesBack(key = from.key())
        else -> throw BadBytes("OnChat $variant")
    }

    fun onCommands(from: FlatOnCommands): OnCommands = when (val variant = from.variant()) {
        FlatOnCommandsVariant.Field -> OnCommands.Field(text = from.text(), hasMore = from.hasMore())
        FlatOnCommandsVariant.Pick -> OnCommands.Pick(
            command = all.commands.inCommandsCommandKey(from.command(onCommandsPickCommand)),
        )
        FlatOnCommandsVariant.Drop -> OnCommands.Drop
        FlatOnCommandsVariant.Set -> OnCommands.Set(
            key = from.key(),
            given = all.commands.inCommandsGiven(from.given(onCommandsSetGiven)),
        )
        FlatOnCommandsVariant.Press -> OnCommands.Press(seen = PreviewIdOfCommands(from.seen()), held = from.held())
        FlatOnCommandsVariant.Dismiss -> OnCommands.Dismiss
        else -> throw BadBytes("OnCommands $variant")
    }

    fun onStep(from: FlatOnStep): OnStep = when (val variant = from.variant()) {
        FlatOnStepVariant.Next -> OnStep.Next
        FlatOnStepVariant.Before -> OnStep.Before
        FlatOnStepVariant.Again -> OnStep.Again
        FlatOnStepVariant.Lines -> OnStep.Lines(text = from.text(), from = rowsFrom(from.from(onStepLinesFrom)))
        FlatOnStepVariant.Follows -> OnStep.Follows(on = from.on())
        FlatOnStepVariant.Copy -> OnStep.Copy(number = from.number())
        FlatOnStepVariant.Share -> OnStep.Share(number = from.number())
        else -> throw BadBytes("OnStep $variant")
    }

    fun onSearch(from: FlatOnSearch): OnSearch = when (val variant = from.variant()) {
        FlatOnSearchVariant.Types -> OnSearch.Types(text = from.text())
        FlatOnSearchVariant.More -> OnSearch.More
        FlatOnSearchVariant.Again -> OnSearch.Again
        FlatOnSearchVariant.GoTo -> OnSearch.GoTo(text = from.text())
        else -> throw BadBytes("OnSearch $variant")
    }

    fun onPermissions(from: FlatOnPermissions): OnPermissions = when (val variant = from.variant()) {
        FlatOnPermissionsVariant.Look -> OnPermissions.Look(form = permissionsForm(from.form(onPermissionsLookForm)))
        FlatOnPermissionsVariant.Press -> OnPermissions.Press(row = RowKeyOfPermissions(from.row()))
        FlatOnPermissionsVariant.PressConfirm -> OnPermissions.PressConfirm(
            row = RowKeyOfPermissions(from.row()),
            computer = ComputerKey(from.computer()),
        )
        FlatOnPermissionsVariant.PressConfirmAll -> OnPermissions.PressConfirmAll(
            holder = all.permissions.inPermissionsHolderKey(from.holder(onPermissionsPressConfirmAllHolder)),
            computer = ComputerKey(from.computer()),
        )
        FlatOnPermissionsVariant.Again -> OnPermissions.Again
        FlatOnPermissionsVariant.Confirm -> OnPermissions.Confirm(
            question = QuestionIdOfPermissions(from.question()),
            computer = from.confirmComputer()?.let { ComputerKey(it) },
        )
        FlatOnPermissionsVariant.Sign -> OnPermissions.Sign(question = QuestionIdOfPermissions(from.question()))
        FlatOnPermissionsVariant.Dismiss -> OnPermissions.Dismiss
        FlatOnPermissionsVariant.PutAway -> OnPermissions.PutAway(said = from.said())
        FlatOnPermissionsVariant.DismissWentBack -> OnPermissions.DismissWentBack(computer = ComputerKey(from.computer()), number = from.number())
        else -> throw BadBytes("OnPermissions $variant")
    }

    fun onAccount(from: FlatOnAccount): OnAccount = when (val variant = from.variant()) {
        FlatOnAccountVariant.AlertTapped -> OnAccount.AlertTapped
        FlatOnAccountVariant.AdditionTapped -> OnAccount.AdditionTapped
        FlatOnAccountVariant.LookAgain -> OnAccount.LookAgain
        FlatOnAccountVariant.SetUp -> OnAccount.SetUp
        FlatOnAccountVariant.LeaveSetUp -> OnAccount.LeaveSetUp
        FlatOnAccountVariant.CancelDeletion -> OnAccount.CancelDeletion(
            deletion = all.devices.inDevicesCardId(from.deletion(onAccountCancelDeletionDeletion)),
        )
        FlatOnAccountVariant.Delete -> OnAccount.Delete(what = onDeleting(from.what(onAccountDeleteWhat)))
        FlatOnAccountVariant.SetupAlertTapped -> OnAccount.SetupAlertTapped
        FlatOnAccountVariant.SetupReturned -> OnAccount.SetupReturned(visit = from.visit())
        else -> throw BadBytes("OnAccount $variant")
    }

    fun onDeleting(from: FlatOnDeleting): OnDeleting = when (val variant = from.variant()) {
        FlatOnDeletingVariant.Open -> OnDeleting.Open
        FlatOnDeletingVariant.Continue -> OnDeleting.Continue
        FlatOnDeletingVariant.SignIn -> OnDeleting.SignIn(way = all.join.inJoinSignInWith(from.way(onDeletingSignInWay)))
        FlatOnDeletingVariant.EnterCode -> OnDeleting.EnterCode(code = SecretOfJoin(from.code()))
        FlatOnDeletingVariant.SendAgain -> OnDeleting.SendAgain
        FlatOnDeletingVariant.Held -> OnDeleting.Held(hold = HoldIdOfDeletion(from.hold()))
        FlatOnDeletingVariant.LookAgain -> OnDeleting.LookAgain
        FlatOnDeletingVariant.Back -> OnDeleting.Back
        else -> throw BadBytes("OnDeleting $variant")
    }

    fun post(from: FlatPost): Post = Post(
        room = RoomId(from.room()),
        text = from.text(),
        edition = from.edition(),
        urgent = from.urgent(),
        answers = if (from.hasAnswers()) from.answers() else null,
    )

    fun toFonso(from: FlatToFonso): ToFonso = ToFonso(
        fonso = FonsoId(from.fonso()),
        text = from.text(),
        edition = from.edition(),
        files = list(from.filesLength()) { FileIdOfOutbox(from.files(it)) },
    )

    fun onMessage(number: Int): OnMessage = OnMessage.entries[number]

    fun onRecord(from: FlatOnRecord): OnRecord = when (val variant = from.variant()) {
        FlatOnRecordVariant.Piece -> OnRecord.Piece(number = from.number())
        FlatOnRecordVariant.Share -> OnRecord.Share
        else -> throw BadBytes("OnRecord $variant")
    }

    fun fileField(from: FlatFileField): FileField = when (val variant = from.variant()) {
        FlatFileFieldVariant.Draft -> FileField.Draft(field = all.store.field(from.field(fileFieldDraftField)))
        FlatFileFieldVariant.Question -> FileField.Question(
            question = QuestionId(from.question()),
            of = all.question.inQuestionPhotosOf(from.of()),
        )
        else -> throw BadBytes("FileField $variant")
    }

    fun toShare(from: FlatToShare): ToShare = ToShare(
        staged = from.staged(),
        note = from.note(),
        given = shared(from.given(toShareGiven)),
        to = list(from.toLength()) { shareTo(from.to(toShareTo, it)) },
    )

    fun shared(from: FlatShared): Shared = Shared(
        title = from.title(),
        texts = list(from.textsLength()) { from.texts(it) },
        files = list(from.filesLength()) { FileIdOfOutbox(from.files(it)) },
    )

    fun onVoice(from: FlatOnVoice): OnVoice = when (val variant = from.variant()) {
        FlatOnVoiceVariant.Begin -> OnVoice.Begin(
            recording = RecordingIdOfVoice(from.recording()),
            field = writingField(from.field(onVoiceBeginField)),
            cursor = if (from.hasCursor()) from.cursor() else null,
        )
        FlatOnVoiceVariant.LetGo -> OnVoice.LetGo(recording = RecordingIdOfVoice(from.recording()))
        FlatOnVoiceVariant.CutOff -> OnVoice.CutOff(recording = RecordingIdOfVoice(from.recording()))
        FlatOnVoiceVariant.NoMicrophone -> OnVoice.NoMicrophone(recording = RecordingIdOfVoice(from.recording()))
        FlatOnVoiceVariant.IsOff -> OnVoice.IsOff(recording = RecordingIdOfVoice(from.recording()))
        FlatOnVoiceVariant.Discard -> OnVoice.Discard(recording = RecordingIdOfVoice(from.recording()))
        FlatOnVoiceVariant.Use -> OnVoice.Use(recording = RecordingIdOfVoice(from.recording()))
        else -> throw BadBytes("OnVoice $variant")
    }

    fun onCall(from: FlatOnCall): OnCall = when (val variant = from.variant()) {
        FlatOnCallVariant.Begin -> OnCall.Begin(fonso = FonsoId(from.fonso()), language = from.language())
        FlatOnCallVariant.Agree -> OnCall.Agree(text = from.text())
        FlatOnCallVariant.Decline -> OnCall.Decline(text = from.text())
        FlatOnCallVariant.NotNow -> OnCall.NotNow
        FlatOnCallVariant.HangUp -> OnCall.HangUp
        FlatOnCallVariant.Mute -> OnCall.Mute(on = from.on())
        FlatOnCallVariant.Resume -> OnCall.Resume
        FlatOnCallVariant.Camera -> OnCall.Camera(on = from.on())
        FlatOnCallVariant.TurnCamera -> OnCall.TurnCamera
        FlatOnCallVariant.Close -> OnCall.Close
        else -> throw BadBytes("OnCall $variant")
    }

    fun onJoining(from: FlatOnJoining): OnJoining = when (val variant = from.variant()) {
        FlatOnJoiningVariant.SignIn -> OnJoining.SignIn(way = all.join.inJoinSignInWith(from.way(onJoiningSignInWay)))
        FlatOnJoiningVariant.SecondAccount -> OnJoining.SecondAccount
        FlatOnJoiningVariant.EnterCode -> OnJoining.EnterCode(code = SecretOfJoin(from.code()))
        FlatOnJoiningVariant.SendAgain -> OnJoining.SendAgain
        FlatOnJoiningVariant.TryAgain -> OnJoining.TryAgain
        FlatOnJoiningVariant.StopWaiting -> OnJoining.StopWaiting
        FlatOnJoiningVariant.Scanned -> OnJoining.Scanned(text = SecretOfJoin(from.text()))
        FlatOnJoiningVariant.PairItToo -> OnJoining.PairItToo
        FlatOnJoiningVariant.Accepted -> OnJoining.Accepted(yes = from.yes())
        FlatOnJoiningVariant.Confirm -> OnJoining.Confirm(computer = ComputerKey(from.computer()))
        FlatOnJoiningVariant.Compared -> OnJoining.Compared(code = from.code(), same = from.same())
        FlatOnJoiningVariant.Stop -> OnJoining.Stop
        FlatOnJoiningVariant.LookAgain -> OnJoining.LookAgain(computer = ComputerKey(from.computer()))
        FlatOnJoiningVariant.Rename -> OnJoining.Rename(name = from.name())
        FlatOnJoiningVariant.AcceptOffer -> OnJoining.AcceptOffer(
            offer = OfferIdOfJoin(from.offer()),
            computers = list(from.computersLength()) { ComputerKey(from.computers(it)) },
        )
        FlatOnJoiningVariant.CloseOffer -> OnJoining.CloseOffer(offer = OfferIdOfJoin(from.offer()))
        FlatOnJoiningVariant.Close -> OnJoining.Close
        FlatOnJoiningVariant.Returned -> OnJoining.Returned(address = SecretOfJoin(from.address()))
        else -> throw BadBytes("OnJoining $variant")
    }

    fun onLeaving(from: FlatOnLeaving): OnLeaving = when (val variant = from.variant()) {
        FlatOnLeavingVariant.Ask -> OnLeaving.Ask
        FlatOnLeavingVariant.Yes -> OnLeaving.Yes
        FlatOnLeavingVariant.Anyway -> OnLeaving.Anyway(review = from.review())
        FlatOnLeavingVariant.Keep -> OnLeaving.Keep
        else -> throw BadBytes("OnLeaving $variant")
    }

    fun onRemoval(from: FlatOnRemoval): OnRemoval = when (val variant = from.variant()) {
        FlatOnRemovalVariant.SeesTheLine -> OnRemoval.SeesTheLine
        FlatOnRemovalVariant.Open -> OnRemoval.Open(number = from.number())
        FlatOnRemovalVariant.Dismiss -> OnRemoval.Dismiss(sheet = all.devices.inDevicesSheet(from.sheet(onRemovalDismissSheet)))
        FlatOnRemovalVariant.Remove -> OnRemoval.Remove(
            displayedActions = all.devices.inDevicesDisplayedActions(from.displayedActions(onRemovalRemoveDisplayedActions)),
        )
        FlatOnRemovalVariant.TryAgain -> OnRemoval.TryAgain(
            displayedActions = all.devices.inDevicesDisplayedActions(from.displayedActions(onRemovalTryAgainDisplayedActions)),
        )
        FlatOnRemovalVariant.Done -> OnRemoval.Done(
            displayedActions = all.devices.inDevicesDisplayedActions(from.displayedActions(onRemovalDoneDisplayedActions)),
        )
        FlatOnRemovalVariant.OpenTheList -> OnRemoval.OpenTheList(
            displayedActions = all.devices.inDevicesDisplayedActions(from.displayedActions(onRemovalOpenTheListDisplayedActions)),
        )
        FlatOnRemovalVariant.OtherConnection -> OnRemoval.OtherConnection(
            displayedActions = all.devices.inDevicesDisplayedActions(from.displayedActions(onRemovalOtherConnectionDisplayedActions)),
            number = from.number(),
        )
        FlatOnRemovalVariant.List -> OnRemoval.List(number = from.number())
        else -> throw BadBytes("OnRemoval $variant")
    }

    fun onAdding(from: FlatOnAdding): OnAdding = when (val variant = from.variant()) {
        FlatOnAddingVariant.Open -> OnAdding.Open(
            camera = from.camera(),
            countries = list(from.countriesLength()) { country(from.countries(onAddingOpenCountries, it)) },
        )
        FlatOnAddingVariant.OpenPending -> OnAdding.OpenPending(life = from.life())
        FlatOnAddingVariant.Shown -> OnAdding.Shown(life = from.life(), removalDrawn = from.removalDrawn())
        FlatOnAddingVariant.Scanned -> OnAdding.Scanned(life = from.life(), text = SecretOfJoin(from.text()))
        FlatOnAddingVariant.Typed -> OnAdding.Typed(life = from.life(), text = SecretOfJoin(from.text()))
        FlatOnAddingVariant.Camera -> OnAdding.Camera(life = from.life(), allowed = from.allowed())
        FlatOnAddingVariant.Press -> OnAdding.Press(life = from.life(), button = from.button())
        FlatOnAddingVariant.Close -> OnAdding.Close(life = from.life())
        else -> throw BadBytes("OnAdding $variant")
    }

    fun country(from: FlatCountry): Country = Country(
        code = from.code(),
        name = from.name(),
    )

    fun answer(from: FlatAnswer): Answer = when (val variant = from.variant()) {
        FlatAnswerVariant.Key -> Answer.Key(key = bytes(from.keyAsByteBuffer()))
        FlatAnswerVariant.Failed -> Answer.Failed
        FlatAnswerVariant.Gone -> Answer.Gone
        FlatAnswerVariant.Checked -> Answer.Checked(
            checked = all.approval.inApprovalChecked(from.checked(answerCheckedChecked)),
        )
        FlatAnswerVariant.SignIn -> Answer.SignIn(
            answer = all.join.inJoinAndroidAnswer(from.answer(answerSignInAnswer)),
        )
        FlatAnswerVariant.Proof -> Answer.Proof(answer = proofAnswer(from.proofAnswer(answerProofProofAnswer)))
        FlatAnswerVariant.Deleted -> Answer.Deleted
        FlatAnswerVariant.Smaller -> Answer.Smaller(
            file = from.file(answerSmallerFile)?.let { all.files.inFilesFile(it) },
        )
        FlatAnswerVariant.ApprovalKey -> Answer.ApprovalKey(
            key = approvalKeyIs(from.approvalKeyKey(answerApprovalKeyApprovalKeyKey)),
        )
        FlatAnswerVariant.Signed -> Answer.Signed(signature = bytes(from.signatureAsByteBuffer()))
        FlatAnswerVariant.Cancelled -> Answer.Cancelled
        FlatAnswerVariant.ForAFeature -> Answer.ForAFeature(end = all.feature.androidEnd(from.end(answerForAFeatureEnd)))
        else -> throw BadBytes("Answer $variant")
    }

    fun proofAnswer(from: FlatProofAnswer): ProofAnswer = when (val variant = from.variant()) {
        FlatProofAnswerVariant.Signature -> ProofAnswer.Signature(signature = bytes(from.signatureAsByteBuffer()))
        FlatProofAnswerVariant.Chain -> ProofAnswer.Chain(
            certificates = list(from.certificatesLength()) { bytes(from.certificates(proofAnswerChainCertificates, it).bytesAsByteBuffer()) },
        )
        else -> throw BadBytes("ProofAnswer $variant")
    }

    fun approvalKeyIs(from: FlatApprovalKeyIs): ApprovalKeyIs = when (val variant = from.variant()) {
        FlatApprovalKeyIsVariant.There -> ApprovalKeyIs.There(
            key = bytes(from.keyAsByteBuffer()),
            chain = list(from.chainLength()) { bytes(from.chain(approvalKeyIsThereChain, it).bytesAsByteBuffer()) },
        )
        FlatApprovalKeyIsVariant.Missing -> ApprovalKeyIs.Missing
        FlatApprovalKeyIsVariant.NoScreenLock -> ApprovalKeyIs.NoScreenLock
        FlatApprovalKeyIsVariant.NoFinger -> ApprovalKeyIs.NoFinger
        FlatApprovalKeyIsVariant.NoSensor -> ApprovalKeyIs.NoSensor
        else -> throw BadBytes("ApprovalKeyIs $variant")
    }

    fun layout(from: FlatLayout): Layout = when (val variant = from.variant()) {
        FlatLayoutVariant.One -> Layout.One
        FlatLayoutVariant.Desk -> Layout.Desk(atChat = from.atChat())
        else -> throw BadBytes("Layout $variant")
    }

    fun phoneSpeech(from: FlatPhoneSpeech): PhoneSpeech = PhoneSpeech(
        check = if (from.hasCheck()) approvalCheck(from.check()) else null,
    )

    fun approvalCheck(number: Int): ApprovalCheck = ApprovalCheck.entries[number]

    fun contentReport(from: FlatContentReport): ContentReport = ContentReport(
        id = from.id(),
        reason = reportReason(from.reason()),
        words = from.words(),
        note = from.note(),
    )

    fun reportReason(number: Int): ReportReason = ReportReason.entries[number]

    fun signal(from: FlatSignal): Signal = when (val variant = from.variant()) {
        FlatSignalVariant.Front -> Signal.Front(onScreen = list(from.onScreenLength()) { from.onScreen(it) })
        FlatSignalVariant.Back -> Signal.Back
        FlatSignalVariant.Network -> Signal.Network(
            network = from.network(signalNetworkNetwork)?.let { phoneNetwork(it) },
        )
        FlatSignalVariant.Metered -> Signal.Metered(isMetered = from.isMetered())
        FlatSignalVariant.TimeChanged -> Signal.TimeChanged
        FlatSignalVariant.AppLanguage -> Signal.AppLanguage(code = from.code())
        FlatSignalVariant.LocalNetwork -> Signal.LocalNetwork(isAllowed = from.isAllowed())
        FlatSignalVariant.Alerts -> Signal.Alerts(how = alertsAre(from.how(signalAlertsHow)))
        FlatSignalVariant.AccountAlert -> Signal.AccountAlert
        FlatSignalVariant.AdditionAlert -> Signal.AdditionAlert
        FlatSignalVariant.ReviewAlert -> Signal.ReviewAlert(review = ReviewIdOfNotes(from.review()))
        FlatSignalVariant.WorkEnds -> Signal.WorkEnds
        FlatSignalVariant.LowMemory -> Signal.LowMemory
        FlatSignalVariant.Locked -> Signal.Locked
        FlatSignalVariant.Unlocked -> Signal.Unlocked
        FlatSignalVariant.Sizes -> Signal.Sizes(sizes = all.pictures.sizes(from.sizes(signalSizesSizes)))
        FlatSignalVariant.PictureGone -> Signal.PictureGone(file = from.file())
        FlatSignalVariant.DocumentGone -> Signal.DocumentGone(name = from.name())
        FlatSignalVariant.Call -> Signal.Call(report = callReport(from.report(signalCallReport)))
        else -> throw BadBytes("Signal $variant")
    }

    fun alertsAre(from: FlatAlertsAre): AlertsAre = when (val variant = from.variant()) {
        FlatAlertsAreVariant.Address -> AlertsAre.Address(address = PushAddress(from.address()))
        FlatAlertsAreVariant.NotAllowed -> AlertsAre.NotAllowed
        FlatAlertsAreVariant.NotAvailable -> AlertsAre.NotAvailable
        else -> throw BadBytes("AlertsAre $variant")
    }

    fun callReport(from: FlatCallReport): CallReport = when (val variant = from.variant()) {
        FlatCallReportVariant.Shown -> CallReport.Shown(on = from.on())
        FlatCallReportVariant.Ready -> CallReport.Ready(call = callNumber(from.call(callReportReadyCall)))
        FlatCallReportVariant.NotReady -> CallReport.NotReady(
            call = callNumber(from.call(callReportNotReadyCall)),
            hindrance = all.call.inCallHindrance(from.hindrance()),
        )
        FlatCallReportVariant.Offer -> CallReport.Offer(
            call = callNumber(from.call(callReportOfferCall)),
            sdp = from.sdp()?.let { SdpOfCall(it) },
        )
        FlatCallReportVariant.Active -> CallReport.Active(call = callNumber(from.call(callReportActiveCall)))
        FlatCallReportVariant.OnHold -> CallReport.OnHold(call = callNumber(from.call(callReportOnHoldCall)))
        FlatCallReportVariant.Lost -> CallReport.Lost(call = callNumber(from.call(callReportLostCall)))
        FlatCallReportVariant.SoundFailed -> CallReport.SoundFailed(call = callNumber(from.call(callReportSoundFailedCall)))
        FlatCallReportVariant.Provider -> CallReport.Provider(
            call = callNumber(from.call(callReportProviderCall)),
            message = MessageOfCall(bytes(from.messageAsByteBuffer())),
        )
        FlatCallReportVariant.Closed -> CallReport.Closed(close = CloseIdOfCall(from.close()))
        FlatCallReportVariant.Told -> CallReport.Told(say = SayIdOfCall(from.say()))
        FlatCallReportVariant.Heard -> CallReport.Heard(
            call = callNumber(from.call(callReportHeardCall)),
            side = all.call.inCallSide(from.side()),
        )
        FlatCallReportVariant.CameraOn -> CallReport.CameraOn(camera = CameraIdOfCall(from.camera()))
        FlatCallReportVariant.CameraOff -> CallReport.CameraOff(
            camera = CameraIdOfCall(from.camera()),
            why = all.call.inCallCameraTrouble(from.why()),
        )
        FlatCallReportVariant.Mute -> CallReport.Mute(call = callNumber(from.call(callReportMuteCall)), on = from.on())
        FlatCallReportVariant.HangUp -> CallReport.HangUp(call = callNumber(from.call(callReportHangUpCall)))
        else -> throw BadBytes("CallReport $variant")
    }
}
