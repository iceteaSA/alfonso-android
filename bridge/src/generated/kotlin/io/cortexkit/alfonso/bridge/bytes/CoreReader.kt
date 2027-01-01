// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.AboutPermission
import io.cortexkit.alfonso.bridge.AccountComputers
import io.cortexkit.alfonso.bridge.AccountFacts
import io.cortexkit.alfonso.bridge.AccountRow
import io.cortexkit.alfonso.bridge.AccountTrouble
import io.cortexkit.alfonso.bridge.AddingButton
import io.cortexkit.alfonso.bridge.AddingDestination
import io.cortexkit.alfonso.bridge.AddingFacts
import io.cortexkit.alfonso.bridge.AddingMark
import io.cortexkit.alfonso.bridge.AddingPage
import io.cortexkit.alfonso.bridge.AddingPrompt
import io.cortexkit.alfonso.bridge.AlsoEnding
import io.cortexkit.alfonso.bridge.AlsoEndingWords
import io.cortexkit.alfonso.bridge.AlsoEnds
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.Ask
import io.cortexkit.alfonso.bridge.AskingWords
import io.cortexkit.alfonso.bridge.Batch
import io.cortexkit.alfonso.bridge.Became
import io.cortexkit.alfonso.bridge.BeforeAdding
import io.cortexkit.alfonso.bridge.Beginning
import io.cortexkit.alfonso.bridge.CallConsent
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallOrder
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.CallsFacts
import io.cortexkit.alfonso.bridge.CardPrompt
import io.cortexkit.alfonso.bridge.Change
import io.cortexkit.alfonso.bridge.ChatLinks
import io.cortexkit.alfonso.bridge.ChoiceWords
import io.cortexkit.alfonso.bridge.Closed
import io.cortexkit.alfonso.bridge.CommandsFacts
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ConfirmAllWords
import io.cortexkit.alfonso.bridge.ConfirmWords
import io.cortexkit.alfonso.bridge.Content
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.DepartureWork
import io.cortexkit.alfonso.bridge.DocumentNews
import io.cortexkit.alfonso.bridge.DocumentText
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.EndsWithChoice
import io.cortexkit.alfonso.bridge.FieldFacts
import io.cortexkit.alfonso.bridge.FieldInRoom
import io.cortexkit.alfonso.bridge.FieldsFacts
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Given
import io.cortexkit.alfonso.bridge.HolderPageWords
import io.cortexkit.alfonso.bridge.HolderWords
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.InField
import io.cortexkit.alfonso.bridge.InShare
import io.cortexkit.alfonso.bridge.InsteadWords
import io.cortexkit.alfonso.bridge.KeysReminder
import io.cortexkit.alfonso.bridge.KeysToChange
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.bridge.Leaves
import io.cortexkit.alfonso.bridge.LeavingFacts
import io.cortexkit.alfonso.bridge.LeavingStep
import io.cortexkit.alfonso.bridge.LeftOutWords
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.LinkedHeading
import io.cortexkit.alfonso.bridge.ListChange
import io.cortexkit.alfonso.bridge.ListWords
import io.cortexkit.alfonso.bridge.LostAnswer
import io.cortexkit.alfonso.bridge.LostChange
import io.cortexkit.alfonso.bridge.LostDraft
import io.cortexkit.alfonso.bridge.LostMessage
import io.cortexkit.alfonso.bridge.LostNotes
import io.cortexkit.alfonso.bridge.LostPost
import io.cortexkit.alfonso.bridge.MayHaveRun
import io.cortexkit.alfonso.bridge.NeedsRow
import io.cortexkit.alfonso.bridge.Next
import io.cortexkit.alfonso.bridge.NoteRow
import io.cortexkit.alfonso.bridge.NotesAbout
import io.cortexkit.alfonso.bridge.NotesNews
import io.cortexkit.alfonso.bridge.Offers
import io.cortexkit.alfonso.bridge.OpenVersion
import io.cortexkit.alfonso.bridge.OpenedNotes
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.PartWords
import io.cortexkit.alfonso.bridge.PendingAddRemoval
import io.cortexkit.alfonso.bridge.PermissionLines
import io.cortexkit.alfonso.bridge.PermissionTrouble
import io.cortexkit.alfonso.bridge.PermissionWarning
import io.cortexkit.alfonso.bridge.PermissionWords
import io.cortexkit.alfonso.bridge.PermissionsFacts
import io.cortexkit.alfonso.bridge.PermissionsFound
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.PermissionsWords
import io.cortexkit.alfonso.bridge.PictureShows
import io.cortexkit.alfonso.bridge.PostLinks
import io.cortexkit.alfonso.bridge.ProblemWords
import io.cortexkit.alfonso.bridge.Prompt
import io.cortexkit.alfonso.bridge.Question
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.QuestionWords
import io.cortexkit.alfonso.bridge.RecordFacts
import io.cortexkit.alfonso.bridge.RecordText
import io.cortexkit.alfonso.bridge.RecorderOrder
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.RemovalFacts
import io.cortexkit.alfonso.bridge.RemovalOffer
import io.cortexkit.alfonso.bridge.Reply
import io.cortexkit.alfonso.bridge.ReportStatus
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.RoomLine
import io.cortexkit.alfonso.bridge.RoomLinks
import io.cortexkit.alfonso.bridge.RoomsFacts
import io.cortexkit.alfonso.bridge.RowPictures
import io.cortexkit.alfonso.bridge.SearchGapWords
import io.cortexkit.alfonso.bridge.SearchNews
import io.cortexkit.alfonso.bridge.SentShare
import io.cortexkit.alfonso.bridge.SetupRequest
import io.cortexkit.alfonso.bridge.ShareFacts
import io.cortexkit.alfonso.bridge.ShareTo
import io.cortexkit.alfonso.bridge.SheetWords
import io.cortexkit.alfonso.bridge.Shortcut
import io.cortexkit.alfonso.bridge.SignedOut
import io.cortexkit.alfonso.bridge.SmallerPhoto
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.StateWords
import io.cortexkit.alfonso.bridge.StepNews
import io.cortexkit.alfonso.bridge.StoppedWords
import io.cortexkit.alfonso.bridge.StorageFacts
import io.cortexkit.alfonso.bridge.StorageLine
import io.cortexkit.alfonso.bridge.StorageRow
import io.cortexkit.alfonso.bridge.TextColors
import io.cortexkit.alfonso.bridge.TextIs
import io.cortexkit.alfonso.bridge.TextLines
import io.cortexkit.alfonso.bridge.TextRows
import io.cortexkit.alfonso.bridge.TextStands
import io.cortexkit.alfonso.bridge.VersionContent
import io.cortexkit.alfonso.bridge.VersionIs
import io.cortexkit.alfonso.bridge.VersionShows
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.Waits
import io.cortexkit.alfonso.bridge.WentBackWords
import io.cortexkit.alfonso.bridge.WhySignedOut
import io.cortexkit.alfonso.bridge.WouldBeLost
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.call.CameraId as CameraIdOfCall
import io.cortexkit.alfonso.bridge.call.CloseId as CloseIdOfCall
import io.cortexkit.alfonso.bridge.call.Message as MessageOfCall
import io.cortexkit.alfonso.bridge.call.SayId as SayIdOfCall
import io.cortexkit.alfonso.bridge.call.Sdp as SdpOfCall
import io.cortexkit.alfonso.bridge.flat.AboutPermission as FlatAboutPermission
import io.cortexkit.alfonso.bridge.flat.AboutPermissionVariant as FlatAboutPermissionVariant
import io.cortexkit.alfonso.bridge.flat.AccountComputers as FlatAccountComputers
import io.cortexkit.alfonso.bridge.flat.AccountFacts as FlatAccountFacts
import io.cortexkit.alfonso.bridge.flat.AccountRow as FlatAccountRow
import io.cortexkit.alfonso.bridge.flat.AccountTrouble as FlatAccountTrouble
import io.cortexkit.alfonso.bridge.flat.AccountTroubleVariant as FlatAccountTroubleVariant
import io.cortexkit.alfonso.bridge.flat.AddingButton as FlatAddingButton
import io.cortexkit.alfonso.bridge.flat.AddingDestination as FlatAddingDestination
import io.cortexkit.alfonso.bridge.flat.AddingDestinationVariant as FlatAddingDestinationVariant
import io.cortexkit.alfonso.bridge.flat.AddingFacts as FlatAddingFacts
import io.cortexkit.alfonso.bridge.flat.AddingMark as FlatAddingMark
import io.cortexkit.alfonso.bridge.flat.AddingPage as FlatAddingPage
import io.cortexkit.alfonso.bridge.flat.AddingPrompt as FlatAddingPrompt
import io.cortexkit.alfonso.bridge.flat.AllTold as FlatAllTold
import io.cortexkit.alfonso.bridge.flat.AlsoEnding as FlatAlsoEnding
import io.cortexkit.alfonso.bridge.flat.AlsoEndingWords as FlatAlsoEndingWords
import io.cortexkit.alfonso.bridge.flat.AlsoEndingWordsVariant as FlatAlsoEndingWordsVariant
import io.cortexkit.alfonso.bridge.flat.AlsoEnds as FlatAlsoEnds
import io.cortexkit.alfonso.bridge.flat.AppFacts as FlatAppFacts
import io.cortexkit.alfonso.bridge.flat.ApprovalKey as FlatApprovalKey
import io.cortexkit.alfonso.bridge.flat.Ask as FlatAsk
import io.cortexkit.alfonso.bridge.flat.AskAndroid as FlatAskAndroid
import io.cortexkit.alfonso.bridge.flat.AskVariant as FlatAskVariant
import io.cortexkit.alfonso.bridge.flat.AskingWords as FlatAskingWords
import io.cortexkit.alfonso.bridge.flat.AskingWordsVariant as FlatAskingWordsVariant
import io.cortexkit.alfonso.bridge.flat.Batch as FlatBatch
import io.cortexkit.alfonso.bridge.flat.Became as FlatBecame
import io.cortexkit.alfonso.bridge.flat.BecameVariant as FlatBecameVariant
import io.cortexkit.alfonso.bridge.flat.BeforeAdding as FlatBeforeAdding
import io.cortexkit.alfonso.bridge.flat.BellFacts as FlatBellFacts
import io.cortexkit.alfonso.bridge.flat.CallConsent as FlatCallConsent
import io.cortexkit.alfonso.bridge.flat.CallNumber as FlatCallNumber
import io.cortexkit.alfonso.bridge.flat.CallOrder as FlatCallOrder
import io.cortexkit.alfonso.bridge.flat.CallOrderVariant as FlatCallOrderVariant
import io.cortexkit.alfonso.bridge.flat.CallPage as FlatCallPage
import io.cortexkit.alfonso.bridge.flat.CallsFacts as FlatCallsFacts
import io.cortexkit.alfonso.bridge.flat.ChatLinks as FlatChatLinks
import io.cortexkit.alfonso.bridge.flat.CheckFor as FlatCheckFor
import io.cortexkit.alfonso.bridge.flat.ChoiceWords as FlatChoiceWords
import io.cortexkit.alfonso.bridge.flat.CommandsFacts as FlatCommandsFacts
import io.cortexkit.alfonso.bridge.flat.ComputerName as FlatComputerName
import io.cortexkit.alfonso.bridge.flat.ConfirmAllWords as FlatConfirmAllWords
import io.cortexkit.alfonso.bridge.flat.ConfirmWords as FlatConfirmWords
import io.cortexkit.alfonso.bridge.flat.Content as FlatContent
import io.cortexkit.alfonso.bridge.flat.ContentVariant as FlatContentVariant
import io.cortexkit.alfonso.bridge.flat.CopyIs as FlatCopyIs
import io.cortexkit.alfonso.bridge.flat.CopyIsVariant as FlatCopyIsVariant
import io.cortexkit.alfonso.bridge.flat.DetailsNews as FlatDetailsNews
import io.cortexkit.alfonso.bridge.flat.DocumentNews as FlatDocumentNews
import io.cortexkit.alfonso.bridge.flat.DocumentText as FlatDocumentText
import io.cortexkit.alfonso.bridge.flat.End as FlatEnd
import io.cortexkit.alfonso.bridge.flat.EndVariant as FlatEndVariant
import io.cortexkit.alfonso.bridge.flat.EndsWithChoice as FlatEndsWithChoice
import io.cortexkit.alfonso.bridge.flat.Face as FlatFace
import io.cortexkit.alfonso.bridge.flat.Field as FlatField
import io.cortexkit.alfonso.bridge.flat.FieldFacts as FlatFieldFacts
import io.cortexkit.alfonso.bridge.flat.FieldInRoom as FlatFieldInRoom
import io.cortexkit.alfonso.bridge.flat.FieldsFacts as FlatFieldsFacts
import io.cortexkit.alfonso.bridge.flat.FilterNews as FlatFilterNews
import io.cortexkit.alfonso.bridge.flat.FonsoNews as FlatFonsoNews
import io.cortexkit.alfonso.bridge.flat.Given as FlatGiven
import io.cortexkit.alfonso.bridge.flat.GivenVariant as FlatGivenVariant
import io.cortexkit.alfonso.bridge.flat.GoTo as FlatGoTo
import io.cortexkit.alfonso.bridge.flat.HolderPageWords as FlatHolderPageWords
import io.cortexkit.alfonso.bridge.flat.HolderWords as FlatHolderWords
import io.cortexkit.alfonso.bridge.flat.HomeFacts as FlatHomeFacts
import io.cortexkit.alfonso.bridge.flat.HomeRow as FlatHomeRow
import io.cortexkit.alfonso.bridge.flat.HomeRowRows as FlatHomeRowRows
import io.cortexkit.alfonso.bridge.flat.HomeRowStep as FlatHomeRowStep
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpagePageWords as FlatInAddcomputerpagePageWords
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageRowKey as FlatInAddcomputerpageRowKey
import io.cortexkit.alfonso.bridge.flat.InAddcomputerpageSays as FlatInAddcomputerpageSays
import io.cortexkit.alfonso.bridge.flat.InAlertsGone as FlatInAlertsGone
import io.cortexkit.alfonso.bridge.flat.InAlertsShow as FlatInAlertsShow
import io.cortexkit.alfonso.bridge.flat.InApprovalCheck as FlatInApprovalCheck
import io.cortexkit.alfonso.bridge.flat.InApprovalNotHere as FlatInApprovalNotHere
import io.cortexkit.alfonso.bridge.flat.InApprovalOpenedText as FlatInApprovalOpenedText
import io.cortexkit.alfonso.bridge.flat.InApprovalPage as FlatInApprovalPage
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCheckWords as FlatInApprovalwordsCheckWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsShown as FlatInApprovalwordsShown
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsVaultHoldWords as FlatInApprovalwordsVaultHoldWords
import io.cortexkit.alfonso.bridge.flat.InCallCameraPage as FlatInCallCameraPage
import io.cortexkit.alfonso.bridge.flat.InCallSaid as FlatInCallSaid
import io.cortexkit.alfonso.bridge.flat.InCallState as FlatInCallState
import io.cortexkit.alfonso.bridge.flat.InCausesParagraph as FlatInCausesParagraph
import io.cortexkit.alfonso.bridge.flat.InCausesQuoted as FlatInCausesQuoted
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble
import io.cortexkit.alfonso.bridge.flat.InChangesDone as FlatInChangesDone
import io.cortexkit.alfonso.bridge.flat.InChangesOwed as FlatInChangesOwed
import io.cortexkit.alfonso.bridge.flat.InChatBatch as FlatInChatBatch
import io.cortexkit.alfonso.bridge.flat.InChatHit as FlatInChatHit
import io.cortexkit.alfonso.bridge.flat.InChatStep as FlatInChatStep
import io.cortexkit.alfonso.bridge.flat.InCommandsPage as FlatInCommandsPage
import io.cortexkit.alfonso.bridge.flat.InDeletionPage as FlatInDeletionPage
import io.cortexkit.alfonso.bridge.flat.InDevicesApprovals as FlatInDevicesApprovals
import io.cortexkit.alfonso.bridge.flat.InDevicesCardId as FlatInDevicesCardId
import io.cortexkit.alfonso.bridge.flat.InDevicesDeletion as FlatInDevicesDeletion
import io.cortexkit.alfonso.bridge.flat.InDevicesPage as FlatInDevicesPage
import io.cortexkit.alfonso.bridge.flat.InDevicesPlace as FlatInDevicesPlace
import io.cortexkit.alfonso.bridge.flat.InDevicesRemovalSheet as FlatInDevicesRemovalSheet
import io.cortexkit.alfonso.bridge.flat.InDevicesSection as FlatInDevicesSection
import io.cortexkit.alfonso.bridge.flat.InDocumentsChat as FlatInDocumentsChat
import io.cortexkit.alfonso.bridge.flat.InDocumentsMarked as FlatInDocumentsMarked
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpening as FlatInDocumentsOpening
import io.cortexkit.alfonso.bridge.flat.InDocumentsOpens as FlatInDocumentsOpens
import io.cortexkit.alfonso.bridge.flat.InDocumentsPage as FlatInDocumentsPage
import io.cortexkit.alfonso.bridge.flat.InDocumentsSmall as FlatInDocumentsSmall
import io.cortexkit.alfonso.bridge.flat.InDocumentsWindow as FlatInDocumentsWindow
import io.cortexkit.alfonso.bridge.flat.InField as FlatInField
import io.cortexkit.alfonso.bridge.flat.InFilesFile as FlatInFilesFile
import io.cortexkit.alfonso.bridge.flat.InFilesLimits as FlatInFilesLimits
import io.cortexkit.alfonso.bridge.flat.InJoinAsk as FlatInJoinAsk
import io.cortexkit.alfonso.bridge.flat.InJoinOfferSheet as FlatInJoinOfferSheet
import io.cortexkit.alfonso.bridge.flat.InJoinPage as FlatInJoinPage
import io.cortexkit.alfonso.bridge.flat.InJoinProof as FlatInJoinProof
import io.cortexkit.alfonso.bridge.flat.InJoinUnfinished as FlatInJoinUnfinished
import io.cortexkit.alfonso.bridge.flat.InNotesBar as FlatInNotesBar
import io.cortexkit.alfonso.bridge.flat.InNotesCannotShow as FlatInNotesCannotShow
import io.cortexkit.alfonso.bridge.flat.InNotesCount as FlatInNotesCount
import io.cortexkit.alfonso.bridge.flat.InNotesDocument as FlatInNotesDocument
import io.cortexkit.alfonso.bridge.flat.InNotesField as FlatInNotesField
import io.cortexkit.alfonso.bridge.flat.InNotesLastCopy as FlatInNotesLastCopy
import io.cortexkit.alfonso.bridge.flat.InNotesNotBegun as FlatInNotesNotBegun
import io.cortexkit.alfonso.bridge.flat.InNotesRow as FlatInNotesRow
import io.cortexkit.alfonso.bridge.flat.InNotesRowWindow as FlatInNotesRowWindow
import io.cortexkit.alfonso.bridge.flat.InNotesVersion as FlatInNotesVersion
import io.cortexkit.alfonso.bridge.flat.InNotesVersionNote as FlatInNotesVersionNote
import io.cortexkit.alfonso.bridge.flat.InOutboxFileTrouble as FlatInOutboxFileTrouble
import io.cortexkit.alfonso.bridge.flat.InOutboxRequestTooLong as FlatInOutboxRequestTooLong
import io.cortexkit.alfonso.bridge.flat.InPermissionsAsking as FlatInPermissionsAsking
import io.cortexkit.alfonso.bridge.flat.InPermissionsFound as FlatInPermissionsFound
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderPage as FlatInPermissionsHolderPage
import io.cortexkit.alfonso.bridge.flat.InPermissionsNote as FlatInPermissionsNote
import io.cortexkit.alfonso.bridge.flat.InPermissionsOtherRow as FlatInPermissionsOtherRow
import io.cortexkit.alfonso.bridge.flat.InPermissionsPage as FlatInPermissionsPage
import io.cortexkit.alfonso.bridge.flat.InPermissionsSaid as FlatInPermissionsSaid
import io.cortexkit.alfonso.bridge.flat.InQuestionField as FlatInQuestionField
import io.cortexkit.alfonso.bridge.flat.InQuestionNoPhoto as FlatInQuestionNoPhoto
import io.cortexkit.alfonso.bridge.flat.InQuestionPage as FlatInQuestionPage
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeyPage as FlatInRemovecomputerKeyPage
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeysLeft as FlatInRemovecomputerKeysLeft
import io.cortexkit.alfonso.bridge.flat.InRoomsRowKey as FlatInRoomsRowKey
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.InShare as FlatInShare
import io.cortexkit.alfonso.bridge.flat.InShellsCopied as FlatInShellsCopied
import io.cortexkit.alfonso.bridge.flat.InShellsStepLines as FlatInShellsStepLines
import io.cortexkit.alfonso.bridge.flat.InVoiceNotBegun as FlatInVoiceNotBegun
import io.cortexkit.alfonso.bridge.flat.InVoiceOffers as FlatInVoiceOffers
import io.cortexkit.alfonso.bridge.flat.InVoiceStrip as FlatInVoiceStrip
import io.cortexkit.alfonso.bridge.flat.InWordsBlock as FlatInWordsBlock
import io.cortexkit.alfonso.bridge.flat.InWordsStyled as FlatInWordsStyled
import io.cortexkit.alfonso.bridge.flat.InWordsStyledText as FlatInWordsStyledText
import io.cortexkit.alfonso.bridge.flat.InWordsTableRow as FlatInWordsTableRow
import io.cortexkit.alfonso.bridge.flat.InWordsTarget as FlatInWordsTarget
import io.cortexkit.alfonso.bridge.flat.InsteadWords as FlatInsteadWords
import io.cortexkit.alfonso.bridge.flat.KeysReminder as FlatKeysReminder
import io.cortexkit.alfonso.bridge.flat.KeysToChange as FlatKeysToChange
import io.cortexkit.alfonso.bridge.flat.Lacks as FlatLacks
import io.cortexkit.alfonso.bridge.flat.Leaves as FlatLeaves
import io.cortexkit.alfonso.bridge.flat.LeavesVariant as FlatLeavesVariant
import io.cortexkit.alfonso.bridge.flat.LeavingFacts as FlatLeavingFacts
import io.cortexkit.alfonso.bridge.flat.LeavingStep as FlatLeavingStep
import io.cortexkit.alfonso.bridge.flat.LeavingStepVariant as FlatLeavingStepVariant
import io.cortexkit.alfonso.bridge.flat.LeftOutWords as FlatLeftOutWords
import io.cortexkit.alfonso.bridge.flat.LineColors as FlatLineColors
import io.cortexkit.alfonso.bridge.flat.LinkIn as FlatLinkIn
import io.cortexkit.alfonso.bridge.flat.LinkInVariant as FlatLinkInVariant
import io.cortexkit.alfonso.bridge.flat.LinkedHeading as FlatLinkedHeading
import io.cortexkit.alfonso.bridge.flat.ListWords as FlatListWords
import io.cortexkit.alfonso.bridge.flat.LostAnswer as FlatLostAnswer
import io.cortexkit.alfonso.bridge.flat.LostChange as FlatLostChange
import io.cortexkit.alfonso.bridge.flat.LostDraft as FlatLostDraft
import io.cortexkit.alfonso.bridge.flat.LostMessage as FlatLostMessage
import io.cortexkit.alfonso.bridge.flat.LostNotes as FlatLostNotes
import io.cortexkit.alfonso.bridge.flat.LostPost as FlatLostPost
import io.cortexkit.alfonso.bridge.flat.MayHaveRun as FlatMayHaveRun
import io.cortexkit.alfonso.bridge.flat.NeedsKey as FlatNeedsKey
import io.cortexkit.alfonso.bridge.flat.NeedsRow as FlatNeedsRow
import io.cortexkit.alfonso.bridge.flat.NeedsRowRows as FlatNeedsRowRows
import io.cortexkit.alfonso.bridge.flat.NeedsRowStep as FlatNeedsRowStep
import io.cortexkit.alfonso.bridge.flat.Next as FlatNext
import io.cortexkit.alfonso.bridge.flat.NoteRow as FlatNoteRow
import io.cortexkit.alfonso.bridge.flat.NotesAbout as FlatNotesAbout
import io.cortexkit.alfonso.bridge.flat.NotesNews as FlatNotesNews
import io.cortexkit.alfonso.bridge.flat.Offers as FlatOffers
import io.cortexkit.alfonso.bridge.flat.OpenVersion as FlatOpenVersion
import io.cortexkit.alfonso.bridge.flat.OpenedNotes as FlatOpenedNotes
import io.cortexkit.alfonso.bridge.flat.OpenedNotesVariant as FlatOpenedNotesVariant
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndI64 as FlatPairOfComputerKeyAndI64
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndInChangesOwed as FlatPairOfComputerKeyAndInChangesOwed
import io.cortexkit.alfonso.bridge.flat.PairOfFonsoIdAndFace as FlatPairOfFonsoIdAndFace
import io.cortexkit.alfonso.bridge.flat.PairOfInNotesDraftIdAndInNotesNotBegun as FlatPairOfInNotesDraftIdAndInNotesNotBegun
import io.cortexkit.alfonso.bridge.flat.PairOfInNotesDraftIdAndInNotesNoteKey as FlatPairOfInNotesDraftIdAndInNotesNoteKey
import io.cortexkit.alfonso.bridge.flat.PairOfInWordsTargetAndInDocumentsOpens as FlatPairOfInWordsTargetAndInDocumentsOpens
import io.cortexkit.alfonso.bridge.flat.PairOfShareToAndBecame as FlatPairOfShareToAndBecame
import io.cortexkit.alfonso.bridge.flat.PairOfU64AndInDevicesPage as FlatPairOfU64AndInDevicesPage
import io.cortexkit.alfonso.bridge.flat.PairedRow as FlatPairedRow
import io.cortexkit.alfonso.bridge.flat.Part as FlatPart
import io.cortexkit.alfonso.bridge.flat.PartWords as FlatPartWords
import io.cortexkit.alfonso.bridge.flat.PendingAddRemoval as FlatPendingAddRemoval
import io.cortexkit.alfonso.bridge.flat.PermissionLines as FlatPermissionLines
import io.cortexkit.alfonso.bridge.flat.PermissionTrouble as FlatPermissionTrouble
import io.cortexkit.alfonso.bridge.flat.PermissionWarning as FlatPermissionWarning
import io.cortexkit.alfonso.bridge.flat.PermissionWords as FlatPermissionWords
import io.cortexkit.alfonso.bridge.flat.PermissionsFacts as FlatPermissionsFacts
import io.cortexkit.alfonso.bridge.flat.PermissionsFound as FlatPermissionsFound
import io.cortexkit.alfonso.bridge.flat.PermissionsShown as FlatPermissionsShown
import io.cortexkit.alfonso.bridge.flat.PermissionsShownVariant as FlatPermissionsShownVariant
import io.cortexkit.alfonso.bridge.flat.PermissionsWords as FlatPermissionsWords
import io.cortexkit.alfonso.bridge.flat.PictureShows as FlatPictureShows
import io.cortexkit.alfonso.bridge.flat.PostLinks as FlatPostLinks
import io.cortexkit.alfonso.bridge.flat.ProblemWords as FlatProblemWords
import io.cortexkit.alfonso.bridge.flat.Prompt as FlatPrompt
import io.cortexkit.alfonso.bridge.flat.PromptVariant as FlatPromptVariant
import io.cortexkit.alfonso.bridge.flat.Question as FlatQuestion
import io.cortexkit.alfonso.bridge.flat.QuestionWords as FlatQuestionWords
import io.cortexkit.alfonso.bridge.flat.Reach as FlatReach
import io.cortexkit.alfonso.bridge.flat.RecordFacts as FlatRecordFacts
import io.cortexkit.alfonso.bridge.flat.RecordText as FlatRecordText
import io.cortexkit.alfonso.bridge.flat.RecorderOrder as FlatRecorderOrder
import io.cortexkit.alfonso.bridge.flat.RecorderOrderVariant as FlatRecorderOrderVariant
import io.cortexkit.alfonso.bridge.flat.Refused as FlatRefused
import io.cortexkit.alfonso.bridge.flat.RefusedVariant as FlatRefusedVariant
import io.cortexkit.alfonso.bridge.flat.RemovalFacts as FlatRemovalFacts
import io.cortexkit.alfonso.bridge.flat.RemovalOffer as FlatRemovalOffer
import io.cortexkit.alfonso.bridge.flat.Reply as FlatReply
import io.cortexkit.alfonso.bridge.flat.RoomLine as FlatRoomLine
import io.cortexkit.alfonso.bridge.flat.RoomLineRows as FlatRoomLineRows
import io.cortexkit.alfonso.bridge.flat.RoomLineStep as FlatRoomLineStep
import io.cortexkit.alfonso.bridge.flat.RoomLinks as FlatRoomLinks
import io.cortexkit.alfonso.bridge.flat.RoomListFacts as FlatRoomListFacts
import io.cortexkit.alfonso.bridge.flat.RoomNews as FlatRoomNews
import io.cortexkit.alfonso.bridge.flat.RoomPost as FlatRoomPost
import io.cortexkit.alfonso.bridge.flat.RoomsFacts as FlatRoomsFacts
import io.cortexkit.alfonso.bridge.flat.RowPictures as FlatRowPictures
import io.cortexkit.alfonso.bridge.flat.SearchGapWords as FlatSearchGapWords
import io.cortexkit.alfonso.bridge.flat.SearchGapWordsVariant as FlatSearchGapWordsVariant
import io.cortexkit.alfonso.bridge.flat.SearchNews as FlatSearchNews
import io.cortexkit.alfonso.bridge.flat.SentShare as FlatSentShare
import io.cortexkit.alfonso.bridge.flat.SetupRequest as FlatSetupRequest
import io.cortexkit.alfonso.bridge.flat.ShareFacts as FlatShareFacts
import io.cortexkit.alfonso.bridge.flat.ShareFonso as FlatShareFonso
import io.cortexkit.alfonso.bridge.flat.ShareRoom as FlatShareRoom
import io.cortexkit.alfonso.bridge.flat.ShareTo as FlatShareTo
import io.cortexkit.alfonso.bridge.flat.ShareToVariant as FlatShareToVariant
import io.cortexkit.alfonso.bridge.flat.SheetWords as FlatSheetWords
import io.cortexkit.alfonso.bridge.flat.Shortcut as FlatShortcut
import io.cortexkit.alfonso.bridge.flat.SignedOut as FlatSignedOut
import io.cortexkit.alfonso.bridge.flat.SmallerPhoto as FlatSmallerPhoto
import io.cortexkit.alfonso.bridge.flat.Stage as FlatStage
import io.cortexkit.alfonso.bridge.flat.StageVariant as FlatStageVariant
import io.cortexkit.alfonso.bridge.flat.StateWords as FlatStateWords
import io.cortexkit.alfonso.bridge.flat.Step as FlatStep
import io.cortexkit.alfonso.bridge.flat.StepNews as FlatStepNews
import io.cortexkit.alfonso.bridge.flat.StoppedWords as FlatStoppedWords
import io.cortexkit.alfonso.bridge.flat.StorageFacts as FlatStorageFacts
import io.cortexkit.alfonso.bridge.flat.StorageLine as FlatStorageLine
import io.cortexkit.alfonso.bridge.flat.TextColors as FlatTextColors
import io.cortexkit.alfonso.bridge.flat.TextColorsVariant as FlatTextColorsVariant
import io.cortexkit.alfonso.bridge.flat.TextIs as FlatTextIs
import io.cortexkit.alfonso.bridge.flat.TextIsVariant as FlatTextIsVariant
import io.cortexkit.alfonso.bridge.flat.TextLines as FlatTextLines
import io.cortexkit.alfonso.bridge.flat.TextRows as FlatTextRows
import io.cortexkit.alfonso.bridge.flat.TextRowsVariant as FlatTextRowsVariant
import io.cortexkit.alfonso.bridge.flat.TextStands as FlatTextStands
import io.cortexkit.alfonso.bridge.flat.TextStandsVariant as FlatTextStandsVariant
import io.cortexkit.alfonso.bridge.flat.VersionContent as FlatVersionContent
import io.cortexkit.alfonso.bridge.flat.VersionIs as FlatVersionIs
import io.cortexkit.alfonso.bridge.flat.VersionIsVariant as FlatVersionIsVariant
import io.cortexkit.alfonso.bridge.flat.View as FlatView
import io.cortexkit.alfonso.bridge.flat.ViewVariant as FlatViewVariant
import io.cortexkit.alfonso.bridge.flat.Waits as FlatWaits
import io.cortexkit.alfonso.bridge.flat.WentBackWords as FlatWentBackWords
import io.cortexkit.alfonso.bridge.flat.WouldBeLost as FlatWouldBeLost
import io.cortexkit.alfonso.bridge.flat.WritingField as FlatWritingField
import io.cortexkit.alfonso.bridge.flat.WritingFieldVariant as FlatWritingFieldVariant
import io.cortexkit.alfonso.bridge.join.Address as AddressOfJoin
import io.cortexkit.alfonso.bridge.notes.DraftId as DraftIdOfNotes
import io.cortexkit.alfonso.bridge.notes.NoteKey as NoteKeyOfNotes
import io.cortexkit.alfonso.bridge.outbox.MessageId as MessageIdOfOutbox
import io.cortexkit.alfonso.bridge.permissions.QuestionId as QuestionIdOfPermissions
import io.cortexkit.alfonso.bridge.permissions.RowKey as RowKeyOfPermissions
import io.cortexkit.alfonso.bridge.voice.RecordingId as RecordingIdOfVoice

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CoreReader(private val all: DownReader) {
    private val accountComputersRows = FlatAccountRow()
    private val accountFactsApprovals = FlatInDevicesApprovals()
    private val accountFactsAsking = FlatInDeletionPage()
    private val accountFactsCard = FlatPairOfU64AndInDevicesPage()
    private val accountFactsDeletion = FlatInDevicesDeletion()
    private val accountFactsSection = FlatInDevicesSection()
    private val accountFactsSetupRequest = FlatSetupRequest()
    private val accountRowName = FlatComputerName()
    private val addingFactsBefore = FlatBeforeAdding()
    private val addingFactsPage = FlatAddingPage()
    private val addingFactsPendingRemoval = FlatPendingAddRemoval()
    private val addingFactsPressContinueWords = FlatInSentencesSentence()
    private val addingFactsWantedRemovals = FlatPendingAddRemoval()
    private val addingMarkKey = FlatInAddcomputerpageRowKey()
    private val addingMarkStatus = FlatInAddcomputerpageSays()
    private val addingPageLater = FlatInAddcomputerpagePageWords()
    private val addingPageMain = FlatAddingButton()
    private val addingPageMarks = FlatAddingMark()
    private val addingPageSecond = FlatAddingButton()
    private val addingPageWords = FlatInAddcomputerpagePageWords()
    private val addingPromptLine = FlatInSentencesSentence()
    private val addingPromptTitle = FlatInSentencesSentence()
    private val alsoEndingPlaces = FlatInSentencesSentence()
    private val alsoEndingWords = FlatAlsoEndingWords()
    private val alsoEndingWordsOursParagraphs = FlatInCausesParagraph()
    private val alsoEndsChoices = FlatEndsWithChoice()
    private val alsoEndsHeading = FlatInSentencesSentence()
    private val appFactsAccountComputers = FlatAccountComputers()
    private val appFactsAccountTrouble = FlatAccountTrouble()
    private val appFactsAdding = FlatAddingFacts()
    private val appFactsComputers = FlatPairedRow()
    private val appFactsDone = FlatPairOfComputerKeyAndInChangesOwed()
    private val appFactsJoining = FlatInJoinPage()
    private val appFactsLacks = FlatLacks()
    private val appFactsLeaving = FlatLeavingFacts()
    private val appFactsOffer = FlatInJoinOfferSheet()
    private val appFactsRemoval = FlatRemovalFacts()
    private val appFactsSettled = FlatNeedsKey()
    private val appFactsSignedOut = FlatSignedOut()
    private val appFactsStage = FlatStage()
    private val appFactsTold = FlatAllTold()
    private val appFactsUnfinished = FlatInJoinUnfinished()
    private val appFactsUntold = FlatMayHaveRun()
    private val appFactsWaits = FlatWaits()
    private val askCheckAddingAddingPrompt = FlatAddingPrompt()
    private val askCheckCheck = FlatInApprovalCheck()
    private val askCheckForCheckFor = FlatCheckFor()
    private val askCheckWords = FlatInApprovalwordsCheckWords()
    private val askForAFeatureWhat = FlatAskAndroid()
    private val askMakeSmallerPhoto = FlatSmallerPhoto()
    private val askSignApprovalSignApprovalWhat = FlatPrompt()
    private val askSignApprovalSignApprovalWords = FlatInApprovalwordsCheckWords()
    private val askSignInAsk = FlatInJoinAsk()
    private val askingWordsInsteadInsteadWords = FlatInsteadWords()
    private val askingWordsQuestionWords = FlatQuestionWords()
    private val askingWordsSheetSheetWords = FlatSheetWords()
    private val batchContent = FlatContent()
    private val batchView = FlatView()
    private val becameLaterComputer = FlatComputerName()
    private val becameRefusedWhy = FlatInSentencesSentence()
    private val beforeAddingAddPhone = FlatInSentencesSentence()
    private val beforeAddingButton = FlatInSentencesSentence()
    private val beforeAddingComputers = FlatInSentencesSentence()
    private val beforeAddingText = FlatInSentencesSentence()
    private val callConsentCall = FlatCallNumber()
    private val callOrderActivateActivateCall = FlatCallNumber()
    private val callOrderCloseCloseCall = FlatCallNumber()
    private val callOrderConnectConnectCall = FlatCallNumber()
    private val callOrderFarewellFarewellCall = FlatCallNumber()
    private val callOrderGateCall = FlatCallNumber()
    private val callOrderHangUpHangUpCall = FlatCallNumber()
    private val callOrderMakeOfferMakeOfferCall = FlatCallNumber()
    private val callOrderPreparePrepareCall = FlatCallNumber()
    private val callOrderSaySayCall = FlatCallNumber()
    private val callOrderStartCameraStartCameraCall = FlatCallNumber()
    private val callOrderStopCameraStopCameraCall = FlatCallNumber()
    private val callPageCall = FlatCallNumber()
    private val callPageCamera = FlatInCallCameraPage()
    private val callPageCard = FlatApprovalKey()
    private val callPageFace = FlatFace()
    private val callPageSaid = FlatInCallSaid()
    private val callPageState = FlatInCallState()
    private val callPageTrouble = FlatInCausesTrouble()
    private val callsFactsAsks = FlatCallConsent()
    private val callsFactsCall = FlatCallPage()
    private val chatLinksChat = FlatInDocumentsChat()
    private val chatLinksLinks = FlatPairOfInWordsTargetAndInDocumentsOpens()
    private val choiceWordsButton = FlatInSentencesSentence()
    private val choiceWordsText = FlatInSentencesSentence()
    private val choiceWordsTitle = FlatInSentencesSentence()
    private val commandsFactsPage = FlatInCommandsPage()
    private val confirmAllWordsButton = FlatInSentencesSentence()
    private val confirmAllWordsCount = FlatInSentencesSentence()
    private val confirmAllWordsTitle = FlatInSentencesSentence()
    private val confirmWordsButton = FlatInSentencesSentence()
    private val confirmWordsWaits = FlatInSentencesSentence()
    private val contentAccountAccountFacts = FlatAccountFacts()
    private val contentAppFacts = FlatAppFacts()
    private val contentApprovalApprovalPage = FlatInApprovalPage()
    private val contentApprovalFace = FlatFace()
    private val contentApprovalOpened = FlatApprovalKey()
    private val contentApprovalText = FlatInApprovalOpenedText()
    private val contentApprovalVaultHold = FlatInApprovalwordsVaultHoldWords()
    private val contentApprovalWords = FlatInApprovalwordsShown()
    private val contentBellBellFacts = FlatBellFacts()
    private val contentBellBellRows = FlatNeedsRowRows()
    private val contentCallsCallsFacts = FlatCallsFacts()
    private val contentChatBatch = FlatInChatBatch()
    private val contentChatFacesFaces = FlatPairOfFonsoIdAndFace()
    private val contentChatLinksChatLinksLinks = FlatChatLinks()
    private val contentChatPicturesChatPicturesRows = FlatRowPictures()
    private val contentCommandsCommandsFacts = FlatCommandsFacts()
    private val contentDetailsDetailsNews = FlatDetailsNews()
    private val contentDocumentDocumentNews = FlatDocumentNews()
    private val contentFieldsFieldsFacts = FlatFieldsFacts()
    private val contentFilterNews = FlatFilterNews()
    private val contentFonsoFonsoNews = FlatFonsoNews()
    private val contentHomeHomeFacts = FlatHomeFacts()
    private val contentHomeRows = FlatHomeRowRows()
    private val contentNotesNotesNews = FlatNotesNews()
    private val contentPermissionsPermissionsFacts = FlatPermissionsFacts()
    private val contentQuestionPage = FlatInQuestionPage()
    private val contentRecordRecordFacts = FlatRecordFacts()
    private val contentRoomLinksLinks = FlatRoomLinks()
    private val contentRoomRoomNews = FlatRoomNews()
    private val contentRoomsPosts = FlatRoomsFacts()
    private val contentRoomsRooms = FlatRoomLineRows()
    private val contentRoomsRoomsFacts = FlatRoomListFacts()
    private val contentSearchSearchNews = FlatSearchNews()
    private val contentShareShareFacts = FlatShareFacts()
    private val contentShortcutsShortcuts = FlatShortcut()
    private val contentStepStepNews = FlatStepNews()
    private val contentStorageStorageFacts = FlatStorageFacts()
    private val contentVersionVersionPage = FlatVersionContent()
    private val documentNewsCopied = FlatInShellsCopied()
    private val documentNewsCopy = FlatCopyIs()
    private val documentNewsOffers = FlatOffers()
    private val documentNewsPage = FlatInDocumentsPage()
    private val documentNewsText = FlatDocumentText()
    private val documentTextColors = FlatTextColors()
    private val documentTextIsIt = FlatTextStands()
    private val documentTextRows = FlatTextRows()
    private val endDidDone = FlatInChangesDone()
    private val endDraftDraft = FlatInField()
    private val endRefusedWhy = FlatRefused()
    private val endStagedShare = FlatInShare()
    private val endsWithChoiceEnds = FlatAlsoEnding()
    private val fieldFactsField = FlatWritingField()
    private val fieldFactsInRoom = FlatFieldInRoom()
    private val fieldFactsOffers = FlatInVoiceOffers()
    private val fieldFactsRecordingComputer = FlatComputerName()
    private val fieldFactsStrip = FlatInVoiceStrip()
    private val fieldFactsTrouble = FlatInCausesTrouble()
    private val fieldsFactsFields = FlatFieldFacts()
    private val givenAddingPlaceDestination = FlatAddingDestination()
    private val givenAlertShow = FlatInAlertsShow()
    private val givenBatchBatch = FlatBatch()
    private val givenCallCallOrder = FlatCallOrder()
    private val givenGoToGoTo = FlatGoTo()
    private val givenQuestionQuestion = FlatQuestion()
    private val givenRecorderOrder = FlatRecorderOrder()
    private val givenReplyReply = FlatReply()
    private val givenShowPlace = FlatInDevicesPlace()
    private val givenTakeAwayGone = FlatInAlertsGone()
    private val holderPageWordsConfirmAll = FlatConfirmAllWords()
    private val holderPageWordsEmpty = FlatInSentencesSentence()
    private val holderPageWordsHolder = FlatHolderWords()
    private val holderWordsCount = FlatInSentencesSentence()
    private val holderWordsNote = FlatInSentencesSentence()
    private val holderWordsTitle = FlatInSentencesSentence()
    private val homeRowRowsRow = FlatHomeRow()
    private val homeRowRowsStep = FlatHomeRowStep()
    private val inFieldFiles = FlatInFilesFile()
    private val inFieldTakes = FlatInFilesLimits()
    private val inFieldTrouble = FlatInOutboxFileTrouble()
    private val inShareFiles = FlatInFilesFile()
    private val insteadWordsLeftOut = FlatLeftOutWords()
    private val insteadWordsTitle = FlatInSentencesSentence()
    private val keysReminderWords = FlatInRemovecomputerKeysLeft()
    private val keysToChangeWords = FlatInRemovecomputerKeyPage()
    private val leavingFactsLost = FlatWouldBeLost()
    private val leavingFactsStep = FlatLeavingStep()
    private val leavingFactsWhat = FlatLeaves()
    private val leftOutWordsName = FlatInSentencesSentence()
    private val leftOutWordsReason = FlatInSentencesSentence()
    private val linkInChatChat = FlatInDocumentsChat()
    private val linkedHeadingHeading = FlatInSentencesSentence()
    private val listWordsChecked = FlatInSentencesSentence()
    private val listWordsEmpty = FlatInSentencesSentence()
    private val listWordsFonsos = FlatInSentencesSentence()
    private val listWordsHolders = FlatHolderWords()
    private val listWordsIntro = FlatInSentencesSentence()
    private val listWordsOthers = FlatInSentencesSentence()
    private val listWordsSearch = FlatInSentencesSentence()
    private val listWordsTitle = FlatInSentencesSentence()
    private val listWordsWentBack = FlatWentBackWords()
    private val lostDraftField = FlatField()
    private val lostNotesDocument = FlatInNotesDocument()
    private val lostNotesDrafts = FlatInNotesCount()
    private val lostNotesOnTheirWay = FlatInNotesCount()
    private val needsRowRowsAfter = FlatNeedsKey()
    private val needsRowRowsKey = FlatNeedsKey()
    private val needsRowRowsRow = FlatNeedsRow()
    private val needsRowRowsStep = FlatNeedsRowStep()
    private val nextGiven = FlatGiven()
    private val noteRowRow = FlatInNotesRow()
    private val noteRowTint = FlatInDocumentsMarked()
    private val notesAboutBegun = FlatPairOfInNotesDraftIdAndInNotesNoteKey()
    private val notesAboutLastCopy = FlatInNotesLastCopy()
    private val notesAboutNotBegun = FlatPairOfInNotesDraftIdAndInNotesNotBegun()
    private val notesAboutText = FlatTextIs()
    private val notesNewsAbout = FlatNotesAbout()
    private val notesNewsBar = FlatInNotesBar()
    private val notesNewsOpened = FlatOpenedNotes()
    private val notesNewsRows = FlatNoteRow()
    private val notesNewsVersions = FlatInNotesVersion()
    private val openVersionState = FlatVersionIs()
    private val openVersionVersion = FlatInNotesVersion()
    private val openedNotesOnDocument = FlatInNotesDocument()
    private val pairOfComputerKeyAndInChangesOwedSecond = FlatInChangesOwed()
    private val pairOfFonsoIdAndFaceSecond = FlatFace()
    private val pairOfInNotesDraftIdAndInNotesNotBegunSecond = FlatInNotesNotBegun()
    private val pairOfInWordsTargetAndInDocumentsOpensFirst = FlatInWordsTarget()
    private val pairOfInWordsTargetAndInDocumentsOpensSecond = FlatInDocumentsOpens()
    private val pairOfShareToAndBecameFirst = FlatShareTo()
    private val pairOfShareToAndBecameSecond = FlatBecame()
    private val pairOfU64AndInDevicesPageSecond = FlatInDevicesPage()
    private val pairedRowName = FlatComputerName()
    private val pairedRowProof = FlatInJoinProof()
    private val pairedRowReach = FlatReach()
    private val partWordsReach = FlatInSentencesSentence()
    private val pendingAddRemovalWords = FlatInSentencesSentence()
    private val permissionLinesText = FlatInSentencesSentence()
    private val permissionLinesTitle = FlatInSentencesSentence()
    private val permissionTroubleAbout = FlatAboutPermission()
    private val permissionTroubleTrouble = FlatInCausesTrouble()
    private val permissionWarningHeading = FlatInSentencesSentence()
    private val permissionWarningReasons = FlatInCausesTrouble()
    private val permissionWarningText = FlatInSentencesSentence()
    private val permissionWordsAlso = FlatInSentencesSentence()
    private val permissionWordsButton = FlatInSentencesSentence()
    private val permissionWordsConfirms = FlatConfirmWords()
    private val permissionWordsDoesntCount = FlatInSentencesSentence()
    private val permissionWordsLeft = FlatInSentencesSentence()
    private val permissionWordsMail = FlatInSentencesSentence()
    private val permissionWordsMark = FlatInSentencesSentence()
    private val permissionWordsMethods = FlatInSentencesSentence()
    private val permissionWordsOld = FlatInSentencesSentence()
    private val permissionWordsOnComputer = FlatInSentencesSentence()
    private val permissionWordsProblems = FlatProblemWords()
    private val permissionWordsReach = FlatInSentencesSentence()
    private val permissionWordsStates = FlatStateWords()
    private val permissionWordsStopped = FlatStoppedWords()
    private val permissionWordsWorker = FlatInSentencesSentence()
    private val permissionsFactsAlsoEnds = FlatAlsoEnds()
    private val permissionsFactsAsking = FlatInPermissionsAsking()
    private val permissionsFactsCannotSign = FlatInApprovalNotHere()
    private val permissionsFactsHeadings = FlatLinkedHeading()
    private val permissionsFactsShown = FlatPermissionsShown()
    private val permissionsFactsTroubles = FlatPermissionTrouble()
    private val permissionsFactsWarnings = FlatPermissionWarning()
    private val permissionsFactsWords = FlatPermissionsWords()
    private val permissionsFoundFound = FlatInPermissionsFound()
    private val permissionsFoundNotes = FlatInPermissionsNote()
    private val permissionsFoundSaid = FlatInPermissionsSaid()
    private val permissionsShownHolderHolderPage = FlatInPermissionsHolderPage()
    private val permissionsShownHoldersPage = FlatInPermissionsPage()
    private val permissionsShownSearchFound = FlatPermissionsFound()
    private val permissionsWordsAsking = FlatAskingWords()
    private val permissionsWordsHolder = FlatHolderPageWords()
    private val permissionsWordsList = FlatListWords()
    private val permissionsWordsNotes = FlatPermissionLines()
    private val permissionsWordsReading = FlatInSentencesSentence()
    private val permissionsWordsRows = FlatPermissionWords()
    private val permissionsWordsSaid = FlatInSentencesSentence()
    private val pictureShowsOpens = FlatInDocumentsOpening()
    private val pictureShowsSmall = FlatInDocumentsSmall()
    private val postLinksFrom = FlatLinkIn()
    private val postLinksLinks = FlatPairOfInWordsTargetAndInDocumentsOpens()
    private val postLinksNotPaired = FlatInWordsTarget()
    private val postLinksRow = FlatInRoomsRowKey()
    private val problemWordsFrom = FlatInSentencesSentence()
    private val promptAddingAddingPrompt = FlatAddingPrompt()
    private val questionAsk = FlatAsk()
    private val questionWordsAfterwards = FlatInSentencesSentence()
    private val questionWordsChoices = FlatChoiceWords()
    private val questionWordsMail = FlatInSentencesSentence()
    private val questionWordsSentence = FlatInSentencesSentence()
    private val questionWordsTitle = FlatInSentencesSentence()
    private val questionWordsWhom = FlatInSentencesSentence()
    private val recordFactsText = FlatRecordText()
    private val refusedFilesWhy = FlatInOutboxFileTrouble()
    private val refusedMessageTooLongSize = FlatInOutboxRequestTooLong()
    private val refusedPhotoPhotoWhy = FlatInQuestionNoPhoto()
    private val refusedVoiceVoiceWhy = FlatInVoiceNotBegun()
    private val removalFactsList = FlatKeysToChange()
    private val removalFactsLost = FlatWouldBeLost()
    private val removalFactsOffers = FlatRemovalOffer()
    private val removalFactsPage = FlatInDevicesRemovalSheet()
    private val removalFactsReminders = FlatKeysReminder()
    private val removalOfferLabel = FlatInSentencesSentence()
    private val removalOfferText = FlatInSentencesSentence()
    private val replyEnd = FlatEnd()
    private val roomLineRowsRow = FlatRoomLine()
    private val roomLineRowsStep = FlatRoomLineStep()
    private val roomLinksPosts = FlatPostLinks()
    private val roomsFactsPosts = FlatRoomPost()
    private val rowPicturesPictures = FlatPictureShows()
    private val searchGapWordsExplainedSentence = FlatInSentencesSentence()
    private val searchGapWordsQuotedQuoted = FlatInCausesQuoted()
    private val searchNewsGap = FlatSearchGapWords()
    private val searchNewsHits = FlatInChatHit()
    private val sentShareTo = FlatPairOfShareToAndBecame()
    private val setupRequestCard = FlatInDevicesCardId()
    private val shareFactsFonsos = FlatShareFonso()
    private val shareFactsRooms = FlatShareRoom()
    private val shareFactsSent = FlatSentShare()
    private val sheetWordsAfterwards = FlatInSentencesSentence()
    private val sheetWordsBlocked = FlatInSentencesSentence()
    private val sheetWordsButton = FlatInSentencesSentence()
    private val sheetWordsLeftOut = FlatLeftOutWords()
    private val sheetWordsNotSigned = FlatInSentencesSentence()
    private val sheetWordsParts = FlatPartWords()
    private val sheetWordsScroll = FlatInSentencesSentence()
    private val sheetWordsSome = FlatInSentencesSentence()
    private val sheetWordsTitle = FlatInSentencesSentence()
    private val shortcutFace = FlatFace()
    private val smallerPhotoFile = FlatInFilesFile()
    private val stateWordsWords = FlatInSentencesSentence()
    private val stepNewsCopied = FlatInShellsCopied()
    private val stepNewsFaces = FlatPairOfFonsoIdAndFace()
    private val stepNewsFile = FlatCopyIs()
    private val stepNewsLines = FlatTextLines()
    private val stepNewsPictures = FlatPictureShows()
    private val stepNewsStep = FlatInChatStep()
    private val stoppedWordsLeadsTo = FlatInPermissionsOtherRow()
    private val stoppedWordsWords = FlatInSentencesSentence()
    private val storageFactsRows = FlatStorageLine()
    private val textColorsCodeInks = FlatInWordsStyled()
    private val textColorsLinesLines = FlatLineColors()
    private val textLinesLines = FlatInShellsStepLines()
    private val textRowsLinesWindow = FlatInDocumentsWindow()
    private val textRowsTableRows = FlatInWordsTableRow()
    private val textStandsLinesSection = FlatPart()
    private val textStandsTableHead = FlatInWordsStyledText()
    private val versionContentOpen = FlatOpenVersion()
    private val versionIsCannotReason = FlatInNotesCannotShow()
    private val versionIsRowsNotes = FlatInNotesVersionNote()
    private val versionIsRowsWindow = FlatInNotesRowWindow()
    private val versionIsTooLongNotes = FlatInNotesVersionNote()
    private val waitsComputers = FlatPairOfComputerKeyAndI64()
    private val wentBackWordsDismiss = FlatInSentencesSentence()
    private val wentBackWordsNotice = FlatInSentencesSentence()
    private val wouldBeLostAnswers = FlatLostAnswer()
    private val wouldBeLostChanges = FlatLostChange()
    private val wouldBeLostDrafts = FlatLostDraft()
    private val wouldBeLostMessages = FlatLostMessage()
    private val wouldBeLostNotes = FlatLostNotes()
    private val wouldBeLostPosts = FlatLostPost()
    private val writingFieldMessageField = FlatField()
    private val writingFieldNoteDocument = FlatInNotesDocument()
    private val writingFieldNoteNoteField = FlatInNotesField()
    private val writingFieldQuestionQuestionField = FlatInQuestionField()

    fun next(from: FlatNext): Next = Next(
        given = given(from.given(nextGiven)),
        loopRan = from.loopRan(),
    )

    fun given(from: FlatGiven): Given = when (val variant = from.variant()) {
        FlatGivenVariant.Question -> Given.Question(question = question(from.question(givenQuestionQuestion)))
        FlatGivenVariant.TakeBack -> Given.TakeBack(question = from.takeBackQuestion())
        FlatGivenVariant.Reply -> Given.Reply(reply = reply(from.reply(givenReplyReply)))
        FlatGivenVariant.Batch -> Given.Batch(batch = batch(from.batch(givenBatchBatch)))
        FlatGivenVariant.Recorder -> Given.Recorder(order = recorderOrder(from.order(givenRecorderOrder)))
        FlatGivenVariant.Call -> Given.Call(order = callOrder(from.callOrder(givenCallCallOrder)))
        FlatGivenVariant.Show -> Given.Show(place = all.devices.inDevicesPlace(from.place(givenShowPlace)))
        FlatGivenVariant.GoTo -> Given.GoTo(goTo = all.feature.goTo(from.goTo(givenGoToGoTo)))
        FlatGivenVariant.AddingPlace -> Given.AddingPlace(
            life = from.life(),
            destination = from.destination(givenAddingPlaceDestination)?.let { addingDestination(it) },
        )
        FlatGivenVariant.Opens -> Given.Opens(feature = from.feature())
        FlatGivenVariant.TakeAway -> Given.TakeAway(
            gone = list(from.goneLength()) { all.alerts.inAlertsGone(from.gone(givenTakeAwayGone, it)) },
        )
        FlatGivenVariant.Alert -> Given.Alert(
            show = all.alerts.inAlertsShow(from.show(givenAlertShow)),
            receipt = from.receipt(),
        )
        FlatGivenVariant.DeleteTheOld -> Given.DeleteTheOld(keys = list(from.keysLength()) { from.keys(it) })
        FlatGivenVariant.StartOver -> Given.StartOver
        FlatGivenVariant.Nothing -> Given.Nothing
        FlatGivenVariant.Stopped -> Given.Stopped(gone = from.stoppedGone(), why = from.why())
        FlatGivenVariant.Closed -> Given.Closed
        else -> throw BadBytes("Given $variant")
    }

    fun question(from: FlatQuestion): Question = Question(
        number = from.number(),
        ask = ask(from.ask(questionAsk)),
    )

    fun ask(from: FlatAsk): Ask = when (val variant = from.variant()) {
        FlatAskVariant.UnwrapKeys -> Ask.UnwrapKeys(wrapped = bytes(from.wrappedAsByteBuffer()))
        FlatAskVariant.WrapKey -> Ask.WrapKey(key = bytes(from.keyAsByteBuffer()))
        FlatAskVariant.Check -> Ask.Check(
            check = all.approval.inApprovalCheck(from.check(askCheckCheck)),
            words = all.approvalwords.inApprovalwordsCheckWords(from.words(askCheckWords)),
        )
        FlatAskVariant.CheckFor -> Ask.CheckFor(checkFor = all.feature.checkFor(from.checkFor(askCheckForCheckFor)))
        FlatAskVariant.CheckAdding -> Ask.CheckAdding(
            addingPrompt = addingPrompt(from.addingPrompt(askCheckAddingAddingPrompt)),
        )
        FlatAskVariant.ForAFeature -> Ask.ForAFeature(what = all.feature.askAndroid(from.what(askForAFeatureWhat)))
        FlatAskVariant.CheckToRun -> Ask.CheckToRun(title = from.title())
        FlatAskVariant.SignIn -> Ask.SignIn(ask = all.join.inJoinAsk(from.ask(askSignInAsk)))
        FlatAskVariant.NewProofKey -> Ask.NewProofKey(
            key = from.newProofKeyKey(),
            challenge = bytes(from.challengeAsByteBuffer()),
        )
        FlatAskVariant.Sign -> Ask.Sign(key = from.signKey(), challenge = bytes(from.challengeAsByteBuffer()))
        FlatAskVariant.DeleteKey -> Ask.DeleteKey(key = from.deleteKeyKey())
        FlatAskVariant.LookAtApprovalKey -> Ask.LookAtApprovalKey(key = from.lookAtApprovalKeyKey())
        FlatAskVariant.ApprovalKey -> Ask.ApprovalKey(
            key = from.approvalKeyKey(),
            challenge = bytes(from.challengeAsByteBuffer()),
        )
        FlatAskVariant.SignApproval -> Ask.SignApproval(
            key = from.signApprovalKey(),
            what = prompt(from.signApprovalWhat(askSignApprovalSignApprovalWhat)),
            words = from.signApprovalWords(askSignApprovalSignApprovalWords)?.let { all.approvalwords.inApprovalwordsCheckWords(it) },
            message = bytes(from.messageAsByteBuffer()),
        )
        FlatAskVariant.TapKey -> Ask.TapKey(
            key = from.tapKeyKey(),
            challenge = bytes(from.challengeAsByteBuffer()),
        )
        FlatAskVariant.SignByTap -> Ask.SignByTap(
            key = from.signByTapKey(),
            message = bytes(from.messageAsByteBuffer()),
        )
        FlatAskVariant.MakeSmaller -> Ask.MakeSmaller(photo = smallerPhoto(from.photo(askMakeSmallerPhoto)))
        else -> throw BadBytes("Ask $variant")
    }

    fun addingPrompt(from: FlatAddingPrompt): AddingPrompt = AddingPrompt(
        title = all.sentences.inSentencesSentence(from.title(addingPromptTitle)),
        line = from.line(addingPromptLine)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun prompt(from: FlatPrompt): Prompt = when (val variant = from.variant()) {
        FlatPromptVariant.Account -> Prompt.Account(what = all.devices.inDevicesPromptFor(from.what()))
        FlatPromptVariant.Adding -> Prompt.Adding(
            addingPrompt = addingPrompt(from.addingPrompt(promptAddingAddingPrompt)),
        )
        FlatPromptVariant.Card -> Prompt.Card(kind = cardPrompt(from.kind()))
        FlatPromptVariant.Feature -> Prompt.Feature(sentence = all.feature.sentence(from.sentence()))
        else -> throw BadBytes("Prompt $variant")
    }

    fun cardPrompt(number: Int): CardPrompt = CardPrompt.entries[number]

    fun smallerPhoto(from: FlatSmallerPhoto): SmallerPhoto = SmallerPhoto(
        file = all.files.inFilesFile(from.file(smallerPhotoFile)),
        maxBytes = if (from.hasMaxBytes()) from.maxBytes() else null,
        maxSide = if (from.hasMaxSide()) from.maxSide() else null,
    )

    fun reply(from: FlatReply): Reply = Reply(
        id = from.id(),
        end = end(from.end(replyEnd)),
    )

    fun end(from: FlatEnd): End = when (val variant = from.variant()) {
        FlatEndVariant.Done -> End.Done
        FlatEndVariant.Did -> End.Did(done = all.changes.inChangesDone(from.done(endDidDone)))
        FlatEndVariant.Draft -> End.Draft(draft = inField(from.draft(endDraftDraft)))
        FlatEndVariant.Staged -> End.Staged(share = inShare(from.share(endStagedShare)))
        FlatEndVariant.RecordPiece -> End.RecordPiece(text = from.text())
        FlatEndVariant.Shared -> End.Shared(file = from.file())
        FlatEndVariant.Refused -> End.Refused(why = refused(from.why(endRefusedWhy)))
        FlatEndVariant.NotSent -> End.NotSent
        FlatEndVariant.Restoring -> End.Restoring
        FlatEndVariant.MaybeArrived -> End.MaybeArrived(looked = from.looked(), word = from.word())
        FlatEndVariant.ContentReported -> End.ContentReported(reportStatus = reportStatus(from.reportStatus()))
        else -> throw BadBytes("End $variant")
    }

    fun inField(from: FlatInField): InField = InField(
        text = from.text(),
        at = if (from.hasAt()) from.at() else null,
        edition = from.edition(),
        cursor = if (from.hasCursor()) from.cursor() else null,
        answers = if (from.hasAnswers()) from.answers() else null,
        urgent = from.urgent(),
        files = list(from.filesLength()) { all.files.inFilesFile(from.files(inFieldFiles, it)) },
        takes = from.takes(inFieldTakes)?.let { all.files.inFilesLimits(it) },
        trouble = from.trouble(inFieldTrouble)?.let { all.outbox.inOutboxFileTrouble(it) },
    )

    fun inShare(from: FlatInShare): InShare = InShare(
        files = list(from.filesLength()) { all.files.inFilesFile(from.files(inShareFiles, it)) },
        wasSent = from.wasSent(),
    )

    fun refused(from: FlatRefused): Refused = when (val variant = from.variant()) {
        FlatRefusedVariant.Malformed -> Refused.Malformed
        FlatRefusedVariant.StorageFull -> Refused.StorageFull
        FlatRefusedVariant.Storage -> Refused.Storage
        FlatRefusedVariant.TooLate -> Refused.TooLate
        FlatRefusedVariant.Changed -> Refused.Changed
        FlatRefusedVariant.NotPaired -> Refused.NotPaired
        FlatRefusedVariant.Moving -> Refused.Moving
        FlatRefusedVariant.MovedAway -> Refused.MovedAway
        FlatRefusedVariant.WithoutPhotos -> Refused.WithoutPhotos
        FlatRefusedVariant.Code -> Refused.Code(code = from.code())
        FlatRefusedVariant.Files -> Refused.Files(why = all.outbox.inOutboxFileTrouble(from.why(refusedFilesWhy)))
        FlatRefusedVariant.Photo -> Refused.Photo(
            why = all.question.inQuestionNoPhoto(from.photoWhy(refusedPhotoPhotoWhy)),
        )
        FlatRefusedVariant.TooLong -> Refused.TooLong
        FlatRefusedVariant.MessageTooLong -> Refused.MessageTooLong(
            size = all.outbox.inOutboxRequestTooLong(from.size(refusedMessageTooLongSize)),
        )
        FlatRefusedVariant.NotNow -> Refused.NotNow
        FlatRefusedVariant.Gone -> Refused.Gone
        FlatRefusedVariant.HasArrived -> Refused.HasArrived
        FlatRefusedVariant.Voice -> Refused.Voice(why = all.voice.inVoiceNotBegun(from.voiceWhy(refusedVoiceVoiceWhy)))
        FlatRefusedVariant.NotTakenBack -> Refused.NotTakenBack
        FlatRefusedVariant.RetryIncomplete -> Refused.RetryIncomplete
        else -> throw BadBytes("Refused $variant")
    }

    fun reportStatus(number: Int): ReportStatus = ReportStatus.entries[number]

    fun batch(from: FlatBatch): Batch = Batch(
        view = view(from.view(batchView)),
        revision = from.revision(),
        content = content(from.content(batchContent)),
    )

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

    fun content(from: FlatContent): Content = when (val variant = from.variant()) {
        FlatContentVariant.App -> Content.App(facts = appFacts(from.facts(contentAppFacts)))
        FlatContentVariant.Home -> Content.Home(
            rows = homeRowRows(from.rows(contentHomeRows)),
            facts = all.views.homeFacts(from.homeFacts(contentHomeHomeFacts)),
        )
        FlatContentVariant.Bell -> Content.Bell(
            rows = needsRowRows(from.bellRows(contentBellBellRows)),
            facts = all.views.bellFacts(from.bellFacts(contentBellBellFacts)),
        )
        FlatContentVariant.Filter -> Content.Filter(news = all.views.filterNews(from.news(contentFilterNews)))
        FlatContentVariant.Fonso -> Content.Fonso(news = all.views.fonsoNews(from.fonsoNews(contentFonsoFonsoNews)))
        FlatContentVariant.Details -> Content.Details(
            news = all.views.detailsNews(from.detailsNews(contentDetailsDetailsNews)),
        )
        FlatContentVariant.Rooms -> Content.Rooms(
            rooms = roomLineRows(from.rooms(contentRoomsRooms)),
            facts = all.views.roomListFacts(from.roomsFacts(contentRoomsRoomsFacts)),
            posts = roomsFacts(from.posts(contentRoomsPosts)),
        )
        FlatContentVariant.Room -> Content.Room(news = all.views.roomNews(from.roomNews(contentRoomRoomNews)))
        FlatContentVariant.RoomLinks -> Content.RoomLinks(links = roomLinks(from.links(contentRoomLinksLinks)))
        FlatContentVariant.Question -> Content.Question(
            number = from.number(),
            page = all.question.inQuestionPage(from.page(contentQuestionPage)),
        )
        FlatContentVariant.Approval -> Content.Approval(
            number = from.number(),
            opened = all.merge.approvalKey(from.opened(contentApprovalOpened)),
            page = all.approval.inApprovalPage(from.approvalPage(contentApprovalApprovalPage)),
            words = all.approvalwords.inApprovalwordsShown(from.words(contentApprovalWords)),
            vaultHold = from.vaultHold(contentApprovalVaultHold)?.let { all.approvalwords.inApprovalwordsVaultHoldWords(it) },
            face = all.views.face(from.face(contentApprovalFace)),
            text = from.text(contentApprovalText)?.let { all.approval.inApprovalOpenedText(it) },
            computerRefusesPhone = from.computerRefusesPhone(),
        )
        FlatContentVariant.Notes -> Content.Notes(news = notesNews(from.notesNews(contentNotesNotesNews)))
        FlatContentVariant.Version -> Content.Version(page = versionContent(from.versionPage(contentVersionVersionPage)))
        FlatContentVariant.Document -> Content.Document(news = documentNews(from.documentNews(contentDocumentDocumentNews)))
        FlatContentVariant.Account -> Content.Account(facts = accountFacts(from.accountFacts(contentAccountAccountFacts)))
        FlatContentVariant.Chat -> Content.Chat(
            number = from.number(),
            batch = all.chat.inChatBatch(from.batch(contentChatBatch)),
        )
        FlatContentVariant.ChatPictures -> Content.ChatPictures(
            number = from.number(),
            rows = list(from.chatPicturesRowsLength()) { rowPictures(from.chatPicturesRows(contentChatPicturesChatPicturesRows, it)) },
        )
        FlatContentVariant.ChatFaces -> Content.ChatFaces(
            number = from.number(),
            faces = list(from.facesLength()) { pairOfFonsoIdAndFace(from.faces(contentChatFacesFaces, it)) },
        )
        FlatContentVariant.ChatLinks -> Content.ChatLinks(
            number = from.number(),
            links = chatLinks(from.chatLinksLinks(contentChatLinksChatLinksLinks)),
        )
        FlatContentVariant.Commands -> Content.Commands(
            number = from.number(),
            facts = commandsFacts(from.commandsFacts(contentCommandsCommandsFacts)),
        )
        FlatContentVariant.Step -> Content.Step(news = stepNews(from.stepNews(contentStepStepNews)))
        FlatContentVariant.Search -> Content.Search(news = searchNews(from.searchNews(contentSearchSearchNews)))
        FlatContentVariant.Permissions -> Content.Permissions(
            number = from.number(),
            facts = permissionsFacts(from.permissionsFacts(contentPermissionsPermissionsFacts)),
        )
        FlatContentVariant.Share -> Content.Share(facts = shareFacts(from.shareFacts(contentShareShareFacts)))
        FlatContentVariant.Fields -> Content.Fields(facts = fieldsFacts(from.fieldsFacts(contentFieldsFieldsFacts)))
        FlatContentVariant.Calls -> Content.Calls(facts = callsFacts(from.callsFacts(contentCallsCallsFacts)))
        FlatContentVariant.Shortcuts -> Content.Shortcuts(
            shortcuts = list(from.shortcutsLength()) { shortcut(from.shortcuts(contentShortcutsShortcuts, it)) },
        )
        FlatContentVariant.Record -> Content.Record(facts = recordFacts(from.recordFacts(contentRecordRecordFacts)))
        FlatContentVariant.Storage -> Content.Storage(facts = storageFacts(from.storageFacts(contentStorageStorageFacts)))
        FlatContentVariant.Feature -> Content.Feature(number = from.number(), isOver = from.isOver())
        else -> throw BadBytes("Content $variant")
    }

    fun appFacts(from: FlatAppFacts): AppFacts = AppFacts(
        stage = stage(from.stage(appFactsStage)),
        computers = list(from.computersLength()) { pairedRow(from.computers(appFactsComputers, it)) },
        lacks = list(from.lacksLength()) { lacks(from.lacks(appFactsLacks, it)) },
        hasVaultHold = from.hasVaultHold(),
        storageFull = from.storageFull(),
        lost = if (from.hasLost()) all.store.reason(from.lost()) else null,
        joining = from.joining(appFactsJoining)?.let { all.join.inJoinPage(it) },
        ownDevice = from.ownDevice(),
        ownName = from.ownName(),
        accountAddress = from.accountAddress()?.let { AddressOfJoin(it) },
        accountComputers = from.accountComputers(appFactsAccountComputers)?.let { accountComputers(it) },
        unfinished = list(from.unfinishedLength()) { all.join.inJoinUnfinished(from.unfinished(appFactsUnfinished, it)) },
        offer = from.offer(appFactsOffer)?.let { all.join.inJoinOfferSheet(it) },
        offersDemo = from.offersDemo(),
        leaving = from.leaving(appFactsLeaving)?.let { leavingFacts(it) },
        removal = removalFacts(from.removal(appFactsRemoval)),
        adding = addingFacts(from.adding(appFactsAdding)),
        accountTrouble = from.accountTrouble(appFactsAccountTrouble)?.let { accountTrouble(it) },
        signedOut = from.signedOut(appFactsSignedOut)?.let { signedOut(it) },
        alertsCantReach = from.alertsCantReach(),
        untold = list(from.untoldLength()) { mayHaveRun(from.untold(appFactsUntold, it)) },
        waits = from.waits(appFactsWaits)?.let { waits(it) },
        departureWork = if (from.hasDepartureWork()) departureWork(from.departureWork()) else null,
        settled = list(from.settledLength()) { all.views.needsKey(from.settled(appFactsSettled, it)) },
        done = list(from.doneLength()) { pairOfComputerKeyAndInChangesOwed(from.done(appFactsDone, it)) },
        told = all.feature.allTold(from.told(appFactsTold)),
    )

    fun stage(from: FlatStage): Stage = when (val variant = from.variant()) {
        FlatStageVariant.Starting -> Stage.Starting
        FlatStageVariant.CantOpen -> Stage.CantOpen(
            why = closed(from.why()),
            leaves = if (from.hasLeaves()) whySignedOut(from.leaves()) else null,
        )
        FlatStageVariant.SignedOut -> Stage.SignedOut
        FlatStageVariant.NoComputer -> Stage.NoComputer
        FlatStageVariant.Ready -> Stage.Ready
        else -> throw BadBytes("Stage $variant")
    }

    fun closed(number: Int): Closed = Closed.entries[number]

    fun whySignedOut(number: Int): WhySignedOut = WhySignedOut.entries[number]

    fun pairedRow(from: FlatPairedRow): PairedRow = PairedRow(
        key = ComputerKey(from.key()),
        name = all.views.computerName(from.name(pairedRowName)),
        reach = all.views.reach(from.reach(pairedRowReach)),
        fonsos = from.fonsos(),
        proof = all.join.inJoinProof(from.proof(pairedRowProof)),
        alerts = from.alerts(),
    )

    fun lacks(from: FlatLacks): Lacks = Lacks(
        computer = ComputerKey(from.computer()),
        parts = list(from.partsLength()) { all.wire.appPart(from.parts(it)) },
    )

    fun accountComputers(from: FlatAccountComputers): AccountComputers = AccountComputers(
        rows = list(from.rowsLength()) { accountRow(from.rows(accountComputersRows, it)) },
        canConfirm = from.canConfirm(),
    )

    fun accountRow(from: FlatAccountRow): AccountRow = AccountRow(
        key = ComputerKey(from.key()),
        name = all.views.computerName(from.name(accountRowName)),
        isOnline = from.isOnline(),
        command = from.command(),
    )

    fun leavingFacts(from: FlatLeavingFacts): LeavingFacts = LeavingFacts(
        what = leaves(from.what(leavingFactsWhat)),
        lost = wouldBeLost(from.lost(leavingFactsLost)),
        step = leavingStep(from.step(leavingFactsStep)),
        anyway = if (from.hasAnyway()) from.anyway() else null,
    )

    fun leaves(from: FlatLeaves): Leaves = when (val variant = from.variant()) {
        FlatLeavesVariant.Phone -> Leaves.Phone
        FlatLeavesVariant.Computer -> Leaves.Computer(computer = ComputerKey(from.computer()))
        else -> throw BadBytes("Leaves $variant")
    }

    fun wouldBeLost(from: FlatWouldBeLost): WouldBeLost = WouldBeLost(
        posts = list(from.postsLength()) { lostPost(from.posts(wouldBeLostPosts, it)) },
        messages = list(from.messagesLength()) { lostMessage(from.messages(wouldBeLostMessages, it)) },
        changes = list(from.changesLength()) { lostChange(from.changes(wouldBeLostChanges, it)) },
        approvals = from.approvals(),
        answers = list(from.answersLength()) { lostAnswer(from.answers(wouldBeLostAnswers, it)) },
        drafts = list(from.draftsLength()) { lostDraft(from.drafts(wouldBeLostDrafts, it)) },
        notes = list(from.notesLength()) { lostNotes(from.notes(wouldBeLostNotes, it)) },
        recordings = from.recordings(),
    )

    fun lostPost(from: FlatLostPost): LostPost = LostPost(
        computer = ComputerKey(from.computer()),
        room = RoomId(from.room()),
        words = Beginning(from.words()),
        mayHaveArrived = from.mayHaveArrived(),
    )

    fun lostMessage(from: FlatLostMessage): LostMessage = LostMessage(
        computer = from.computer()?.let { ComputerKey(it) },
        fonso = FonsoId(from.fonso()),
        words = Beginning(from.words()),
        files = from.files(),
        mayHaveArrived = from.mayHaveArrived(),
    )

    fun lostChange(from: FlatLostChange): LostChange = LostChange(
        computer = from.computer()?.let { ComputerKey(it) },
        kind = all.changes.inChangesKind(from.kind()),
    )

    fun lostAnswer(from: FlatLostAnswer): LostAnswer = LostAnswer(
        computer = ComputerKey(from.computer()),
        question = QuestionId(from.question()),
    )

    fun lostDraft(from: FlatLostDraft): LostDraft = LostDraft(
        computer = ComputerKey(from.computer()),
        field = all.store.field(from.field(lostDraftField)),
        words = Beginning(from.words()),
        files = from.files(),
    )

    fun lostNotes(from: FlatLostNotes): LostNotes = LostNotes(
        computer = ComputerKey(from.computer()),
        document = from.document(lostNotesDocument)?.let { all.notes.inNotesDocument(it) },
        fonso = from.fonso()?.let { FonsoId(it) },
        drafts = all.notes.inNotesCount(from.drafts(lostNotesDrafts)),
        onTheirWay = all.notes.inNotesCount(from.onTheirWay(lostNotesOnTheirWay)),
    )

    fun leavingStep(from: FlatLeavingStep): LeavingStep = when (val variant = from.variant()) {
        FlatLeavingStepVariant.Asks -> LeavingStep.Asks
        FlatLeavingStepVariant.Checking -> LeavingStep.Checking
        FlatLeavingStepVariant.Reviewed -> LeavingStep.Reviewed(review = from.review(), warned = from.warned())
        FlatLeavingStepVariant.UnderWay -> LeavingStep.UnderWay
        FlatLeavingStepVariant.Refused -> LeavingStep.Refused(word = from.word())
        FlatLeavingStepVariant.NotConfirmed -> LeavingStep.NotConfirmed
        else -> throw BadBytes("LeavingStep $variant")
    }

    fun removalFacts(from: FlatRemovalFacts): RemovalFacts = RemovalFacts(
        page = from.page(removalFactsPage)?.let { all.devices.inDevicesRemovalSheet(it) },
        lost = wouldBeLost(from.lost(removalFactsLost)),
        offers = list(from.offersLength()) { removalOffer(from.offers(removalFactsOffers, it)) },
        reminders = list(from.remindersLength()) { keysReminder(from.reminders(removalFactsReminders, it)) },
        list = from.list(removalFactsList)?.let { keysToChange(it) },
    )

    fun removalOffer(from: FlatRemovalOffer): RemovalOffer = RemovalOffer(
        computer = ComputerKey(from.computer()),
        text = all.sentences.inSentencesSentence(from.text(removalOfferText)),
        label = all.sentences.inSentencesSentence(from.label(removalOfferLabel)),
        open = from.open(),
    )

    fun keysReminder(from: FlatKeysReminder): KeysReminder = KeysReminder(
        words = all.removecomputer.inRemovecomputerKeysLeft(from.words(keysReminderWords)),
        open = from.open(),
    )

    fun keysToChange(from: FlatKeysToChange): KeysToChange = KeysToChange(
        words = all.removecomputer.inRemovecomputerKeyPage(from.words(keysToChangeWords)),
        rows = list(from.rowsLength()) { from.rows(it) },
        delete = if (from.hasDelete()) from.delete() else null,
        close = if (from.hasClose()) from.close() else null,
    )

    fun addingFacts(from: FlatAddingFacts): AddingFacts = AddingFacts(
        offered = from.offered(),
        page = from.page(addingFactsPage)?.let { addingPage(it) },
        pendingRemoval = from.pendingRemoval(addingFactsPendingRemoval)?.let { pendingAddRemoval(it) },
        wantedRemovals = list(from.wantedRemovalsLength()) { pendingAddRemoval(from.wantedRemovals(addingFactsWantedRemovals, it)) },
        pressContinue = list(from.pressContinueLength()) { ComputerKey(from.pressContinue(it)) },
        pressContinueWords = from.pressContinueWords(addingFactsPressContinueWords)?.let { all.sentences.inSentencesSentence(it) },
        before = from.before(addingFactsBefore)?.let { beforeAdding(it) },
    )

    fun addingPage(from: FlatAddingPage): AddingPage = AddingPage(
        life = from.life(),
        kind = all.addcomputerpage.inAddcomputerpageTitle(from.kind()),
        ground = all.addcomputerpage.inAddcomputerpageGround(from.ground()),
        field = if (from.hasField()) all.addcomputerpage.inAddcomputerpageField(from.field()) else null,
        words = all.addcomputerpage.inAddcomputerpagePageWords(from.words(addingPageWords)),
        later = from.later(addingPageLater)?.let { all.addcomputerpage.inAddcomputerpagePageWords(it) },
        marks = list(from.marksLength()) { addingMark(from.marks(addingPageMarks, it)) },
        main = from.main(addingPageMain)?.let { addingButton(it) },
        second = from.second(addingPageSecond)?.let { addingButton(it) },
        waitsToBeDrawn = from.waitsToBeDrawn(),
    )

    fun addingMark(from: FlatAddingMark): AddingMark = AddingMark(
        key = all.addcomputerpage.inAddcomputerpageRowKey(from.key(addingMarkKey)),
        status = from.status(addingMarkStatus)?.let { all.addcomputerpage.inAddcomputerpageSays(it) },
    )

    fun addingButton(from: FlatAddingButton): AddingButton = AddingButton(
        number = from.number(),
        press = all.addcomputerpage.inAddcomputerpagePress(from.press()),
        look = all.addcomputerpage.inAddcomputerpageLook(from.look()),
        works = from.works(),
        checks = from.checks(),
    )

    fun pendingAddRemoval(from: FlatPendingAddRemoval): PendingAddRemoval = PendingAddRemoval(
        life = from.life(),
        computer = ComputerKey(from.computer()),
        name = from.name(),
        words = all.sentences.inSentencesSentence(from.words(pendingAddRemovalWords)),
        reopenOnEntry = from.reopenOnEntry(),
    )

    fun beforeAdding(from: FlatBeforeAdding): BeforeAdding = BeforeAdding(
        text = all.sentences.inSentencesSentence(from.text(beforeAddingText)),
        computers = all.sentences.inSentencesSentence(from.computers(beforeAddingComputers)),
        addPhone = all.sentences.inSentencesSentence(from.addPhone(beforeAddingAddPhone)),
        button = all.sentences.inSentencesSentence(from.button(beforeAddingButton)),
    )

    fun accountTrouble(from: FlatAccountTrouble): AccountTrouble = when (val variant = from.variant()) {
        FlatAccountTroubleVariant.SignInAgain -> AccountTrouble.SignInAgain
        FlatAccountTroubleVariant.NotActive -> AccountTrouble.NotActive
        FlatAccountTroubleVariant.OtherKey -> AccountTrouble.OtherKey
        FlatAccountTroubleVariant.NoCommonVersion -> AccountTrouble.NoCommonVersion(older = all.views.older(from.older()))
        FlatAccountTroubleVariant.Proxy -> AccountTrouble.Proxy(why = all.join.inJoinProxyTrouble(from.why()))
        else -> throw BadBytes("AccountTrouble $variant")
    }

    fun signedOut(from: FlatSignedOut): SignedOut = SignedOut(
        why = whySignedOut(from.why()),
        posts = from.posts(),
        changes = from.changes(),
        answers = from.answers(),
        drafts = from.drafts(),
        notes = from.notes(),
        recordings = from.recordings(),
    )

    fun mayHaveRun(from: FlatMayHaveRun): MayHaveRun = MayHaveRun(
        id = from.id(),
        kind = all.changes.inChangesKind(from.kind()),
        computer = from.computer()?.let { ComputerKey(it) },
    )

    fun waits(from: FlatWaits): Waits = Waits(
        computers = list(from.computersLength()) { pairOfComputerKeyAndI64(from.computers(waitsComputers, it)) },
    )

    fun departureWork(number: Int): DepartureWork = DepartureWork.entries[number]

    fun roomsFacts(from: FlatRoomsFacts): RoomsFacts = RoomsFacts(
        posts = list(from.postsLength()) { all.views.roomPost(from.posts(roomsFactsPosts, it)) },
        unreadable = list(from.unreadableLength()) { MessageIdOfOutbox(from.unreadable(it)) },
    )

    fun roomLinks(from: FlatRoomLinks): RoomLinks = RoomLinks(
        posts = list(from.postsLength()) { postLinks(from.posts(roomLinksPosts, it)) },
    )

    fun postLinks(from: FlatPostLinks): PostLinks = PostLinks(
        row = all.rooms.inRoomsRowKey(from.row(postLinksRow)),
        from = linkIn(from.from(postLinksFrom)),
        links = list(from.linksLength()) { pairOfInWordsTargetAndInDocumentsOpens(from.links(postLinksLinks, it)) },
        notPaired = list(from.notPairedLength()) { all.words.inWordsTarget(from.notPaired(postLinksNotPaired, it)) },
    )

    fun linkIn(from: FlatLinkIn): LinkIn = when (val variant = from.variant()) {
        FlatLinkInVariant.Chat -> LinkIn.Chat(chat = all.documents.inDocumentsChat(from.chat(linkInChatChat)))
        FlatLinkInVariant.Board -> LinkIn.Board(fonso = FonsoId(from.fonso()))
        FlatLinkInVariant.Elsewhere -> LinkIn.Elsewhere
        else -> throw BadBytes("LinkIn $variant")
    }

    fun notesNews(from: FlatNotesNews): NotesNews = NotesNews(
        number = from.number(),
        isWhole = from.isWhole(),
        opened = openedNotes(from.opened(notesNewsOpened)),
        about = notesAbout(from.about(notesNewsAbout)),
        bar = all.notes.inNotesBar(from.bar(notesNewsBar)),
        order = if (from.orderVector() == null) null else list(from.orderLength()) { NoteKeyOfNotes(from.order(it)) },
        rows = list(from.rowsLength()) { noteRow(from.rows(notesNewsRows, it)) },
        versions = if (from.versionsVector() == null) null else list(from.versionsLength()) { all.notes.inNotesVersion(from.versions(notesNewsVersions, it)) },
    )

    fun openedNotes(from: FlatOpenedNotes): OpenedNotes = when (val variant = from.variant()) {
        FlatOpenedNotesVariant.Looking -> OpenedNotes.Looking
        FlatOpenedNotesVariant.On -> OpenedNotes.On(
            document = all.notes.inNotesDocument(from.document(openedNotesOnDocument)),
            fonso = from.fonso()?.let { FonsoId(it) },
            version = from.version(),
        )
        FlatOpenedNotesVariant.Cannot -> OpenedNotes.Cannot(why = all.notes.inNotesCannotOpen(from.why()))
        else -> throw BadBytes("OpenedNotes $variant")
    }

    fun notesAbout(from: FlatNotesAbout): NotesAbout = NotesAbout(
        text = textIs(from.text(notesAboutText)),
        takes = all.notes.inNotesTakes(from.takes()),
        earlier = all.notes.inNotesEarlier(from.earlier()),
        kept = all.notes.inNotesKept(from.kept()),
        lastCopy = from.lastCopy(notesAboutLastCopy)?.let { all.notes.inNotesLastCopy(it) },
        beginsAt = from.beginsAt()?.let { NoteKeyOfNotes(it) },
        begun = from.begun(notesAboutBegun)?.let { pairOfInNotesDraftIdAndInNotesNoteKey(it) },
        notBegun = from.notBegun(notesAboutNotBegun)?.let { pairOfInNotesDraftIdAndInNotesNotBegun(it) },
    )

    fun textIs(from: FlatTextIs): TextIs = when (val variant = from.variant()) {
        FlatTextIsVariant.None -> TextIs.None
        FlatTextIsVariant.Coming -> TextIs.Coming
        FlatTextIsVariant.Shown -> TextIs.Shown(version = from.version())
        FlatTextIsVariant.CannotRead -> TextIs.CannotRead
        else -> throw BadBytes("TextIs $variant")
    }

    fun noteRow(from: FlatNoteRow): NoteRow = NoteRow(
        row = all.notes.inNotesRow(from.row(noteRowRow)),
        tint = list(from.tintLength()) { all.documents.inDocumentsMarked(from.tint(noteRowTint, it)) },
    )

    fun versionContent(from: FlatVersionContent): VersionContent = VersionContent(
        number = from.number(),
        open = from.open(versionContentOpen)?.let { openVersion(it) },
    )

    fun openVersion(from: FlatOpenVersion): OpenVersion = OpenVersion(
        version = all.notes.inNotesVersion(from.version(openVersionVersion)),
        shows = versionShows(from.shows()),
        state = versionIs(from.state(openVersionState)),
    )

    fun versionShows(number: Int): VersionShows = VersionShows.entries[number]

    fun versionIs(from: FlatVersionIs): VersionIs = when (val variant = from.variant()) {
        FlatVersionIsVariant.Coming -> VersionIs.Coming
        FlatVersionIsVariant.Cannot -> VersionIs.Cannot(
            reason = all.notes.inNotesCannotShow(from.reason(versionIsCannotReason)),
            canPass = from.canPass(),
        )
        FlatVersionIsVariant.Rows -> VersionIs.Rows(
            count = from.count(),
            window = all.notes.inNotesRowWindow(from.window(versionIsRowsWindow)),
            notes = list(from.notesLength()) { all.notes.inNotesVersionNote(from.notes(versionIsRowsNotes, it)) },
        )
        FlatVersionIsVariant.Unchanged -> VersionIs.Unchanged
        FlatVersionIsVariant.TooLong -> VersionIs.TooLong(
            notes = list(from.notesLength()) { all.notes.inNotesVersionNote(from.notes(versionIsTooLongNotes, it)) },
        )
        else -> throw BadBytes("VersionIs $variant")
    }

    fun documentNews(from: FlatDocumentNews): DocumentNews = DocumentNews(
        number = from.number(),
        isWhole = from.isWhole(),
        page = all.documents.inDocumentsPage(from.page(documentNewsPage)),
        folder = from.folder(),
        offers = from.offers(documentNewsOffers)?.let { offers(it) },
        copy = copyIs(from.copy(documentNewsCopy)),
        text = from.text(documentNewsText)?.let { documentText(it) },
        copied = from.copied(documentNewsCopied)?.let { all.shells.inShellsCopied(it) },
    )

    fun offers(from: FlatOffers): Offers = Offers(
        name = from.name(),
        mime = from.mime(),
        mayBeOpened = from.mayBeOpened(),
    )

    fun copyIs(from: FlatCopyIs): CopyIs = when (val variant = from.variant()) {
        FlatCopyIsVariant.None -> CopyIs.None
        FlatCopyIsVariant.Coming -> CopyIs.Coming
        FlatCopyIsVariant.There -> CopyIs.There(path = from.path())
        FlatCopyIsVariant.NotMade -> CopyIs.NotMade
        else -> throw BadBytes("CopyIs $variant")
    }

    fun documentText(from: FlatDocumentText): DocumentText = DocumentText(
        number = from.number(),
        `is` = textStands(from.isIt(documentTextIsIt)),
        rows = list(from.rowsLength()) { textRows(from.rows(documentTextRows, it)) },
        colors = list(from.colorsLength()) { textColors(from.colors(documentTextColors, it)) },
    )

    fun textStands(from: FlatTextStands): TextStands = when (val variant = from.variant()) {
        FlatTextStandsVariant.Coming -> TextStands.Coming
        FlatTextStandsVariant.Lines -> TextStands.Lines(
            count = from.count(),
            section = all.std.part(from.section(textStandsLinesSection)),
            line = if (from.hasLine()) from.line() else null,
            hasChanged = from.hasChanged(),
        )
        FlatTextStandsVariant.Blocks -> TextStands.Blocks(count = from.count())
        FlatTextStandsVariant.Table -> TextStands.Table(
            columns = list(from.columnsLength()) { all.words.inWordsAlign(from.columns(it)) },
            head = list(from.headLength()) { all.words.inWordsStyledText(from.head(textStandsTableHead, it)) },
            count = from.count(),
        )
        else -> throw BadBytes("TextStands $variant")
    }

    fun textRows(from: FlatTextRows): TextRows = when (val variant = from.variant()) {
        FlatTextRowsVariant.Lines -> TextRows.Lines(
            window = all.documents.inDocumentsWindow(from.window(textRowsLinesWindow)),
        )
        FlatTextRowsVariant.Blocks -> TextRows.Blocks(
            first = from.first(),
            blocks = list(from.blocksLength()) { all.words.inWordsBlock(from.blocks(FlatInWordsBlock(), it)) },
        )
        FlatTextRowsVariant.Table -> TextRows.Table(
            first = from.first(),
            rows = list(from.rowsLength()) { all.words.inWordsTableRow(from.rows(textRowsTableRows, it)) },
        )
        else -> throw BadBytes("TextRows $variant")
    }

    fun textColors(from: FlatTextColors): TextColors = when (val variant = from.variant()) {
        FlatTextColorsVariant.Lines -> TextColors.Lines(
            first = from.first(),
            lines = list(from.linesLength()) { all.bytes.lineColors(from.lines(textColorsLinesLines, it)) },
        )
        FlatTextColorsVariant.Code -> TextColors.Code(
            block = from.block(),
            within = list(from.withinLength()) { from.within(it) },
            inks = list(from.inksLength()) { all.words.inWordsStyled(from.inks(textColorsCodeInks, it)) },
        )
        else -> throw BadBytes("TextColors $variant")
    }

    fun accountFacts(from: FlatAccountFacts): AccountFacts = AccountFacts(
        section = all.devices.inDevicesSection(from.section(accountFactsSection)),
        card = from.card(accountFactsCard)?.let { pairOfU64AndInDevicesPage(it) },
        deletion = from.deletion(accountFactsDeletion)?.let { all.devices.inDevicesDeletion(it) },
        asking = from.asking(accountFactsAsking)?.let { all.deletion.inDeletionPage(it) },
        offersDeletion = from.offersDeletion(),
        arrival = if (from.hasArrival()) all.devices.inDevicesArrival(from.arrival()) else null,
        approvals = all.devices.inDevicesApprovals(from.approvals(accountFactsApprovals)),
        setupRequest = from.setupRequest(accountFactsSetupRequest)?.let { setupRequest(it) },
        setupVisit = if (from.hasSetupVisit()) from.setupVisit() else null,
    )

    fun setupRequest(from: FlatSetupRequest): SetupRequest = SetupRequest(
        card = all.devices.inDevicesCardId(from.card(setupRequestCard)),
        handle = from.handle(),
    )

    fun rowPictures(from: FlatRowPictures): RowPictures = RowPictures(
        row = from.row(),
        pictures = list(from.picturesLength()) { pictureShows(from.pictures(rowPicturesPictures, it)) },
    )

    fun pictureShows(from: FlatPictureShows): PictureShows = PictureShows(
        small = all.documents.inDocumentsSmall(from.small(pictureShowsSmall)),
        opens = all.documents.inDocumentsOpening(from.opens(pictureShowsOpens)),
    )

    fun chatLinks(from: FlatChatLinks): ChatLinks = ChatLinks(
        chat = all.documents.inDocumentsChat(from.chat(chatLinksChat)),
        links = list(from.linksLength()) { pairOfInWordsTargetAndInDocumentsOpens(from.links(chatLinksLinks, it)) },
    )

    fun commandsFacts(from: FlatCommandsFacts): CommandsFacts = CommandsFacts(
        page = all.commands.inCommandsPage(from.page(commandsFactsPage)),
        emptied = from.emptied(),
    )

    fun stepNews(from: FlatStepNews): StepNews = StepNews(
        number = from.number(),
        isWhole = from.isWhole(),
        step = all.chat.inChatStep(from.step(stepNewsStep)),
        pictures = list(from.picturesLength()) { pictureShows(from.pictures(stepNewsPictures, it)) },
        faces = list(from.facesLength()) { pairOfFonsoIdAndFace(from.faces(stepNewsFaces, it)) },
        lines = list(from.linesLength()) { textLines(from.lines(stepNewsLines, it)) },
        copied = from.copied(stepNewsCopied)?.let { all.shells.inShellsCopied(it) },
        file = copyIs(from.file(stepNewsFile)),
    )

    fun textLines(from: FlatTextLines): TextLines = TextLines(
        text = from.text(),
        lines = all.shells.inShellsStepLines(from.lines(textLinesLines)),
    )

    fun searchNews(from: FlatSearchNews): SearchNews = SearchNews(
        number = from.number(),
        isWhole = from.isWhole(),
        state = all.chat.inChatFinding(from.state()),
        hits = list(from.hitsLength()) { all.chat.inChatHit(from.hits(searchNewsHits, it)) },
        hasMore = from.hasMore(),
        gap = from.gap(searchNewsGap)?.let { searchGapWords(it) },
    )

    fun searchGapWords(from: FlatSearchGapWords): SearchGapWords = when (val variant = from.variant()) {
        FlatSearchGapWordsVariant.Explained -> SearchGapWords.Explained(
            sentence = all.sentences.inSentencesSentence(from.sentence(searchGapWordsExplainedSentence)),
        )
        FlatSearchGapWordsVariant.Quoted -> SearchGapWords.Quoted(
            quoted = all.causes.inCausesQuoted(from.quoted(searchGapWordsQuotedQuoted)),
        )
        FlatSearchGapWordsVariant.Unexplained -> SearchGapWords.Unexplained
        else -> throw BadBytes("SearchGapWords $variant")
    }

    fun permissionsFacts(from: FlatPermissionsFacts): PermissionsFacts = PermissionsFacts(
        shown = permissionsShown(from.shown(permissionsFactsShown)),
        words = permissionsWords(from.words(permissionsFactsWords)),
        asking = from.asking(permissionsFactsAsking)?.let { all.permissions.inPermissionsAsking(it) },
        cannotSign = from.cannotSign(permissionsFactsCannotSign)?.let { all.approval.inApprovalNotHere(it) },
        troubles = list(from.troublesLength()) { permissionTrouble(from.troubles(permissionsFactsTroubles, it)) },
        headings = list(from.headingsLength()) { linkedHeading(from.headings(permissionsFactsHeadings, it)) },
        alsoEnds = from.alsoEnds(permissionsFactsAlsoEnds)?.let { alsoEnds(it) },
        warnings = list(from.warningsLength()) { permissionWarning(from.warnings(permissionsFactsWarnings, it)) },
    )

    fun permissionsShown(from: FlatPermissionsShown): PermissionsShown = when (val variant = from.variant()) {
        FlatPermissionsShownVariant.Holders -> PermissionsShown.Holders(
            page = all.permissions.inPermissionsPage(from.page(permissionsShownHoldersPage)),
        )
        FlatPermissionsShownVariant.Holder -> PermissionsShown.Holder(
            page = all.permissions.inPermissionsHolderPage(from.holderPage(permissionsShownHolderHolderPage)),
        )
        FlatPermissionsShownVariant.Search -> PermissionsShown.Search(found = permissionsFound(from.found(permissionsShownSearchFound)))
        FlatPermissionsShownVariant.Question -> PermissionsShown.Question
        else -> throw BadBytes("PermissionsShown $variant")
    }

    fun permissionsFound(from: FlatPermissionsFound): PermissionsFound = PermissionsFound(
        text = from.text(),
        found = list(from.foundLength()) { all.permissions.inPermissionsFound(from.found(permissionsFoundFound, it)) },
        checkedAt = if (from.hasCheckedAt()) from.checkedAt() else null,
        notes = list(from.notesLength()) { all.permissions.inPermissionsNote(from.notes(permissionsFoundNotes, it)) },
        said = list(from.saidLength()) { all.permissions.inPermissionsSaid(from.said(permissionsFoundSaid, it)) },
    )

    fun permissionsWords(from: FlatPermissionsWords): PermissionsWords = PermissionsWords(
        list = from.list(permissionsWordsList)?.let { listWords(it) },
        holder = from.holder(permissionsWordsHolder)?.let { holderPageWords(it) },
        notes = list(from.notesLength()) { permissionLines(from.notes(permissionsWordsNotes, it)) },
        said = list(from.saidLength()) { all.sentences.inSentencesSentence(from.said(permissionsWordsSaid, it)) },
        rows = list(from.rowsLength()) { permissionWords(from.rows(permissionsWordsRows, it)) },
        reading = all.sentences.inSentencesSentence(from.reading(permissionsWordsReading)),
        asking = from.asking(permissionsWordsAsking)?.let { askingWords(it) },
    )

    fun listWords(from: FlatListWords): ListWords = ListWords(
        title = all.sentences.inSentencesSentence(from.title(listWordsTitle)),
        intro = all.sentences.inSentencesSentence(from.intro(listWordsIntro)),
        checked = from.checked(listWordsChecked)?.let { all.sentences.inSentencesSentence(it) },
        search = all.sentences.inSentencesSentence(from.search(listWordsSearch)),
        fonsos = all.sentences.inSentencesSentence(from.fonsos(listWordsFonsos)),
        others = all.sentences.inSentencesSentence(from.others(listWordsOthers)),
        empty = from.empty(listWordsEmpty)?.let { all.sentences.inSentencesSentence(it) },
        wentBack = list(from.wentBackLength()) { wentBackWords(from.wentBack(listWordsWentBack, it)) },
        holders = list(from.holdersLength()) { holderWords(from.holders(listWordsHolders, it)) },
    )

    fun wentBackWords(from: FlatWentBackWords): WentBackWords = WentBackWords(
        notice = all.sentences.inSentencesSentence(from.notice(wentBackWordsNotice)),
        dismiss = from.dismiss(wentBackWordsDismiss)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun holderWords(from: FlatHolderWords): HolderWords = HolderWords(
        title = all.sentences.inSentencesSentence(from.title(holderWordsTitle)),
        count = all.sentences.inSentencesSentence(from.count(holderWordsCount)),
        note = from.note(holderWordsNote)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun holderPageWords(from: FlatHolderPageWords): HolderPageWords = HolderPageWords(
        holder = holderWords(from.holder(holderPageWordsHolder)),
        empty = from.empty(holderPageWordsEmpty)?.let { all.sentences.inSentencesSentence(it) },
        confirmAll = list(from.confirmAllLength()) { confirmAllWords(from.confirmAll(holderPageWordsConfirmAll, it)) },
    )

    fun confirmAllWords(from: FlatConfirmAllWords): ConfirmAllWords = ConfirmAllWords(
        title = all.sentences.inSentencesSentence(from.title(confirmAllWordsTitle)),
        count = from.count(confirmAllWordsCount)?.let { all.sentences.inSentencesSentence(it) },
        button = all.sentences.inSentencesSentence(from.button(confirmAllWordsButton)),
    )

    fun permissionLines(from: FlatPermissionLines): PermissionLines = PermissionLines(
        title = all.sentences.inSentencesSentence(from.title(permissionLinesTitle)),
        text = from.text(permissionLinesText)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun permissionWords(from: FlatPermissionWords): PermissionWords = PermissionWords(
        row = RowKeyOfPermissions(from.row()),
        mark = from.mark(permissionWordsMark)?.let { all.sentences.inSentencesSentence(it) },
        worker = from.worker(permissionWordsWorker)?.let { all.sentences.inSentencesSentence(it) },
        mail = list(from.mailLength()) { all.sentences.inSentencesSentence(from.mail(permissionWordsMail, it)) },
        methods = from.methods(permissionWordsMethods)?.let { all.sentences.inSentencesSentence(it) },
        reach = list(from.reachLength()) { all.sentences.inSentencesSentence(from.reach(permissionWordsReach, it)) },
        left = from.left(permissionWordsLeft)?.let { all.sentences.inSentencesSentence(it) },
        doesntCount = from.doesntCount(permissionWordsDoesntCount)?.let { all.sentences.inSentencesSentence(it) },
        old = list(from.oldLength()) { all.sentences.inSentencesSentence(from.old(permissionWordsOld, it)) },
        states = list(from.statesLength()) { stateWords(from.states(permissionWordsStates, it)) },
        also = list(from.alsoLength()) { all.sentences.inSentencesSentence(from.also(permissionWordsAlso, it)) },
        onComputer = from.onComputer(permissionWordsOnComputer)?.let { all.sentences.inSentencesSentence(it) },
        stopped = list(from.stoppedLength()) { stoppedWords(from.stopped(permissionWordsStopped, it)) },
        confirms = list(from.confirmsLength()) { confirmWords(from.confirms(permissionWordsConfirms, it)) },
        problems = list(from.problemsLength()) { problemWords(from.problems(permissionWordsProblems, it)) },
        button = from.button(permissionWordsButton)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun stateWords(from: FlatStateWords): StateWords = StateWords(
        words = all.sentences.inSentencesSentence(from.words(stateWordsWords)),
        computer = from.computer()?.let { ComputerKey(it) },
    )

    fun stoppedWords(from: FlatStoppedWords): StoppedWords = StoppedWords(
        words = all.sentences.inSentencesSentence(from.words(stoppedWordsWords)),
        leadsTo = from.leadsTo(stoppedWordsLeadsTo)?.let { all.permissions.inPermissionsOtherRow(it) },
    )

    fun confirmWords(from: FlatConfirmWords): ConfirmWords = ConfirmWords(
        computer = ComputerKey(from.computer()),
        waits = from.waits(confirmWordsWaits)?.let { all.sentences.inSentencesSentence(it) },
        button = all.sentences.inSentencesSentence(from.button(confirmWordsButton)),
    )

    fun problemWords(from: FlatProblemWords): ProblemWords = ProblemWords(
        from = from.from(problemWordsFrom)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun askingWords(from: FlatAskingWords): AskingWords = when (val variant = from.variant()) {
        FlatAskingWordsVariant.Question -> AskingWords.Question(words = questionWords(from.words(askingWordsQuestionWords)))
        FlatAskingWordsVariant.Sheet -> AskingWords.Sheet(words = sheetWords(from.sheetWords(askingWordsSheetSheetWords)))
        FlatAskingWordsVariant.Instead -> AskingWords.Instead(
            words = insteadWords(from.insteadWords(askingWordsInsteadInsteadWords)),
        )
        else -> throw BadBytes("AskingWords $variant")
    }

    fun questionWords(from: FlatQuestionWords): QuestionWords = QuestionWords(
        title = all.sentences.inSentencesSentence(from.title(questionWordsTitle)),
        whom = all.sentences.inSentencesSentence(from.whom(questionWordsWhom)),
        sentence = from.sentence(questionWordsSentence)?.let { all.sentences.inSentencesSentence(it) },
        mail = list(from.mailLength()) { all.sentences.inSentencesSentence(from.mail(questionWordsMail, it)) },
        afterwards = list(from.afterwardsLength()) { all.sentences.inSentencesSentence(from.afterwards(questionWordsAfterwards, it)) },
        choices = list(from.choicesLength()) { choiceWords(from.choices(questionWordsChoices, it)) },
    )

    fun choiceWords(from: FlatChoiceWords): ChoiceWords = ChoiceWords(
        title = all.sentences.inSentencesSentence(from.title(choiceWordsTitle)),
        text = from.text(choiceWordsText)?.let { all.sentences.inSentencesSentence(it) },
        button = all.sentences.inSentencesSentence(from.button(choiceWordsButton)),
    )

    fun sheetWords(from: FlatSheetWords): SheetWords = SheetWords(
        title = all.sentences.inSentencesSentence(from.title(sheetWordsTitle)),
        some = from.some(sheetWordsSome)?.let { all.sentences.inSentencesSentence(it) },
        parts = list(from.partsLength()) { partWords(from.parts(sheetWordsParts, it)) },
        leftOut = list(from.leftOutLength()) { leftOutWords(from.leftOut(sheetWordsLeftOut, it)) },
        afterwards = list(from.afterwardsLength()) { all.sentences.inSentencesSentence(from.afterwards(sheetWordsAfterwards, it)) },
        button = from.button(sheetWordsButton)?.let { all.sentences.inSentencesSentence(it) },
        scroll = from.scroll(sheetWordsScroll)?.let { all.sentences.inSentencesSentence(it) },
        blocked = from.blocked(sheetWordsBlocked)?.let { all.sentences.inSentencesSentence(it) },
        notSigned = from.notSigned(sheetWordsNotSigned)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun partWords(from: FlatPartWords): PartWords = PartWords(
        reach = list(from.reachLength()) { all.sentences.inSentencesSentence(from.reach(partWordsReach, it)) },
    )

    fun leftOutWords(from: FlatLeftOutWords): LeftOutWords = LeftOutWords(
        name = from.name(leftOutWordsName)?.let { all.sentences.inSentencesSentence(it) },
        reason = all.sentences.inSentencesSentence(from.reason(leftOutWordsReason)),
    )

    fun insteadWords(from: FlatInsteadWords): InsteadWords = InsteadWords(
        title = from.title(insteadWordsTitle)?.let { all.sentences.inSentencesSentence(it) },
        leftOut = list(from.leftOutLength()) { leftOutWords(from.leftOut(insteadWordsLeftOut, it)) },
    )

    fun permissionTrouble(from: FlatPermissionTrouble): PermissionTrouble = PermissionTrouble(
        about = aboutPermission(from.about(permissionTroubleAbout)),
        trouble = all.causes.inCausesTrouble(from.trouble(permissionTroubleTrouble)),
    )

    fun aboutPermission(from: FlatAboutPermission): AboutPermission = when (val variant = from.variant()) {
        FlatAboutPermissionVariant.List -> AboutPermission.List(computer = ComputerKey(from.computer()))
        FlatAboutPermissionVariant.Module -> AboutPermission.Module(computer = ComputerKey(from.computer()), module = from.module())
        FlatAboutPermissionVariant.Place -> AboutPermission.Place(
            row = RowKeyOfPermissions(from.row()),
            computer = ComputerKey(from.computer()),
        )
        FlatAboutPermissionVariant.Said -> AboutPermission.Said(id = from.id())
        FlatAboutPermissionVariant.Question -> AboutPermission.Question
        else -> throw BadBytes("AboutPermission $variant")
    }

    fun linkedHeading(from: FlatLinkedHeading): LinkedHeading = LinkedHeading(
        parent = RowKeyOfPermissions(from.parent()),
        heading = all.sentences.inSentencesSentence(from.heading(linkedHeadingHeading)),
    )

    fun alsoEnds(from: FlatAlsoEnds): AlsoEnds = AlsoEnds(
        question = QuestionIdOfPermissions(from.question()),
        heading = all.sentences.inSentencesSentence(from.heading(alsoEndsHeading)),
        choices = list(from.choicesLength()) { endsWithChoice(from.choices(alsoEndsChoices, it)) },
    )

    fun endsWithChoice(from: FlatEndsWithChoice): EndsWithChoice = EndsWithChoice(
        ends = list(from.endsLength()) { alsoEnding(from.ends(endsWithChoiceEnds, it)) },
    )

    fun alsoEnding(from: FlatAlsoEnding): AlsoEnding = AlsoEnding(
        words = alsoEndingWords(from.words(alsoEndingWords)),
        places = from.places(alsoEndingPlaces)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun alsoEndingWords(from: FlatAlsoEndingWords): AlsoEndingWords = when (val variant = from.variant()) {
        FlatAlsoEndingWordsVariant.Ours -> AlsoEndingWords.Ours(
            paragraphs = list(from.paragraphsLength()) { all.causes.inCausesParagraph(from.paragraphs(alsoEndingWordsOursParagraphs, it)) },
        )
        FlatAlsoEndingWordsVariant.AsWritten -> AlsoEndingWords.AsWritten(text = from.text())
        else -> throw BadBytes("AlsoEndingWords $variant")
    }

    fun permissionWarning(from: FlatPermissionWarning): PermissionWarning = PermissionWarning(
        heading = all.sentences.inSentencesSentence(from.heading(permissionWarningHeading)),
        text = from.text(permissionWarningText)?.let { all.sentences.inSentencesSentence(it) },
        reasons = list(from.reasonsLength()) { all.causes.inCausesTrouble(from.reasons(permissionWarningReasons, it)) },
    )

    fun shareFacts(from: FlatShareFacts): ShareFacts = ShareFacts(
        fonsos = list(from.fonsosLength()) { all.views.shareFonso(from.fonsos(shareFactsFonsos, it)) },
        rooms = list(from.roomsLength()) { all.views.shareRoom(from.rooms(shareFactsRooms, it)) },
        sent = from.sent(shareFactsSent)?.let { sentShare(it) },
    )

    fun sentShare(from: FlatSentShare): SentShare = SentShare(
        staged = from.staged(),
        to = list(from.toLength()) { pairOfShareToAndBecame(from.to(sentShareTo, it)) },
    )

    fun shareTo(from: FlatShareTo): ShareTo = when (val variant = from.variant()) {
        FlatShareToVariant.Fonso -> ShareTo.Fonso(fonso = FonsoId(from.fonso()))
        FlatShareToVariant.Room -> ShareTo.Room(room = RoomId(from.room()), on = ComputerKey(from.on()))
        else -> throw BadBytes("ShareTo $variant")
    }

    fun became(from: FlatBecame): Became = when (val variant = from.variant()) {
        FlatBecameVariant.Sending -> Became.Sending
        FlatBecameVariant.Later -> Became.Later(
            computer = from.computer(becameLaterComputer)?.let { all.views.computerName(it) },
        )
        FlatBecameVariant.Sent -> Became.Sent
        FlatBecameVariant.Refused -> Became.Refused(
            why = from.why(becameRefusedWhy)?.let { all.sentences.inSentencesSentence(it) },
            roomHasEnded = from.roomHasEnded(),
        )
        FlatBecameVariant.MayHaveArrived -> Became.MayHaveArrived
        FlatBecameVariant.Gone -> Became.Gone
        else -> throw BadBytes("Became $variant")
    }

    fun fieldsFacts(from: FlatFieldsFacts): FieldsFacts = FieldsFacts(
        fields = list(from.fieldsLength()) { fieldFacts(from.fields(fieldsFactsFields, it)) },
    )

    fun fieldFacts(from: FlatFieldFacts): FieldFacts = FieldFacts(
        field = writingField(from.field(fieldFactsField)),
        edition = from.edition(),
        strip = from.strip(fieldFactsStrip)?.let { all.voice.inVoiceStrip(it) },
        offers = from.offers(fieldFactsOffers)?.let { all.voice.inVoiceOffers(it) },
        trouble = from.trouble(fieldFactsTrouble)?.let { all.causes.inCausesTrouble(it) },
        hasButton = from.hasButton(),
        inRoom = from.inRoom(fieldFactsInRoom)?.let { fieldInRoom(it) },
        left = if (from.hasLeft()) from.left() else null,
        tooManyBytes = if (from.hasTooManyBytes()) from.tooManyBytes() else null,
        recordingOn = from.recordingOn()?.let { ComputerKey(it) },
        recordingComputer = from.recordingComputer(fieldFactsRecordingComputer)?.let { all.views.computerName(it) },
    )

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

    fun fieldInRoom(from: FlatFieldInRoom): FieldInRoom = FieldInRoom(
        addresses = all.rooms.inRoomsAddresses(from.addresses()),
        mayBeUrgent = from.mayBeUrgent(),
    )

    fun callsFacts(from: FlatCallsFacts): CallsFacts = CallsFacts(
        call = from.call(callsFactsCall)?.let { callPage(it) },
        asks = from.asks(callsFactsAsks)?.let { callConsent(it) },
        canBeCalled = list(from.canBeCalledLength()) { FonsoId(from.canBeCalled(it)) },
    )

    fun callPage(from: FlatCallPage): CallPage = CallPage(
        call = callNumber(from.call(callPageCall)),
        fonso = FonsoId(from.fonso()),
        name = from.name(),
        computer = from.computer()?.let { ComputerKey(it) },
        card = from.card(callPageCard)?.let { all.merge.approvalKey(it) },
        trouble = from.trouble(callPageTrouble)?.let { all.causes.inCausesTrouble(it) },
        state = all.call.inCallState(from.state(callPageState)),
        face = all.views.face(from.face(callPageFace)),
        isMuted = from.isMuted(),
        isOnHold = from.isOnHold(),
        camera = all.call.inCallCameraPage(from.camera(callPageCamera)),
        said = from.said(callPageSaid)?.let { all.call.inCallSaid(it) },
        doing = if (from.hasDoing()) all.call.inCallDoing(from.doing()) else null,
        isConnectingAgain = from.isConnectingAgain(),
        closesByItself = from.closesByItself(),
        canTryAgain = from.canTryAgain(),
    )

    fun callNumber(from: FlatCallNumber): CallNumber = CallNumber(
        high = from.high(),
        low = from.low(),
    )

    fun callConsent(from: FlatCallConsent): CallConsent = CallConsent(
        call = callNumber(from.call(callConsentCall)),
        fonso = FonsoId(from.fonso()),
        provider = from.provider(),
        getsUpdates = from.getsUpdates(),
    )

    fun shortcut(from: FlatShortcut): Shortcut = Shortcut(
        fonso = FonsoId(from.fonso()),
        name = from.name(),
        face = all.views.face(from.face(shortcutFace)),
    )

    fun recordFacts(from: FlatRecordFacts): RecordFacts = RecordFacts(
        number = from.number(),
        text = from.text(recordFactsText)?.let { recordText(it) },
    )

    fun recordText(from: FlatRecordText): RecordText = RecordText(
        from = if (from.hasFrom()) from.from() else null,
        until = if (from.hasUntil()) from.until() else null,
        lines = from.lines(),
        pieces = from.pieces(),
    )

    fun storageFacts(from: FlatStorageFacts): StorageFacts = StorageFacts(
        rows = list(from.rowsLength()) { storageLine(from.rows(storageFactsRows, it)) },
        sum = if (from.hasSum()) from.sum() else null,
        isClearing = from.isClearing(),
    )

    fun storageLine(from: FlatStorageLine): StorageLine = StorageLine(
        row = storageRow(from.row()),
        bytes = if (from.hasBytes()) from.bytes() else null,
        canBeCleared = from.canBeCleared(),
    )

    fun storageRow(number: Int): StorageRow = StorageRow.entries[number]

    fun recorderOrder(from: FlatRecorderOrder): RecorderOrder = when (val variant = from.variant()) {
        FlatRecorderOrderVariant.Record -> RecorderOrder.Record(recording = RecordingIdOfVoice(from.recording()), file = from.file())
        FlatRecorderOrderVariant.Stop -> RecorderOrder.Stop(recording = RecordingIdOfVoice(from.recording()))
        else -> throw BadBytes("RecorderOrder $variant")
    }

    fun callOrder(from: FlatCallOrder): CallOrder = when (val variant = from.variant()) {
        FlatCallOrderVariant.HangUpAll -> CallOrder.HangUpAll
        FlatCallOrderVariant.Gate -> CallOrder.Gate(
            call = from.call(callOrderGateCall)?.let { callNumber(it) },
            sound = from.sound(),
            picture = from.picture(),
            until = from.until(),
        )
        FlatCallOrderVariant.Prepare -> CallOrder.Prepare(
            call = callNumber(from.prepareCall(callOrderPreparePrepareCall)),
            fonso = FonsoId(from.fonso()),
            name = from.name(),
        )
        FlatCallOrderVariant.MakeOffer -> CallOrder.MakeOffer(
            call = callNumber(from.makeOfferCall(callOrderMakeOfferMakeOfferCall)),
            kind = all.call.inCallKind(from.kind()),
        )
        FlatCallOrderVariant.Close -> CallOrder.Close(
            call = callNumber(from.closeCall(callOrderCloseCloseCall)),
            close = CloseIdOfCall(from.close()),
        )
        FlatCallOrderVariant.Say -> CallOrder.Say(
            call = callNumber(from.sayCall(callOrderSaySayCall)),
            say = SayIdOfCall(from.say()),
            message = MessageOfCall(bytes(from.messageAsByteBuffer())),
        )
        FlatCallOrderVariant.Connect -> CallOrder.Connect(
            call = callNumber(from.connectCall(callOrderConnectConnectCall)),
            sdp = SdpOfCall(from.sdp()),
        )
        FlatCallOrderVariant.Activate -> CallOrder.Activate(call = callNumber(from.activateCall(callOrderActivateActivateCall)))
        FlatCallOrderVariant.StartCamera -> CallOrder.StartCamera(
            call = callNumber(from.startCameraCall(callOrderStartCameraStartCameraCall)),
            camera = CameraIdOfCall(from.camera()),
            lens = all.call.inCallLens(from.lens()),
        )
        FlatCallOrderVariant.StopCamera -> CallOrder.StopCamera(
            call = callNumber(from.stopCameraCall(callOrderStopCameraStopCameraCall)),
        )
        FlatCallOrderVariant.Farewell -> CallOrder.Farewell(call = callNumber(from.farewellCall(callOrderFarewellFarewellCall)))
        FlatCallOrderVariant.HangUp -> CallOrder.HangUp(call = callNumber(from.hangUpCall(callOrderHangUpHangUpCall)))
        else -> throw BadBytes("CallOrder $variant")
    }

    fun addingDestination(from: FlatAddingDestination): AddingDestination = when (val variant = from.variant()) {
        FlatAddingDestinationVariant.AndroidSettings -> AddingDestination.AndroidSettings
        FlatAddingDestinationVariant.Computers -> AddingDestination.Computers
        FlatAddingDestinationVariant.Computer -> AddingDestination.Computer(computer = ComputerKey(from.computer()))
        else -> throw BadBytes("AddingDestination $variant")
    }

    private fun pairOfComputerKeyAndI64(from: FlatPairOfComputerKeyAndI64) = Pair(ComputerKey(from.first()), from.second())

    private fun pairOfComputerKeyAndInChangesOwed(from: FlatPairOfComputerKeyAndInChangesOwed) = Pair(ComputerKey(from.first()), all.changes.inChangesOwed(from.second(pairOfComputerKeyAndInChangesOwedSecond)))

    private fun pairOfFonsoIdAndFace(from: FlatPairOfFonsoIdAndFace) = Pair(FonsoId(from.first()), all.views.face(from.second(pairOfFonsoIdAndFaceSecond)))

    private fun pairOfInNotesDraftIdAndInNotesNotBegun(from: FlatPairOfInNotesDraftIdAndInNotesNotBegun) = Pair(DraftIdOfNotes(from.first()), all.notes.inNotesNotBegun(from.second(pairOfInNotesDraftIdAndInNotesNotBegunSecond)))

    private fun pairOfInNotesDraftIdAndInNotesNoteKey(from: FlatPairOfInNotesDraftIdAndInNotesNoteKey) = Pair(DraftIdOfNotes(from.first()), NoteKeyOfNotes(from.second()))

    private fun pairOfInWordsTargetAndInDocumentsOpens(from: FlatPairOfInWordsTargetAndInDocumentsOpens) = Pair(all.words.inWordsTarget(from.first(pairOfInWordsTargetAndInDocumentsOpensFirst)), all.documents.inDocumentsOpens(from.second(pairOfInWordsTargetAndInDocumentsOpensSecond)))

    private fun pairOfShareToAndBecame(from: FlatPairOfShareToAndBecame) = Pair(shareTo(from.first(pairOfShareToAndBecameFirst)), became(from.second(pairOfShareToAndBecameSecond)))

    private fun pairOfU64AndInDevicesPage(from: FlatPairOfU64AndInDevicesPage) = Pair(from.first(), all.devices.inDevicesPage(from.second(pairOfU64AndInDevicesPageSecond)))

    private fun homeRowRows(from: FlatHomeRowRows): ListChange<HomeRow> {
        val count = from.stepsLength()
        if (from.fresh()) return ListChange.Fresh(list(count) { all.views.homeRow(from.steps(homeRowRowsStep, it).row(homeRowRowsRow)) })
        return ListChange.Changes(
            list(count) { place ->
                homeRowRowsStep(from.steps(homeRowRowsStep, place))
            },
        )
    }

    private fun homeRowRowsStep(from: FlatHomeRowStep): Change<HomeRow> = when (val step = from.step()) {
        FlatStep.Remove -> Change.Remove(FonsoId(from.key()))
        FlatStep.Put -> Change.Put(from.after()?.let { FonsoId(it) }, all.views.homeRow(from.row(homeRowRowsRow)))
        FlatStep.Replace -> Change.Replace(all.views.homeRow(from.row(homeRowRowsRow)))
        else -> throw BadBytes("step $step")
    }

    private fun needsRowRows(from: FlatNeedsRowRows): ListChange<NeedsRow> {
        val count = from.stepsLength()
        if (from.fresh()) return ListChange.Fresh(list(count) { all.views.needsRow(from.steps(needsRowRowsStep, it).row(needsRowRowsRow)) })
        return ListChange.Changes(
            list(count) { place ->
                needsRowRowsStep(from.steps(needsRowRowsStep, place))
            },
        )
    }

    private fun needsRowRowsStep(from: FlatNeedsRowStep): Change<NeedsRow> = when (val step = from.step()) {
        FlatStep.Remove -> Change.Remove(all.views.needsKey(from.key(needsRowRowsKey)))
        FlatStep.Put -> Change.Put(from.after(needsRowRowsAfter)?.let { all.views.needsKey(it) }, all.views.needsRow(from.row(needsRowRowsRow)))
        FlatStep.Replace -> Change.Replace(all.views.needsRow(from.row(needsRowRowsRow)))
        else -> throw BadBytes("step $step")
    }

    private fun roomLineRows(from: FlatRoomLineRows): ListChange<RoomLine> {
        val count = from.stepsLength()
        if (from.fresh()) return ListChange.Fresh(list(count) { all.views.roomLine(from.steps(roomLineRowsStep, it).row(roomLineRowsRow)) })
        return ListChange.Changes(
            list(count) { place ->
                roomLineRowsStep(from.steps(roomLineRowsStep, place))
            },
        )
    }

    private fun roomLineRowsStep(from: FlatRoomLineStep): Change<RoomLine> = when (val step = from.step()) {
        FlatStep.Remove -> Change.Remove(RoomId(from.key()))
        FlatStep.Put -> Change.Put(from.after()?.let { RoomId(it) }, all.views.roomLine(from.row(roomLineRowsRow)))
        FlatStep.Replace -> Change.Replace(all.views.roomLine(from.row(roomLineRowsRow)))
        else -> throw BadBytes("step $step")
    }
}
