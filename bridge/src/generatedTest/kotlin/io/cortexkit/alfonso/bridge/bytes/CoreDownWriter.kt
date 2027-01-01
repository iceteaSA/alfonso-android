// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.CallConsent
import io.cortexkit.alfonso.bridge.CallNumber
import io.cortexkit.alfonso.bridge.CallOrder
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.CallsFacts
import io.cortexkit.alfonso.bridge.Change
import io.cortexkit.alfonso.bridge.ChatLinks
import io.cortexkit.alfonso.bridge.ChoiceWords
import io.cortexkit.alfonso.bridge.CommandsFacts
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ConfirmAllWords
import io.cortexkit.alfonso.bridge.ConfirmWords
import io.cortexkit.alfonso.bridge.Content
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.DocumentNews
import io.cortexkit.alfonso.bridge.DocumentText
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.EndsWithChoice
import io.cortexkit.alfonso.bridge.Face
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
import io.cortexkit.alfonso.bridge.NeedsKey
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
import io.cortexkit.alfonso.bridge.QuestionWords
import io.cortexkit.alfonso.bridge.RecordFacts
import io.cortexkit.alfonso.bridge.RecordText
import io.cortexkit.alfonso.bridge.RecorderOrder
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.RemovalFacts
import io.cortexkit.alfonso.bridge.RemovalOffer
import io.cortexkit.alfonso.bridge.Reply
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
import io.cortexkit.alfonso.bridge.TextColors
import io.cortexkit.alfonso.bridge.TextIs
import io.cortexkit.alfonso.bridge.TextLines
import io.cortexkit.alfonso.bridge.TextRows
import io.cortexkit.alfonso.bridge.TextStands
import io.cortexkit.alfonso.bridge.VersionContent
import io.cortexkit.alfonso.bridge.VersionIs
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.Waits
import io.cortexkit.alfonso.bridge.WentBackWords
import io.cortexkit.alfonso.bridge.WouldBeLost
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.changes.Owed as OwedOfChanges
import io.cortexkit.alfonso.bridge.devices.Page as PageOfDevices
import io.cortexkit.alfonso.bridge.documents.Opens as OpensOfDocuments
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
import io.cortexkit.alfonso.bridge.flat.AlsoEnding as FlatAlsoEnding
import io.cortexkit.alfonso.bridge.flat.AlsoEndingWords as FlatAlsoEndingWords
import io.cortexkit.alfonso.bridge.flat.AlsoEndingWordsVariant as FlatAlsoEndingWordsVariant
import io.cortexkit.alfonso.bridge.flat.AlsoEnds as FlatAlsoEnds
import io.cortexkit.alfonso.bridge.flat.AppFacts as FlatAppFacts
import io.cortexkit.alfonso.bridge.flat.Ask as FlatAsk
import io.cortexkit.alfonso.bridge.flat.AskVariant as FlatAskVariant
import io.cortexkit.alfonso.bridge.flat.AskingWords as FlatAskingWords
import io.cortexkit.alfonso.bridge.flat.AskingWordsVariant as FlatAskingWordsVariant
import io.cortexkit.alfonso.bridge.flat.Batch as FlatBatch
import io.cortexkit.alfonso.bridge.flat.Became as FlatBecame
import io.cortexkit.alfonso.bridge.flat.BecameVariant as FlatBecameVariant
import io.cortexkit.alfonso.bridge.flat.BeforeAdding as FlatBeforeAdding
import io.cortexkit.alfonso.bridge.flat.CallConsent as FlatCallConsent
import io.cortexkit.alfonso.bridge.flat.CallNumber as FlatCallNumber
import io.cortexkit.alfonso.bridge.flat.CallOrder as FlatCallOrder
import io.cortexkit.alfonso.bridge.flat.CallOrderVariant as FlatCallOrderVariant
import io.cortexkit.alfonso.bridge.flat.CallPage as FlatCallPage
import io.cortexkit.alfonso.bridge.flat.CallsFacts as FlatCallsFacts
import io.cortexkit.alfonso.bridge.flat.ChatLinks as FlatChatLinks
import io.cortexkit.alfonso.bridge.flat.ChoiceWords as FlatChoiceWords
import io.cortexkit.alfonso.bridge.flat.CommandsFacts as FlatCommandsFacts
import io.cortexkit.alfonso.bridge.flat.ConfirmAllWords as FlatConfirmAllWords
import io.cortexkit.alfonso.bridge.flat.ConfirmWords as FlatConfirmWords
import io.cortexkit.alfonso.bridge.flat.Content as FlatContent
import io.cortexkit.alfonso.bridge.flat.ContentVariant as FlatContentVariant
import io.cortexkit.alfonso.bridge.flat.CopyIs as FlatCopyIs
import io.cortexkit.alfonso.bridge.flat.CopyIsVariant as FlatCopyIsVariant
import io.cortexkit.alfonso.bridge.flat.DocumentNews as FlatDocumentNews
import io.cortexkit.alfonso.bridge.flat.DocumentText as FlatDocumentText
import io.cortexkit.alfonso.bridge.flat.End as FlatEnd
import io.cortexkit.alfonso.bridge.flat.EndVariant as FlatEndVariant
import io.cortexkit.alfonso.bridge.flat.EndsWithChoice as FlatEndsWithChoice
import io.cortexkit.alfonso.bridge.flat.FieldFacts as FlatFieldFacts
import io.cortexkit.alfonso.bridge.flat.FieldInRoom as FlatFieldInRoom
import io.cortexkit.alfonso.bridge.flat.FieldsFacts as FlatFieldsFacts
import io.cortexkit.alfonso.bridge.flat.Given as FlatGiven
import io.cortexkit.alfonso.bridge.flat.GivenVariant as FlatGivenVariant
import io.cortexkit.alfonso.bridge.flat.HolderPageWords as FlatHolderPageWords
import io.cortexkit.alfonso.bridge.flat.HolderWords as FlatHolderWords
import io.cortexkit.alfonso.bridge.flat.HomeRowRows as FlatHomeRowRows
import io.cortexkit.alfonso.bridge.flat.HomeRowStep as FlatHomeRowStep
import io.cortexkit.alfonso.bridge.flat.InField as FlatInField
import io.cortexkit.alfonso.bridge.flat.InShare as FlatInShare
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
import io.cortexkit.alfonso.bridge.flat.RecordFacts as FlatRecordFacts
import io.cortexkit.alfonso.bridge.flat.RecordText as FlatRecordText
import io.cortexkit.alfonso.bridge.flat.RecorderOrder as FlatRecorderOrder
import io.cortexkit.alfonso.bridge.flat.RecorderOrderVariant as FlatRecorderOrderVariant
import io.cortexkit.alfonso.bridge.flat.Refused as FlatRefused
import io.cortexkit.alfonso.bridge.flat.RefusedVariant as FlatRefusedVariant
import io.cortexkit.alfonso.bridge.flat.RemovalFacts as FlatRemovalFacts
import io.cortexkit.alfonso.bridge.flat.RemovalOffer as FlatRemovalOffer
import io.cortexkit.alfonso.bridge.flat.Reply as FlatReply
import io.cortexkit.alfonso.bridge.flat.RoomLineRows as FlatRoomLineRows
import io.cortexkit.alfonso.bridge.flat.RoomLineStep as FlatRoomLineStep
import io.cortexkit.alfonso.bridge.flat.RoomLinks as FlatRoomLinks
import io.cortexkit.alfonso.bridge.flat.RoomsFacts as FlatRoomsFacts
import io.cortexkit.alfonso.bridge.flat.RowPictures as FlatRowPictures
import io.cortexkit.alfonso.bridge.flat.SearchGapWords as FlatSearchGapWords
import io.cortexkit.alfonso.bridge.flat.SearchGapWordsVariant as FlatSearchGapWordsVariant
import io.cortexkit.alfonso.bridge.flat.SearchNews as FlatSearchNews
import io.cortexkit.alfonso.bridge.flat.SentShare as FlatSentShare
import io.cortexkit.alfonso.bridge.flat.SetupRequest as FlatSetupRequest
import io.cortexkit.alfonso.bridge.flat.ShareFacts as FlatShareFacts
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
import io.cortexkit.alfonso.bridge.notes.DraftId as DraftIdOfNotes
import io.cortexkit.alfonso.bridge.notes.NotBegun as NotBegunOfNotes
import io.cortexkit.alfonso.bridge.notes.NoteKey as NoteKeyOfNotes
import io.cortexkit.alfonso.bridge.words.Target as TargetOfWords

