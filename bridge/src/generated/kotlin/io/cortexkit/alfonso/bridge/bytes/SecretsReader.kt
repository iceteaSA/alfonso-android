// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.flat.InKeyeditPage as FlatInKeyeditPage
import io.cortexkit.alfonso.bridge.flat.InSecretsAbout as FlatInSecretsAbout
import io.cortexkit.alfonso.bridge.flat.InSecretsAddressField as FlatInSecretsAddressField
import io.cortexkit.alfonso.bridge.flat.InSecretsAt as FlatInSecretsAt
import io.cortexkit.alfonso.bridge.flat.InSecretsBroken as FlatInSecretsBroken
import io.cortexkit.alfonso.bridge.flat.InSecretsBrokenVariant as FlatInSecretsBrokenVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsCard as FlatInSecretsCard
import io.cortexkit.alfonso.bridge.flat.InSecretsCardKey as FlatInSecretsCardKey
import io.cortexkit.alfonso.bridge.flat.InSecretsChangeBlocked as FlatInSecretsChangeBlocked
import io.cortexkit.alfonso.bridge.flat.InSecretsChangeBlockedVariant as FlatInSecretsChangeBlockedVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsChoiceState as FlatInSecretsChoiceState
import io.cortexkit.alfonso.bridge.flat.InSecretsChoiceStateVariant as FlatInSecretsChoiceStateVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsDelete as FlatInSecretsDelete
import io.cortexkit.alfonso.bridge.flat.InSecretsDeleteQuestion as FlatInSecretsDeleteQuestion
import io.cortexkit.alfonso.bridge.flat.InSecretsDeleteVariant as FlatInSecretsDeleteVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsDestination as FlatInSecretsDestination
import io.cortexkit.alfonso.bridge.flat.InSecretsEditButton as FlatInSecretsEditButton
import io.cortexkit.alfonso.bridge.flat.InSecretsEditPage as FlatInSecretsEditPage
import io.cortexkit.alfonso.bridge.flat.InSecretsElsewhere as FlatInSecretsElsewhere
import io.cortexkit.alfonso.bridge.flat.InSecretsElsewhereKey as FlatInSecretsElsewhereKey
import io.cortexkit.alfonso.bridge.flat.InSecretsEnded as FlatInSecretsEnded
import io.cortexkit.alfonso.bridge.flat.InSecretsEndedVariant as FlatInSecretsEndedVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsField as FlatInSecretsField
import io.cortexkit.alfonso.bridge.flat.InSecretsFieldName as FlatInSecretsFieldName
import io.cortexkit.alfonso.bridge.flat.InSecretsFieldVariant as FlatInSecretsFieldVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsFormPage as FlatInSecretsFormPage
import io.cortexkit.alfonso.bridge.flat.InSecretsHolder as FlatInSecretsHolder
import io.cortexkit.alfonso.bridge.flat.InSecretsHolderVariant as FlatInSecretsHolderVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsHowFar as FlatInSecretsHowFar
import io.cortexkit.alfonso.bridge.flat.InSecretsHowFarVariant as FlatInSecretsHowFarVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsKeepChange as FlatInSecretsKeepChange
import io.cortexkit.alfonso.bridge.flat.InSecretsKeepChoice as FlatInSecretsKeepChoice
import io.cortexkit.alfonso.bridge.flat.InSecretsKeepEnd as FlatInSecretsKeepEnd
import io.cortexkit.alfonso.bridge.flat.InSecretsKeepEndVariant as FlatInSecretsKeepEndVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsKeepOffer as FlatInSecretsKeepOffer
import io.cortexkit.alfonso.bridge.flat.InSecretsKeepOfferVariant as FlatInSecretsKeepOfferVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsKeepQuestion as FlatInSecretsKeepQuestion
import io.cortexkit.alfonso.bridge.flat.InSecretsKeeping as FlatInSecretsKeeping
import io.cortexkit.alfonso.bridge.flat.InSecretsKept as FlatInSecretsKept
import io.cortexkit.alfonso.bridge.flat.InSecretsKeptVariant as FlatInSecretsKeptVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsLine as FlatInSecretsLine
import io.cortexkit.alfonso.bridge.flat.InSecretsListTrouble as FlatInSecretsListTrouble
import io.cortexkit.alfonso.bridge.flat.InSecretsListTroubleVariant as FlatInSecretsListTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsNameTrouble as FlatInSecretsNameTrouble
import io.cortexkit.alfonso.bridge.flat.InSecretsNameTroubleVariant as FlatInSecretsNameTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsOnOther as FlatInSecretsOnOther
import io.cortexkit.alfonso.bridge.flat.InSecretsPage as FlatInSecretsPage
import io.cortexkit.alfonso.bridge.flat.InSecretsPlace as FlatInSecretsPlace
import io.cortexkit.alfonso.bridge.flat.InSecretsPlaceTrouble as FlatInSecretsPlaceTrouble
import io.cortexkit.alfonso.bridge.flat.InSecretsPlaceTroubleVariant as FlatInSecretsPlaceTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsPlaceVariant as FlatInSecretsPlaceVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsProgram as FlatInSecretsProgram
import io.cortexkit.alfonso.bridge.flat.InSecretsProgramElsewhere as FlatInSecretsProgramElsewhere
import io.cortexkit.alfonso.bridge.flat.InSecretsProgramVariant as FlatInSecretsProgramVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsReportKey as FlatInSecretsReportKey
import io.cortexkit.alfonso.bridge.flat.InSecretsReportQuestion as FlatInSecretsReportQuestion
import io.cortexkit.alfonso.bridge.flat.InSecretsReportedBy as FlatInSecretsReportedBy
import io.cortexkit.alfonso.bridge.flat.InSecretsReportedComputer as FlatInSecretsReportedComputer
import io.cortexkit.alfonso.bridge.flat.InSecretsReportedRow as FlatInSecretsReportedRow
import io.cortexkit.alfonso.bridge.flat.InSecretsReportedScope as FlatInSecretsReportedScope
import io.cortexkit.alfonso.bridge.flat.InSecretsReportedSecret as FlatInSecretsReportedSecret
import io.cortexkit.alfonso.bridge.flat.InSecretsRevokeQuestion as FlatInSecretsRevokeQuestion
import io.cortexkit.alfonso.bridge.flat.InSecretsRow as FlatInSecretsRow
import io.cortexkit.alfonso.bridge.flat.InSecretsRowKey as FlatInSecretsRowKey
import io.cortexkit.alfonso.bridge.flat.InSecretsRowState as FlatInSecretsRowState
import io.cortexkit.alfonso.bridge.flat.InSecretsRowStateVariant as FlatInSecretsRowStateVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsSaid as FlatInSecretsSaid
import io.cortexkit.alfonso.bridge.flat.InSecretsSaving as FlatInSecretsSaving
import io.cortexkit.alfonso.bridge.flat.InSecretsSavingVariant as FlatInSecretsSavingVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsSays as FlatInSecretsSays
import io.cortexkit.alfonso.bridge.flat.InSecretsSaysVariant as FlatInSecretsSaysVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsSealedField as FlatInSecretsSealedField
import io.cortexkit.alfonso.bridge.flat.InSecretsSeenEdit as FlatInSecretsSeenEdit
import io.cortexkit.alfonso.bridge.flat.InSecretsServicePage as FlatInSecretsServicePage
import io.cortexkit.alfonso.bridge.flat.InSecretsSheet as FlatInSecretsSheet
import io.cortexkit.alfonso.bridge.flat.InSecretsSheetVariant as FlatInSecretsSheetVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsShown as FlatInSecretsShown
import io.cortexkit.alfonso.bridge.flat.InSecretsSshKey as FlatInSecretsSshKey
import io.cortexkit.alfonso.bridge.flat.InSecretsTextField as FlatInSecretsTextField
import io.cortexkit.alfonso.bridge.flat.InSecretsTextTrouble as FlatInSecretsTextTrouble
import io.cortexkit.alfonso.bridge.flat.InSecretsTextTroubleVariant as FlatInSecretsTextTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsUsed as FlatInSecretsUsed
import io.cortexkit.alfonso.bridge.flat.InSecretsUsedVariant as FlatInSecretsUsedVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsValueTrouble as FlatInSecretsValueTrouble
import io.cortexkit.alfonso.bridge.flat.InSecretsValueTroubleVariant as FlatInSecretsValueTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsWebsiteField as FlatInSecretsWebsiteField
import io.cortexkit.alfonso.bridge.flat.InSecretsWhy as FlatInSecretsWhy
import io.cortexkit.alfonso.bridge.flat.InSecretsWhyVariant as FlatInSecretsWhyVariant
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.InSignedSyncedVersion as FlatInSignedSyncedVersion
import io.cortexkit.alfonso.bridge.flat.MemberComputer as FlatMemberComputer
import io.cortexkit.alfonso.bridge.flat.WaitingOn as FlatWaitingOn
import io.cortexkit.alfonso.bridge.secrets.About as AboutOfSecrets
import io.cortexkit.alfonso.bridge.secrets.AddressField as AddressFieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.AddressTrouble as AddressTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.At as AtOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Broken as BrokenOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Card as CardOfSecrets
import io.cortexkit.alfonso.bridge.secrets.CardKey as CardKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ChangeBlocked as ChangeBlockedOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ChoiceState as ChoiceStateOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Delete as DeleteOfSecrets
import io.cortexkit.alfonso.bridge.secrets.DeleteQuestion as DeleteQuestionOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Destination as DestinationOfSecrets
import io.cortexkit.alfonso.bridge.secrets.EditButton as EditButtonOfSecrets
import io.cortexkit.alfonso.bridge.secrets.EditPage as EditPageOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Elsewhere as ElsewhereOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ElsewhereKey as ElsewhereKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Ended as EndedOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Field as FieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.FieldId as FieldIdOfSecrets
import io.cortexkit.alfonso.bridge.secrets.FieldName as FieldNameOfSecrets
import io.cortexkit.alfonso.bridge.secrets.FormPage as FormPageOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Holder as HolderOfSecrets
import io.cortexkit.alfonso.bridge.secrets.HowFar as HowFarOfSecrets
import io.cortexkit.alfonso.bridge.secrets.KeepChange as KeepChangeOfSecrets
import io.cortexkit.alfonso.bridge.secrets.KeepChoice as KeepChoiceOfSecrets
import io.cortexkit.alfonso.bridge.secrets.KeepEnd as KeepEndOfSecrets
import io.cortexkit.alfonso.bridge.secrets.KeepOffer as KeepOfferOfSecrets
import io.cortexkit.alfonso.bridge.secrets.KeepQuestion as KeepQuestionOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Keeping as KeepingOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Kept as KeptOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Lasts as LastsOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Line as LineOfSecrets
import io.cortexkit.alfonso.bridge.secrets.LinkTrouble as LinkTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ListTrouble as ListTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.NameTrouble as NameTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.NoChanges as NoChangesOfSecrets
import io.cortexkit.alfonso.bridge.secrets.NotTheSame as NotTheSameOfSecrets
import io.cortexkit.alfonso.bridge.secrets.OnOther as OnOtherOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Page as PageOfSecrets
import io.cortexkit.alfonso.bridge.secrets.PathTrouble as PathTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Place as PlaceOfSecrets
import io.cortexkit.alfonso.bridge.secrets.PlaceKind as PlaceKindOfSecrets
import io.cortexkit.alfonso.bridge.secrets.PlaceTrouble as PlaceTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Program as ProgramOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ProgramElsewhere as ProgramElsewhereOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportKey as ReportKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportQuestion as ReportQuestionOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportState as ReportStateOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportedBy as ReportedByOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportedComputer as ReportedComputerOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportedRow as ReportedRowOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportedScope as ReportedScopeOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportedSecret as ReportedSecretOfSecrets
import io.cortexkit.alfonso.bridge.secrets.RevokeQuestion as RevokeQuestionOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Row as RowOfSecrets
import io.cortexkit.alfonso.bridge.secrets.RowKey as RowKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.RowState as RowStateOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Said as SaidOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Saving as SavingOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SavingId as SavingIdOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Says as SaysOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SealedField as SealedFieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SecretKind as SecretKindOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SeenEdit as SeenEditOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ServicePage as ServicePageOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Sheet as SheetOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SheetId as SheetIdOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Shown as ShownOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SshKey as SshKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.TextField as TextFieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.TextTrouble as TextTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Used as UsedOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ValueTrouble as ValueTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.WebsiteField as WebsiteFieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Why as WhyOfSecrets

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class SecretsReader(private val all: DownReader) {
    private val inSecretsAddressFieldAddress = FlatInSecretsTextField()
    private val inSecretsAddressFieldPath = FlatInSecretsTextField()
    private val inSecretsCardBroken = FlatInSecretsBroken()
    private val inSecretsCardDelete = FlatInSecretsDelete()
    private val inSecretsCardEdit = FlatInSecretsEditButton()
    private val inSecretsCardHere = FlatInSecretsRow()
    private val inSecretsCardKeeping = FlatInSecretsKeeping()
    private val inSecretsCardKey = FlatInSecretsCardKey()
    private val inSecretsCardOnTheWay = FlatInSentencesSentence()
    private val inSecretsCardOnlyOn = FlatInSecretsAt()
    private val inSecretsCardOthers = FlatInSecretsOnOther()
    private val inSecretsCardUsed = FlatInSecretsUsed()
    private val inSecretsCardWaiting = FlatWaitingOn()
    private val inSecretsChoiceStateNoListWhy = FlatInSecretsWhy()
    private val inSecretsDeleteNotNowWhy = FlatInSecretsChangeBlocked()
    private val inSecretsDeleteQuestionComputer = FlatInSecretsAt()
    private val inSecretsDeleteQuestionOfAnother = FlatMemberComputer()
    private val inSecretsEditButtonLabel = FlatInSentencesSentence()
    private val inSecretsEditButtonWhy = FlatInSentencesSentence()
    private val inSecretsEditPageComputer = FlatInSecretsAt()
    private val inSecretsEditPageFields = FlatInSecretsWebsiteField()
    private val inSecretsEditPagePage = FlatInKeyeditPage()
    private val inSecretsEditPageSeen = FlatInSecretsSeenEdit()
    private val inSecretsElsewhereKeyItems = FlatInSignedSyncedVersion()
    private val inSecretsElsewhereOthers = FlatInSecretsOnOther()
    private val inSecretsEndedKeptOnOneEnd = FlatInSecretsKeepEnd()
    private val inSecretsEndedLeftUnclearSentence = FlatInSentencesSentence()
    private val inSecretsEndedNotDeletedWhy = FlatInSecretsWhy()
    private val inSecretsEndedSavingRefusedWhy = FlatInSecretsWhy()
    private val inSecretsEndedSharedAgainEnd = FlatInSecretsKeepEnd()
    private val inSecretsFieldPartFieldName = FlatInSecretsFieldName()
    private val inSecretsFormPageAddresses = FlatInSecretsAddressField()
    private val inSecretsFormPageComputer = FlatInSecretsAt()
    private val inSecretsFormPageName = FlatInSecretsTextField()
    private val inSecretsFormPagePlaceName = FlatInSecretsTextField()
    private val inSecretsFormPageSaving = FlatInSecretsSaving()
    private val inSecretsFormPageSealed = FlatInSecretsSealedField()
    private val inSecretsFormPageSites = FlatInSecretsTextField()
    private val inSecretsKeepChangeComputer = FlatInSecretsAt()
    private val inSecretsKeepChangeHowFar = FlatInSecretsHowFar()
    private val inSecretsKeepChoiceComputer = FlatInSecretsAt()
    private val inSecretsKeepChoiceState = FlatInSecretsChoiceState()
    private val inSecretsKeepEndNotDoneWhy = FlatInSecretsWhy()
    private val inSecretsKeepOfferKeepOnAt = FlatInSecretsAt()
    private val inSecretsKeepQuestionComputers = FlatInSecretsKeepChoice()
    private val inSecretsKeepingChange = FlatInSecretsKeepChange()
    private val inSecretsKeepingOffers = FlatInSecretsKeepOffer()
    private val inSecretsKeepingWorks = FlatInSecretsChangeBlocked()
    private val inSecretsKeptAtComputer = FlatInSecretsAt()
    private val inSecretsKeptNoAgreementList = FlatInSecretsLine()
    private val inSecretsLineComputer = FlatInSecretsAt()
    private val inSecretsLineSays = FlatInSecretsSays()
    private val inSecretsListTroubleRefusedWhy = FlatInSecretsWhy()
    private val inSecretsOnOtherComputer = FlatInSecretsAt()
    private val inSecretsOnOtherRows = FlatInSecretsRow()
    private val inSecretsPageAsking = FlatInSecretsAt()
    private val inSecretsPageKept = FlatInSecretsKept()
    private val inSecretsPageList = FlatInSecretsShown()
    private val inSecretsPageSaid = FlatInSecretsSaid()
    private val inSecretsPageSilent = FlatInSecretsAt()
    private val inSecretsPageTrouble = FlatInSecretsListTrouble()
    private val inSecretsProgramElsewhereComputer = FlatMemberComputer()
    private val inSecretsProgramElsewhereDelete = FlatInSecretsElsewhereKey()
    private val inSecretsProgramElsewhereTargets = FlatInSecretsProgram()
    private val inSecretsReportQuestionComputer = FlatInSecretsReportedComputer()
    private val inSecretsReportQuestionHolder = FlatInSecretsHolder()
    private val inSecretsReportQuestionScope = FlatInSecretsReportedScope()
    private val inSecretsReportQuestionVault = FlatInSecretsAt()
    private val inSecretsReportedByComputer = FlatInSecretsReportedComputer()
    private val inSecretsReportedBySecrets = FlatInSecretsReportedSecret()
    private val inSecretsReportedComputerMember = FlatMemberComputer()
    private val inSecretsReportedRowHolder = FlatInSecretsHolder()
    private val inSecretsReportedRowKey = FlatInSecretsReportKey()
    private val inSecretsReportedRowScope = FlatInSecretsReportedScope()
    private val inSecretsReportedScopeProgram = FlatInSecretsProgram()
    private val inSecretsReportedSecretRows = FlatInSecretsReportedRow()
    private val inSecretsRevokeQuestionComputer = FlatInSecretsAt()
    private val inSecretsRevokeQuestionHolder = FlatInSecretsHolder()
    private val inSecretsRowCovers = FlatInSentencesSentence()
    private val inSecretsRowHolder = FlatInSecretsHolder()
    private val inSecretsRowKey = FlatInSecretsRowKey()
    private val inSecretsRowProgram = FlatInSecretsProgram()
    private val inSecretsRowState = FlatInSecretsRowState()
    private val inSecretsRowStateNotRevokedWhy = FlatInSecretsWhy()
    private val inSecretsSaidWhat = FlatInSecretsEnded()
    private val inSecretsSavingEditingWhy = FlatInSecretsWhy()
    private val inSecretsSavingWaitsWaitsWhy = FlatInSecretsWhy()
    private val inSecretsSaysOtherAt = FlatInSecretsAt()
    private val inSecretsSealedFieldField = FlatInSecretsField()
    private val inSecretsSealedFieldTrouble = FlatInSecretsValueTrouble()
    private val inSecretsServicePageAbout = FlatInSecretsAbout()
    private val inSecretsServicePageComputer = FlatInSecretsAt()
    private val inSecretsServicePageSaving = FlatInSecretsSaving()
    private val inSecretsServicePageSealed = FlatInSecretsSealedField()
    private val inSecretsServicePageTrouble = FlatInSecretsWhy()
    private val inSecretsSheetAddFormPage = FlatInSecretsFormPage()
    private val inSecretsSheetDeleteDeleteQuestion = FlatInSecretsDeleteQuestion()
    private val inSecretsSheetEditEditPage = FlatInSecretsEditPage()
    private val inSecretsSheetKeepKeepQuestion = FlatInSecretsKeepQuestion()
    private val inSecretsSheetRevokeReportedReportQuestion = FlatInSecretsReportQuestion()
    private val inSecretsSheetRevokeRevokeQuestion = FlatInSecretsRevokeQuestion()
    private val inSecretsSheetServiceServicePage = FlatInSecretsServicePage()
    private val inSecretsShownCards = FlatInSecretsCard()
    private val inSecretsShownElsewhere = FlatInSecretsElsewhere()
    private val inSecretsShownProgramsElsewhere = FlatInSecretsProgramElsewhere()
    private val inSecretsShownReported = FlatInSecretsReportedBy()
    private val inSecretsShownSshKeys = FlatInSecretsSshKey()
    private val inSecretsSshKeyRows = FlatInSecretsRow()
    private val inSecretsTextFieldTrouble = FlatInSecretsTextTrouble()
    private val inSecretsTextTroubleNameNameTrouble = FlatInSecretsNameTrouble()
    private val inSecretsTextTroublePlacePlaceTrouble = FlatInSecretsPlaceTrouble()
    private val inSecretsUsedKeyPlace = FlatInSecretsPlace()
    private val inSecretsUsedKeyTo = FlatInSecretsDestination()
    private val inSecretsWebsiteFieldProblem = FlatInSentencesSentence()
    private val inSecretsWhyUnusableValueTrouble = FlatInSecretsValueTrouble()

    fun inSecretsPage(from: FlatInSecretsPage): PageOfSecrets = PageOfSecrets(
        kept = inSecretsKept(from.kept(inSecretsPageKept)),
        asking = list(from.askingLength()) { inSecretsAt(from.asking(inSecretsPageAsking, it)) },
        silent = list(from.silentLength()) { inSecretsAt(from.silent(inSecretsPageSilent, it)) },
        noChanges = if (from.hasNoChanges()) inSecretsNoChanges(from.noChanges()) else null,
        list = from.list(inSecretsPageList)?.let { inSecretsShown(it) },
        isReading = from.isReading(),
        trouble = from.trouble(inSecretsPageTrouble)?.let { inSecretsListTrouble(it) },
        canAdd = from.canAdd(),
        said = list(from.saidLength()) { inSecretsSaid(from.said(inSecretsPageSaid, it)) },
        changesAt = if (from.hasChangesAt()) from.changesAt() else null,
    )

    fun inSecretsKept(from: FlatInSecretsKept): KeptOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsKeptVariant.At -> KeptOfSecrets.At(
            computer = inSecretsAt(from.computer(inSecretsKeptAtComputer)),
            everywhere = from.everywhere(),
        )
        FlatInSecretsKeptVariant.NoAgreement -> KeptOfSecrets.NoAgreement(
            list = list(from.listLength()) { inSecretsLine(from.list(inSecretsKeptNoAgreementList, it)) },
        )
        FlatInSecretsKeptVariant.NotFound -> KeptOfSecrets.NotFound
        FlatInSecretsKeptVariant.Nowhere -> KeptOfSecrets.Nowhere
        else -> throw BadBytes("KeptOfSecrets $variant")
    }

    fun inSecretsAt(from: FlatInSecretsAt): AtOfSecrets = AtOfSecrets(
        key = ComputerKey(from.key()),
        name = from.name(),
    )

    fun inSecretsLine(from: FlatInSecretsLine): LineOfSecrets = LineOfSecrets(
        computer = inSecretsAt(from.computer(inSecretsLineComputer)),
        says = inSecretsSays(from.says(inSecretsLineSays)),
    )

    fun inSecretsSays(from: FlatInSecretsSays): SaysOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsSaysVariant.Itself -> SaysOfSecrets.Itself
        FlatInSecretsSaysVariant.Everywhere -> SaysOfSecrets.Everywhere
        FlatInSecretsSaysVariant.Other -> SaysOfSecrets.Other(at = inSecretsAt(from.at(inSecretsSaysOtherAt)))
        FlatInSecretsSaysVariant.Unpaired -> SaysOfSecrets.Unpaired
        FlatInSecretsSaysVariant.Somebody -> SaysOfSecrets.Somebody
        FlatInSecretsSaysVariant.CantTell -> SaysOfSecrets.CantTell
        FlatInSecretsSaysVariant.NoAnswer -> SaysOfSecrets.NoAnswer
        else -> throw BadBytes("SaysOfSecrets $variant")
    }

    fun inSecretsNoChanges(number: Int): NoChangesOfSecrets = NoChangesOfSecrets.entries[number]

    fun inSecretsShown(from: FlatInSecretsShown): ShownOfSecrets = ShownOfSecrets(
        checkedAt = from.checkedAt(),
        isCatchingUp = from.isCatchingUp(),
        cards = list(from.cardsLength()) { inSecretsCard(from.cards(inSecretsShownCards, it)) },
        sshKeys = list(from.sshKeysLength()) { inSecretsSshKey(from.sshKeys(inSecretsShownSshKeys, it)) },
        elsewhere = list(from.elsewhereLength()) { inSecretsElsewhere(from.elsewhere(inSecretsShownElsewhere, it)) },
        programsElsewhere = list(from.programsElsewhereLength()) { inSecretsProgramElsewhere(from.programsElsewhere(inSecretsShownProgramsElsewhere, it)) },
        reported = list(from.reportedLength()) { inSecretsReportedBy(from.reported(inSecretsShownReported, it)) },
        unreadable = from.unreadable(),
        isEmpty = from.isEmpty(),
        shownGrantsIncomplete = from.shownGrantsIncomplete(),
    )

    fun inSecretsCard(from: FlatInSecretsCard): CardOfSecrets = CardOfSecrets(
        key = inSecretsCardKey(from.key(inSecretsCardKey)),
        kind = inSecretsSecretKind(from.kind()),
        used = inSecretsUsed(from.used(inSecretsCardUsed)),
        broken = from.broken(inSecretsCardBroken)?.let { inSecretsBroken(it) },
        onlyOn = from.onlyOn(inSecretsCardOnlyOn)?.let { inSecretsAt(it) },
        isSilent = from.isSilent(),
        isCatchingUp = from.isCatchingUp(),
        waiting = list(from.waitingLength()) { all.bytes.waitingOn(from.waiting(inSecretsCardWaiting, it)) },
        here = list(from.hereLength()) { inSecretsRow(from.here(inSecretsCardHere, it)) },
        others = list(from.othersLength()) { inSecretsOnOther(from.others(inSecretsCardOthers, it)) },
        unreadable = from.unreadable(),
        onTheWay = list(from.onTheWayLength()) { all.sentences.inSentencesSentence(from.onTheWay(inSecretsCardOnTheWay, it)) },
        edit = from.edit(inSecretsCardEdit)?.let { inSecretsEditButton(it) },
        keeping = inSecretsKeeping(from.keeping(inSecretsCardKeeping)),
        delete = inSecretsDelete(from.delete(inSecretsCardDelete)),
    )

    fun inSecretsCardKey(from: FlatInSecretsCardKey): CardKeyOfSecrets = CardKeyOfSecrets(
        name = from.name(),
        incarnation = from.incarnation(),
        vault = ComputerKey(from.vault()),
    )

    fun inSecretsSecretKind(number: Int): SecretKindOfSecrets = SecretKindOfSecrets.entries[number]

    fun inSecretsUsed(from: FlatInSecretsUsed): UsedOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsUsedVariant.Key -> UsedOfSecrets.Key(
            to = list(from.toLength()) { inSecretsDestination(from.to(inSecretsUsedKeyTo, it)) },
            place = from.place(inSecretsUsedKeyPlace)?.let { inSecretsPlace(it) },
        )
        FlatInSecretsUsedVariant.Login -> UsedOfSecrets.Login(list = list(from.listLength()) { from.list(it) })
        FlatInSecretsUsedVariant.Sudo -> UsedOfSecrets.Sudo(list = list(from.listLength()) { from.list(it) })
        FlatInSecretsUsedVariant.Unreadable -> UsedOfSecrets.Unreadable
        else -> throw BadBytes("UsedOfSecrets $variant")
    }

    fun inSecretsDestination(from: FlatInSecretsDestination): DestinationOfSecrets = DestinationOfSecrets(
        address = from.address(),
        path = from.path(),
        anyBelow = from.anyBelow(),
    )

    fun inSecretsPlace(from: FlatInSecretsPlace): PlaceOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsPlaceVariant.Bearer -> PlaceOfSecrets.Bearer
        FlatInSecretsPlaceVariant.SignIn -> PlaceOfSecrets.SignIn(text = from.text())
        FlatInSecretsPlaceVariant.Header -> PlaceOfSecrets.Header(text = from.text())
        FlatInSecretsPlaceVariant.Query -> PlaceOfSecrets.Query(text = from.text())
        FlatInSecretsPlaceVariant.Json -> PlaceOfSecrets.Json(text = from.text())
        else -> throw BadBytes("PlaceOfSecrets $variant")
    }

    fun inSecretsBroken(from: FlatInSecretsBroken): BrokenOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsBrokenVariant.CantRead -> BrokenOfSecrets.CantRead
        FlatInSecretsBrokenVariant.AddressRefused -> BrokenOfSecrets.AddressRefused
        FlatInSecretsBrokenVariant.OtherComputer -> BrokenOfSecrets.OtherComputer
        FlatInSecretsBrokenVariant.Because -> BrokenOfSecrets.Because(text = from.text())
        else -> throw BadBytes("BrokenOfSecrets $variant")
    }

    fun inSecretsRow(from: FlatInSecretsRow): RowOfSecrets = RowOfSecrets(
        key = inSecretsRowKey(from.key(inSecretsRowKey)),
        holder = inSecretsHolder(from.holder(inSecretsRowHolder)),
        lasts = inSecretsLasts(from.lasts()),
        endsAt = if (from.hasEndsAt()) from.endsAt() else null,
        hasEnded = from.hasEnded(),
        usedAt = if (from.hasUsedAt()) from.usedAt() else null,
        methods = list(from.methodsLength()) { from.methods(it) },
        covers = from.covers(inSecretsRowCovers)?.let { all.sentences.inSentencesSentence(it) },
        signIn = from.signIn(),
        program = from.program(inSecretsRowProgram)?.let { inSecretsProgram(it) },
        state = inSecretsRowState(from.state(inSecretsRowState)),
        canRevoke = from.canRevoke(),
    )

    fun inSecretsRowKey(from: FlatInSecretsRowKey): RowKeyOfSecrets = RowKeyOfSecrets(
        id = from.id(),
        digest = from.digest(),
        on = from.on(),
        vault = ComputerKey(from.vault()),
    )

    fun inSecretsHolder(from: FlatInSecretsHolder): HolderOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsHolderVariant.Fonso -> HolderOfSecrets.Fonso(id = from.id()?.let { FonsoId(it) }, workers = from.workers())
        FlatInSecretsHolderVariant.Worker -> HolderOfSecrets.Worker(of = from.of()?.let { FonsoId(it) })
        FlatInSecretsHolderVariant.Automation -> HolderOfSecrets.Automation(id = from.automationId(), version = from.version())
        FlatInSecretsHolderVariant.Other -> HolderOfSecrets.Other
        else -> throw BadBytes("HolderOfSecrets $variant")
    }

    fun inSecretsLasts(number: Int): LastsOfSecrets = LastsOfSecrets.entries[number]

    fun inSecretsProgram(from: FlatInSecretsProgram): ProgramOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsProgramVariant.Sudo -> ProgramOfSecrets.Sudo(user = from.user())
        FlatInSecretsProgramVariant.Ssh -> ProgramOfSecrets.Ssh(user = from.user(), address = from.address())
        else -> throw BadBytes("ProgramOfSecrets $variant")
    }

    fun inSecretsRowState(from: FlatInSecretsRowState): RowStateOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsRowStateVariant.Active -> RowStateOfSecrets.Active
        FlatInSecretsRowStateVariant.NotYet -> RowStateOfSecrets.NotYet
        FlatInSecretsRowStateVariant.NotConfirmed -> RowStateOfSecrets.NotConfirmed
        FlatInSecretsRowStateVariant.Revoking -> RowStateOfSecrets.Revoking
        FlatInSecretsRowStateVariant.Removing -> RowStateOfSecrets.Removing
        FlatInSecretsRowStateVariant.RemovalNotConfirmed -> RowStateOfSecrets.RemovalNotConfirmed
        FlatInSecretsRowStateVariant.Removed -> RowStateOfSecrets.Removed
        FlatInSecretsRowStateVariant.NotKnown -> RowStateOfSecrets.NotKnown
        FlatInSecretsRowStateVariant.NotRevoked -> RowStateOfSecrets.NotRevoked(why = inSecretsWhy(from.why(inSecretsRowStateNotRevokedWhy)))
        FlatInSecretsRowStateVariant.Other -> RowStateOfSecrets.Other
        else -> throw BadBytes("RowStateOfSecrets $variant")
    }

    fun inSecretsWhy(from: FlatInSecretsWhy): WhyOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsWhyVariant.NoAnswer -> WhyOfSecrets.NoAnswer
        FlatInSecretsWhyVariant.NotReached -> WhyOfSecrets.NotReached
        FlatInSecretsWhyVariant.NotNow -> WhyOfSecrets.NotNow
        FlatInSecretsWhyVariant.NotReady -> WhyOfSecrets.NotReady
        FlatInSecretsWhyVariant.NoChanges -> WhyOfSecrets.NoChanges(noChanges = inSecretsNoChanges(from.noChanges()))
        FlatInSecretsWhyVariant.NotRegistered -> WhyOfSecrets.NotRegistered
        FlatInSecretsWhyVariant.KeptElsewhere -> WhyOfSecrets.KeptElsewhere
        FlatInSecretsWhyVariant.NameTaken -> WhyOfSecrets.NameTaken
        FlatInSecretsWhyVariant.Unusable -> WhyOfSecrets.Unusable(
            valueTrouble = from.valueTrouble(inSecretsWhyUnusableValueTrouble)?.let { inSecretsValueTrouble(it) },
        )
        FlatInSecretsWhyVariant.NoSeveral -> WhyOfSecrets.NoSeveral
        FlatInSecretsWhyVariant.NoSignIn -> WhyOfSecrets.NoSignIn
        FlatInSecretsWhyVariant.NoSudo -> WhyOfSecrets.NoSudo
        FlatInSecretsWhyVariant.Refused -> WhyOfSecrets.Refused
        FlatInSecretsWhyVariant.TooLong -> WhyOfSecrets.TooLong
        FlatInSecretsWhyVariant.SealNotOpened -> WhyOfSecrets.SealNotOpened
        FlatInSecretsWhyVariant.DeletedSince -> WhyOfSecrets.DeletedSince
        FlatInSecretsWhyVariant.NoKeyToSeal -> WhyOfSecrets.NoKeyToSeal
        FlatInSecretsWhyVariant.NotWritten -> WhyOfSecrets.NotWritten
        FlatInSecretsWhyVariant.DifferentVersions -> WhyOfSecrets.DifferentVersions
        FlatInSecretsWhyVariant.AlreadyConnected -> WhyOfSecrets.AlreadyConnected
        FlatInSecretsWhyVariant.Declined -> WhyOfSecrets.Declined
        FlatInSecretsWhyVariant.NotAnswered -> WhyOfSecrets.NotAnswered
        FlatInSecretsWhyVariant.SyncOff -> WhyOfSecrets.SyncOff
        FlatInSecretsWhyVariant.SyncDisabled -> WhyOfSecrets.SyncDisabled(message = from.message())
        FlatInSecretsWhyVariant.ComputerTooOld -> WhyOfSecrets.ComputerTooOld
        FlatInSecretsWhyVariant.NeverShared -> WhyOfSecrets.NeverShared
        FlatInSecretsWhyVariant.PhoneNotListed -> WhyOfSecrets.PhoneNotListed
        FlatInSecretsWhyVariant.KeyExists -> WhyOfSecrets.KeyExists
        FlatInSecretsWhyVariant.NoSuchService -> WhyOfSecrets.NoSuchService
        FlatInSecretsWhyVariant.Other -> WhyOfSecrets.Other(text = from.text())
        else -> throw BadBytes("WhyOfSecrets $variant")
    }

    fun inSecretsValueTrouble(from: FlatInSecretsValueTrouble): ValueTroubleOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsValueTroubleVariant.TooShort -> ValueTroubleOfSecrets.TooShort(least = from.least())
        FlatInSecretsValueTroubleVariant.TooLong -> ValueTroubleOfSecrets.TooLong(most = from.most())
        FlatInSecretsValueTroubleVariant.Placeholder -> ValueTroubleOfSecrets.Placeholder
        FlatInSecretsValueTroubleVariant.CantBeSent -> ValueTroubleOfSecrets.CantBeSent
        FlatInSecretsValueTroubleVariant.NotText -> ValueTroubleOfSecrets.NotText
        FlatInSecretsValueTroubleVariant.Link -> ValueTroubleOfSecrets.Link(linkTrouble = inSecretsLinkTrouble(from.linkTrouble()))
        else -> throw BadBytes("ValueTroubleOfSecrets $variant")
    }

    fun inSecretsLinkTrouble(number: Int): LinkTroubleOfSecrets = LinkTroubleOfSecrets.entries[number]

    fun inSecretsOnOther(from: FlatInSecretsOnOther): OnOtherOfSecrets = OnOtherOfSecrets(
        computer = from.computer(inSecretsOnOtherComputer)?.let { inSecretsAt(it) },
        mayDiffer = from.mayDiffer(),
        rows = list(from.rowsLength()) { inSecretsRow(from.rows(inSecretsOnOtherRows, it)) },
        unreadable = from.unreadable(),
    )

    fun inSecretsEditButton(from: FlatInSecretsEditButton): EditButtonOfSecrets = EditButtonOfSecrets(
        label = all.sentences.inSentencesSentence(from.label(inSecretsEditButtonLabel)),
        can = from.can(),
        why = from.why(inSecretsEditButtonWhy)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inSecretsKeeping(from: FlatInSecretsKeeping): KeepingOfSecrets = KeepingOfSecrets(
        offers = inSecretsKeepOffer(from.offers(inSecretsKeepingOffers)),
        works = (from.works(inSecretsKeepingWorks)?.let { inSecretsChangeBlocked(it) })?.let { Allowed.No(it) } ?: Allowed.Yes,
        change = from.change(inSecretsKeepingChange)?.let { inSecretsKeepChange(it) },
    )

    fun inSecretsKeepOffer(from: FlatInSecretsKeepOffer): KeepOfferOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsKeepOfferVariant.Nothing -> KeepOfferOfSecrets.Nothing
        FlatInSecretsKeepOfferVariant.ChooseVersionFirst -> KeepOfferOfSecrets.ChooseVersionFirst
        FlatInSecretsKeepOfferVariant.Choose -> KeepOfferOfSecrets.Choose
        FlatInSecretsKeepOfferVariant.KeepOn -> KeepOfferOfSecrets.KeepOn(at = inSecretsAt(from.at(inSecretsKeepOfferKeepOnAt)))
        FlatInSecretsKeepOfferVariant.Share -> KeepOfferOfSecrets.Share
        else -> throw BadBytes("KeepOfferOfSecrets $variant")
    }

    fun inSecretsChangeBlocked(from: FlatInSecretsChangeBlocked): ChangeBlockedOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsChangeBlockedVariant.Deleting -> ChangeBlockedOfSecrets.Deleting
        FlatInSecretsChangeBlockedVariant.Keeping -> ChangeBlockedOfSecrets.Keeping
        FlatInSecretsChangeBlockedVariant.Sharing -> ChangeBlockedOfSecrets.Sharing
        FlatInSecretsChangeBlockedVariant.NoAnswer -> ChangeBlockedOfSecrets.NoAnswer
        FlatInSecretsChangeBlockedVariant.Reading -> ChangeBlockedOfSecrets.Reading
        FlatInSecretsChangeBlockedVariant.NotKnownYet -> ChangeBlockedOfSecrets.NotKnownYet
        FlatInSecretsChangeBlockedVariant.NoChanges -> ChangeBlockedOfSecrets.NoChanges(noChanges = inSecretsNoChanges(from.noChanges()))
        FlatInSecretsChangeBlockedVariant.NotOffered -> ChangeBlockedOfSecrets.NotOffered
        FlatInSecretsChangeBlockedVariant.ChooseVersionFirst -> ChangeBlockedOfSecrets.ChooseVersionFirst
        else -> throw BadBytes("ChangeBlockedOfSecrets $variant")
    }

    fun inSecretsKeepChange(from: FlatInSecretsKeepChange): KeepChangeOfSecrets = KeepChangeOfSecrets(
        computer = inSecretsAt(from.computer(inSecretsKeepChangeComputer)),
        isKept = from.isKept(),
        howFar = inSecretsHowFar(from.howFar(inSecretsKeepChangeHowFar)),
    )

    fun inSecretsHowFar(from: FlatInSecretsHowFar): HowFarOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsHowFarVariant.Checking -> HowFarOfSecrets.Checking
        FlatInSecretsHowFarVariant.UnderWay -> HowFarOfSecrets.UnderWay(waitsForPerson = from.waitsForPerson())
        FlatInSecretsHowFarVariant.Done -> HowFarOfSecrets.Done
        FlatInSecretsHowFarVariant.NotHeardHere -> HowFarOfSecrets.NotHeardHere
        FlatInSecretsHowFarVariant.NotKnown -> HowFarOfSecrets.NotKnown
        else -> throw BadBytes("HowFarOfSecrets $variant")
    }

    fun inSecretsDelete(from: FlatInSecretsDelete): DeleteOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsDeleteVariant.Offered -> DeleteOfSecrets.Offered
        FlatInSecretsDeleteVariant.NotNow -> DeleteOfSecrets.NotNow(why = inSecretsChangeBlocked(from.why(inSecretsDeleteNotNowWhy)))
        FlatInSecretsDeleteVariant.Checking -> DeleteOfSecrets.Checking
        FlatInSecretsDeleteVariant.Deleting -> DeleteOfSecrets.Deleting
        FlatInSecretsDeleteVariant.NotKnown -> DeleteOfSecrets.NotKnown
        else -> throw BadBytes("DeleteOfSecrets $variant")
    }

    fun inSecretsSshKey(from: FlatInSecretsSshKey): SshKeyOfSecrets = SshKeyOfSecrets(
        id = from.id(),
        fingerprint = from.fingerprint(),
        rows = list(from.rowsLength()) { inSecretsRow(from.rows(inSecretsSshKeyRows, it)) },
        unreadable = from.unreadable(),
    )

    fun inSecretsElsewhere(from: FlatInSecretsElsewhere): ElsewhereOfSecrets = ElsewhereOfSecrets(
        name = from.name(),
        others = list(from.othersLength()) { inSecretsOnOther(from.others(inSecretsElsewhereOthers, it)) },
    )

    fun inSecretsProgramElsewhere(from: FlatInSecretsProgramElsewhere): ProgramElsewhereOfSecrets = ProgramElsewhereOfSecrets(
        computer = all.merge.memberComputer(from.computer(inSecretsProgramElsewhereComputer)),
        name = from.name(),
        targets = list(from.targetsLength()) { inSecretsProgram(from.targets(inSecretsProgramElsewhereTargets, it)) },
        delete = from.delete(inSecretsProgramElsewhereDelete)?.let { inSecretsElsewhereKey(it) },
    )

    fun inSecretsElsewhereKey(from: FlatInSecretsElsewhereKey): ElsewhereKeyOfSecrets = ElsewhereKeyOfSecrets(
        vault = ComputerKey(from.vault()),
        computer = from.computer(),
        name = from.name(),
        items = list(from.itemsLength()) { all.signed.inSignedSyncedVersion(from.items(inSecretsElsewhereKeyItems, it)) },
    )

    fun inSecretsReportedBy(from: FlatInSecretsReportedBy): ReportedByOfSecrets = ReportedByOfSecrets(
        computer = inSecretsReportedComputer(from.computer(inSecretsReportedByComputer)),
        secrets = list(from.secretsLength()) { inSecretsReportedSecret(from.secrets(inSecretsReportedBySecrets, it)) },
    )

    fun inSecretsReportedComputer(from: FlatInSecretsReportedComputer): ReportedComputerOfSecrets = ReportedComputerOfSecrets(
        member = all.merge.memberComputer(from.member(inSecretsReportedComputerMember)),
        mark = from.mark(),
    )

    fun inSecretsReportedSecret(from: FlatInSecretsReportedSecret): ReportedSecretOfSecrets = ReportedSecretOfSecrets(
        name = from.name(),
        rows = list(from.rowsLength()) { inSecretsReportedRow(from.rows(inSecretsReportedSecretRows, it)) },
    )

    fun inSecretsReportedRow(from: FlatInSecretsReportedRow): ReportedRowOfSecrets = ReportedRowOfSecrets(
        key = inSecretsReportKey(from.key(inSecretsReportedRowKey)),
        holder = inSecretsHolder(from.holder(inSecretsReportedRowHolder)),
        scope = inSecretsReportedScope(from.scope(inSecretsReportedRowScope)),
        state = inSecretsReportState(from.state()),
        canRevoke = from.canRevoke(),
    )

    fun inSecretsReportKey(from: FlatInSecretsReportKey): ReportKeyOfSecrets = ReportKeyOfSecrets(
        vault = ComputerKey(from.vault()),
        reading = from.reading(),
        computer = from.computer(),
        id = from.id(),
        digest = from.digest(),
    )

    fun inSecretsReportedScope(from: FlatInSecretsReportedScope): ReportedScopeOfSecrets = ReportedScopeOfSecrets(
        lasts = inSecretsLasts(from.lasts()),
        endsAt = if (from.hasEndsAt()) from.endsAt() else null,
        methods = list(from.methodsLength()) { from.methods(it) },
        signIn = from.signIn(),
        program = from.program(inSecretsReportedScopeProgram)?.let { inSecretsProgram(it) },
        install = from.install(),
    )

    fun inSecretsReportState(number: Int): ReportStateOfSecrets = ReportStateOfSecrets.entries[number]

    fun inSecretsListTrouble(from: FlatInSecretsListTrouble): ListTroubleOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsListTroubleVariant.NoAnswer -> ListTroubleOfSecrets.NoAnswer
        FlatInSecretsListTroubleVariant.Refused -> ListTroubleOfSecrets.Refused(why = inSecretsWhy(from.why(inSecretsListTroubleRefusedWhy)))
        FlatInSecretsListTroubleVariant.Unreadable -> ListTroubleOfSecrets.Unreadable
        else -> throw BadBytes("ListTroubleOfSecrets $variant")
    }

    fun inSecretsSaid(from: FlatInSecretsSaid): SaidOfSecrets = SaidOfSecrets(
        id = from.id(),
        name = from.name(),
        computer = from.computer(),
        what = inSecretsEnded(from.what(inSecretsSaidWhat)),
    )

    fun inSecretsEnded(from: FlatInSecretsEnded): EndedOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsEndedVariant.Deleted -> EndedOfSecrets.Deleted
        FlatInSecretsEndedVariant.NotDeletedChanged -> EndedOfSecrets.NotDeletedChanged
        FlatInSecretsEndedVariant.NotDeleted -> EndedOfSecrets.NotDeleted(why = inSecretsWhy(from.why(inSecretsEndedNotDeletedWhy)))
        FlatInSecretsEndedVariant.NotDeletedNotVerified -> EndedOfSecrets.NotDeletedNotVerified
        FlatInSecretsEndedVariant.NotDeletedNotSigned -> EndedOfSecrets.NotDeletedNotSigned
        FlatInSecretsEndedVariant.NotConfirmedStillThere -> EndedOfSecrets.NotConfirmedStillThere
        FlatInSecretsEndedVariant.NotKnown -> EndedOfSecrets.NotKnown
        FlatInSecretsEndedVariant.RevokedBefore -> EndedOfSecrets.RevokedBefore
        FlatInSecretsEndedVariant.RevocationNotStarted -> EndedOfSecrets.RevocationNotStarted
        FlatInSecretsEndedVariant.NotSaved -> EndedOfSecrets.NotSaved
        FlatInSecretsEndedVariant.DeletedSince -> EndedOfSecrets.DeletedSince
        FlatInSecretsEndedVariant.SavingRefused -> EndedOfSecrets.SavingRefused(why = inSecretsWhy(from.why(inSecretsEndedSavingRefusedWhy)))
        FlatInSecretsEndedVariant.LeftUnclear -> EndedOfSecrets.LeftUnclear(
            sentence = all.sentences.inSentencesSentence(from.sentence(inSecretsEndedLeftUnclearSentence)),
        )
        FlatInSecretsEndedVariant.KeptOnOne -> EndedOfSecrets.KeptOnOne(end = inSecretsKeepEnd(from.end(inSecretsEndedKeptOnOneEnd)))
        FlatInSecretsEndedVariant.SharedAgain -> EndedOfSecrets.SharedAgain(end = inSecretsKeepEnd(from.end(inSecretsEndedSharedAgainEnd)))
        else -> throw BadBytes("EndedOfSecrets $variant")
    }

    fun inSecretsKeepEnd(from: FlatInSecretsKeepEnd): KeepEndOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsKeepEndVariant.Done -> KeepEndOfSecrets.Done
        FlatInSecretsKeepEndVariant.NotConfirmedStillAsBefore -> KeepEndOfSecrets.NotConfirmedStillAsBefore
        FlatInSecretsKeepEndVariant.RowChanged -> KeepEndOfSecrets.RowChanged
        FlatInSecretsKeepEndVariant.NotTheSame -> KeepEndOfSecrets.NotTheSame(notTheSame = inSecretsNotTheSame(from.notTheSame()))
        FlatInSecretsKeepEndVariant.Gone -> KeepEndOfSecrets.Gone
        FlatInSecretsKeepEndVariant.NotDone -> KeepEndOfSecrets.NotDone(why = inSecretsWhy(from.why(inSecretsKeepEndNotDoneWhy)))
        FlatInSecretsKeepEndVariant.NotKnown -> KeepEndOfSecrets.NotKnown
        else -> throw BadBytes("KeepEndOfSecrets $variant")
    }

    fun inSecretsNotTheSame(number: Int): NotTheSameOfSecrets = NotTheSameOfSecrets.entries[number]

    fun inSecretsSheet(from: FlatInSecretsSheet): SheetOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsSheetVariant.Revoke -> SheetOfSecrets.Revoke(
            revokeQuestion = inSecretsRevokeQuestion(from.revokeQuestion(inSecretsSheetRevokeRevokeQuestion)),
        )
        FlatInSecretsSheetVariant.RevokeReported -> SheetOfSecrets.RevokeReported(
            reportQuestion = inSecretsReportQuestion(from.reportQuestion(inSecretsSheetRevokeReportedReportQuestion)),
        )
        FlatInSecretsSheetVariant.Delete -> SheetOfSecrets.Delete(
            deleteQuestion = inSecretsDeleteQuestion(from.deleteQuestion(inSecretsSheetDeleteDeleteQuestion)),
        )
        FlatInSecretsSheetVariant.Keep -> SheetOfSecrets.Keep(
            keepQuestion = inSecretsKeepQuestion(from.keepQuestion(inSecretsSheetKeepKeepQuestion)),
        )
        FlatInSecretsSheetVariant.Add -> SheetOfSecrets.Add(
            formPage = inSecretsFormPage(from.formPage(inSecretsSheetAddFormPage)),
        )
        FlatInSecretsSheetVariant.Edit -> SheetOfSecrets.Edit(
            editPage = inSecretsEditPage(from.editPage(inSecretsSheetEditEditPage)),
        )
        FlatInSecretsSheetVariant.Service -> SheetOfSecrets.Service(
            servicePage = inSecretsServicePage(from.servicePage(inSecretsSheetServiceServicePage)),
        )
        else -> throw BadBytes("SheetOfSecrets $variant")
    }

    fun inSecretsRevokeQuestion(from: FlatInSecretsRevokeQuestion): RevokeQuestionOfSecrets = RevokeQuestionOfSecrets(
        id = SheetIdOfSecrets(from.id()),
        name = from.name(),
        holder = inSecretsHolder(from.holder(inSecretsRevokeQuestionHolder)),
        computer = from.computer(inSecretsRevokeQuestionComputer)?.let { inSecretsAt(it) },
        isHere = from.isHere(),
        versions = from.versions(),
    )

    fun inSecretsReportQuestion(from: FlatInSecretsReportQuestion): ReportQuestionOfSecrets = ReportQuestionOfSecrets(
        id = SheetIdOfSecrets(from.id()),
        name = from.name(),
        holder = inSecretsHolder(from.holder(inSecretsReportQuestionHolder)),
        computer = inSecretsReportedComputer(from.computer(inSecretsReportQuestionComputer)),
        vault = inSecretsAt(from.vault(inSecretsReportQuestionVault)),
        hasSameName = from.hasSameName(),
        scope = from.scope(inSecretsReportQuestionScope)?.let { inSecretsReportedScope(it) },
    )

    fun inSecretsDeleteQuestion(from: FlatInSecretsDeleteQuestion): DeleteQuestionOfSecrets = DeleteQuestionOfSecrets(
        id = SheetIdOfSecrets(from.id()),
        name = from.name(),
        computer = inSecretsAt(from.computer(inSecretsDeleteQuestionComputer)),
        everywhere = if (from.hasEverywhere()) from.everywhere() else null,
        ofAnother = from.ofAnother(inSecretsDeleteQuestionOfAnother)?.let { all.merge.memberComputer(it) },
        endsAt = from.endsAt(),
        isSigning = from.isSigning(),
    )

    fun inSecretsKeepQuestion(from: FlatInSecretsKeepQuestion): KeepQuestionOfSecrets = KeepQuestionOfSecrets(
        id = SheetIdOfSecrets(from.id()),
        name = from.name(),
        computers = list(from.computersLength()) { inSecretsKeepChoice(from.computers(inSecretsKeepQuestionComputers, it)) },
        canKeep = from.canKeep(),
    )

    fun inSecretsKeepChoice(from: FlatInSecretsKeepChoice): KeepChoiceOfSecrets = KeepChoiceOfSecrets(
        computer = inSecretsAt(from.computer(inSecretsKeepChoiceComputer)),
        isPicked = from.isPicked(),
        state = inSecretsChoiceState(from.state(inSecretsKeepChoiceState)),
    )

    fun inSecretsChoiceState(from: FlatInSecretsChoiceState): ChoiceStateOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsChoiceStateVariant.Free -> ChoiceStateOfSecrets.Free
        FlatInSecretsChoiceStateVariant.NotConnected -> ChoiceStateOfSecrets.NotConnected
        FlatInSecretsChoiceStateVariant.NotKnownYet -> ChoiceStateOfSecrets.NotKnownYet
        FlatInSecretsChoiceStateVariant.NoChanges -> ChoiceStateOfSecrets.NoChanges(noChanges = inSecretsNoChanges(from.noChanges()))
        FlatInSecretsChoiceStateVariant.Checking -> ChoiceStateOfSecrets.Checking
        FlatInSecretsChoiceStateVariant.Ready -> ChoiceStateOfSecrets.Ready
        FlatInSecretsChoiceStateVariant.NotTheSame -> ChoiceStateOfSecrets.NotTheSame(notTheSame = inSecretsNotTheSame(from.notTheSame()))
        FlatInSecretsChoiceStateVariant.NoList -> ChoiceStateOfSecrets.NoList(why = inSecretsWhy(from.why(inSecretsChoiceStateNoListWhy)))
        else -> throw BadBytes("ChoiceStateOfSecrets $variant")
    }

    fun inSecretsFormPage(from: FlatInSecretsFormPage): FormPageOfSecrets = FormPageOfSecrets(
        id = SheetIdOfSecrets(from.id()),
        computer = inSecretsAt(from.computer(inSecretsFormPageComputer)),
        kind = inSecretsSecretKind(from.kind()),
        name = inSecretsTextField(from.name(inSecretsFormPageName)),
        addresses = list(from.addressesLength()) { inSecretsAddressField(from.addresses(inSecretsFormPageAddresses, it)) },
        canAddAddress = from.canAddAddress(),
        needsCertificate = from.needsCertificate(),
        place = inSecretsPlaceKind(from.place()),
        placeName = inSecretsTextField(from.placeName(inSecretsFormPagePlaceName)),
        sites = list(from.sitesLength()) { inSecretsTextField(from.sites(inSecretsFormPageSites, it)) },
        canAddSite = from.canAddSite(),
        sealed = list(from.sealedLength()) { inSecretsSealedField(from.sealed(inSecretsFormPageSealed, it)) },
        canSave = from.canSave(),
        saving = inSecretsSaving(from.saving(inSecretsFormPageSaving)),
        savingId = from.savingId()?.let { SavingIdOfSecrets(it) },
    )

    fun inSecretsTextField(from: FlatInSecretsTextField): TextFieldOfSecrets = TextFieldOfSecrets(
        text = from.text(),
        trouble = from.trouble(inSecretsTextFieldTrouble)?.let { inSecretsTextTrouble(it) },
    )

    fun inSecretsTextTrouble(from: FlatInSecretsTextTrouble): TextTroubleOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsTextTroubleVariant.Name -> TextTroubleOfSecrets.Name(
            nameTrouble = inSecretsNameTrouble(from.nameTrouble(inSecretsTextTroubleNameNameTrouble)),
        )
        FlatInSecretsTextTroubleVariant.Address -> TextTroubleOfSecrets.Address(addressTrouble = inSecretsAddressTrouble(from.addressTrouble()))
        FlatInSecretsTextTroubleVariant.Path -> TextTroubleOfSecrets.Path(pathTrouble = inSecretsPathTrouble(from.pathTrouble()))
        FlatInSecretsTextTroubleVariant.Place -> TextTroubleOfSecrets.Place(
            placeTrouble = inSecretsPlaceTrouble(from.placeTrouble(inSecretsTextTroublePlacePlaceTrouble)),
        )
        else -> throw BadBytes("TextTroubleOfSecrets $variant")
    }

    fun inSecretsNameTrouble(from: FlatInSecretsNameTrouble): NameTroubleOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsNameTroubleVariant.Form -> NameTroubleOfSecrets.Form
        FlatInSecretsNameTroubleVariant.TooLong -> NameTroubleOfSecrets.TooLong(most = from.most())
        FlatInSecretsNameTroubleVariant.Taken -> NameTroubleOfSecrets.Taken
        else -> throw BadBytes("NameTroubleOfSecrets $variant")
    }

    fun inSecretsAddressTrouble(number: Int): AddressTroubleOfSecrets = AddressTroubleOfSecrets.entries[number]

    fun inSecretsPathTrouble(number: Int): PathTroubleOfSecrets = PathTroubleOfSecrets.entries[number]

    fun inSecretsPlaceTrouble(from: FlatInSecretsPlaceTrouble): PlaceTroubleOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsPlaceTroubleVariant.Form -> PlaceTroubleOfSecrets.Form
        FlatInSecretsPlaceTroubleVariant.TooLong -> PlaceTroubleOfSecrets.TooLong(most = from.most())
        FlatInSecretsPlaceTroubleVariant.Forbidden -> PlaceTroubleOfSecrets.Forbidden
        else -> throw BadBytes("PlaceTroubleOfSecrets $variant")
    }

    fun inSecretsAddressField(from: FlatInSecretsAddressField): AddressFieldOfSecrets = AddressFieldOfSecrets(
        address = inSecretsTextField(from.address(inSecretsAddressFieldAddress)),
        path = inSecretsTextField(from.path(inSecretsAddressFieldPath)),
        anyBelow = from.anyBelow(),
    )

    fun inSecretsPlaceKind(number: Int): PlaceKindOfSecrets = PlaceKindOfSecrets.entries[number]

    fun inSecretsSealedField(from: FlatInSecretsSealedField): SealedFieldOfSecrets = SealedFieldOfSecrets(
        field = inSecretsField(from.field(inSecretsSealedFieldField)),
        isFilled = from.isFilled(),
        trouble = from.trouble(inSecretsSealedFieldTrouble)?.let { inSecretsValueTrouble(it) },
        label = from.label(),
        isAFile = from.isAFile(),
        isPlain = from.isPlain(),
    )

    fun inSecretsField(from: FlatInSecretsField): FieldOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsFieldVariant.Key -> FieldOfSecrets.Key
        FlatInSecretsFieldVariant.User -> FieldOfSecrets.User
        FlatInSecretsFieldVariant.Password -> FieldOfSecrets.Password
        FlatInSecretsFieldVariant.Link -> FieldOfSecrets.Link
        FlatInSecretsFieldVariant.Sudo -> FieldOfSecrets.Sudo
        FlatInSecretsFieldVariant.Part -> FieldOfSecrets.Part(
            fieldName = inSecretsFieldName(from.fieldName(inSecretsFieldPartFieldName)),
        )
        else -> throw BadBytes("FieldOfSecrets $variant")
    }

    fun inSecretsFieldName(from: FlatInSecretsFieldName): FieldNameOfSecrets = FieldNameOfSecrets(
        name = from.name(),
        most = from.most(),
    )

    fun inSecretsSaving(from: FlatInSecretsSaving): SavingOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsSavingVariant.Editing -> SavingOfSecrets.Editing(why = from.why(inSecretsSavingEditingWhy)?.let { inSecretsWhy(it) })
        FlatInSecretsSavingVariant.Under -> SavingOfSecrets.Under
        FlatInSecretsSavingVariant.Waits -> SavingOfSecrets.Waits(why = inSecretsWhy(from.waitsWhy(inSecretsSavingWaitsWaitsWhy)))
        else -> throw BadBytes("SavingOfSecrets $variant")
    }

    fun inSecretsEditPage(from: FlatInSecretsEditPage): EditPageOfSecrets = EditPageOfSecrets(
        seen = inSecretsSeenEdit(from.seen(inSecretsEditPageSeen)),
        computer = inSecretsAt(from.computer(inSecretsEditPageComputer)),
        fields = list(from.fieldsLength()) { inSecretsWebsiteField(from.fields(inSecretsEditPageFields, it)) },
        isFilled = from.isFilled(),
        hasTyped = from.hasTyped(),
        page = all.keyedit.inKeyeditPage(from.page(inSecretsEditPagePage)),
    )

    fun inSecretsSeenEdit(from: FlatInSecretsSeenEdit): SeenEditOfSecrets = SeenEditOfSecrets(
        sheet = SheetIdOfSecrets(from.sheet()),
        state = from.state(),
    )

    fun inSecretsWebsiteField(from: FlatInSecretsWebsiteField): WebsiteFieldOfSecrets = WebsiteFieldOfSecrets(
        id = FieldIdOfSecrets(from.id()),
        text = from.text(),
        problem = from.problem(inSecretsWebsiteFieldProblem)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inSecretsServicePage(from: FlatInSecretsServicePage): ServicePageOfSecrets = ServicePageOfSecrets(
        id = SheetIdOfSecrets(from.id()),
        computer = inSecretsAt(from.computer(inSecretsServicePageComputer)),
        about = from.about(inSecretsServicePageAbout)?.let { inSecretsAbout(it) },
        trouble = from.trouble(inSecretsServicePageTrouble)?.let { inSecretsWhy(it) },
        sealed = list(from.sealedLength()) { inSecretsSealedField(from.sealed(inSecretsServicePageSealed, it)) },
        canSave = from.canSave(),
        saving = inSecretsSaving(from.saving(inSecretsServicePageSaving)),
        savingId = from.savingId()?.let { SavingIdOfSecrets(it) },
        isSaved = from.isSaved(),
    )

    fun inSecretsAbout(from: FlatInSecretsAbout): AboutOfSecrets = AboutOfSecrets(
        name = from.name(),
        keyPage = from.keyPage(),
        note = from.note(),
        mediaChoice = from.mediaChoice(),
    )
}