/** Each function puts one value into the buffer and returns its place there. */
internal class CoreDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun next(from: Next): Int {
        val given = given(from.given)
        FlatNext.startNext(to)
        FlatNext.addGiven(to, given)
        FlatNext.addLoopRan(to, from.loopRan)
        return FlatNext.endNext(to)
    }

    fun given(from: Given): Int = when (from) {
        is Given.Question -> {
            val question = question(from.question)
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Question)
            FlatGiven.addQuestion(to, question)
            FlatGiven.endGiven(to)
        }
        is Given.TakeBack -> {
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.TakeBack)
            FlatGiven.addTakeBackQuestion(to, from.question)
            FlatGiven.endGiven(to)
        }
        is Given.Reply -> {
            val reply = reply(from.reply)
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Reply)
            FlatGiven.addReply(to, reply)
            FlatGiven.endGiven(to)
        }
        is Given.Batch -> {
            val batch = batch(from.batch)
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Batch)
            FlatGiven.addBatch(to, batch)
            FlatGiven.endGiven(to)
        }
        is Given.Recorder -> {
            val order = recorderOrder(from.order)
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Recorder)
            FlatGiven.addOrder(to, order)
            FlatGiven.endGiven(to)
        }
        is Given.Call -> {
            val callOrder = callOrder(from.order)
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Call)
            FlatGiven.addCallOrder(to, callOrder)
            FlatGiven.endGiven(to)
        }
        is Given.Show -> {
            val place = all.devices.inDevicesPlace(from.place)
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Show)
            FlatGiven.addPlace(to, place)
            FlatGiven.endGiven(to)
        }
        is Given.GoTo -> {
            val goTo = all.feature.goTo(from.goTo)
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.GoTo)
            FlatGiven.addGoTo(to, goTo)
            FlatGiven.endGiven(to)
        }
        is Given.AddingPlace -> {
            val destination = from.destination?.let { addingDestination(it) } ?: 0
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.AddingPlace)
            FlatGiven.addLife(to, from.life)
            FlatGiven.addDestination(to, destination)
            FlatGiven.endGiven(to)
        }
        is Given.Opens -> {
            val feature = text(from.feature)
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Opens)
            FlatGiven.addFeature(to, feature)
            FlatGiven.endGiven(to)
        }
        is Given.TakeAway -> {
            val gone = places(from.gone) { all.alerts.inAlertsGone(it) }
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.TakeAway)
            FlatGiven.addGone(to, gone)
            FlatGiven.endGiven(to)
        }
        is Given.Alert -> {
            val show = all.alerts.inAlertsShow(from.show)
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Alert)
            FlatGiven.addShow(to, show)
            FlatGiven.addReceipt(to, from.receipt)
            FlatGiven.endGiven(to)
        }
        is Given.DeleteTheOld -> {
            val keys = places(from.keys) { text(it) }
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.DeleteTheOld)
            FlatGiven.addKeys(to, keys)
            FlatGiven.endGiven(to)
        }
        Given.StartOver -> {
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.StartOver)
            FlatGiven.endGiven(to)
        }
        Given.Nothing -> {
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Nothing)
            FlatGiven.endGiven(to)
        }
        is Given.Stopped -> {
            val why = text(from.why)
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Stopped)
            FlatGiven.addStoppedGone(to, from.gone)
            FlatGiven.addWhy(to, why)
            FlatGiven.endGiven(to)
        }
        Given.Closed -> {
            FlatGiven.startGiven(to)
            FlatGiven.addVariant(to, FlatGivenVariant.Closed)
            FlatGiven.endGiven(to)
        }
    }

    fun question(from: Question): Int {
        val ask = ask(from.ask)
        FlatQuestion.startQuestion(to)
        FlatQuestion.addNumber(to, from.number)
        FlatQuestion.addAsk(to, ask)
        return FlatQuestion.endQuestion(to)
    }

    fun ask(from: Ask): Int = when (from) {
        is Ask.UnwrapKeys -> {
            val wrapped = bytes(from.wrapped)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.UnwrapKeys)
            FlatAsk.addWrapped(to, wrapped)
            FlatAsk.endAsk(to)
        }
        is Ask.WrapKey -> {
            val key = bytes(from.key)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.WrapKey)
            FlatAsk.addKey(to, key)
            FlatAsk.endAsk(to)
        }
        is Ask.Check -> {
            val check = all.approval.inApprovalCheck(from.check)
            val words = all.approvalwords.inApprovalwordsCheckWords(from.words)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.Check)
            FlatAsk.addCheck(to, check)
            FlatAsk.addWords(to, words)
            FlatAsk.endAsk(to)
        }
        is Ask.CheckFor -> {
            val checkFor = all.feature.checkFor(from.checkFor)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.CheckFor)
            FlatAsk.addCheckFor(to, checkFor)
            FlatAsk.endAsk(to)
        }
        is Ask.CheckAdding -> {
            val addingPrompt = addingPrompt(from.addingPrompt)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.CheckAdding)
            FlatAsk.addAddingPrompt(to, addingPrompt)
            FlatAsk.endAsk(to)
        }
        is Ask.ForAFeature -> {
            val what = all.feature.askAndroid(from.what)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.ForAFeature)
            FlatAsk.addWhat(to, what)
            FlatAsk.endAsk(to)
        }
        is Ask.CheckToRun -> {
            val title = text(from.title)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.CheckToRun)
            FlatAsk.addTitle(to, title)
            FlatAsk.endAsk(to)
        }
        is Ask.SignIn -> {
            val ask = all.join.inJoinAsk(from.ask)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.SignIn)
            FlatAsk.addAsk(to, ask)
            FlatAsk.endAsk(to)
        }
        is Ask.NewProofKey -> {
            val newProofKeyKey = text(from.key)
            val challenge = bytes(from.challenge)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.NewProofKey)
            FlatAsk.addNewProofKeyKey(to, newProofKeyKey)
            FlatAsk.addChallenge(to, challenge)
            FlatAsk.endAsk(to)
        }
        is Ask.Sign -> {
            val signKey = text(from.key)
            val challenge = bytes(from.challenge)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.Sign)
            FlatAsk.addSignKey(to, signKey)
            FlatAsk.addChallenge(to, challenge)
            FlatAsk.endAsk(to)
        }
        is Ask.DeleteKey -> {
            val deleteKeyKey = text(from.key)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.DeleteKey)
            FlatAsk.addDeleteKeyKey(to, deleteKeyKey)
            FlatAsk.endAsk(to)
        }
        is Ask.LookAtApprovalKey -> {
            val lookAtApprovalKeyKey = text(from.key)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.LookAtApprovalKey)
            FlatAsk.addLookAtApprovalKeyKey(to, lookAtApprovalKeyKey)
            FlatAsk.endAsk(to)
        }
        is Ask.ApprovalKey -> {
            val approvalKeyKey = text(from.key)
            val challenge = bytes(from.challenge)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.ApprovalKey)
            FlatAsk.addApprovalKeyKey(to, approvalKeyKey)
            FlatAsk.addChallenge(to, challenge)
            FlatAsk.endAsk(to)
        }
        is Ask.SignApproval -> {
            val signApprovalKey = text(from.key)
            val signApprovalWhat = prompt(from.what)
            val signApprovalWords = from.words?.let { all.approvalwords.inApprovalwordsCheckWords(it) } ?: 0
            val message = bytes(from.message)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.SignApproval)
            FlatAsk.addSignApprovalKey(to, signApprovalKey)
            FlatAsk.addSignApprovalWhat(to, signApprovalWhat)
            FlatAsk.addSignApprovalWords(to, signApprovalWords)
            FlatAsk.addMessage(to, message)
            FlatAsk.endAsk(to)
        }
        is Ask.TapKey -> {
            val tapKeyKey = text(from.key)
            val challenge = bytes(from.challenge)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.TapKey)
            FlatAsk.addTapKeyKey(to, tapKeyKey)
            FlatAsk.addChallenge(to, challenge)
            FlatAsk.endAsk(to)
        }
        is Ask.SignByTap -> {
            val signByTapKey = text(from.key)
            val message = bytes(from.message)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.SignByTap)
            FlatAsk.addSignByTapKey(to, signByTapKey)
            FlatAsk.addMessage(to, message)
            FlatAsk.endAsk(to)
        }
        is Ask.MakeSmaller -> {
            val photo = smallerPhoto(from.photo)
            FlatAsk.startAsk(to)
            FlatAsk.addVariant(to, FlatAskVariant.MakeSmaller)
            FlatAsk.addPhoto(to, photo)
            FlatAsk.endAsk(to)
        }
    }

    fun addingPrompt(from: AddingPrompt): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val line = from.line?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatAddingPrompt.startAddingPrompt(to)
        FlatAddingPrompt.addTitle(to, title)
        FlatAddingPrompt.addLine(to, line)
        return FlatAddingPrompt.endAddingPrompt(to)
    }

    fun prompt(from: Prompt): Int = when (from) {
        is Prompt.Account -> {
            FlatPrompt.startPrompt(to)
            FlatPrompt.addVariant(to, FlatPromptVariant.Account)
            FlatPrompt.addWhat(to, from.what.ordinal)
            FlatPrompt.endPrompt(to)
        }
        is Prompt.Adding -> {
            val addingPrompt = addingPrompt(from.addingPrompt)
            FlatPrompt.startPrompt(to)
            FlatPrompt.addVariant(to, FlatPromptVariant.Adding)
            FlatPrompt.addAddingPrompt(to, addingPrompt)
            FlatPrompt.endPrompt(to)
        }
        is Prompt.Card -> {
            FlatPrompt.startPrompt(to)
            FlatPrompt.addVariant(to, FlatPromptVariant.Card)
            FlatPrompt.addKind(to, from.kind.ordinal)
            FlatPrompt.endPrompt(to)
        }
        is Prompt.Feature -> {
            FlatPrompt.startPrompt(to)
            FlatPrompt.addVariant(to, FlatPromptVariant.Feature)
            FlatPrompt.addSentence(to, from.sentence.ordinal)
            FlatPrompt.endPrompt(to)
        }
    }

    fun smallerPhoto(from: SmallerPhoto): Int {
        val file = all.files.inFilesFile(from.file)
        FlatSmallerPhoto.startSmallerPhoto(to)
        FlatSmallerPhoto.addFile(to, file)
        from.maxBytes?.let { present { FlatSmallerPhoto.addMaxBytes(to, it) } }
        from.maxSide?.let { present { FlatSmallerPhoto.addMaxSide(to, it) } }
        return FlatSmallerPhoto.endSmallerPhoto(to)
    }

    fun reply(from: Reply): Int {
        val end = end(from.end)
        FlatReply.startReply(to)
        FlatReply.addId(to, from.id)
        FlatReply.addEnd(to, end)
        return FlatReply.endReply(to)
    }

    fun end(from: End): Int = when (from) {
        End.Done -> {
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.Done)
            FlatEnd.endEnd(to)
        }
        is End.Did -> {
            val done = all.changes.inChangesDone(from.done)
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.Did)
            FlatEnd.addDone(to, done)
            FlatEnd.endEnd(to)
        }
        is End.Draft -> {
            val draft = inField(from.draft)
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.Draft)
            FlatEnd.addDraft(to, draft)
            FlatEnd.endEnd(to)
        }
        is End.Staged -> {
            val share = inShare(from.share)
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.Staged)
            FlatEnd.addShare(to, share)
            FlatEnd.endEnd(to)
        }
        is End.RecordPiece -> {
            val text = text(from.text)
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.RecordPiece)
            FlatEnd.addText(to, text)
            FlatEnd.endEnd(to)
        }
        is End.Shared -> {
            val file = text(from.file)
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.Shared)
            FlatEnd.addFile(to, file)
            FlatEnd.endEnd(to)
        }
        is End.Refused -> {
            val why = refused(from.why)
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.Refused)
            FlatEnd.addWhy(to, why)
            FlatEnd.endEnd(to)
        }
        End.NotSent -> {
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.NotSent)
            FlatEnd.endEnd(to)
        }
        End.Restoring -> {
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.Restoring)
            FlatEnd.endEnd(to)
        }
        is End.MaybeArrived -> {
            val word = from.word?.let { text(it) } ?: 0
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.MaybeArrived)
            FlatEnd.addLooked(to, from.looked)
            FlatEnd.addWord(to, word)
            FlatEnd.endEnd(to)
        }
        is End.ContentReported -> {
            FlatEnd.startEnd(to)
            FlatEnd.addVariant(to, FlatEndVariant.ContentReported)
            FlatEnd.addReportStatus(to, from.reportStatus.ordinal)
            FlatEnd.endEnd(to)
        }
    }

    fun inField(from: InField): Int {
        val text = text(from.text)
        val files = places(from.files) { all.files.inFilesFile(it) }
        val takes = from.takes?.let { all.files.inFilesLimits(it) } ?: 0
        val trouble = from.trouble?.let { all.outbox.inOutboxFileTrouble(it) } ?: 0
        FlatInField.startInField(to)
        FlatInField.addText(to, text)
        from.at?.let { present { FlatInField.addAt(to, it) } }
        FlatInField.addEdition(to, from.edition)
        from.cursor?.let { present { FlatInField.addCursor(to, it) } }
        from.answers?.let { present { FlatInField.addAnswers(to, it) } }
        FlatInField.addUrgent(to, from.urgent)
        FlatInField.addFiles(to, files)
        FlatInField.addTakes(to, takes)
        FlatInField.addTrouble(to, trouble)
        return FlatInField.endInField(to)
    }

    fun inShare(from: InShare): Int {
        val files = places(from.files) { all.files.inFilesFile(it) }
        FlatInShare.startInShare(to)
        FlatInShare.addFiles(to, files)
        FlatInShare.addWasSent(to, from.wasSent)
        return FlatInShare.endInShare(to)
    }

    fun refused(from: Refused): Int = when (from) {
        Refused.Malformed -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.Malformed)
            FlatRefused.endRefused(to)
        }
        Refused.StorageFull -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.StorageFull)
            FlatRefused.endRefused(to)
        }
        Refused.Storage -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.Storage)
            FlatRefused.endRefused(to)
        }
        Refused.TooLate -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.TooLate)
            FlatRefused.endRefused(to)
        }
        Refused.Changed -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.Changed)
            FlatRefused.endRefused(to)
        }
        Refused.NotPaired -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.NotPaired)
            FlatRefused.endRefused(to)
        }
        Refused.Moving -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.Moving)
            FlatRefused.endRefused(to)
        }
        Refused.MovedAway -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.MovedAway)
            FlatRefused.endRefused(to)
        }
        Refused.WithoutPhotos -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.WithoutPhotos)
            FlatRefused.endRefused(to)
        }
        is Refused.Code -> {
            val code = text(from.code)
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.Code)
            FlatRefused.addCode(to, code)
            FlatRefused.endRefused(to)
        }
        is Refused.Files -> {
            val why = all.outbox.inOutboxFileTrouble(from.why)
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.Files)
            FlatRefused.addWhy(to, why)
            FlatRefused.endRefused(to)
        }
        is Refused.Photo -> {
            val photoWhy = all.question.inQuestionNoPhoto(from.why)
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.Photo)
            FlatRefused.addPhotoWhy(to, photoWhy)
            FlatRefused.endRefused(to)
        }
        Refused.TooLong -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.TooLong)
            FlatRefused.endRefused(to)
        }
        is Refused.MessageTooLong -> {
            val size = all.outbox.inOutboxRequestTooLong(from.size)
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.MessageTooLong)
            FlatRefused.addSize(to, size)
            FlatRefused.endRefused(to)
        }
        Refused.NotNow -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.NotNow)
            FlatRefused.endRefused(to)
        }
        Refused.Gone -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.Gone)
            FlatRefused.endRefused(to)
        }
        Refused.HasArrived -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.HasArrived)
            FlatRefused.endRefused(to)
        }
        is Refused.Voice -> {
            val voiceWhy = all.voice.inVoiceNotBegun(from.why)
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.Voice)
            FlatRefused.addVoiceWhy(to, voiceWhy)
            FlatRefused.endRefused(to)
        }
        Refused.NotTakenBack -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.NotTakenBack)
            FlatRefused.endRefused(to)
        }
        Refused.RetryIncomplete -> {
            FlatRefused.startRefused(to)
            FlatRefused.addVariant(to, FlatRefusedVariant.RetryIncomplete)
            FlatRefused.endRefused(to)
        }
    }

    fun batch(from: Batch): Int {
        val view = view(from.view)
        val content = content(from.content)
        FlatBatch.startBatch(to)
        FlatBatch.addView(to, view)
        FlatBatch.addRevision(to, from.revision)
        FlatBatch.addContent(to, content)
        return FlatBatch.endBatch(to)
    }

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

    fun content(from: Content): Int = when (from) {
        is Content.App -> {
            val facts = appFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.App)
            FlatContent.addFacts(to, facts)
            FlatContent.endContent(to)
        }
        is Content.Home -> {
            val rows = homeRowRows(from.rows)
            val homeFacts = all.views.homeFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Home)
            FlatContent.addRows(to, rows)
            FlatContent.addHomeFacts(to, homeFacts)
            FlatContent.endContent(to)
        }
        is Content.Bell -> {
            val bellRows = needsRowRows(from.rows)
            val bellFacts = all.views.bellFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Bell)
            FlatContent.addBellRows(to, bellRows)
            FlatContent.addBellFacts(to, bellFacts)
            FlatContent.endContent(to)
        }
        is Content.Filter -> {
            val news = all.views.filterNews(from.news)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Filter)
            FlatContent.addNews(to, news)
            FlatContent.endContent(to)
        }
        is Content.Fonso -> {
            val fonsoNews = all.views.fonsoNews(from.news)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Fonso)
            FlatContent.addFonsoNews(to, fonsoNews)
            FlatContent.endContent(to)
        }
        is Content.Details -> {
            val detailsNews = all.views.detailsNews(from.news)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Details)
            FlatContent.addDetailsNews(to, detailsNews)
            FlatContent.endContent(to)
        }
        is Content.Rooms -> {
            val rooms = roomLineRows(from.rooms)
            val roomsFacts = all.views.roomListFacts(from.facts)
            val posts = roomsFacts(from.posts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Rooms)
            FlatContent.addRooms(to, rooms)
            FlatContent.addRoomsFacts(to, roomsFacts)
            FlatContent.addPosts(to, posts)
            FlatContent.endContent(to)
        }
        is Content.Room -> {
            val roomNews = all.views.roomNews(from.news)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Room)
            FlatContent.addRoomNews(to, roomNews)
            FlatContent.endContent(to)
        }
        is Content.RoomLinks -> {
            val links = roomLinks(from.links)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.RoomLinks)
            FlatContent.addLinks(to, links)
            FlatContent.endContent(to)
        }
        is Content.Question -> {
            val page = all.question.inQuestionPage(from.page)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Question)
            FlatContent.addNumber(to, from.number)
            FlatContent.addPage(to, page)
            FlatContent.endContent(to)
        }
        is Content.Approval -> {
            val opened = all.merge.approvalKey(from.opened)
            val approvalPage = all.approval.inApprovalPage(from.page)
            val words = all.approvalwords.inApprovalwordsShown(from.words)
            val vaultHold = from.vaultHold?.let { all.approvalwords.inApprovalwordsVaultHoldWords(it) } ?: 0
            val face = all.views.face(from.face)
            val text = from.text?.let { all.approval.inApprovalOpenedText(it) } ?: 0
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Approval)
            FlatContent.addNumber(to, from.number)
            FlatContent.addOpened(to, opened)
            FlatContent.addApprovalPage(to, approvalPage)
            FlatContent.addWords(to, words)
            FlatContent.addVaultHold(to, vaultHold)
            FlatContent.addFace(to, face)
            FlatContent.addText(to, text)
            FlatContent.addComputerRefusesPhone(to, from.computerRefusesPhone)
            FlatContent.endContent(to)
        }
        is Content.Notes -> {
            val notesNews = notesNews(from.news)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Notes)
            FlatContent.addNotesNews(to, notesNews)
            FlatContent.endContent(to)
        }
        is Content.Version -> {
            val versionPage = versionContent(from.page)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Version)
            FlatContent.addVersionPage(to, versionPage)
            FlatContent.endContent(to)
        }
        is Content.Document -> {
            val documentNews = documentNews(from.news)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Document)
            FlatContent.addDocumentNews(to, documentNews)
            FlatContent.endContent(to)
        }
        is Content.Account -> {
            val accountFacts = accountFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Account)
            FlatContent.addAccountFacts(to, accountFacts)
            FlatContent.endContent(to)
        }
        is Content.Chat -> {
            val batch = all.chat.inChatBatch(from.batch)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Chat)
            FlatContent.addNumber(to, from.number)
            FlatContent.addBatch(to, batch)
            FlatContent.endContent(to)
        }
        is Content.ChatPictures -> {
            val chatPicturesRows = places(from.rows) { rowPictures(it) }
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.ChatPictures)
            FlatContent.addNumber(to, from.number)
            FlatContent.addChatPicturesRows(to, chatPicturesRows)
            FlatContent.endContent(to)
        }
        is Content.ChatFaces -> {
            val faces = places(from.faces) { pairOfFonsoIdAndFace(it) }
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.ChatFaces)
            FlatContent.addNumber(to, from.number)
            FlatContent.addFaces(to, faces)
            FlatContent.endContent(to)
        }
        is Content.ChatLinks -> {
            val chatLinksLinks = chatLinks(from.links)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.ChatLinks)
            FlatContent.addNumber(to, from.number)
            FlatContent.addChatLinksLinks(to, chatLinksLinks)
            FlatContent.endContent(to)
        }
        is Content.Commands -> {
            val commandsFacts = commandsFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Commands)
            FlatContent.addNumber(to, from.number)
            FlatContent.addCommandsFacts(to, commandsFacts)
            FlatContent.endContent(to)
        }
        is Content.Step -> {
            val stepNews = stepNews(from.news)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Step)
            FlatContent.addStepNews(to, stepNews)
            FlatContent.endContent(to)
        }
        is Content.Search -> {
            val searchNews = searchNews(from.news)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Search)
            FlatContent.addSearchNews(to, searchNews)
            FlatContent.endContent(to)
        }
        is Content.Permissions -> {
            val permissionsFacts = permissionsFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Permissions)
            FlatContent.addNumber(to, from.number)
            FlatContent.addPermissionsFacts(to, permissionsFacts)
            FlatContent.endContent(to)
        }
        is Content.Share -> {
            val shareFacts = shareFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Share)
            FlatContent.addShareFacts(to, shareFacts)
            FlatContent.endContent(to)
        }
        is Content.Fields -> {
            val fieldsFacts = fieldsFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Fields)
            FlatContent.addFieldsFacts(to, fieldsFacts)
            FlatContent.endContent(to)
        }
        is Content.Calls -> {
            val callsFacts = callsFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Calls)
            FlatContent.addCallsFacts(to, callsFacts)
            FlatContent.endContent(to)
        }
        is Content.Shortcuts -> {
            val shortcuts = places(from.shortcuts) { shortcut(it) }
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Shortcuts)
            FlatContent.addShortcuts(to, shortcuts)
            FlatContent.endContent(to)
        }
        is Content.Record -> {
            val recordFacts = recordFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Record)
            FlatContent.addRecordFacts(to, recordFacts)
            FlatContent.endContent(to)
        }
        is Content.Storage -> {
            val storageFacts = storageFacts(from.facts)
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Storage)
            FlatContent.addStorageFacts(to, storageFacts)
            FlatContent.endContent(to)
        }
        is Content.Feature -> {
            FlatContent.startContent(to)
            FlatContent.addVariant(to, FlatContentVariant.Feature)
            FlatContent.addNumber(to, from.number)
            FlatContent.addIsOver(to, from.isOver)
            FlatContent.endContent(to)
        }
    }

    fun appFacts(from: AppFacts): Int {
        val stage = stage(from.stage)
        val computers = places(from.computers) { pairedRow(it) }
        val lacks = places(from.lacks) { lacks(it) }
        val joining = from.joining?.let { all.join.inJoinPage(it) } ?: 0
        val ownDevice = from.ownDevice?.let { text(it) } ?: 0
        val ownName = from.ownName?.let { text(it) } ?: 0
        val accountAddress = from.accountAddress?.let { text(it.text) } ?: 0
        val accountComputers = from.accountComputers?.let { accountComputers(it) } ?: 0
        val unfinished = places(from.unfinished) { all.join.inJoinUnfinished(it) }
        val offer = from.offer?.let { all.join.inJoinOfferSheet(it) } ?: 0
        val leaving = from.leaving?.let { leavingFacts(it) } ?: 0
        val removal = removalFacts(from.removal)
        val adding = addingFacts(from.adding)
        val accountTrouble = from.accountTrouble?.let { accountTrouble(it) } ?: 0
        val signedOut = from.signedOut?.let { signedOut(it) } ?: 0
        val untold = places(from.untold) { mayHaveRun(it) }
        val waits = from.waits?.let { waits(it) } ?: 0
        val settled = places(from.settled) { all.views.needsKey(it) }
        val done = places(from.done) { pairOfComputerKeyAndInChangesOwed(it) }
        val told = all.feature.allTold(from.told)
        FlatAppFacts.startAppFacts(to)
        FlatAppFacts.addStage(to, stage)
        FlatAppFacts.addComputers(to, computers)
        FlatAppFacts.addLacks(to, lacks)
        FlatAppFacts.addHasVaultHold(to, from.hasVaultHold)
        FlatAppFacts.addStorageFull(to, from.storageFull)
        from.lost?.let { present { FlatAppFacts.addLost(to, it.ordinal) } }
        FlatAppFacts.addJoining(to, joining)
        FlatAppFacts.addOwnDevice(to, ownDevice)
        FlatAppFacts.addOwnName(to, ownName)
        FlatAppFacts.addAccountAddress(to, accountAddress)
        FlatAppFacts.addAccountComputers(to, accountComputers)
        FlatAppFacts.addUnfinished(to, unfinished)
        FlatAppFacts.addOffer(to, offer)
        FlatAppFacts.addOffersDemo(to, from.offersDemo)
        FlatAppFacts.addLeaving(to, leaving)
        FlatAppFacts.addRemoval(to, removal)
        FlatAppFacts.addAdding(to, adding)
        FlatAppFacts.addAccountTrouble(to, accountTrouble)
        FlatAppFacts.addSignedOut(to, signedOut)
        FlatAppFacts.addAlertsCantReach(to, from.alertsCantReach)
        FlatAppFacts.addUntold(to, untold)
        FlatAppFacts.addWaits(to, waits)
        from.departureWork?.let { present { FlatAppFacts.addDepartureWork(to, it.ordinal) } }
        FlatAppFacts.addSettled(to, settled)
        FlatAppFacts.addDone(to, done)
        FlatAppFacts.addTold(to, told)
        return FlatAppFacts.endAppFacts(to)
    }

    fun stage(from: Stage): Int = when (from) {
        Stage.Starting -> {
            FlatStage.startStage(to)
            FlatStage.addVariant(to, FlatStageVariant.Starting)
            FlatStage.endStage(to)
        }
        is Stage.CantOpen -> {
            FlatStage.startStage(to)
            FlatStage.addVariant(to, FlatStageVariant.CantOpen)
            FlatStage.addWhy(to, from.why.ordinal)
            from.leaves?.let { present { FlatStage.addLeaves(to, it.ordinal) } }
            FlatStage.endStage(to)
        }
        Stage.SignedOut -> {
            FlatStage.startStage(to)
            FlatStage.addVariant(to, FlatStageVariant.SignedOut)
            FlatStage.endStage(to)
        }
        Stage.NoComputer -> {
            FlatStage.startStage(to)
            FlatStage.addVariant(to, FlatStageVariant.NoComputer)
            FlatStage.endStage(to)
        }
        Stage.Ready -> {
            FlatStage.startStage(to)
            FlatStage.addVariant(to, FlatStageVariant.Ready)
            FlatStage.endStage(to)
        }
    }

    fun pairedRow(from: PairedRow): Int {
        val key = text(from.key.text)
        val name = all.views.computerName(from.name)
        val reach = all.views.reach(from.reach)
        val proof = all.join.inJoinProof(from.proof)
        FlatPairedRow.startPairedRow(to)
        FlatPairedRow.addKey(to, key)
        FlatPairedRow.addName(to, name)
        FlatPairedRow.addReach(to, reach)
        FlatPairedRow.addFonsos(to, from.fonsos)
        FlatPairedRow.addProof(to, proof)
        FlatPairedRow.addAlerts(to, from.alerts)
        return FlatPairedRow.endPairedRow(to)
    }

    fun lacks(from: Lacks): Int {
        val computer = text(from.computer.text)
        val parts = ordinals(from.parts) { it.ordinal }
        FlatLacks.startLacks(to)
        FlatLacks.addComputer(to, computer)
        FlatLacks.addParts(to, parts)
        return FlatLacks.endLacks(to)
    }

    fun accountComputers(from: AccountComputers): Int {
        val rows = places(from.rows) { accountRow(it) }
        FlatAccountComputers.startAccountComputers(to)
        FlatAccountComputers.addRows(to, rows)
        FlatAccountComputers.addCanConfirm(to, from.canConfirm)
        return FlatAccountComputers.endAccountComputers(to)
    }

    fun accountRow(from: AccountRow): Int {
        val key = text(from.key.text)
        val name = all.views.computerName(from.name)
        val command = from.command?.let { text(it) } ?: 0
        FlatAccountRow.startAccountRow(to)
        FlatAccountRow.addKey(to, key)
        FlatAccountRow.addName(to, name)
        FlatAccountRow.addIsOnline(to, from.isOnline)
        FlatAccountRow.addCommand(to, command)
        return FlatAccountRow.endAccountRow(to)
    }

    fun leavingFacts(from: LeavingFacts): Int {
        val what = leaves(from.what)
        val lost = wouldBeLost(from.lost)
        val step = leavingStep(from.step)
        FlatLeavingFacts.startLeavingFacts(to)
        FlatLeavingFacts.addWhat(to, what)
        FlatLeavingFacts.addLost(to, lost)
        FlatLeavingFacts.addStep(to, step)
        from.anyway?.let { present { FlatLeavingFacts.addAnyway(to, it) } }
        return FlatLeavingFacts.endLeavingFacts(to)
    }

    fun leaves(from: Leaves): Int = when (from) {
        Leaves.Phone -> {
            FlatLeaves.startLeaves(to)
            FlatLeaves.addVariant(to, FlatLeavesVariant.Phone)
            FlatLeaves.endLeaves(to)
        }
        is Leaves.Computer -> {
            val computer = text(from.computer.text)
            FlatLeaves.startLeaves(to)
            FlatLeaves.addVariant(to, FlatLeavesVariant.Computer)
            FlatLeaves.addComputer(to, computer)
            FlatLeaves.endLeaves(to)
        }
    }

    fun wouldBeLost(from: WouldBeLost): Int {
        val posts = places(from.posts) { lostPost(it) }
        val messages = places(from.messages) { lostMessage(it) }
        val changes = places(from.changes) { lostChange(it) }
        val answers = places(from.answers) { lostAnswer(it) }
        val drafts = places(from.drafts) { lostDraft(it) }
        val notes = places(from.notes) { lostNotes(it) }
        FlatWouldBeLost.startWouldBeLost(to)
        FlatWouldBeLost.addPosts(to, posts)
        FlatWouldBeLost.addMessages(to, messages)
        FlatWouldBeLost.addChanges(to, changes)
        FlatWouldBeLost.addApprovals(to, from.approvals)
        FlatWouldBeLost.addAnswers(to, answers)
        FlatWouldBeLost.addDrafts(to, drafts)
        FlatWouldBeLost.addNotes(to, notes)
        FlatWouldBeLost.addRecordings(to, from.recordings)
        return FlatWouldBeLost.endWouldBeLost(to)
    }

    fun lostPost(from: LostPost): Int {
        val computer = text(from.computer.text)
        val room = text(from.room.text)
        val words = text(from.words.text)
        FlatLostPost.startLostPost(to)
        FlatLostPost.addComputer(to, computer)
        FlatLostPost.addRoom(to, room)
        FlatLostPost.addWords(to, words)
        FlatLostPost.addMayHaveArrived(to, from.mayHaveArrived)
        return FlatLostPost.endLostPost(to)
    }

    fun lostMessage(from: LostMessage): Int {
        val computer = from.computer?.let { text(it.text) } ?: 0
        val fonso = text(from.fonso.text)
        val words = text(from.words.text)
        FlatLostMessage.startLostMessage(to)
        FlatLostMessage.addComputer(to, computer)
        FlatLostMessage.addFonso(to, fonso)
        FlatLostMessage.addWords(to, words)
        FlatLostMessage.addFiles(to, from.files)
        FlatLostMessage.addMayHaveArrived(to, from.mayHaveArrived)
        return FlatLostMessage.endLostMessage(to)
    }

    fun lostChange(from: LostChange): Int {
        val computer = from.computer?.let { text(it.text) } ?: 0
        FlatLostChange.startLostChange(to)
        FlatLostChange.addComputer(to, computer)
        FlatLostChange.addKind(to, from.kind.ordinal)
        return FlatLostChange.endLostChange(to)
    }

    fun lostAnswer(from: LostAnswer): Int {
        val computer = text(from.computer.text)
        val question = text(from.question.text)
        FlatLostAnswer.startLostAnswer(to)
        FlatLostAnswer.addComputer(to, computer)
        FlatLostAnswer.addQuestion(to, question)
        return FlatLostAnswer.endLostAnswer(to)
    }

    fun lostDraft(from: LostDraft): Int {
        val computer = text(from.computer.text)
        val field = all.store.field(from.field)
        val words = text(from.words.text)
        FlatLostDraft.startLostDraft(to)
        FlatLostDraft.addComputer(to, computer)
        FlatLostDraft.addField(to, field)
        FlatLostDraft.addWords(to, words)
        FlatLostDraft.addFiles(to, from.files)
        return FlatLostDraft.endLostDraft(to)
    }

    fun lostNotes(from: LostNotes): Int {
        val computer = text(from.computer.text)
        val document = from.document?.let { all.notes.inNotesDocument(it) } ?: 0
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        val drafts = all.notes.inNotesCount(from.drafts)
        val onTheirWay = all.notes.inNotesCount(from.onTheirWay)
        FlatLostNotes.startLostNotes(to)
        FlatLostNotes.addComputer(to, computer)
        FlatLostNotes.addDocument(to, document)
        FlatLostNotes.addFonso(to, fonso)
        FlatLostNotes.addDrafts(to, drafts)
        FlatLostNotes.addOnTheirWay(to, onTheirWay)
        return FlatLostNotes.endLostNotes(to)
    }

    fun leavingStep(from: LeavingStep): Int = when (from) {
        LeavingStep.Asks -> {
            FlatLeavingStep.startLeavingStep(to)
            FlatLeavingStep.addVariant(to, FlatLeavingStepVariant.Asks)
            FlatLeavingStep.endLeavingStep(to)
        }
        LeavingStep.Checking -> {
            FlatLeavingStep.startLeavingStep(to)
            FlatLeavingStep.addVariant(to, FlatLeavingStepVariant.Checking)
            FlatLeavingStep.endLeavingStep(to)
        }
        is LeavingStep.Reviewed -> {
            FlatLeavingStep.startLeavingStep(to)
            FlatLeavingStep.addVariant(to, FlatLeavingStepVariant.Reviewed)
            FlatLeavingStep.addReview(to, from.review)
            FlatLeavingStep.addWarned(to, from.warned)
            FlatLeavingStep.endLeavingStep(to)
        }
        LeavingStep.UnderWay -> {
            FlatLeavingStep.startLeavingStep(to)
            FlatLeavingStep.addVariant(to, FlatLeavingStepVariant.UnderWay)
            FlatLeavingStep.endLeavingStep(to)
        }
        is LeavingStep.Refused -> {
            val word = text(from.word)
            FlatLeavingStep.startLeavingStep(to)
            FlatLeavingStep.addVariant(to, FlatLeavingStepVariant.Refused)
            FlatLeavingStep.addWord(to, word)
            FlatLeavingStep.endLeavingStep(to)
        }
        LeavingStep.NotConfirmed -> {
            FlatLeavingStep.startLeavingStep(to)
            FlatLeavingStep.addVariant(to, FlatLeavingStepVariant.NotConfirmed)
            FlatLeavingStep.endLeavingStep(to)
        }
    }

    fun removalFacts(from: RemovalFacts): Int {
        val page = from.page?.let { all.devices.inDevicesRemovalSheet(it) } ?: 0
        val lost = wouldBeLost(from.lost)
        val offers = places(from.offers) { removalOffer(it) }
        val reminders = places(from.reminders) { keysReminder(it) }
        val list = from.list?.let { keysToChange(it) } ?: 0
        FlatRemovalFacts.startRemovalFacts(to)
        FlatRemovalFacts.addPage(to, page)
        FlatRemovalFacts.addLost(to, lost)
        FlatRemovalFacts.addOffers(to, offers)
        FlatRemovalFacts.addReminders(to, reminders)
        FlatRemovalFacts.addList(to, list)
        return FlatRemovalFacts.endRemovalFacts(to)
    }

    fun removalOffer(from: RemovalOffer): Int {
        val computer = text(from.computer.text)
        val text = all.sentences.inSentencesSentence(from.text)
        val label = all.sentences.inSentencesSentence(from.label)
        FlatRemovalOffer.startRemovalOffer(to)
        FlatRemovalOffer.addComputer(to, computer)
        FlatRemovalOffer.addText(to, text)
        FlatRemovalOffer.addLabel(to, label)
        FlatRemovalOffer.addOpen(to, from.open)
        return FlatRemovalOffer.endRemovalOffer(to)
    }

    fun keysReminder(from: KeysReminder): Int {
        val words = all.removecomputer.inRemovecomputerKeysLeft(from.words)
        FlatKeysReminder.startKeysReminder(to)
        FlatKeysReminder.addWords(to, words)
        FlatKeysReminder.addOpen(to, from.open)
        return FlatKeysReminder.endKeysReminder(to)
    }

    fun keysToChange(from: KeysToChange): Int {
        val words = all.removecomputer.inRemovecomputerKeyPage(from.words)
        val rows = numbers(from.rows)
        FlatKeysToChange.startKeysToChange(to)
        FlatKeysToChange.addWords(to, words)
        FlatKeysToChange.addRows(to, rows)
        from.delete?.let { present { FlatKeysToChange.addDelete(to, it) } }
        from.close?.let { present { FlatKeysToChange.addClose(to, it) } }
        return FlatKeysToChange.endKeysToChange(to)
    }

    fun addingFacts(from: AddingFacts): Int {
        val page = from.page?.let { addingPage(it) } ?: 0
        val pendingRemoval = from.pendingRemoval?.let { pendingAddRemoval(it) } ?: 0
        val wantedRemovals = places(from.wantedRemovals) { pendingAddRemoval(it) }
        val pressContinue = places(from.pressContinue) { text(it.text) }
        val pressContinueWords = from.pressContinueWords?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val before = from.before?.let { beforeAdding(it) } ?: 0
        FlatAddingFacts.startAddingFacts(to)
        FlatAddingFacts.addOffered(to, from.offered)
        FlatAddingFacts.addPage(to, page)
        FlatAddingFacts.addPendingRemoval(to, pendingRemoval)
        FlatAddingFacts.addWantedRemovals(to, wantedRemovals)
        FlatAddingFacts.addPressContinue(to, pressContinue)
        FlatAddingFacts.addPressContinueWords(to, pressContinueWords)
        FlatAddingFacts.addBefore(to, before)
        return FlatAddingFacts.endAddingFacts(to)
    }

    fun addingPage(from: AddingPage): Int {
        val words = all.addcomputerpage.inAddcomputerpagePageWords(from.words)
        val later = from.later?.let { all.addcomputerpage.inAddcomputerpagePageWords(it) } ?: 0
        val marks = places(from.marks) { addingMark(it) }
        val main = from.main?.let { addingButton(it) } ?: 0
        val second = from.second?.let { addingButton(it) } ?: 0
        FlatAddingPage.startAddingPage(to)
        FlatAddingPage.addLife(to, from.life)
        FlatAddingPage.addKind(to, from.kind.ordinal)
        FlatAddingPage.addGround(to, from.ground.ordinal)
        from.field?.let { present { FlatAddingPage.addField(to, it.ordinal) } }
        FlatAddingPage.addWords(to, words)
        FlatAddingPage.addLater(to, later)
        FlatAddingPage.addMarks(to, marks)
        FlatAddingPage.addMain(to, main)
        FlatAddingPage.addSecond(to, second)
        FlatAddingPage.addWaitsToBeDrawn(to, from.waitsToBeDrawn)
        return FlatAddingPage.endAddingPage(to)
    }

    fun addingMark(from: AddingMark): Int {
        val key = all.addcomputerpage.inAddcomputerpageRowKey(from.key)
        val status = from.status?.let { all.addcomputerpage.inAddcomputerpageSays(it) } ?: 0
        FlatAddingMark.startAddingMark(to)
        FlatAddingMark.addKey(to, key)
        FlatAddingMark.addStatus(to, status)
        return FlatAddingMark.endAddingMark(to)
    }

    fun addingButton(from: AddingButton): Int {
        FlatAddingButton.startAddingButton(to)
        FlatAddingButton.addNumber(to, from.number)
        FlatAddingButton.addPress(to, from.press.ordinal)
        FlatAddingButton.addLook(to, from.look.ordinal)
        FlatAddingButton.addWorks(to, from.works)
        FlatAddingButton.addChecks(to, from.checks)
        return FlatAddingButton.endAddingButton(to)
    }

    fun pendingAddRemoval(from: PendingAddRemoval): Int {
        val computer = text(from.computer.text)
        val name = text(from.name)
        val words = all.sentences.inSentencesSentence(from.words)
        FlatPendingAddRemoval.startPendingAddRemoval(to)
        FlatPendingAddRemoval.addLife(to, from.life)
        FlatPendingAddRemoval.addComputer(to, computer)
        FlatPendingAddRemoval.addName(to, name)
        FlatPendingAddRemoval.addWords(to, words)
        FlatPendingAddRemoval.addReopenOnEntry(to, from.reopenOnEntry)
        return FlatPendingAddRemoval.endPendingAddRemoval(to)
    }

    fun beforeAdding(from: BeforeAdding): Int {
        val text = all.sentences.inSentencesSentence(from.text)
        val computers = all.sentences.inSentencesSentence(from.computers)
        val addPhone = all.sentences.inSentencesSentence(from.addPhone)
        val button = all.sentences.inSentencesSentence(from.button)
        FlatBeforeAdding.startBeforeAdding(to)
        FlatBeforeAdding.addText(to, text)
        FlatBeforeAdding.addComputers(to, computers)
        FlatBeforeAdding.addAddPhone(to, addPhone)
        FlatBeforeAdding.addButton(to, button)
        return FlatBeforeAdding.endBeforeAdding(to)
    }

    fun accountTrouble(from: AccountTrouble): Int = when (from) {
        AccountTrouble.SignInAgain -> {
            FlatAccountTrouble.startAccountTrouble(to)
            FlatAccountTrouble.addVariant(to, FlatAccountTroubleVariant.SignInAgain)
            FlatAccountTrouble.endAccountTrouble(to)
        }
        AccountTrouble.NotActive -> {
            FlatAccountTrouble.startAccountTrouble(to)
            FlatAccountTrouble.addVariant(to, FlatAccountTroubleVariant.NotActive)
            FlatAccountTrouble.endAccountTrouble(to)
        }
        AccountTrouble.OtherKey -> {
            FlatAccountTrouble.startAccountTrouble(to)
            FlatAccountTrouble.addVariant(to, FlatAccountTroubleVariant.OtherKey)
            FlatAccountTrouble.endAccountTrouble(to)
        }
        is AccountTrouble.NoCommonVersion -> {
            FlatAccountTrouble.startAccountTrouble(to)
            FlatAccountTrouble.addVariant(to, FlatAccountTroubleVariant.NoCommonVersion)
            FlatAccountTrouble.addOlder(to, from.older.ordinal)
            FlatAccountTrouble.endAccountTrouble(to)
        }
        is AccountTrouble.Proxy -> {
            FlatAccountTrouble.startAccountTrouble(to)
            FlatAccountTrouble.addVariant(to, FlatAccountTroubleVariant.Proxy)
            FlatAccountTrouble.addWhy(to, from.why.ordinal)
            FlatAccountTrouble.endAccountTrouble(to)
        }
    }

    fun signedOut(from: SignedOut): Int {
        FlatSignedOut.startSignedOut(to)
        FlatSignedOut.addWhy(to, from.why.ordinal)
        FlatSignedOut.addPosts(to, from.posts)
        FlatSignedOut.addChanges(to, from.changes)
        FlatSignedOut.addAnswers(to, from.answers)
        FlatSignedOut.addDrafts(to, from.drafts)
        FlatSignedOut.addNotes(to, from.notes)
        FlatSignedOut.addRecordings(to, from.recordings)
        return FlatSignedOut.endSignedOut(to)
    }

    fun mayHaveRun(from: MayHaveRun): Int {
        val computer = from.computer?.let { text(it.text) } ?: 0
        FlatMayHaveRun.startMayHaveRun(to)
        FlatMayHaveRun.addId(to, from.id)
        FlatMayHaveRun.addKind(to, from.kind.ordinal)
        FlatMayHaveRun.addComputer(to, computer)
        return FlatMayHaveRun.endMayHaveRun(to)
    }

    fun waits(from: Waits): Int {
        val computers = places(from.computers) { pairOfComputerKeyAndI64(it) }
        FlatWaits.startWaits(to)
        FlatWaits.addComputers(to, computers)
        return FlatWaits.endWaits(to)
    }

    fun roomsFacts(from: RoomsFacts): Int {
        val posts = places(from.posts) { all.views.roomPost(it) }
        val unreadable = places(from.unreadable) { text(it.text) }
        FlatRoomsFacts.startRoomsFacts(to)
        FlatRoomsFacts.addPosts(to, posts)
        FlatRoomsFacts.addUnreadable(to, unreadable)
        return FlatRoomsFacts.endRoomsFacts(to)
    }

    fun roomLinks(from: RoomLinks): Int {
        val posts = places(from.posts) { postLinks(it) }
        FlatRoomLinks.startRoomLinks(to)
        FlatRoomLinks.addPosts(to, posts)
        return FlatRoomLinks.endRoomLinks(to)
    }

    fun postLinks(from: PostLinks): Int {
        val row = all.rooms.inRoomsRowKey(from.row)
        val itsFrom = linkIn(from.from)
        val links = places(from.links) { pairOfInWordsTargetAndInDocumentsOpens(it) }
        val notPaired = places(from.notPaired) { all.words.inWordsTarget(it) }
        FlatPostLinks.startPostLinks(to)
        FlatPostLinks.addRow(to, row)
        FlatPostLinks.addFrom(to, itsFrom)
        FlatPostLinks.addLinks(to, links)
        FlatPostLinks.addNotPaired(to, notPaired)
        return FlatPostLinks.endPostLinks(to)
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

    fun notesNews(from: NotesNews): Int {
        val opened = openedNotes(from.opened)
        val about = notesAbout(from.about)
        val bar = all.notes.inNotesBar(from.bar)
        val order = from.order?.let { places(it, evenIfEmpty = true) { text(it.text) } } ?: 0
        val rows = places(from.rows) { noteRow(it) }
        val versions = from.versions?.let { places(it, evenIfEmpty = true) { all.notes.inNotesVersion(it) } } ?: 0
        FlatNotesNews.startNotesNews(to)
        FlatNotesNews.addNumber(to, from.number)
        FlatNotesNews.addIsWhole(to, from.isWhole)
        FlatNotesNews.addOpened(to, opened)
        FlatNotesNews.addAbout(to, about)
        FlatNotesNews.addBar(to, bar)
        FlatNotesNews.addOrder(to, order)
        FlatNotesNews.addRows(to, rows)
        FlatNotesNews.addVersions(to, versions)
        return FlatNotesNews.endNotesNews(to)
    }

    fun openedNotes(from: OpenedNotes): Int = when (from) {
        OpenedNotes.Looking -> {
            FlatOpenedNotes.startOpenedNotes(to)
            FlatOpenedNotes.addVariant(to, FlatOpenedNotesVariant.Looking)
            FlatOpenedNotes.endOpenedNotes(to)
        }
        is OpenedNotes.On -> {
            val document = all.notes.inNotesDocument(from.document)
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            val version = from.version?.let { text(it) } ?: 0
            FlatOpenedNotes.startOpenedNotes(to)
            FlatOpenedNotes.addVariant(to, FlatOpenedNotesVariant.On)
            FlatOpenedNotes.addDocument(to, document)
            FlatOpenedNotes.addFonso(to, fonso)
            FlatOpenedNotes.addVersion(to, version)
            FlatOpenedNotes.endOpenedNotes(to)
        }
        is OpenedNotes.Cannot -> {
            FlatOpenedNotes.startOpenedNotes(to)
            FlatOpenedNotes.addVariant(to, FlatOpenedNotesVariant.Cannot)
            FlatOpenedNotes.addWhy(to, from.why.ordinal)
            FlatOpenedNotes.endOpenedNotes(to)
        }
    }

    fun notesAbout(from: NotesAbout): Int {
        val text = textIs(from.text)
        val lastCopy = from.lastCopy?.let { all.notes.inNotesLastCopy(it) } ?: 0
        val beginsAt = from.beginsAt?.let { text(it.text) } ?: 0
        val begun = from.begun?.let { pairOfInNotesDraftIdAndInNotesNoteKey(it) } ?: 0
        val notBegun = from.notBegun?.let { pairOfInNotesDraftIdAndInNotesNotBegun(it) } ?: 0
        FlatNotesAbout.startNotesAbout(to)
        FlatNotesAbout.addText(to, text)
        FlatNotesAbout.addTakes(to, from.takes.ordinal)
        FlatNotesAbout.addEarlier(to, from.earlier.ordinal)
        FlatNotesAbout.addKept(to, from.kept.ordinal)
        FlatNotesAbout.addLastCopy(to, lastCopy)
        FlatNotesAbout.addBeginsAt(to, beginsAt)
        FlatNotesAbout.addBegun(to, begun)
        FlatNotesAbout.addNotBegun(to, notBegun)
        return FlatNotesAbout.endNotesAbout(to)
    }

    fun textIs(from: TextIs): Int = when (from) {
        TextIs.None -> {
            FlatTextIs.startTextIs(to)
            FlatTextIs.addVariant(to, FlatTextIsVariant.None)
            FlatTextIs.endTextIs(to)
        }
        TextIs.Coming -> {
            FlatTextIs.startTextIs(to)
            FlatTextIs.addVariant(to, FlatTextIsVariant.Coming)
            FlatTextIs.endTextIs(to)
        }
        is TextIs.Shown -> {
            val version = text(from.version)
            FlatTextIs.startTextIs(to)
            FlatTextIs.addVariant(to, FlatTextIsVariant.Shown)
            FlatTextIs.addVersion(to, version)
            FlatTextIs.endTextIs(to)
        }
        TextIs.CannotRead -> {
            FlatTextIs.startTextIs(to)
            FlatTextIs.addVariant(to, FlatTextIsVariant.CannotRead)
            FlatTextIs.endTextIs(to)
        }
    }

    fun noteRow(from: NoteRow): Int {
        val row = all.notes.inNotesRow(from.row)
        val tint = places(from.tint) { all.documents.inDocumentsMarked(it) }
        FlatNoteRow.startNoteRow(to)
        FlatNoteRow.addRow(to, row)
        FlatNoteRow.addTint(to, tint)
        return FlatNoteRow.endNoteRow(to)
    }

    fun versionContent(from: VersionContent): Int {
        val open = from.open?.let { openVersion(it) } ?: 0
        FlatVersionContent.startVersionContent(to)
        FlatVersionContent.addNumber(to, from.number)
        FlatVersionContent.addOpen(to, open)
        return FlatVersionContent.endVersionContent(to)
    }

    fun openVersion(from: OpenVersion): Int {
        val version = all.notes.inNotesVersion(from.version)
        val state = versionIs(from.state)
        FlatOpenVersion.startOpenVersion(to)
        FlatOpenVersion.addVersion(to, version)
        FlatOpenVersion.addShows(to, from.shows.ordinal)
        FlatOpenVersion.addState(to, state)
        return FlatOpenVersion.endOpenVersion(to)
    }

    fun versionIs(from: VersionIs): Int = when (from) {
        VersionIs.Coming -> {
            FlatVersionIs.startVersionIs(to)
            FlatVersionIs.addVariant(to, FlatVersionIsVariant.Coming)
            FlatVersionIs.endVersionIs(to)
        }
        is VersionIs.Cannot -> {
            val reason = all.notes.inNotesCannotShow(from.reason)
            FlatVersionIs.startVersionIs(to)
            FlatVersionIs.addVariant(to, FlatVersionIsVariant.Cannot)
            FlatVersionIs.addReason(to, reason)
            FlatVersionIs.addCanPass(to, from.canPass)
            FlatVersionIs.endVersionIs(to)
        }
        is VersionIs.Rows -> {
            val window = all.notes.inNotesRowWindow(from.window)
            val notes = places(from.notes) { all.notes.inNotesVersionNote(it) }
            FlatVersionIs.startVersionIs(to)
            FlatVersionIs.addVariant(to, FlatVersionIsVariant.Rows)
            FlatVersionIs.addCount(to, from.count)
            FlatVersionIs.addWindow(to, window)
            FlatVersionIs.addNotes(to, notes)
            FlatVersionIs.endVersionIs(to)
        }
        VersionIs.Unchanged -> {
            FlatVersionIs.startVersionIs(to)
            FlatVersionIs.addVariant(to, FlatVersionIsVariant.Unchanged)
            FlatVersionIs.endVersionIs(to)
        }
        is VersionIs.TooLong -> {
            val notes = places(from.notes) { all.notes.inNotesVersionNote(it) }
            FlatVersionIs.startVersionIs(to)
            FlatVersionIs.addVariant(to, FlatVersionIsVariant.TooLong)
            FlatVersionIs.addNotes(to, notes)
            FlatVersionIs.endVersionIs(to)
        }
    }

    fun documentNews(from: DocumentNews): Int {
        val page = all.documents.inDocumentsPage(from.page)
        val folder = from.folder?.let { text(it) } ?: 0
        val offers = from.offers?.let { offers(it) } ?: 0
        val copy = copyIs(from.copy)
        val text = from.text?.let { documentText(it) } ?: 0
        val copied = from.copied?.let { all.shells.inShellsCopied(it) } ?: 0
        FlatDocumentNews.startDocumentNews(to)
        FlatDocumentNews.addNumber(to, from.number)
        FlatDocumentNews.addIsWhole(to, from.isWhole)
        FlatDocumentNews.addPage(to, page)
        FlatDocumentNews.addFolder(to, folder)
        FlatDocumentNews.addOffers(to, offers)
        FlatDocumentNews.addCopy(to, copy)
        FlatDocumentNews.addText(to, text)
        FlatDocumentNews.addCopied(to, copied)
        return FlatDocumentNews.endDocumentNews(to)
    }

    fun offers(from: Offers): Int {
        val name = text(from.name)
        val mime = text(from.mime)
        FlatOffers.startOffers(to)
        FlatOffers.addName(to, name)
        FlatOffers.addMime(to, mime)
        FlatOffers.addMayBeOpened(to, from.mayBeOpened)
        return FlatOffers.endOffers(to)
    }

    fun copyIs(from: CopyIs): Int = when (from) {
        CopyIs.None -> {
            FlatCopyIs.startCopyIs(to)
            FlatCopyIs.addVariant(to, FlatCopyIsVariant.None)
            FlatCopyIs.endCopyIs(to)
        }
        CopyIs.Coming -> {
            FlatCopyIs.startCopyIs(to)
            FlatCopyIs.addVariant(to, FlatCopyIsVariant.Coming)
            FlatCopyIs.endCopyIs(to)
        }
        is CopyIs.There -> {
            val path = text(from.path)
            FlatCopyIs.startCopyIs(to)
            FlatCopyIs.addVariant(to, FlatCopyIsVariant.There)
            FlatCopyIs.addPath(to, path)
            FlatCopyIs.endCopyIs(to)
        }
        CopyIs.NotMade -> {
            FlatCopyIs.startCopyIs(to)
            FlatCopyIs.addVariant(to, FlatCopyIsVariant.NotMade)
            FlatCopyIs.endCopyIs(to)
        }
    }

    fun documentText(from: DocumentText): Int {
        val isIt = textStands(from.`is`)
        val rows = places(from.rows) { textRows(it) }
        val colors = places(from.colors) { textColors(it) }
        FlatDocumentText.startDocumentText(to)
        FlatDocumentText.addNumber(to, from.number)
        FlatDocumentText.addIsIt(to, isIt)
        FlatDocumentText.addRows(to, rows)
        FlatDocumentText.addColors(to, colors)
        return FlatDocumentText.endDocumentText(to)
    }

    fun textStands(from: TextStands): Int = when (from) {
        TextStands.Coming -> {
            FlatTextStands.startTextStands(to)
            FlatTextStands.addVariant(to, FlatTextStandsVariant.Coming)
            FlatTextStands.endTextStands(to)
        }
        is TextStands.Lines -> {
            val section = all.std.part(from.section)
            FlatTextStands.startTextStands(to)
            FlatTextStands.addVariant(to, FlatTextStandsVariant.Lines)
            FlatTextStands.addCount(to, from.count)
            FlatTextStands.addSection(to, section)
            from.line?.let { present { FlatTextStands.addLine(to, it) } }
            FlatTextStands.addHasChanged(to, from.hasChanged)
            FlatTextStands.endTextStands(to)
        }
        is TextStands.Blocks -> {
            FlatTextStands.startTextStands(to)
            FlatTextStands.addVariant(to, FlatTextStandsVariant.Blocks)
            FlatTextStands.addCount(to, from.count)
            FlatTextStands.endTextStands(to)
        }
        is TextStands.Table -> {
            val columns = ordinals(from.columns) { it.ordinal }
            val head = places(from.head) { all.words.inWordsStyledText(it) }
            FlatTextStands.startTextStands(to)
            FlatTextStands.addVariant(to, FlatTextStandsVariant.Table)
            FlatTextStands.addColumns(to, columns)
            FlatTextStands.addHead(to, head)
            FlatTextStands.addCount(to, from.count)
            FlatTextStands.endTextStands(to)
        }
    }

    fun textRows(from: TextRows): Int = when (from) {
        is TextRows.Lines -> {
            val window = all.documents.inDocumentsWindow(from.window)
            FlatTextRows.startTextRows(to)
            FlatTextRows.addVariant(to, FlatTextRowsVariant.Lines)
            FlatTextRows.addWindow(to, window)
            FlatTextRows.endTextRows(to)
        }
        is TextRows.Blocks -> {
            val blocks = places(from.blocks) { all.words.inWordsBlock(it) }
            FlatTextRows.startTextRows(to)
            FlatTextRows.addVariant(to, FlatTextRowsVariant.Blocks)
            FlatTextRows.addFirst(to, from.first)
            FlatTextRows.addBlocks(to, blocks)
            FlatTextRows.endTextRows(to)
        }
        is TextRows.Table -> {
            val rows = places(from.rows) { all.words.inWordsTableRow(it) }
            FlatTextRows.startTextRows(to)
            FlatTextRows.addVariant(to, FlatTextRowsVariant.Table)
            FlatTextRows.addFirst(to, from.first)
            FlatTextRows.addRows(to, rows)
            FlatTextRows.endTextRows(to)
        }
    }

    fun textColors(from: TextColors): Int = when (from) {
        is TextColors.Lines -> {
            val lines = places(from.lines) { all.bytes.lineColors(it) }
            FlatTextColors.startTextColors(to)
            FlatTextColors.addVariant(to, FlatTextColorsVariant.Lines)
            FlatTextColors.addFirst(to, from.first)
            FlatTextColors.addLines(to, lines)
            FlatTextColors.endTextColors(to)
        }
        is TextColors.Code -> {
            val within = smallNumbers(from.within)
            val inks = places(from.inks) { all.words.inWordsStyled(it) }
            FlatTextColors.startTextColors(to)
            FlatTextColors.addVariant(to, FlatTextColorsVariant.Code)
            FlatTextColors.addBlock(to, from.block)
            FlatTextColors.addWithin(to, within)
            FlatTextColors.addInks(to, inks)
            FlatTextColors.endTextColors(to)
        }
    }

    fun accountFacts(from: AccountFacts): Int {
        val section = all.devices.inDevicesSection(from.section)
        val card = from.card?.let { pairOfU64AndInDevicesPage(it) } ?: 0
        val deletion = from.deletion?.let { all.devices.inDevicesDeletion(it) } ?: 0
        val asking = from.asking?.let { all.deletion.inDeletionPage(it) } ?: 0
        val approvals = all.devices.inDevicesApprovals(from.approvals)
        val setupRequest = from.setupRequest?.let { setupRequest(it) } ?: 0
        FlatAccountFacts.startAccountFacts(to)
        FlatAccountFacts.addSection(to, section)
        FlatAccountFacts.addCard(to, card)
        FlatAccountFacts.addDeletion(to, deletion)
        FlatAccountFacts.addAsking(to, asking)
        FlatAccountFacts.addOffersDeletion(to, from.offersDeletion)
        from.arrival?.let { present { FlatAccountFacts.addArrival(to, it.ordinal) } }
        FlatAccountFacts.addApprovals(to, approvals)
        FlatAccountFacts.addSetupRequest(to, setupRequest)
        from.setupVisit?.let { present { FlatAccountFacts.addSetupVisit(to, it) } }
        return FlatAccountFacts.endAccountFacts(to)
    }

    fun setupRequest(from: SetupRequest): Int {
        val card = all.devices.inDevicesCardId(from.card)
        FlatSetupRequest.startSetupRequest(to)
        FlatSetupRequest.addCard(to, card)
        FlatSetupRequest.addHandle(to, from.handle)
        return FlatSetupRequest.endSetupRequest(to)
    }

    fun rowPictures(from: RowPictures): Int {
        val row = text(from.row)
        val pictures = places(from.pictures) { pictureShows(it) }
        FlatRowPictures.startRowPictures(to)
        FlatRowPictures.addRow(to, row)
        FlatRowPictures.addPictures(to, pictures)
        return FlatRowPictures.endRowPictures(to)
    }

    fun pictureShows(from: PictureShows): Int {
        val small = all.documents.inDocumentsSmall(from.small)
        val opens = all.documents.inDocumentsOpening(from.opens)
        FlatPictureShows.startPictureShows(to)
        FlatPictureShows.addSmall(to, small)
        FlatPictureShows.addOpens(to, opens)
        return FlatPictureShows.endPictureShows(to)
    }

    fun chatLinks(from: ChatLinks): Int {
        val chat = all.documents.inDocumentsChat(from.chat)
        val links = places(from.links) { pairOfInWordsTargetAndInDocumentsOpens(it) }
        FlatChatLinks.startChatLinks(to)
        FlatChatLinks.addChat(to, chat)
        FlatChatLinks.addLinks(to, links)
        return FlatChatLinks.endChatLinks(to)
    }

    fun commandsFacts(from: CommandsFacts): Int {
        val page = all.commands.inCommandsPage(from.page)
        FlatCommandsFacts.startCommandsFacts(to)
        FlatCommandsFacts.addPage(to, page)
        FlatCommandsFacts.addEmptied(to, from.emptied)
        return FlatCommandsFacts.endCommandsFacts(to)
    }

    fun stepNews(from: StepNews): Int {
        val step = all.chat.inChatStep(from.step)
        val pictures = places(from.pictures) { pictureShows(it) }
        val faces = places(from.faces) { pairOfFonsoIdAndFace(it) }
        val lines = places(from.lines) { textLines(it) }
        val copied = from.copied?.let { all.shells.inShellsCopied(it) } ?: 0
        val file = copyIs(from.file)
        FlatStepNews.startStepNews(to)
        FlatStepNews.addNumber(to, from.number)
        FlatStepNews.addIsWhole(to, from.isWhole)
        FlatStepNews.addStep(to, step)
        FlatStepNews.addPictures(to, pictures)
        FlatStepNews.addFaces(to, faces)
        FlatStepNews.addLines(to, lines)
        FlatStepNews.addCopied(to, copied)
        FlatStepNews.addFile(to, file)
        return FlatStepNews.endStepNews(to)
    }

    fun textLines(from: TextLines): Int {
        val lines = all.shells.inShellsStepLines(from.lines)
        FlatTextLines.startTextLines(to)
        FlatTextLines.addText(to, from.text)
        FlatTextLines.addLines(to, lines)
        return FlatTextLines.endTextLines(to)
    }

    fun searchNews(from: SearchNews): Int {
        val hits = places(from.hits) { all.chat.inChatHit(it) }
        val gap = from.gap?.let { searchGapWords(it) } ?: 0
        FlatSearchNews.startSearchNews(to)
        FlatSearchNews.addNumber(to, from.number)
        FlatSearchNews.addIsWhole(to, from.isWhole)
        FlatSearchNews.addState(to, from.state.ordinal)
        FlatSearchNews.addHits(to, hits)
        FlatSearchNews.addHasMore(to, from.hasMore)
        FlatSearchNews.addGap(to, gap)
        return FlatSearchNews.endSearchNews(to)
    }

    fun searchGapWords(from: SearchGapWords): Int = when (from) {
        is SearchGapWords.Explained -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatSearchGapWords.startSearchGapWords(to)
            FlatSearchGapWords.addVariant(to, FlatSearchGapWordsVariant.Explained)
            FlatSearchGapWords.addSentence(to, sentence)
            FlatSearchGapWords.endSearchGapWords(to)
        }
        is SearchGapWords.Quoted -> {
            val quoted = all.causes.inCausesQuoted(from.quoted)
            FlatSearchGapWords.startSearchGapWords(to)
            FlatSearchGapWords.addVariant(to, FlatSearchGapWordsVariant.Quoted)
            FlatSearchGapWords.addQuoted(to, quoted)
            FlatSearchGapWords.endSearchGapWords(to)
        }
        SearchGapWords.Unexplained -> {
            FlatSearchGapWords.startSearchGapWords(to)
            FlatSearchGapWords.addVariant(to, FlatSearchGapWordsVariant.Unexplained)
            FlatSearchGapWords.endSearchGapWords(to)
        }
    }

    fun permissionsFacts(from: PermissionsFacts): Int {
        val shown = permissionsShown(from.shown)
        val words = permissionsWords(from.words)
        val asking = from.asking?.let { all.permissions.inPermissionsAsking(it) } ?: 0
        val cannotSign = from.cannotSign?.let { all.approval.inApprovalNotHere(it) } ?: 0
        val troubles = places(from.troubles) { permissionTrouble(it) }
        val headings = places(from.headings) { linkedHeading(it) }
        val alsoEnds = from.alsoEnds?.let { alsoEnds(it) } ?: 0
        val warnings = places(from.warnings) { permissionWarning(it) }
        FlatPermissionsFacts.startPermissionsFacts(to)
        FlatPermissionsFacts.addShown(to, shown)
        FlatPermissionsFacts.addWords(to, words)
        FlatPermissionsFacts.addAsking(to, asking)
        FlatPermissionsFacts.addCannotSign(to, cannotSign)
        FlatPermissionsFacts.addTroubles(to, troubles)
        FlatPermissionsFacts.addHeadings(to, headings)
        FlatPermissionsFacts.addAlsoEnds(to, alsoEnds)
        FlatPermissionsFacts.addWarnings(to, warnings)
        return FlatPermissionsFacts.endPermissionsFacts(to)
    }

    fun permissionsShown(from: PermissionsShown): Int = when (from) {
        is PermissionsShown.Holders -> {
            val page = all.permissions.inPermissionsPage(from.page)
            FlatPermissionsShown.startPermissionsShown(to)
            FlatPermissionsShown.addVariant(to, FlatPermissionsShownVariant.Holders)
            FlatPermissionsShown.addPage(to, page)
            FlatPermissionsShown.endPermissionsShown(to)
        }
        is PermissionsShown.Holder -> {
            val holderPage = all.permissions.inPermissionsHolderPage(from.page)
            FlatPermissionsShown.startPermissionsShown(to)
            FlatPermissionsShown.addVariant(to, FlatPermissionsShownVariant.Holder)
            FlatPermissionsShown.addHolderPage(to, holderPage)
            FlatPermissionsShown.endPermissionsShown(to)
        }
        is PermissionsShown.Search -> {
            val found = permissionsFound(from.found)
            FlatPermissionsShown.startPermissionsShown(to)
            FlatPermissionsShown.addVariant(to, FlatPermissionsShownVariant.Search)
            FlatPermissionsShown.addFound(to, found)
            FlatPermissionsShown.endPermissionsShown(to)
        }
        PermissionsShown.Question -> {
            FlatPermissionsShown.startPermissionsShown(to)
            FlatPermissionsShown.addVariant(to, FlatPermissionsShownVariant.Question)
            FlatPermissionsShown.endPermissionsShown(to)
        }
    }

    fun permissionsFound(from: PermissionsFound): Int {
        val text = text(from.text)
        val found = places(from.found) { all.permissions.inPermissionsFound(it) }
        val notes = places(from.notes) { all.permissions.inPermissionsNote(it) }
        val said = places(from.said) { all.permissions.inPermissionsSaid(it) }
        FlatPermissionsFound.startPermissionsFound(to)
        FlatPermissionsFound.addText(to, text)
        FlatPermissionsFound.addFound(to, found)
        from.checkedAt?.let { present { FlatPermissionsFound.addCheckedAt(to, it) } }
        FlatPermissionsFound.addNotes(to, notes)
        FlatPermissionsFound.addSaid(to, said)
        return FlatPermissionsFound.endPermissionsFound(to)
    }

    fun permissionsWords(from: PermissionsWords): Int {
        val list = from.list?.let { listWords(it) } ?: 0
        val holder = from.holder?.let { holderPageWords(it) } ?: 0
        val notes = places(from.notes) { permissionLines(it) }
        val said = places(from.said) { all.sentences.inSentencesSentence(it) }
        val rows = places(from.rows) { permissionWords(it) }
        val reading = all.sentences.inSentencesSentence(from.reading)
        val asking = from.asking?.let { askingWords(it) } ?: 0
        FlatPermissionsWords.startPermissionsWords(to)
        FlatPermissionsWords.addList(to, list)
        FlatPermissionsWords.addHolder(to, holder)
        FlatPermissionsWords.addNotes(to, notes)
        FlatPermissionsWords.addSaid(to, said)
        FlatPermissionsWords.addRows(to, rows)
        FlatPermissionsWords.addReading(to, reading)
        FlatPermissionsWords.addAsking(to, asking)
        return FlatPermissionsWords.endPermissionsWords(to)
    }

    fun listWords(from: ListWords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val intro = all.sentences.inSentencesSentence(from.intro)
        val checked = from.checked?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val search = all.sentences.inSentencesSentence(from.search)
        val fonsos = all.sentences.inSentencesSentence(from.fonsos)
        val others = all.sentences.inSentencesSentence(from.others)
        val empty = from.empty?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val wentBack = places(from.wentBack) { wentBackWords(it) }
        val holders = places(from.holders) { holderWords(it) }
        FlatListWords.startListWords(to)
        FlatListWords.addTitle(to, title)
        FlatListWords.addIntro(to, intro)
        FlatListWords.addChecked(to, checked)
        FlatListWords.addSearch(to, search)
        FlatListWords.addFonsos(to, fonsos)
        FlatListWords.addOthers(to, others)
        FlatListWords.addEmpty(to, empty)
        FlatListWords.addWentBack(to, wentBack)
        FlatListWords.addHolders(to, holders)
        return FlatListWords.endListWords(to)
    }

    fun wentBackWords(from: WentBackWords): Int {
        val notice = all.sentences.inSentencesSentence(from.notice)
        val dismiss = from.dismiss?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatWentBackWords.startWentBackWords(to)
        FlatWentBackWords.addNotice(to, notice)
        FlatWentBackWords.addDismiss(to, dismiss)
        return FlatWentBackWords.endWentBackWords(to)
    }

    fun holderWords(from: HolderWords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val count = all.sentences.inSentencesSentence(from.count)
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatHolderWords.startHolderWords(to)
        FlatHolderWords.addTitle(to, title)
        FlatHolderWords.addCount(to, count)
        FlatHolderWords.addNote(to, note)
        return FlatHolderWords.endHolderWords(to)
    }

    fun holderPageWords(from: HolderPageWords): Int {
        val holder = holderWords(from.holder)
        val empty = from.empty?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val confirmAll = places(from.confirmAll) { confirmAllWords(it) }
        FlatHolderPageWords.startHolderPageWords(to)
        FlatHolderPageWords.addHolder(to, holder)
        FlatHolderPageWords.addEmpty(to, empty)
        FlatHolderPageWords.addConfirmAll(to, confirmAll)
        return FlatHolderPageWords.endHolderPageWords(to)
    }

    fun confirmAllWords(from: ConfirmAllWords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val count = from.count?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val button = all.sentences.inSentencesSentence(from.button)
        FlatConfirmAllWords.startConfirmAllWords(to)
        FlatConfirmAllWords.addTitle(to, title)
        FlatConfirmAllWords.addCount(to, count)
        FlatConfirmAllWords.addButton(to, button)
        return FlatConfirmAllWords.endConfirmAllWords(to)
    }

    fun permissionLines(from: PermissionLines): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val text = from.text?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatPermissionLines.startPermissionLines(to)
        FlatPermissionLines.addTitle(to, title)
        FlatPermissionLines.addText(to, text)
        return FlatPermissionLines.endPermissionLines(to)
    }

    fun permissionWords(from: PermissionWords): Int {
        val row = text(from.row.text)
        val mark = from.mark?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val worker = from.worker?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val mail = places(from.mail) { all.sentences.inSentencesSentence(it) }
        val methods = from.methods?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val reach = places(from.reach) { all.sentences.inSentencesSentence(it) }
        val left = from.left?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val doesntCount = from.doesntCount?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val old = places(from.old) { all.sentences.inSentencesSentence(it) }
        val states = places(from.states) { stateWords(it) }
        val also = places(from.also) { all.sentences.inSentencesSentence(it) }
        val onComputer = from.onComputer?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val stopped = places(from.stopped) { stoppedWords(it) }
        val confirms = places(from.confirms) { confirmWords(it) }
        val problems = places(from.problems) { problemWords(it) }
        val button = from.button?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatPermissionWords.startPermissionWords(to)
        FlatPermissionWords.addRow(to, row)
        FlatPermissionWords.addMark(to, mark)
        FlatPermissionWords.addWorker(to, worker)
        FlatPermissionWords.addMail(to, mail)
        FlatPermissionWords.addMethods(to, methods)
        FlatPermissionWords.addReach(to, reach)
        FlatPermissionWords.addLeft(to, left)
        FlatPermissionWords.addDoesntCount(to, doesntCount)
        FlatPermissionWords.addOld(to, old)
        FlatPermissionWords.addStates(to, states)
        FlatPermissionWords.addAlso(to, also)
        FlatPermissionWords.addOnComputer(to, onComputer)
        FlatPermissionWords.addStopped(to, stopped)
        FlatPermissionWords.addConfirms(to, confirms)
        FlatPermissionWords.addProblems(to, problems)
        FlatPermissionWords.addButton(to, button)
        return FlatPermissionWords.endPermissionWords(to)
    }

    fun stateWords(from: StateWords): Int {
        val words = all.sentences.inSentencesSentence(from.words)
        val computer = from.computer?.let { text(it.text) } ?: 0
        FlatStateWords.startStateWords(to)
        FlatStateWords.addWords(to, words)
        FlatStateWords.addComputer(to, computer)
        return FlatStateWords.endStateWords(to)
    }

    fun stoppedWords(from: StoppedWords): Int {
        val words = all.sentences.inSentencesSentence(from.words)
        val leadsTo = from.leadsTo?.let { all.permissions.inPermissionsOtherRow(it) } ?: 0
        FlatStoppedWords.startStoppedWords(to)
        FlatStoppedWords.addWords(to, words)
        FlatStoppedWords.addLeadsTo(to, leadsTo)
        return FlatStoppedWords.endStoppedWords(to)
    }

    fun confirmWords(from: ConfirmWords): Int {
        val computer = text(from.computer.text)
        val waits = from.waits?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val button = all.sentences.inSentencesSentence(from.button)
        FlatConfirmWords.startConfirmWords(to)
        FlatConfirmWords.addComputer(to, computer)
        FlatConfirmWords.addWaits(to, waits)
        FlatConfirmWords.addButton(to, button)
        return FlatConfirmWords.endConfirmWords(to)
    }

    fun problemWords(from: ProblemWords): Int {
        val itsFrom = from.from?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatProblemWords.startProblemWords(to)
        FlatProblemWords.addFrom(to, itsFrom)
        return FlatProblemWords.endProblemWords(to)
    }

    fun askingWords(from: AskingWords): Int = when (from) {
        is AskingWords.Question -> {
            val words = questionWords(from.words)
            FlatAskingWords.startAskingWords(to)
            FlatAskingWords.addVariant(to, FlatAskingWordsVariant.Question)
            FlatAskingWords.addWords(to, words)
            FlatAskingWords.endAskingWords(to)
        }
        is AskingWords.Sheet -> {
            val sheetWords = sheetWords(from.words)
            FlatAskingWords.startAskingWords(to)
            FlatAskingWords.addVariant(to, FlatAskingWordsVariant.Sheet)
            FlatAskingWords.addSheetWords(to, sheetWords)
            FlatAskingWords.endAskingWords(to)
        }
        is AskingWords.Instead -> {
            val insteadWords = insteadWords(from.words)
            FlatAskingWords.startAskingWords(to)
            FlatAskingWords.addVariant(to, FlatAskingWordsVariant.Instead)
            FlatAskingWords.addInsteadWords(to, insteadWords)
            FlatAskingWords.endAskingWords(to)
        }
    }

    fun questionWords(from: QuestionWords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val whom = all.sentences.inSentencesSentence(from.whom)
        val sentence = from.sentence?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val mail = places(from.mail) { all.sentences.inSentencesSentence(it) }
        val afterwards = places(from.afterwards) { all.sentences.inSentencesSentence(it) }
        val choices = places(from.choices) { choiceWords(it) }
        FlatQuestionWords.startQuestionWords(to)
        FlatQuestionWords.addTitle(to, title)
        FlatQuestionWords.addWhom(to, whom)
        FlatQuestionWords.addSentence(to, sentence)
        FlatQuestionWords.addMail(to, mail)
        FlatQuestionWords.addAfterwards(to, afterwards)
        FlatQuestionWords.addChoices(to, choices)
        return FlatQuestionWords.endQuestionWords(to)
    }

    fun choiceWords(from: ChoiceWords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val text = from.text?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val button = all.sentences.inSentencesSentence(from.button)
        FlatChoiceWords.startChoiceWords(to)
        FlatChoiceWords.addTitle(to, title)
        FlatChoiceWords.addText(to, text)
        FlatChoiceWords.addButton(to, button)
        return FlatChoiceWords.endChoiceWords(to)
    }

    fun sheetWords(from: SheetWords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val some = from.some?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val parts = places(from.parts) { partWords(it) }
        val leftOut = places(from.leftOut) { leftOutWords(it) }
        val afterwards = places(from.afterwards) { all.sentences.inSentencesSentence(it) }
        val button = from.button?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val scroll = from.scroll?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val blocked = from.blocked?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val notSigned = from.notSigned?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatSheetWords.startSheetWords(to)
        FlatSheetWords.addTitle(to, title)
        FlatSheetWords.addSome(to, some)
        FlatSheetWords.addParts(to, parts)
        FlatSheetWords.addLeftOut(to, leftOut)
        FlatSheetWords.addAfterwards(to, afterwards)
        FlatSheetWords.addButton(to, button)
        FlatSheetWords.addScroll(to, scroll)
        FlatSheetWords.addBlocked(to, blocked)
        FlatSheetWords.addNotSigned(to, notSigned)
        return FlatSheetWords.endSheetWords(to)
    }

    fun partWords(from: PartWords): Int {
        val reach = places(from.reach) { all.sentences.inSentencesSentence(it) }
        FlatPartWords.startPartWords(to)
        FlatPartWords.addReach(to, reach)
        return FlatPartWords.endPartWords(to)
    }

    fun leftOutWords(from: LeftOutWords): Int {
        val name = from.name?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val reason = all.sentences.inSentencesSentence(from.reason)
        FlatLeftOutWords.startLeftOutWords(to)
        FlatLeftOutWords.addName(to, name)
        FlatLeftOutWords.addReason(to, reason)
        return FlatLeftOutWords.endLeftOutWords(to)
    }

    fun insteadWords(from: InsteadWords): Int {
        val title = from.title?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val leftOut = places(from.leftOut) { leftOutWords(it) }
        FlatInsteadWords.startInsteadWords(to)
        FlatInsteadWords.addTitle(to, title)
        FlatInsteadWords.addLeftOut(to, leftOut)
        return FlatInsteadWords.endInsteadWords(to)
    }

    fun permissionTrouble(from: PermissionTrouble): Int {
        val about = aboutPermission(from.about)
        val trouble = all.causes.inCausesTrouble(from.trouble)
        FlatPermissionTrouble.startPermissionTrouble(to)
        FlatPermissionTrouble.addAbout(to, about)
        FlatPermissionTrouble.addTrouble(to, trouble)
        return FlatPermissionTrouble.endPermissionTrouble(to)
    }

    fun aboutPermission(from: AboutPermission): Int = when (from) {
        is AboutPermission.List -> {
            val computer = text(from.computer.text)
            FlatAboutPermission.startAboutPermission(to)
            FlatAboutPermission.addVariant(to, FlatAboutPermissionVariant.List)
            FlatAboutPermission.addComputer(to, computer)
            FlatAboutPermission.endAboutPermission(to)
        }
        is AboutPermission.Module -> {
            val computer = text(from.computer.text)
            val module = text(from.module)
            FlatAboutPermission.startAboutPermission(to)
            FlatAboutPermission.addVariant(to, FlatAboutPermissionVariant.Module)
            FlatAboutPermission.addComputer(to, computer)
            FlatAboutPermission.addModule(to, module)
            FlatAboutPermission.endAboutPermission(to)
        }
        is AboutPermission.Place -> {
            val row = text(from.row.text)
            val computer = text(from.computer.text)
            FlatAboutPermission.startAboutPermission(to)
            FlatAboutPermission.addVariant(to, FlatAboutPermissionVariant.Place)
            FlatAboutPermission.addRow(to, row)
            FlatAboutPermission.addComputer(to, computer)
            FlatAboutPermission.endAboutPermission(to)
        }
        is AboutPermission.Said -> {
            FlatAboutPermission.startAboutPermission(to)
            FlatAboutPermission.addVariant(to, FlatAboutPermissionVariant.Said)
            FlatAboutPermission.addId(to, from.id)
            FlatAboutPermission.endAboutPermission(to)
        }
        AboutPermission.Question -> {
            FlatAboutPermission.startAboutPermission(to)
            FlatAboutPermission.addVariant(to, FlatAboutPermissionVariant.Question)
            FlatAboutPermission.endAboutPermission(to)
        }
    }

    fun linkedHeading(from: LinkedHeading): Int {
        val parent = text(from.parent.text)
        val heading = all.sentences.inSentencesSentence(from.heading)
        FlatLinkedHeading.startLinkedHeading(to)
        FlatLinkedHeading.addParent(to, parent)
        FlatLinkedHeading.addHeading(to, heading)
        return FlatLinkedHeading.endLinkedHeading(to)
    }

    fun alsoEnds(from: AlsoEnds): Int {
        val heading = all.sentences.inSentencesSentence(from.heading)
        val choices = places(from.choices) { endsWithChoice(it) }
        FlatAlsoEnds.startAlsoEnds(to)
        FlatAlsoEnds.addQuestion(to, from.question.number)
        FlatAlsoEnds.addHeading(to, heading)
        FlatAlsoEnds.addChoices(to, choices)
        return FlatAlsoEnds.endAlsoEnds(to)
    }

    fun endsWithChoice(from: EndsWithChoice): Int {
        val ends = places(from.ends) { alsoEnding(it) }
        FlatEndsWithChoice.startEndsWithChoice(to)
        FlatEndsWithChoice.addEnds(to, ends)
        return FlatEndsWithChoice.endEndsWithChoice(to)
    }

    fun alsoEnding(from: AlsoEnding): Int {
        val words = alsoEndingWords(from.words)
        val places = from.places?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatAlsoEnding.startAlsoEnding(to)
        FlatAlsoEnding.addWords(to, words)
        FlatAlsoEnding.addPlaces(to, places)
        return FlatAlsoEnding.endAlsoEnding(to)
    }

    fun alsoEndingWords(from: AlsoEndingWords): Int = when (from) {
        is AlsoEndingWords.Ours -> {
            val paragraphs = places(from.paragraphs) { all.causes.inCausesParagraph(it) }
            FlatAlsoEndingWords.startAlsoEndingWords(to)
            FlatAlsoEndingWords.addVariant(to, FlatAlsoEndingWordsVariant.Ours)
            FlatAlsoEndingWords.addParagraphs(to, paragraphs)
            FlatAlsoEndingWords.endAlsoEndingWords(to)
        }
        is AlsoEndingWords.AsWritten -> {
            val text = text(from.text)
            FlatAlsoEndingWords.startAlsoEndingWords(to)
            FlatAlsoEndingWords.addVariant(to, FlatAlsoEndingWordsVariant.AsWritten)
            FlatAlsoEndingWords.addText(to, text)
            FlatAlsoEndingWords.endAlsoEndingWords(to)
        }
    }

    fun permissionWarning(from: PermissionWarning): Int {
        val heading = all.sentences.inSentencesSentence(from.heading)
        val text = from.text?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val reasons = places(from.reasons) { all.causes.inCausesTrouble(it) }
        FlatPermissionWarning.startPermissionWarning(to)
        FlatPermissionWarning.addHeading(to, heading)
        FlatPermissionWarning.addText(to, text)
        FlatPermissionWarning.addReasons(to, reasons)
        return FlatPermissionWarning.endPermissionWarning(to)
    }

    fun shareFacts(from: ShareFacts): Int {
        val fonsos = places(from.fonsos) { all.views.shareFonso(it) }
        val rooms = places(from.rooms) { all.views.shareRoom(it) }
        val sent = from.sent?.let { sentShare(it) } ?: 0
        FlatShareFacts.startShareFacts(to)
        FlatShareFacts.addFonsos(to, fonsos)
        FlatShareFacts.addRooms(to, rooms)
        FlatShareFacts.addSent(to, sent)
        return FlatShareFacts.endShareFacts(to)
    }

    fun sentShare(from: SentShare): Int {
        val itsTo = places(from.to) { pairOfShareToAndBecame(it) }
        FlatSentShare.startSentShare(to)
        FlatSentShare.addStaged(to, from.staged)
        FlatSentShare.addTo(to, itsTo)
        return FlatSentShare.endSentShare(to)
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

    fun became(from: Became): Int = when (from) {
        Became.Sending -> {
            FlatBecame.startBecame(to)
            FlatBecame.addVariant(to, FlatBecameVariant.Sending)
            FlatBecame.endBecame(to)
        }
        is Became.Later -> {
            val computer = from.computer?.let { all.views.computerName(it) } ?: 0
            FlatBecame.startBecame(to)
            FlatBecame.addVariant(to, FlatBecameVariant.Later)
            FlatBecame.addComputer(to, computer)
            FlatBecame.endBecame(to)
        }
        Became.Sent -> {
            FlatBecame.startBecame(to)
            FlatBecame.addVariant(to, FlatBecameVariant.Sent)
            FlatBecame.endBecame(to)
        }
        is Became.Refused -> {
            val why = from.why?.let { all.sentences.inSentencesSentence(it) } ?: 0
            FlatBecame.startBecame(to)
            FlatBecame.addVariant(to, FlatBecameVariant.Refused)
            FlatBecame.addWhy(to, why)
            FlatBecame.addRoomHasEnded(to, from.roomHasEnded)
            FlatBecame.endBecame(to)
        }
        Became.MayHaveArrived -> {
            FlatBecame.startBecame(to)
            FlatBecame.addVariant(to, FlatBecameVariant.MayHaveArrived)
            FlatBecame.endBecame(to)
        }
        Became.Gone -> {
            FlatBecame.startBecame(to)
            FlatBecame.addVariant(to, FlatBecameVariant.Gone)
            FlatBecame.endBecame(to)
        }
    }

    fun fieldsFacts(from: FieldsFacts): Int {
        val fields = places(from.fields) { fieldFacts(it) }
        FlatFieldsFacts.startFieldsFacts(to)
        FlatFieldsFacts.addFields(to, fields)
        return FlatFieldsFacts.endFieldsFacts(to)
    }

    fun fieldFacts(from: FieldFacts): Int {
        val field = writingField(from.field)
        val strip = from.strip?.let { all.voice.inVoiceStrip(it) } ?: 0
        val offers = from.offers?.let { all.voice.inVoiceOffers(it) } ?: 0
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        val inRoom = from.inRoom?.let { fieldInRoom(it) } ?: 0
        val recordingOn = from.recordingOn?.let { text(it.text) } ?: 0
        val recordingComputer = from.recordingComputer?.let { all.views.computerName(it) } ?: 0
        FlatFieldFacts.startFieldFacts(to)
        FlatFieldFacts.addField(to, field)
        FlatFieldFacts.addEdition(to, from.edition)
        FlatFieldFacts.addStrip(to, strip)
        FlatFieldFacts.addOffers(to, offers)
        FlatFieldFacts.addTrouble(to, trouble)
        FlatFieldFacts.addHasButton(to, from.hasButton)
        FlatFieldFacts.addInRoom(to, inRoom)
        from.left?.let { present { FlatFieldFacts.addLeft(to, it) } }
        from.tooManyBytes?.let { present { FlatFieldFacts.addTooManyBytes(to, it) } }
        FlatFieldFacts.addRecordingOn(to, recordingOn)
        FlatFieldFacts.addRecordingComputer(to, recordingComputer)
        return FlatFieldFacts.endFieldFacts(to)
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

    fun fieldInRoom(from: FieldInRoom): Int {
        FlatFieldInRoom.startFieldInRoom(to)
        FlatFieldInRoom.addAddresses(to, from.addresses.ordinal)
        FlatFieldInRoom.addMayBeUrgent(to, from.mayBeUrgent)
        return FlatFieldInRoom.endFieldInRoom(to)
    }

    fun callsFacts(from: CallsFacts): Int {
        val call = from.call?.let { callPage(it) } ?: 0
        val asks = from.asks?.let { callConsent(it) } ?: 0
        val canBeCalled = places(from.canBeCalled) { text(it.text) }
        FlatCallsFacts.startCallsFacts(to)
        FlatCallsFacts.addCall(to, call)
        FlatCallsFacts.addAsks(to, asks)
        FlatCallsFacts.addCanBeCalled(to, canBeCalled)
        return FlatCallsFacts.endCallsFacts(to)
    }

    fun callPage(from: CallPage): Int {
        val call = callNumber(from.call)
        val fonso = text(from.fonso.text)
        val name = from.name?.let { text(it) } ?: 0
        val computer = from.computer?.let { text(it.text) } ?: 0
        val card = from.card?.let { all.merge.approvalKey(it) } ?: 0
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        val state = all.call.inCallState(from.state)
        val face = all.views.face(from.face)
        val camera = all.call.inCallCameraPage(from.camera)
        val said = from.said?.let { all.call.inCallSaid(it) } ?: 0
        FlatCallPage.startCallPage(to)
        FlatCallPage.addCall(to, call)
        FlatCallPage.addFonso(to, fonso)
        FlatCallPage.addName(to, name)
        FlatCallPage.addComputer(to, computer)
        FlatCallPage.addCard(to, card)
        FlatCallPage.addTrouble(to, trouble)
        FlatCallPage.addState(to, state)
        FlatCallPage.addFace(to, face)
        FlatCallPage.addIsMuted(to, from.isMuted)
        FlatCallPage.addIsOnHold(to, from.isOnHold)
        FlatCallPage.addCamera(to, camera)
        FlatCallPage.addSaid(to, said)
        from.doing?.let { present { FlatCallPage.addDoing(to, it.ordinal) } }
        FlatCallPage.addIsConnectingAgain(to, from.isConnectingAgain)
        FlatCallPage.addClosesByItself(to, from.closesByItself)
        FlatCallPage.addCanTryAgain(to, from.canTryAgain)
        return FlatCallPage.endCallPage(to)
    }

    fun callNumber(from: CallNumber): Int {
        FlatCallNumber.startCallNumber(to)
        FlatCallNumber.addHigh(to, from.high)
        FlatCallNumber.addLow(to, from.low)
        return FlatCallNumber.endCallNumber(to)
    }

    fun callConsent(from: CallConsent): Int {
        val call = callNumber(from.call)
        val fonso = text(from.fonso.text)
        val provider = text(from.provider)
        FlatCallConsent.startCallConsent(to)
        FlatCallConsent.addCall(to, call)
        FlatCallConsent.addFonso(to, fonso)
        FlatCallConsent.addProvider(to, provider)
        FlatCallConsent.addGetsUpdates(to, from.getsUpdates)
        return FlatCallConsent.endCallConsent(to)
    }

    fun shortcut(from: Shortcut): Int {
        val fonso = text(from.fonso.text)
        val name = text(from.name)
        val face = all.views.face(from.face)
        FlatShortcut.startShortcut(to)
        FlatShortcut.addFonso(to, fonso)
        FlatShortcut.addName(to, name)
        FlatShortcut.addFace(to, face)
        return FlatShortcut.endShortcut(to)
    }

    fun recordFacts(from: RecordFacts): Int {
        val text = from.text?.let { recordText(it) } ?: 0
        FlatRecordFacts.startRecordFacts(to)
        FlatRecordFacts.addNumber(to, from.number)
        FlatRecordFacts.addText(to, text)
        return FlatRecordFacts.endRecordFacts(to)
    }

    fun recordText(from: RecordText): Int {
        FlatRecordText.startRecordText(to)
        from.from?.let { present { FlatRecordText.addFrom(to, it) } }
        from.until?.let { present { FlatRecordText.addUntil(to, it) } }
        FlatRecordText.addLines(to, from.lines)
        FlatRecordText.addPieces(to, from.pieces)
        return FlatRecordText.endRecordText(to)
    }

    fun storageFacts(from: StorageFacts): Int {
        val rows = places(from.rows) { storageLine(it) }
        FlatStorageFacts.startStorageFacts(to)
        FlatStorageFacts.addRows(to, rows)
        from.sum?.let { present { FlatStorageFacts.addSum(to, it) } }
        FlatStorageFacts.addIsClearing(to, from.isClearing)
        return FlatStorageFacts.endStorageFacts(to)
    }

    fun storageLine(from: StorageLine): Int {
        FlatStorageLine.startStorageLine(to)
        FlatStorageLine.addRow(to, from.row.ordinal)
        from.bytes?.let { present { FlatStorageLine.addBytes(to, it) } }
        FlatStorageLine.addCanBeCleared(to, from.canBeCleared)
        return FlatStorageLine.endStorageLine(to)
    }

    fun recorderOrder(from: RecorderOrder): Int = when (from) {
        is RecorderOrder.Record -> {
            val recording = text(from.recording.text)
            val file = text(from.file)
            FlatRecorderOrder.startRecorderOrder(to)
            FlatRecorderOrder.addVariant(to, FlatRecorderOrderVariant.Record)
            FlatRecorderOrder.addRecording(to, recording)
            FlatRecorderOrder.addFile(to, file)
            FlatRecorderOrder.endRecorderOrder(to)
        }
        is RecorderOrder.Stop -> {
            val recording = text(from.recording.text)
            FlatRecorderOrder.startRecorderOrder(to)
            FlatRecorderOrder.addVariant(to, FlatRecorderOrderVariant.Stop)
            FlatRecorderOrder.addRecording(to, recording)
            FlatRecorderOrder.endRecorderOrder(to)
        }
    }

    fun callOrder(from: CallOrder): Int = when (from) {
        CallOrder.HangUpAll -> {
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.HangUpAll)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.Gate -> {
            val call = from.call?.let { callNumber(it) } ?: 0
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.Gate)
            FlatCallOrder.addCall(to, call)
            FlatCallOrder.addSound(to, from.sound)
            FlatCallOrder.addPicture(to, from.picture)
            FlatCallOrder.addUntil(to, from.until)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.Prepare -> {
            val prepareCall = callNumber(from.call)
            val fonso = text(from.fonso.text)
            val name = from.name?.let { text(it) } ?: 0
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.Prepare)
            FlatCallOrder.addPrepareCall(to, prepareCall)
            FlatCallOrder.addFonso(to, fonso)
            FlatCallOrder.addName(to, name)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.MakeOffer -> {
            val makeOfferCall = callNumber(from.call)
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.MakeOffer)
            FlatCallOrder.addMakeOfferCall(to, makeOfferCall)
            FlatCallOrder.addKind(to, from.kind.ordinal)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.Close -> {
            val closeCall = callNumber(from.call)
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.Close)
            FlatCallOrder.addCloseCall(to, closeCall)
            FlatCallOrder.addClose(to, from.close.number)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.Say -> {
            val sayCall = callNumber(from.call)
            val message = bytes(from.message.bytes)
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.Say)
            FlatCallOrder.addSayCall(to, sayCall)
            FlatCallOrder.addSay(to, from.say.number)
            FlatCallOrder.addMessage(to, message)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.Connect -> {
            val connectCall = callNumber(from.call)
            val sdp = text(from.sdp.text)
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.Connect)
            FlatCallOrder.addConnectCall(to, connectCall)
            FlatCallOrder.addSdp(to, sdp)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.Activate -> {
            val activateCall = callNumber(from.call)
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.Activate)
            FlatCallOrder.addActivateCall(to, activateCall)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.StartCamera -> {
            val startCameraCall = callNumber(from.call)
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.StartCamera)
            FlatCallOrder.addStartCameraCall(to, startCameraCall)
            FlatCallOrder.addCamera(to, from.camera.number)
            FlatCallOrder.addLens(to, from.lens.ordinal)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.StopCamera -> {
            val stopCameraCall = callNumber(from.call)
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.StopCamera)
            FlatCallOrder.addStopCameraCall(to, stopCameraCall)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.Farewell -> {
            val farewellCall = callNumber(from.call)
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.Farewell)
            FlatCallOrder.addFarewellCall(to, farewellCall)
            FlatCallOrder.endCallOrder(to)
        }
        is CallOrder.HangUp -> {
            val hangUpCall = callNumber(from.call)
            FlatCallOrder.startCallOrder(to)
            FlatCallOrder.addVariant(to, FlatCallOrderVariant.HangUp)
            FlatCallOrder.addHangUpCall(to, hangUpCall)
            FlatCallOrder.endCallOrder(to)
        }
    }

    fun addingDestination(from: AddingDestination): Int = when (from) {
        AddingDestination.AndroidSettings -> {
            FlatAddingDestination.startAddingDestination(to)
            FlatAddingDestination.addVariant(to, FlatAddingDestinationVariant.AndroidSettings)
            FlatAddingDestination.endAddingDestination(to)
        }
        AddingDestination.Computers -> {
            FlatAddingDestination.startAddingDestination(to)
            FlatAddingDestination.addVariant(to, FlatAddingDestinationVariant.Computers)
            FlatAddingDestination.endAddingDestination(to)
        }
        is AddingDestination.Computer -> {
            val computer = text(from.computer.text)
            FlatAddingDestination.startAddingDestination(to)
            FlatAddingDestination.addVariant(to, FlatAddingDestinationVariant.Computer)
            FlatAddingDestination.addComputer(to, computer)
            FlatAddingDestination.endAddingDestination(to)
        }
    }

    private fun pairOfComputerKeyAndI64(from: Pair<ComputerKey, Long>): Int {
        val first = text(from.first.text)
        FlatPairOfComputerKeyAndI64.startPairOfComputerKeyAndI64(to)
        FlatPairOfComputerKeyAndI64.addFirst(to, first)
        FlatPairOfComputerKeyAndI64.addSecond(to, from.second)
        return FlatPairOfComputerKeyAndI64.endPairOfComputerKeyAndI64(to)
    }

    private fun pairOfComputerKeyAndInChangesOwed(from: Pair<ComputerKey, OwedOfChanges>): Int {
        val first = text(from.first.text)
        val second = all.changes.inChangesOwed(from.second)
        FlatPairOfComputerKeyAndInChangesOwed.startPairOfComputerKeyAndInChangesOwed(to)
        FlatPairOfComputerKeyAndInChangesOwed.addFirst(to, first)
        FlatPairOfComputerKeyAndInChangesOwed.addSecond(to, second)
        return FlatPairOfComputerKeyAndInChangesOwed.endPairOfComputerKeyAndInChangesOwed(to)
    }

    private fun pairOfFonsoIdAndFace(from: Pair<FonsoId, Face>): Int {
        val first = text(from.first.text)
        val second = all.views.face(from.second)
        FlatPairOfFonsoIdAndFace.startPairOfFonsoIdAndFace(to)
        FlatPairOfFonsoIdAndFace.addFirst(to, first)
        FlatPairOfFonsoIdAndFace.addSecond(to, second)
        return FlatPairOfFonsoIdAndFace.endPairOfFonsoIdAndFace(to)
    }

    private fun pairOfInNotesDraftIdAndInNotesNotBegun(from: Pair<DraftIdOfNotes, NotBegunOfNotes>): Int {
        val first = text(from.first.text)
        val second = all.notes.inNotesNotBegun(from.second)
        FlatPairOfInNotesDraftIdAndInNotesNotBegun.startPairOfInNotesDraftIdAndInNotesNotBegun(to)
        FlatPairOfInNotesDraftIdAndInNotesNotBegun.addFirst(to, first)
        FlatPairOfInNotesDraftIdAndInNotesNotBegun.addSecond(to, second)
        return FlatPairOfInNotesDraftIdAndInNotesNotBegun.endPairOfInNotesDraftIdAndInNotesNotBegun(to)
    }

    private fun pairOfInNotesDraftIdAndInNotesNoteKey(from: Pair<DraftIdOfNotes, NoteKeyOfNotes>): Int {
        val first = text(from.first.text)
        val second = text(from.second.text)
        FlatPairOfInNotesDraftIdAndInNotesNoteKey.startPairOfInNotesDraftIdAndInNotesNoteKey(to)
        FlatPairOfInNotesDraftIdAndInNotesNoteKey.addFirst(to, first)
        FlatPairOfInNotesDraftIdAndInNotesNoteKey.addSecond(to, second)
        return FlatPairOfInNotesDraftIdAndInNotesNoteKey.endPairOfInNotesDraftIdAndInNotesNoteKey(to)
    }

    private fun pairOfInWordsTargetAndInDocumentsOpens(from: Pair<TargetOfWords, OpensOfDocuments>): Int {
        val first = all.words.inWordsTarget(from.first)
        val second = all.documents.inDocumentsOpens(from.second)
        FlatPairOfInWordsTargetAndInDocumentsOpens.startPairOfInWordsTargetAndInDocumentsOpens(to)
        FlatPairOfInWordsTargetAndInDocumentsOpens.addFirst(to, first)
        FlatPairOfInWordsTargetAndInDocumentsOpens.addSecond(to, second)
        return FlatPairOfInWordsTargetAndInDocumentsOpens.endPairOfInWordsTargetAndInDocumentsOpens(to)
    }

    private fun pairOfShareToAndBecame(from: Pair<ShareTo, Became>): Int {
        val first = shareTo(from.first)
        val second = became(from.second)
        FlatPairOfShareToAndBecame.startPairOfShareToAndBecame(to)
        FlatPairOfShareToAndBecame.addFirst(to, first)
        FlatPairOfShareToAndBecame.addSecond(to, second)
        return FlatPairOfShareToAndBecame.endPairOfShareToAndBecame(to)
    }

    private fun pairOfU64AndInDevicesPage(from: Pair<Long, PageOfDevices>): Int {
        val second = all.devices.inDevicesPage(from.second)
        FlatPairOfU64AndInDevicesPage.startPairOfU64AndInDevicesPage(to)
        FlatPairOfU64AndInDevicesPage.addFirst(to, from.first)
        FlatPairOfU64AndInDevicesPage.addSecond(to, second)
        return FlatPairOfU64AndInDevicesPage.endPairOfU64AndInDevicesPage(to)
    }

    private fun homeRowRows(from: ListChange<HomeRow>): Int {
        val steps = when (from) {
            is ListChange.Fresh -> places(from.rows) { homeRowRowsStep(FlatStep.Put, null, null, it) }
            is ListChange.Changes -> places(from.steps) { homeRowRowsStep(it) }
        }
        FlatHomeRowRows.startHomeRowRows(to)
        FlatHomeRowRows.addFresh(to, from is ListChange.Fresh)
        FlatHomeRowRows.addSteps(to, steps)
        return FlatHomeRowRows.endHomeRowRows(to)
    }

    private fun homeRowRowsStep(from: Change<HomeRow>): Int = when (from) {
        is Change.Remove -> homeRowRowsStep(FlatStep.Remove, from.key as FonsoId, null, null)
        is Change.Put -> homeRowRowsStep(FlatStep.Put, null, from.after as FonsoId?, from.row)
        is Change.Replace -> homeRowRowsStep(FlatStep.Replace, null, null, from.row)
    }

    private fun homeRowRowsStep(step: Int, key: FonsoId?, after: FonsoId?, row: HomeRow?): Int {
        val itsKey = key?.let { text(it.text) } ?: 0
        val itsAfter = after?.let { text(it.text) } ?: 0
        val itsRow = row?.let { all.views.homeRow(it) } ?: 0
        FlatHomeRowStep.startHomeRowStep(to)
        FlatHomeRowStep.addStep(to, step)
        FlatHomeRowStep.addKey(to, itsKey)
        FlatHomeRowStep.addAfter(to, itsAfter)
        FlatHomeRowStep.addRow(to, itsRow)
        return FlatHomeRowStep.endHomeRowStep(to)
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
        val itsKey = key?.let { all.views.needsKey(it) } ?: 0
        val itsAfter = after?.let { all.views.needsKey(it) } ?: 0
        val itsRow = row?.let { all.views.needsRow(it) } ?: 0
        FlatNeedsRowStep.startNeedsRowStep(to)
        FlatNeedsRowStep.addStep(to, step)
        FlatNeedsRowStep.addKey(to, itsKey)
        FlatNeedsRowStep.addAfter(to, itsAfter)
        FlatNeedsRowStep.addRow(to, itsRow)
        return FlatNeedsRowStep.endNeedsRowStep(to)
    }

    private fun roomLineRows(from: ListChange<RoomLine>): Int {
        val steps = when (from) {
            is ListChange.Fresh -> places(from.rows) { roomLineRowsStep(FlatStep.Put, null, null, it) }
            is ListChange.Changes -> places(from.steps) { roomLineRowsStep(it) }
        }
        FlatRoomLineRows.startRoomLineRows(to)
        FlatRoomLineRows.addFresh(to, from is ListChange.Fresh)
        FlatRoomLineRows.addSteps(to, steps)
        return FlatRoomLineRows.endRoomLineRows(to)
    }

    private fun roomLineRowsStep(from: Change<RoomLine>): Int = when (from) {
        is Change.Remove -> roomLineRowsStep(FlatStep.Remove, from.key as RoomId, null, null)
        is Change.Put -> roomLineRowsStep(FlatStep.Put, null, from.after as RoomId?, from.row)
        is Change.Replace -> roomLineRowsStep(FlatStep.Replace, null, null, from.row)
    }

    private fun roomLineRowsStep(step: Int, key: RoomId?, after: RoomId?, row: RoomLine?): Int {
        val itsKey = key?.let { text(it.text) } ?: 0
        val itsAfter = after?.let { text(it.text) } ?: 0
        val itsRow = row?.let { all.views.roomLine(it) } ?: 0
        FlatRoomLineStep.startRoomLineStep(to)
        FlatRoomLineStep.addStep(to, step)
        FlatRoomLineStep.addKey(to, itsKey)
        FlatRoomLineStep.addAfter(to, itsAfter)
        FlatRoomLineStep.addRow(to, itsRow)
        return FlatRoomLineStep.endRoomLineStep(to)
    }
}
