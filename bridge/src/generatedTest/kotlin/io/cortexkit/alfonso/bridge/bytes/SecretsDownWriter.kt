// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Allowed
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
import io.cortexkit.alfonso.bridge.secrets.About as AboutOfSecrets
import io.cortexkit.alfonso.bridge.secrets.AddressField as AddressFieldOfSecrets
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
import io.cortexkit.alfonso.bridge.secrets.Line as LineOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ListTrouble as ListTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.NameTrouble as NameTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.OnOther as OnOtherOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Page as PageOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Place as PlaceOfSecrets
import io.cortexkit.alfonso.bridge.secrets.PlaceTrouble as PlaceTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Program as ProgramOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ProgramElsewhere as ProgramElsewhereOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportKey as ReportKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportQuestion as ReportQuestionOfSecrets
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
import io.cortexkit.alfonso.bridge.secrets.Says as SaysOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SealedField as SealedFieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SeenEdit as SeenEditOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ServicePage as ServicePageOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Sheet as SheetOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Shown as ShownOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SshKey as SshKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.TextField as TextFieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.TextTrouble as TextTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Used as UsedOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ValueTrouble as ValueTroubleOfSecrets
import io.cortexkit.alfonso.bridge.secrets.WebsiteField as WebsiteFieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Why as WhyOfSecrets

/** Each function puts one value into the buffer and returns its place there. */
internal class SecretsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inSecretsPage(from: PageOfSecrets): Int {
        val kept = inSecretsKept(from.kept)
        val asking = places(from.asking) { inSecretsAt(it) }
        val silent = places(from.silent) { inSecretsAt(it) }
        val list = from.list?.let { inSecretsShown(it) } ?: 0
        val trouble = from.trouble?.let { inSecretsListTrouble(it) } ?: 0
        val said = places(from.said) { inSecretsSaid(it) }
        FlatInSecretsPage.startInSecretsPage(to)
        FlatInSecretsPage.addKept(to, kept)
        FlatInSecretsPage.addAsking(to, asking)
        FlatInSecretsPage.addSilent(to, silent)
        from.noChanges?.let { present { FlatInSecretsPage.addNoChanges(to, it.ordinal) } }
        FlatInSecretsPage.addList(to, list)
        FlatInSecretsPage.addIsReading(to, from.isReading)
        FlatInSecretsPage.addTrouble(to, trouble)
        FlatInSecretsPage.addCanAdd(to, from.canAdd)
        FlatInSecretsPage.addSaid(to, said)
        from.changesAt?.let { present { FlatInSecretsPage.addChangesAt(to, it) } }
        return FlatInSecretsPage.endInSecretsPage(to)
    }

    fun inSecretsKept(from: KeptOfSecrets): Int = when (from) {
        is KeptOfSecrets.At -> {
            val computer = inSecretsAt(from.computer)
            FlatInSecretsKept.startInSecretsKept(to)
            FlatInSecretsKept.addVariant(to, FlatInSecretsKeptVariant.At)
            FlatInSecretsKept.addComputer(to, computer)
            FlatInSecretsKept.addEverywhere(to, from.everywhere)
            FlatInSecretsKept.endInSecretsKept(to)
        }
        is KeptOfSecrets.NoAgreement -> {
            val list = places(from.list) { inSecretsLine(it) }
            FlatInSecretsKept.startInSecretsKept(to)
            FlatInSecretsKept.addVariant(to, FlatInSecretsKeptVariant.NoAgreement)
            FlatInSecretsKept.addList(to, list)
            FlatInSecretsKept.endInSecretsKept(to)
        }
        KeptOfSecrets.NotFound -> {
            FlatInSecretsKept.startInSecretsKept(to)
            FlatInSecretsKept.addVariant(to, FlatInSecretsKeptVariant.NotFound)
            FlatInSecretsKept.endInSecretsKept(to)
        }
        KeptOfSecrets.Nowhere -> {
            FlatInSecretsKept.startInSecretsKept(to)
            FlatInSecretsKept.addVariant(to, FlatInSecretsKeptVariant.Nowhere)
            FlatInSecretsKept.endInSecretsKept(to)
        }
    }

    fun inSecretsAt(from: AtOfSecrets): Int {
        val key = text(from.key.text)
        val name = text(from.name)
        FlatInSecretsAt.startInSecretsAt(to)
        FlatInSecretsAt.addKey(to, key)
        FlatInSecretsAt.addName(to, name)
        return FlatInSecretsAt.endInSecretsAt(to)
    }

    fun inSecretsLine(from: LineOfSecrets): Int {
        val computer = inSecretsAt(from.computer)
        val says = inSecretsSays(from.says)
        FlatInSecretsLine.startInSecretsLine(to)
        FlatInSecretsLine.addComputer(to, computer)
        FlatInSecretsLine.addSays(to, says)
        return FlatInSecretsLine.endInSecretsLine(to)
    }

    fun inSecretsSays(from: SaysOfSecrets): Int = when (from) {
        SaysOfSecrets.Itself -> {
            FlatInSecretsSays.startInSecretsSays(to)
            FlatInSecretsSays.addVariant(to, FlatInSecretsSaysVariant.Itself)
            FlatInSecretsSays.endInSecretsSays(to)
        }
        SaysOfSecrets.Everywhere -> {
            FlatInSecretsSays.startInSecretsSays(to)
            FlatInSecretsSays.addVariant(to, FlatInSecretsSaysVariant.Everywhere)
            FlatInSecretsSays.endInSecretsSays(to)
        }
        is SaysOfSecrets.Other -> {
            val at = inSecretsAt(from.at)
            FlatInSecretsSays.startInSecretsSays(to)
            FlatInSecretsSays.addVariant(to, FlatInSecretsSaysVariant.Other)
            FlatInSecretsSays.addAt(to, at)
            FlatInSecretsSays.endInSecretsSays(to)
        }
        SaysOfSecrets.Unpaired -> {
            FlatInSecretsSays.startInSecretsSays(to)
            FlatInSecretsSays.addVariant(to, FlatInSecretsSaysVariant.Unpaired)
            FlatInSecretsSays.endInSecretsSays(to)
        }
        SaysOfSecrets.Somebody -> {
            FlatInSecretsSays.startInSecretsSays(to)
            FlatInSecretsSays.addVariant(to, FlatInSecretsSaysVariant.Somebody)
            FlatInSecretsSays.endInSecretsSays(to)
        }
        SaysOfSecrets.CantTell -> {
            FlatInSecretsSays.startInSecretsSays(to)
            FlatInSecretsSays.addVariant(to, FlatInSecretsSaysVariant.CantTell)
            FlatInSecretsSays.endInSecretsSays(to)
        }
        SaysOfSecrets.NoAnswer -> {
            FlatInSecretsSays.startInSecretsSays(to)
            FlatInSecretsSays.addVariant(to, FlatInSecretsSaysVariant.NoAnswer)
            FlatInSecretsSays.endInSecretsSays(to)
        }
    }

    fun inSecretsShown(from: ShownOfSecrets): Int {
        val cards = places(from.cards) { inSecretsCard(it) }
        val sshKeys = places(from.sshKeys) { inSecretsSshKey(it) }
        val elsewhere = places(from.elsewhere) { inSecretsElsewhere(it) }
        val programsElsewhere = places(from.programsElsewhere) { inSecretsProgramElsewhere(it) }
        val reported = places(from.reported) { inSecretsReportedBy(it) }
        FlatInSecretsShown.startInSecretsShown(to)
        FlatInSecretsShown.addCheckedAt(to, from.checkedAt)
        FlatInSecretsShown.addIsCatchingUp(to, from.isCatchingUp)
        FlatInSecretsShown.addCards(to, cards)
        FlatInSecretsShown.addSshKeys(to, sshKeys)
        FlatInSecretsShown.addElsewhere(to, elsewhere)
        FlatInSecretsShown.addProgramsElsewhere(to, programsElsewhere)
        FlatInSecretsShown.addReported(to, reported)
        FlatInSecretsShown.addUnreadable(to, from.unreadable)
        FlatInSecretsShown.addIsEmpty(to, from.isEmpty)
        FlatInSecretsShown.addShownGrantsIncomplete(to, from.shownGrantsIncomplete)
        return FlatInSecretsShown.endInSecretsShown(to)
    }

    fun inSecretsCard(from: CardOfSecrets): Int {
        val key = inSecretsCardKey(from.key)
        val used = inSecretsUsed(from.used)
        val broken = from.broken?.let { inSecretsBroken(it) } ?: 0
        val onlyOn = from.onlyOn?.let { inSecretsAt(it) } ?: 0
        val waiting = places(from.waiting) { all.bytes.waitingOn(it) }
        val here = places(from.here) { inSecretsRow(it) }
        val others = places(from.others) { inSecretsOnOther(it) }
        val onTheWay = places(from.onTheWay) { all.sentences.inSentencesSentence(it) }
        val edit = from.edit?.let { inSecretsEditButton(it) } ?: 0
        val keeping = inSecretsKeeping(from.keeping)
        val delete = inSecretsDelete(from.delete)
        FlatInSecretsCard.startInSecretsCard(to)
        FlatInSecretsCard.addKey(to, key)
        FlatInSecretsCard.addKind(to, from.kind.ordinal)
        FlatInSecretsCard.addUsed(to, used)
        FlatInSecretsCard.addBroken(to, broken)
        FlatInSecretsCard.addOnlyOn(to, onlyOn)
        FlatInSecretsCard.addIsSilent(to, from.isSilent)
        FlatInSecretsCard.addIsCatchingUp(to, from.isCatchingUp)
        FlatInSecretsCard.addWaiting(to, waiting)
        FlatInSecretsCard.addHere(to, here)
        FlatInSecretsCard.addOthers(to, others)
        FlatInSecretsCard.addUnreadable(to, from.unreadable)
        FlatInSecretsCard.addOnTheWay(to, onTheWay)
        FlatInSecretsCard.addEdit(to, edit)
        FlatInSecretsCard.addKeeping(to, keeping)
        FlatInSecretsCard.addDelete(to, delete)
        return FlatInSecretsCard.endInSecretsCard(to)
    }

    fun inSecretsCardKey(from: CardKeyOfSecrets): Int {
        val name = text(from.name)
        val incarnation = text(from.incarnation)
        val vault = text(from.vault.text)
        FlatInSecretsCardKey.startInSecretsCardKey(to)
        FlatInSecretsCardKey.addName(to, name)
        FlatInSecretsCardKey.addIncarnation(to, incarnation)
        FlatInSecretsCardKey.addVault(to, vault)
        return FlatInSecretsCardKey.endInSecretsCardKey(to)
    }

    fun inSecretsUsed(from: UsedOfSecrets): Int = when (from) {
        is UsedOfSecrets.Key -> {
            val itsTo = places(from.to) { inSecretsDestination(it) }
            val place = from.place?.let { inSecretsPlace(it) } ?: 0
            FlatInSecretsUsed.startInSecretsUsed(to)
            FlatInSecretsUsed.addVariant(to, FlatInSecretsUsedVariant.Key)
            FlatInSecretsUsed.addTo(to, itsTo)
            FlatInSecretsUsed.addPlace(to, place)
            FlatInSecretsUsed.endInSecretsUsed(to)
        }
        is UsedOfSecrets.Login -> {
            val list = places(from.list) { text(it) }
            FlatInSecretsUsed.startInSecretsUsed(to)
            FlatInSecretsUsed.addVariant(to, FlatInSecretsUsedVariant.Login)
            FlatInSecretsUsed.addList(to, list)
            FlatInSecretsUsed.endInSecretsUsed(to)
        }
        is UsedOfSecrets.Sudo -> {
            val list = places(from.list) { text(it) }
            FlatInSecretsUsed.startInSecretsUsed(to)
            FlatInSecretsUsed.addVariant(to, FlatInSecretsUsedVariant.Sudo)
            FlatInSecretsUsed.addList(to, list)
            FlatInSecretsUsed.endInSecretsUsed(to)
        }
        UsedOfSecrets.Unreadable -> {
            FlatInSecretsUsed.startInSecretsUsed(to)
            FlatInSecretsUsed.addVariant(to, FlatInSecretsUsedVariant.Unreadable)
            FlatInSecretsUsed.endInSecretsUsed(to)
        }
    }

    fun inSecretsDestination(from: DestinationOfSecrets): Int {
        val address = text(from.address)
        val path = from.path?.let { text(it) } ?: 0
        val anyBelow = from.anyBelow?.let { text(it) } ?: 0
        FlatInSecretsDestination.startInSecretsDestination(to)
        FlatInSecretsDestination.addAddress(to, address)
        FlatInSecretsDestination.addPath(to, path)
        FlatInSecretsDestination.addAnyBelow(to, anyBelow)
        return FlatInSecretsDestination.endInSecretsDestination(to)
    }

    fun inSecretsPlace(from: PlaceOfSecrets): Int = when (from) {
        PlaceOfSecrets.Bearer -> {
            FlatInSecretsPlace.startInSecretsPlace(to)
            FlatInSecretsPlace.addVariant(to, FlatInSecretsPlaceVariant.Bearer)
            FlatInSecretsPlace.endInSecretsPlace(to)
        }
        is PlaceOfSecrets.SignIn -> {
            val text = text(from.text)
            FlatInSecretsPlace.startInSecretsPlace(to)
            FlatInSecretsPlace.addVariant(to, FlatInSecretsPlaceVariant.SignIn)
            FlatInSecretsPlace.addText(to, text)
            FlatInSecretsPlace.endInSecretsPlace(to)
        }
        is PlaceOfSecrets.Header -> {
            val text = text(from.text)
            FlatInSecretsPlace.startInSecretsPlace(to)
            FlatInSecretsPlace.addVariant(to, FlatInSecretsPlaceVariant.Header)
            FlatInSecretsPlace.addText(to, text)
            FlatInSecretsPlace.endInSecretsPlace(to)
        }
        is PlaceOfSecrets.Query -> {
            val text = text(from.text)
            FlatInSecretsPlace.startInSecretsPlace(to)
            FlatInSecretsPlace.addVariant(to, FlatInSecretsPlaceVariant.Query)
            FlatInSecretsPlace.addText(to, text)
            FlatInSecretsPlace.endInSecretsPlace(to)
        }
        is PlaceOfSecrets.Json -> {
            val text = text(from.text)
            FlatInSecretsPlace.startInSecretsPlace(to)
            FlatInSecretsPlace.addVariant(to, FlatInSecretsPlaceVariant.Json)
            FlatInSecretsPlace.addText(to, text)
            FlatInSecretsPlace.endInSecretsPlace(to)
        }
    }

    fun inSecretsBroken(from: BrokenOfSecrets): Int = when (from) {
        BrokenOfSecrets.CantRead -> {
            FlatInSecretsBroken.startInSecretsBroken(to)
            FlatInSecretsBroken.addVariant(to, FlatInSecretsBrokenVariant.CantRead)
            FlatInSecretsBroken.endInSecretsBroken(to)
        }
        BrokenOfSecrets.AddressRefused -> {
            FlatInSecretsBroken.startInSecretsBroken(to)
            FlatInSecretsBroken.addVariant(to, FlatInSecretsBrokenVariant.AddressRefused)
            FlatInSecretsBroken.endInSecretsBroken(to)
        }
        BrokenOfSecrets.OtherComputer -> {
            FlatInSecretsBroken.startInSecretsBroken(to)
            FlatInSecretsBroken.addVariant(to, FlatInSecretsBrokenVariant.OtherComputer)
            FlatInSecretsBroken.endInSecretsBroken(to)
        }
        is BrokenOfSecrets.Because -> {
            val text = text(from.text)
            FlatInSecretsBroken.startInSecretsBroken(to)
            FlatInSecretsBroken.addVariant(to, FlatInSecretsBrokenVariant.Because)
            FlatInSecretsBroken.addText(to, text)
            FlatInSecretsBroken.endInSecretsBroken(to)
        }
    }

    fun inSecretsRow(from: RowOfSecrets): Int {
        val key = inSecretsRowKey(from.key)
        val holder = inSecretsHolder(from.holder)
        val methods = places(from.methods) { text(it) }
        val covers = from.covers?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val program = from.program?.let { inSecretsProgram(it) } ?: 0
        val state = inSecretsRowState(from.state)
        FlatInSecretsRow.startInSecretsRow(to)
        FlatInSecretsRow.addKey(to, key)
        FlatInSecretsRow.addHolder(to, holder)
        FlatInSecretsRow.addLasts(to, from.lasts.ordinal)
        from.endsAt?.let { present { FlatInSecretsRow.addEndsAt(to, it) } }
        FlatInSecretsRow.addHasEnded(to, from.hasEnded)
        from.usedAt?.let { present { FlatInSecretsRow.addUsedAt(to, it) } }
        FlatInSecretsRow.addMethods(to, methods)
        FlatInSecretsRow.addCovers(to, covers)
        FlatInSecretsRow.addSignIn(to, from.signIn)
        FlatInSecretsRow.addProgram(to, program)
        FlatInSecretsRow.addState(to, state)
        FlatInSecretsRow.addCanRevoke(to, from.canRevoke)
        return FlatInSecretsRow.endInSecretsRow(to)
    }

    fun inSecretsRowKey(from: RowKeyOfSecrets): Int {
        val id = text(from.id)
        val digest = from.digest?.let { text(it) } ?: 0
        val on = text(from.on)
        val vault = text(from.vault.text)
        FlatInSecretsRowKey.startInSecretsRowKey(to)
        FlatInSecretsRowKey.addId(to, id)
        FlatInSecretsRowKey.addDigest(to, digest)
        FlatInSecretsRowKey.addOn(to, on)
        FlatInSecretsRowKey.addVault(to, vault)
        return FlatInSecretsRowKey.endInSecretsRowKey(to)
    }

    fun inSecretsHolder(from: HolderOfSecrets): Int = when (from) {
        is HolderOfSecrets.Fonso -> {
            val id = from.id?.let { text(it.text) } ?: 0
            FlatInSecretsHolder.startInSecretsHolder(to)
            FlatInSecretsHolder.addVariant(to, FlatInSecretsHolderVariant.Fonso)
            FlatInSecretsHolder.addId(to, id)
            FlatInSecretsHolder.addWorkers(to, from.workers)
            FlatInSecretsHolder.endInSecretsHolder(to)
        }
        is HolderOfSecrets.Worker -> {
            val of = from.of?.let { text(it.text) } ?: 0
            FlatInSecretsHolder.startInSecretsHolder(to)
            FlatInSecretsHolder.addVariant(to, FlatInSecretsHolderVariant.Worker)
            FlatInSecretsHolder.addOf(to, of)
            FlatInSecretsHolder.endInSecretsHolder(to)
        }
        is HolderOfSecrets.Automation -> {
            val automationId = text(from.id)
            FlatInSecretsHolder.startInSecretsHolder(to)
            FlatInSecretsHolder.addVariant(to, FlatInSecretsHolderVariant.Automation)
            FlatInSecretsHolder.addAutomationId(to, automationId)
            FlatInSecretsHolder.addVersion(to, from.version)
            FlatInSecretsHolder.endInSecretsHolder(to)
        }
        HolderOfSecrets.Other -> {
            FlatInSecretsHolder.startInSecretsHolder(to)
            FlatInSecretsHolder.addVariant(to, FlatInSecretsHolderVariant.Other)
            FlatInSecretsHolder.endInSecretsHolder(to)
        }
    }

    fun inSecretsProgram(from: ProgramOfSecrets): Int = when (from) {
        is ProgramOfSecrets.Sudo -> {
            val user = text(from.user)
            FlatInSecretsProgram.startInSecretsProgram(to)
            FlatInSecretsProgram.addVariant(to, FlatInSecretsProgramVariant.Sudo)
            FlatInSecretsProgram.addUser(to, user)
            FlatInSecretsProgram.endInSecretsProgram(to)
        }
        is ProgramOfSecrets.Ssh -> {
            val user = text(from.user)
            val address = text(from.address)
            FlatInSecretsProgram.startInSecretsProgram(to)
            FlatInSecretsProgram.addVariant(to, FlatInSecretsProgramVariant.Ssh)
            FlatInSecretsProgram.addUser(to, user)
            FlatInSecretsProgram.addAddress(to, address)
            FlatInSecretsProgram.endInSecretsProgram(to)
        }
    }

    fun inSecretsRowState(from: RowStateOfSecrets): Int = when (from) {
        RowStateOfSecrets.Active -> {
            FlatInSecretsRowState.startInSecretsRowState(to)
            FlatInSecretsRowState.addVariant(to, FlatInSecretsRowStateVariant.Active)
            FlatInSecretsRowState.endInSecretsRowState(to)
        }
        RowStateOfSecrets.NotYet -> {
            FlatInSecretsRowState.startInSecretsRowState(to)
            FlatInSecretsRowState.addVariant(to, FlatInSecretsRowStateVariant.NotYet)
            FlatInSecretsRowState.endInSecretsRowState(to)
        }
        RowStateOfSecrets.NotConfirmed -> {
            FlatInSecretsRowState.startInSecretsRowState(to)
            FlatInSecretsRowState.addVariant(to, FlatInSecretsRowStateVariant.NotConfirmed)
            FlatInSecretsRowState.endInSecretsRowState(to)
        }
        RowStateOfSecrets.Revoking -> {
            FlatInSecretsRowState.startInSecretsRowState(to)
            FlatInSecretsRowState.addVariant(to, FlatInSecretsRowStateVariant.Revoking)
            FlatInSecretsRowState.endInSecretsRowState(to)
        }
        RowStateOfSecrets.Removing -> {
            FlatInSecretsRowState.startInSecretsRowState(to)
            FlatInSecretsRowState.addVariant(to, FlatInSecretsRowStateVariant.Removing)
            FlatInSecretsRowState.endInSecretsRowState(to)
        }
        RowStateOfSecrets.RemovalNotConfirmed -> {
            FlatInSecretsRowState.startInSecretsRowState(to)
            FlatInSecretsRowState.addVariant(to, FlatInSecretsRowStateVariant.RemovalNotConfirmed)
            FlatInSecretsRowState.endInSecretsRowState(to)
        }
        RowStateOfSecrets.Removed -> {
            FlatInSecretsRowState.startInSecretsRowState(to)
            FlatInSecretsRowState.addVariant(to, FlatInSecretsRowStateVariant.Removed)
            FlatInSecretsRowState.endInSecretsRowState(to)
        }
        RowStateOfSecrets.NotKnown -> {
            FlatInSecretsRowState.startInSecretsRowState(to)
            FlatInSecretsRowState.addVariant(to, FlatInSecretsRowStateVariant.NotKnown)
            FlatInSecretsRowState.endInSecretsRowState(to)
        }
        is RowStateOfSecrets.NotRevoked -> {
            val why = inSecretsWhy(from.why)
            FlatInSecretsRowState.startInSecretsRowState(to)
            FlatInSecretsRowState.addVariant(to, FlatInSecretsRowStateVariant.NotRevoked)
            FlatInSecretsRowState.addWhy(to, why)
            FlatInSecretsRowState.endInSecretsRowState(to)
        }
        RowStateOfSecrets.Other -> {
            FlatInSecretsRowState.startInSecretsRowState(to)
            FlatInSecretsRowState.addVariant(to, FlatInSecretsRowStateVariant.Other)
            FlatInSecretsRowState.endInSecretsRowState(to)
        }
    }

    fun inSecretsWhy(from: WhyOfSecrets): Int = when (from) {
        WhyOfSecrets.NoAnswer -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NoAnswer)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NotReached -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NotReached)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NotNow -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NotNow)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NotReady -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NotReady)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        is WhyOfSecrets.NoChanges -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NoChanges)
            FlatInSecretsWhy.addNoChanges(to, from.noChanges.ordinal)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NotRegistered -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NotRegistered)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.KeptElsewhere -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.KeptElsewhere)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NameTaken -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NameTaken)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        is WhyOfSecrets.Unusable -> {
            val valueTrouble = from.valueTrouble?.let { inSecretsValueTrouble(it) } ?: 0
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.Unusable)
            FlatInSecretsWhy.addValueTrouble(to, valueTrouble)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NoSeveral -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NoSeveral)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NoSignIn -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NoSignIn)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NoSudo -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NoSudo)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.Refused -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.Refused)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.TooLong -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.TooLong)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.SealNotOpened -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.SealNotOpened)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.DeletedSince -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.DeletedSince)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NoKeyToSeal -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NoKeyToSeal)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NotWritten -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NotWritten)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.DifferentVersions -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.DifferentVersions)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.AlreadyConnected -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.AlreadyConnected)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.Declined -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.Declined)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NotAnswered -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NotAnswered)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.SyncOff -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.SyncOff)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        is WhyOfSecrets.SyncDisabled -> {
            val message = from.message?.let { text(it) } ?: 0
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.SyncDisabled)
            FlatInSecretsWhy.addMessage(to, message)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.ComputerTooOld -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.ComputerTooOld)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NeverShared -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NeverShared)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.PhoneNotListed -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.PhoneNotListed)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.KeyExists -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.KeyExists)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        WhyOfSecrets.NoSuchService -> {
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.NoSuchService)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
        is WhyOfSecrets.Other -> {
            val text = from.text?.let { text(it) } ?: 0
            FlatInSecretsWhy.startInSecretsWhy(to)
            FlatInSecretsWhy.addVariant(to, FlatInSecretsWhyVariant.Other)
            FlatInSecretsWhy.addText(to, text)
            FlatInSecretsWhy.endInSecretsWhy(to)
        }
    }

    fun inSecretsValueTrouble(from: ValueTroubleOfSecrets): Int = when (from) {
        is ValueTroubleOfSecrets.TooShort -> {
            FlatInSecretsValueTrouble.startInSecretsValueTrouble(to)
            FlatInSecretsValueTrouble.addVariant(to, FlatInSecretsValueTroubleVariant.TooShort)
            FlatInSecretsValueTrouble.addLeast(to, from.least)
            FlatInSecretsValueTrouble.endInSecretsValueTrouble(to)
        }
        is ValueTroubleOfSecrets.TooLong -> {
            FlatInSecretsValueTrouble.startInSecretsValueTrouble(to)
            FlatInSecretsValueTrouble.addVariant(to, FlatInSecretsValueTroubleVariant.TooLong)
            FlatInSecretsValueTrouble.addMost(to, from.most)
            FlatInSecretsValueTrouble.endInSecretsValueTrouble(to)
        }
        ValueTroubleOfSecrets.Placeholder -> {
            FlatInSecretsValueTrouble.startInSecretsValueTrouble(to)
            FlatInSecretsValueTrouble.addVariant(to, FlatInSecretsValueTroubleVariant.Placeholder)
            FlatInSecretsValueTrouble.endInSecretsValueTrouble(to)
        }
        ValueTroubleOfSecrets.CantBeSent -> {
            FlatInSecretsValueTrouble.startInSecretsValueTrouble(to)
            FlatInSecretsValueTrouble.addVariant(to, FlatInSecretsValueTroubleVariant.CantBeSent)
            FlatInSecretsValueTrouble.endInSecretsValueTrouble(to)
        }
        ValueTroubleOfSecrets.NotText -> {
            FlatInSecretsValueTrouble.startInSecretsValueTrouble(to)
            FlatInSecretsValueTrouble.addVariant(to, FlatInSecretsValueTroubleVariant.NotText)
            FlatInSecretsValueTrouble.endInSecretsValueTrouble(to)
        }
        is ValueTroubleOfSecrets.Link -> {
            FlatInSecretsValueTrouble.startInSecretsValueTrouble(to)
            FlatInSecretsValueTrouble.addVariant(to, FlatInSecretsValueTroubleVariant.Link)
            FlatInSecretsValueTrouble.addLinkTrouble(to, from.linkTrouble.ordinal)
            FlatInSecretsValueTrouble.endInSecretsValueTrouble(to)
        }
    }

    fun inSecretsOnOther(from: OnOtherOfSecrets): Int {
        val computer = from.computer?.let { inSecretsAt(it) } ?: 0
        val rows = places(from.rows) { inSecretsRow(it) }
        FlatInSecretsOnOther.startInSecretsOnOther(to)
        FlatInSecretsOnOther.addComputer(to, computer)
        FlatInSecretsOnOther.addMayDiffer(to, from.mayDiffer)
        FlatInSecretsOnOther.addRows(to, rows)
        FlatInSecretsOnOther.addUnreadable(to, from.unreadable)
        return FlatInSecretsOnOther.endInSecretsOnOther(to)
    }

    fun inSecretsEditButton(from: EditButtonOfSecrets): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        val why = from.why?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInSecretsEditButton.startInSecretsEditButton(to)
        FlatInSecretsEditButton.addLabel(to, label)
        FlatInSecretsEditButton.addCan(to, from.can)
        FlatInSecretsEditButton.addWhy(to, why)
        return FlatInSecretsEditButton.endInSecretsEditButton(to)
    }

    fun inSecretsKeeping(from: KeepingOfSecrets): Int {
        val offers = inSecretsKeepOffer(from.offers)
        val works = (from.works as? Allowed.No)?.let { inSecretsChangeBlocked(it.why) } ?: 0
        val change = from.change?.let { inSecretsKeepChange(it) } ?: 0
        FlatInSecretsKeeping.startInSecretsKeeping(to)
        FlatInSecretsKeeping.addOffers(to, offers)
        FlatInSecretsKeeping.addWorks(to, works)
        FlatInSecretsKeeping.addChange(to, change)
        return FlatInSecretsKeeping.endInSecretsKeeping(to)
    }

    fun inSecretsKeepOffer(from: KeepOfferOfSecrets): Int = when (from) {
        KeepOfferOfSecrets.Nothing -> {
            FlatInSecretsKeepOffer.startInSecretsKeepOffer(to)
            FlatInSecretsKeepOffer.addVariant(to, FlatInSecretsKeepOfferVariant.Nothing)
            FlatInSecretsKeepOffer.endInSecretsKeepOffer(to)
        }
        KeepOfferOfSecrets.ChooseVersionFirst -> {
            FlatInSecretsKeepOffer.startInSecretsKeepOffer(to)
            FlatInSecretsKeepOffer.addVariant(to, FlatInSecretsKeepOfferVariant.ChooseVersionFirst)
            FlatInSecretsKeepOffer.endInSecretsKeepOffer(to)
        }
        KeepOfferOfSecrets.Choose -> {
            FlatInSecretsKeepOffer.startInSecretsKeepOffer(to)
            FlatInSecretsKeepOffer.addVariant(to, FlatInSecretsKeepOfferVariant.Choose)
            FlatInSecretsKeepOffer.endInSecretsKeepOffer(to)
        }
        is KeepOfferOfSecrets.KeepOn -> {
            val at = inSecretsAt(from.at)
            FlatInSecretsKeepOffer.startInSecretsKeepOffer(to)
            FlatInSecretsKeepOffer.addVariant(to, FlatInSecretsKeepOfferVariant.KeepOn)
            FlatInSecretsKeepOffer.addAt(to, at)
            FlatInSecretsKeepOffer.endInSecretsKeepOffer(to)
        }
        KeepOfferOfSecrets.Share -> {
            FlatInSecretsKeepOffer.startInSecretsKeepOffer(to)
            FlatInSecretsKeepOffer.addVariant(to, FlatInSecretsKeepOfferVariant.Share)
            FlatInSecretsKeepOffer.endInSecretsKeepOffer(to)
        }
    }

    fun inSecretsChangeBlocked(from: ChangeBlockedOfSecrets): Int = when (from) {
        ChangeBlockedOfSecrets.Deleting -> {
            FlatInSecretsChangeBlocked.startInSecretsChangeBlocked(to)
            FlatInSecretsChangeBlocked.addVariant(to, FlatInSecretsChangeBlockedVariant.Deleting)
            FlatInSecretsChangeBlocked.endInSecretsChangeBlocked(to)
        }
        ChangeBlockedOfSecrets.Keeping -> {
            FlatInSecretsChangeBlocked.startInSecretsChangeBlocked(to)
            FlatInSecretsChangeBlocked.addVariant(to, FlatInSecretsChangeBlockedVariant.Keeping)
            FlatInSecretsChangeBlocked.endInSecretsChangeBlocked(to)
        }
        ChangeBlockedOfSecrets.Sharing -> {
            FlatInSecretsChangeBlocked.startInSecretsChangeBlocked(to)
            FlatInSecretsChangeBlocked.addVariant(to, FlatInSecretsChangeBlockedVariant.Sharing)
            FlatInSecretsChangeBlocked.endInSecretsChangeBlocked(to)
        }
        ChangeBlockedOfSecrets.NoAnswer -> {
            FlatInSecretsChangeBlocked.startInSecretsChangeBlocked(to)
            FlatInSecretsChangeBlocked.addVariant(to, FlatInSecretsChangeBlockedVariant.NoAnswer)
            FlatInSecretsChangeBlocked.endInSecretsChangeBlocked(to)
        }
        ChangeBlockedOfSecrets.Reading -> {
            FlatInSecretsChangeBlocked.startInSecretsChangeBlocked(to)
            FlatInSecretsChangeBlocked.addVariant(to, FlatInSecretsChangeBlockedVariant.Reading)
            FlatInSecretsChangeBlocked.endInSecretsChangeBlocked(to)
        }
        ChangeBlockedOfSecrets.NotKnownYet -> {
            FlatInSecretsChangeBlocked.startInSecretsChangeBlocked(to)
            FlatInSecretsChangeBlocked.addVariant(to, FlatInSecretsChangeBlockedVariant.NotKnownYet)
            FlatInSecretsChangeBlocked.endInSecretsChangeBlocked(to)
        }
        is ChangeBlockedOfSecrets.NoChanges -> {
            FlatInSecretsChangeBlocked.startInSecretsChangeBlocked(to)
            FlatInSecretsChangeBlocked.addVariant(to, FlatInSecretsChangeBlockedVariant.NoChanges)
            FlatInSecretsChangeBlocked.addNoChanges(to, from.noChanges.ordinal)
            FlatInSecretsChangeBlocked.endInSecretsChangeBlocked(to)
        }
        ChangeBlockedOfSecrets.NotOffered -> {
            FlatInSecretsChangeBlocked.startInSecretsChangeBlocked(to)
            FlatInSecretsChangeBlocked.addVariant(to, FlatInSecretsChangeBlockedVariant.NotOffered)
            FlatInSecretsChangeBlocked.endInSecretsChangeBlocked(to)
        }
        ChangeBlockedOfSecrets.ChooseVersionFirst -> {
            FlatInSecretsChangeBlocked.startInSecretsChangeBlocked(to)
            FlatInSecretsChangeBlocked.addVariant(to, FlatInSecretsChangeBlockedVariant.ChooseVersionFirst)
            FlatInSecretsChangeBlocked.endInSecretsChangeBlocked(to)
        }
    }

    fun inSecretsKeepChange(from: KeepChangeOfSecrets): Int {
        val computer = inSecretsAt(from.computer)
        val howFar = inSecretsHowFar(from.howFar)
        FlatInSecretsKeepChange.startInSecretsKeepChange(to)
        FlatInSecretsKeepChange.addComputer(to, computer)
        FlatInSecretsKeepChange.addIsKept(to, from.isKept)
        FlatInSecretsKeepChange.addHowFar(to, howFar)
        return FlatInSecretsKeepChange.endInSecretsKeepChange(to)
    }

    fun inSecretsHowFar(from: HowFarOfSecrets): Int = when (from) {
        HowFarOfSecrets.Checking -> {
            FlatInSecretsHowFar.startInSecretsHowFar(to)
            FlatInSecretsHowFar.addVariant(to, FlatInSecretsHowFarVariant.Checking)
            FlatInSecretsHowFar.endInSecretsHowFar(to)
        }
        is HowFarOfSecrets.UnderWay -> {
            FlatInSecretsHowFar.startInSecretsHowFar(to)
            FlatInSecretsHowFar.addVariant(to, FlatInSecretsHowFarVariant.UnderWay)
            FlatInSecretsHowFar.addWaitsForPerson(to, from.waitsForPerson)
            FlatInSecretsHowFar.endInSecretsHowFar(to)
        }
        HowFarOfSecrets.Done -> {
            FlatInSecretsHowFar.startInSecretsHowFar(to)
            FlatInSecretsHowFar.addVariant(to, FlatInSecretsHowFarVariant.Done)
            FlatInSecretsHowFar.endInSecretsHowFar(to)
        }
        HowFarOfSecrets.NotHeardHere -> {
            FlatInSecretsHowFar.startInSecretsHowFar(to)
            FlatInSecretsHowFar.addVariant(to, FlatInSecretsHowFarVariant.NotHeardHere)
            FlatInSecretsHowFar.endInSecretsHowFar(to)
        }
        HowFarOfSecrets.NotKnown -> {
            FlatInSecretsHowFar.startInSecretsHowFar(to)
            FlatInSecretsHowFar.addVariant(to, FlatInSecretsHowFarVariant.NotKnown)
            FlatInSecretsHowFar.endInSecretsHowFar(to)
        }
    }

    fun inSecretsDelete(from: DeleteOfSecrets): Int = when (from) {
        DeleteOfSecrets.Offered -> {
            FlatInSecretsDelete.startInSecretsDelete(to)
            FlatInSecretsDelete.addVariant(to, FlatInSecretsDeleteVariant.Offered)
            FlatInSecretsDelete.endInSecretsDelete(to)
        }
        is DeleteOfSecrets.NotNow -> {
            val why = inSecretsChangeBlocked(from.why)
            FlatInSecretsDelete.startInSecretsDelete(to)
            FlatInSecretsDelete.addVariant(to, FlatInSecretsDeleteVariant.NotNow)
            FlatInSecretsDelete.addWhy(to, why)
            FlatInSecretsDelete.endInSecretsDelete(to)
        }
        DeleteOfSecrets.Checking -> {
            FlatInSecretsDelete.startInSecretsDelete(to)
            FlatInSecretsDelete.addVariant(to, FlatInSecretsDeleteVariant.Checking)
            FlatInSecretsDelete.endInSecretsDelete(to)
        }
        DeleteOfSecrets.Deleting -> {
            FlatInSecretsDelete.startInSecretsDelete(to)
            FlatInSecretsDelete.addVariant(to, FlatInSecretsDeleteVariant.Deleting)
            FlatInSecretsDelete.endInSecretsDelete(to)
        }
        DeleteOfSecrets.NotKnown -> {
            FlatInSecretsDelete.startInSecretsDelete(to)
            FlatInSecretsDelete.addVariant(to, FlatInSecretsDeleteVariant.NotKnown)
            FlatInSecretsDelete.endInSecretsDelete(to)
        }
    }

    fun inSecretsSshKey(from: SshKeyOfSecrets): Int {
        val id = text(from.id)
        val fingerprint = text(from.fingerprint)
        val rows = places(from.rows) { inSecretsRow(it) }
        FlatInSecretsSshKey.startInSecretsSshKey(to)
        FlatInSecretsSshKey.addId(to, id)
        FlatInSecretsSshKey.addFingerprint(to, fingerprint)
        FlatInSecretsSshKey.addRows(to, rows)
        FlatInSecretsSshKey.addUnreadable(to, from.unreadable)
        return FlatInSecretsSshKey.endInSecretsSshKey(to)
    }

    fun inSecretsElsewhere(from: ElsewhereOfSecrets): Int {
        val name = text(from.name)
        val others = places(from.others) { inSecretsOnOther(it) }
        FlatInSecretsElsewhere.startInSecretsElsewhere(to)
        FlatInSecretsElsewhere.addName(to, name)
        FlatInSecretsElsewhere.addOthers(to, others)
        return FlatInSecretsElsewhere.endInSecretsElsewhere(to)
    }

    fun inSecretsProgramElsewhere(from: ProgramElsewhereOfSecrets): Int {
        val computer = all.merge.memberComputer(from.computer)
        val name = text(from.name)
        val targets = places(from.targets) { inSecretsProgram(it) }
        val delete = from.delete?.let { inSecretsElsewhereKey(it) } ?: 0
        FlatInSecretsProgramElsewhere.startInSecretsProgramElsewhere(to)
        FlatInSecretsProgramElsewhere.addComputer(to, computer)
        FlatInSecretsProgramElsewhere.addName(to, name)
        FlatInSecretsProgramElsewhere.addTargets(to, targets)
        FlatInSecretsProgramElsewhere.addDelete(to, delete)
        return FlatInSecretsProgramElsewhere.endInSecretsProgramElsewhere(to)
    }

    fun inSecretsElsewhereKey(from: ElsewhereKeyOfSecrets): Int {
        val vault = text(from.vault.text)
        val computer = text(from.computer)
        val name = text(from.name)
        val items = places(from.items) { all.signed.inSignedSyncedVersion(it) }
        FlatInSecretsElsewhereKey.startInSecretsElsewhereKey(to)
        FlatInSecretsElsewhereKey.addVault(to, vault)
        FlatInSecretsElsewhereKey.addComputer(to, computer)
        FlatInSecretsElsewhereKey.addName(to, name)
        FlatInSecretsElsewhereKey.addItems(to, items)
        return FlatInSecretsElsewhereKey.endInSecretsElsewhereKey(to)
    }

    fun inSecretsReportedBy(from: ReportedByOfSecrets): Int {
        val computer = inSecretsReportedComputer(from.computer)
        val secrets = places(from.secrets) { inSecretsReportedSecret(it) }
        FlatInSecretsReportedBy.startInSecretsReportedBy(to)
        FlatInSecretsReportedBy.addComputer(to, computer)
        FlatInSecretsReportedBy.addSecrets(to, secrets)
        return FlatInSecretsReportedBy.endInSecretsReportedBy(to)
    }

    fun inSecretsReportedComputer(from: ReportedComputerOfSecrets): Int {
        val member = all.merge.memberComputer(from.member)
        val mark = from.mark?.let { text(it) } ?: 0
        FlatInSecretsReportedComputer.startInSecretsReportedComputer(to)
        FlatInSecretsReportedComputer.addMember(to, member)
        FlatInSecretsReportedComputer.addMark(to, mark)
        return FlatInSecretsReportedComputer.endInSecretsReportedComputer(to)
    }

    fun inSecretsReportedSecret(from: ReportedSecretOfSecrets): Int {
        val name = text(from.name)
        val rows = places(from.rows) { inSecretsReportedRow(it) }
        FlatInSecretsReportedSecret.startInSecretsReportedSecret(to)
        FlatInSecretsReportedSecret.addName(to, name)
        FlatInSecretsReportedSecret.addRows(to, rows)
        return FlatInSecretsReportedSecret.endInSecretsReportedSecret(to)
    }

    fun inSecretsReportedRow(from: ReportedRowOfSecrets): Int {
        val key = inSecretsReportKey(from.key)
        val holder = inSecretsHolder(from.holder)
        val scope = inSecretsReportedScope(from.scope)
        FlatInSecretsReportedRow.startInSecretsReportedRow(to)
        FlatInSecretsReportedRow.addKey(to, key)
        FlatInSecretsReportedRow.addHolder(to, holder)
        FlatInSecretsReportedRow.addScope(to, scope)
        FlatInSecretsReportedRow.addState(to, from.state.ordinal)
        FlatInSecretsReportedRow.addCanRevoke(to, from.canRevoke)
        return FlatInSecretsReportedRow.endInSecretsReportedRow(to)
    }

    fun inSecretsReportKey(from: ReportKeyOfSecrets): Int {
        val vault = text(from.vault.text)
        val computer = text(from.computer)
        val id = text(from.id)
        val digest = text(from.digest)
        FlatInSecretsReportKey.startInSecretsReportKey(to)
        FlatInSecretsReportKey.addVault(to, vault)
        FlatInSecretsReportKey.addReading(to, from.reading)
        FlatInSecretsReportKey.addComputer(to, computer)
        FlatInSecretsReportKey.addId(to, id)
        FlatInSecretsReportKey.addDigest(to, digest)
        return FlatInSecretsReportKey.endInSecretsReportKey(to)
    }

    fun inSecretsReportedScope(from: ReportedScopeOfSecrets): Int {
        val methods = places(from.methods) { text(it) }
        val program = from.program?.let { inSecretsProgram(it) } ?: 0
        val install = from.install?.let { text(it) } ?: 0
        FlatInSecretsReportedScope.startInSecretsReportedScope(to)
        FlatInSecretsReportedScope.addLasts(to, from.lasts.ordinal)
        from.endsAt?.let { present { FlatInSecretsReportedScope.addEndsAt(to, it) } }
        FlatInSecretsReportedScope.addMethods(to, methods)
        FlatInSecretsReportedScope.addSignIn(to, from.signIn)
        FlatInSecretsReportedScope.addProgram(to, program)
        FlatInSecretsReportedScope.addInstall(to, install)
        return FlatInSecretsReportedScope.endInSecretsReportedScope(to)
    }

    fun inSecretsListTrouble(from: ListTroubleOfSecrets): Int = when (from) {
        ListTroubleOfSecrets.NoAnswer -> {
            FlatInSecretsListTrouble.startInSecretsListTrouble(to)
            FlatInSecretsListTrouble.addVariant(to, FlatInSecretsListTroubleVariant.NoAnswer)
            FlatInSecretsListTrouble.endInSecretsListTrouble(to)
        }
        is ListTroubleOfSecrets.Refused -> {
            val why = inSecretsWhy(from.why)
            FlatInSecretsListTrouble.startInSecretsListTrouble(to)
            FlatInSecretsListTrouble.addVariant(to, FlatInSecretsListTroubleVariant.Refused)
            FlatInSecretsListTrouble.addWhy(to, why)
            FlatInSecretsListTrouble.endInSecretsListTrouble(to)
        }
        ListTroubleOfSecrets.Unreadable -> {
            FlatInSecretsListTrouble.startInSecretsListTrouble(to)
            FlatInSecretsListTrouble.addVariant(to, FlatInSecretsListTroubleVariant.Unreadable)
            FlatInSecretsListTrouble.endInSecretsListTrouble(to)
        }
    }

    fun inSecretsSaid(from: SaidOfSecrets): Int {
        val name = text(from.name)
        val computer = text(from.computer)
        val what = inSecretsEnded(from.what)
        FlatInSecretsSaid.startInSecretsSaid(to)
        FlatInSecretsSaid.addId(to, from.id)
        FlatInSecretsSaid.addName(to, name)
        FlatInSecretsSaid.addComputer(to, computer)
        FlatInSecretsSaid.addWhat(to, what)
        return FlatInSecretsSaid.endInSecretsSaid(to)
    }

    fun inSecretsEnded(from: EndedOfSecrets): Int = when (from) {
        EndedOfSecrets.Deleted -> {
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.Deleted)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        EndedOfSecrets.NotDeletedChanged -> {
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.NotDeletedChanged)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        is EndedOfSecrets.NotDeleted -> {
            val why = inSecretsWhy(from.why)
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.NotDeleted)
            FlatInSecretsEnded.addWhy(to, why)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        EndedOfSecrets.NotDeletedNotVerified -> {
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.NotDeletedNotVerified)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        EndedOfSecrets.NotDeletedNotSigned -> {
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.NotDeletedNotSigned)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        EndedOfSecrets.NotConfirmedStillThere -> {
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.NotConfirmedStillThere)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        EndedOfSecrets.NotKnown -> {
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.NotKnown)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        EndedOfSecrets.RevokedBefore -> {
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.RevokedBefore)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        EndedOfSecrets.RevocationNotStarted -> {
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.RevocationNotStarted)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        EndedOfSecrets.NotSaved -> {
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.NotSaved)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        EndedOfSecrets.DeletedSince -> {
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.DeletedSince)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        is EndedOfSecrets.SavingRefused -> {
            val why = inSecretsWhy(from.why)
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.SavingRefused)
            FlatInSecretsEnded.addWhy(to, why)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        is EndedOfSecrets.LeftUnclear -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.LeftUnclear)
            FlatInSecretsEnded.addSentence(to, sentence)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        is EndedOfSecrets.KeptOnOne -> {
            val end = inSecretsKeepEnd(from.end)
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.KeptOnOne)
            FlatInSecretsEnded.addEnd(to, end)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
        is EndedOfSecrets.SharedAgain -> {
            val end = inSecretsKeepEnd(from.end)
            FlatInSecretsEnded.startInSecretsEnded(to)
            FlatInSecretsEnded.addVariant(to, FlatInSecretsEndedVariant.SharedAgain)
            FlatInSecretsEnded.addEnd(to, end)
            FlatInSecretsEnded.endInSecretsEnded(to)
        }
    }

    fun inSecretsKeepEnd(from: KeepEndOfSecrets): Int = when (from) {
        KeepEndOfSecrets.Done -> {
            FlatInSecretsKeepEnd.startInSecretsKeepEnd(to)
            FlatInSecretsKeepEnd.addVariant(to, FlatInSecretsKeepEndVariant.Done)
            FlatInSecretsKeepEnd.endInSecretsKeepEnd(to)
        }
        KeepEndOfSecrets.NotConfirmedStillAsBefore -> {
            FlatInSecretsKeepEnd.startInSecretsKeepEnd(to)
            FlatInSecretsKeepEnd.addVariant(to, FlatInSecretsKeepEndVariant.NotConfirmedStillAsBefore)
            FlatInSecretsKeepEnd.endInSecretsKeepEnd(to)
        }
        KeepEndOfSecrets.RowChanged -> {
            FlatInSecretsKeepEnd.startInSecretsKeepEnd(to)
            FlatInSecretsKeepEnd.addVariant(to, FlatInSecretsKeepEndVariant.RowChanged)
            FlatInSecretsKeepEnd.endInSecretsKeepEnd(to)
        }
        is KeepEndOfSecrets.NotTheSame -> {
            FlatInSecretsKeepEnd.startInSecretsKeepEnd(to)
            FlatInSecretsKeepEnd.addVariant(to, FlatInSecretsKeepEndVariant.NotTheSame)
            FlatInSecretsKeepEnd.addNotTheSame(to, from.notTheSame.ordinal)
            FlatInSecretsKeepEnd.endInSecretsKeepEnd(to)
        }
        KeepEndOfSecrets.Gone -> {
            FlatInSecretsKeepEnd.startInSecretsKeepEnd(to)
            FlatInSecretsKeepEnd.addVariant(to, FlatInSecretsKeepEndVariant.Gone)
            FlatInSecretsKeepEnd.endInSecretsKeepEnd(to)
        }
        is KeepEndOfSecrets.NotDone -> {
            val why = inSecretsWhy(from.why)
            FlatInSecretsKeepEnd.startInSecretsKeepEnd(to)
            FlatInSecretsKeepEnd.addVariant(to, FlatInSecretsKeepEndVariant.NotDone)
            FlatInSecretsKeepEnd.addWhy(to, why)
            FlatInSecretsKeepEnd.endInSecretsKeepEnd(to)
        }
        KeepEndOfSecrets.NotKnown -> {
            FlatInSecretsKeepEnd.startInSecretsKeepEnd(to)
            FlatInSecretsKeepEnd.addVariant(to, FlatInSecretsKeepEndVariant.NotKnown)
            FlatInSecretsKeepEnd.endInSecretsKeepEnd(to)
        }
    }

    fun inSecretsSheet(from: SheetOfSecrets): Int = when (from) {
        is SheetOfSecrets.Revoke -> {
            val revokeQuestion = inSecretsRevokeQuestion(from.revokeQuestion)
            FlatInSecretsSheet.startInSecretsSheet(to)
            FlatInSecretsSheet.addVariant(to, FlatInSecretsSheetVariant.Revoke)
            FlatInSecretsSheet.addRevokeQuestion(to, revokeQuestion)
            FlatInSecretsSheet.endInSecretsSheet(to)
        }
        is SheetOfSecrets.RevokeReported -> {
            val reportQuestion = inSecretsReportQuestion(from.reportQuestion)
            FlatInSecretsSheet.startInSecretsSheet(to)
            FlatInSecretsSheet.addVariant(to, FlatInSecretsSheetVariant.RevokeReported)
            FlatInSecretsSheet.addReportQuestion(to, reportQuestion)
            FlatInSecretsSheet.endInSecretsSheet(to)
        }
        is SheetOfSecrets.Delete -> {
            val deleteQuestion = inSecretsDeleteQuestion(from.deleteQuestion)
            FlatInSecretsSheet.startInSecretsSheet(to)
            FlatInSecretsSheet.addVariant(to, FlatInSecretsSheetVariant.Delete)
            FlatInSecretsSheet.addDeleteQuestion(to, deleteQuestion)
            FlatInSecretsSheet.endInSecretsSheet(to)
        }
        is SheetOfSecrets.Keep -> {
            val keepQuestion = inSecretsKeepQuestion(from.keepQuestion)
            FlatInSecretsSheet.startInSecretsSheet(to)
            FlatInSecretsSheet.addVariant(to, FlatInSecretsSheetVariant.Keep)
            FlatInSecretsSheet.addKeepQuestion(to, keepQuestion)
            FlatInSecretsSheet.endInSecretsSheet(to)
        }
        is SheetOfSecrets.Add -> {
            val formPage = inSecretsFormPage(from.formPage)
            FlatInSecretsSheet.startInSecretsSheet(to)
            FlatInSecretsSheet.addVariant(to, FlatInSecretsSheetVariant.Add)
            FlatInSecretsSheet.addFormPage(to, formPage)
            FlatInSecretsSheet.endInSecretsSheet(to)
        }
        is SheetOfSecrets.Edit -> {
            val editPage = inSecretsEditPage(from.editPage)
            FlatInSecretsSheet.startInSecretsSheet(to)
            FlatInSecretsSheet.addVariant(to, FlatInSecretsSheetVariant.Edit)
            FlatInSecretsSheet.addEditPage(to, editPage)
            FlatInSecretsSheet.endInSecretsSheet(to)
        }
        is SheetOfSecrets.Service -> {
            val servicePage = inSecretsServicePage(from.servicePage)
            FlatInSecretsSheet.startInSecretsSheet(to)
            FlatInSecretsSheet.addVariant(to, FlatInSecretsSheetVariant.Service)
            FlatInSecretsSheet.addServicePage(to, servicePage)
            FlatInSecretsSheet.endInSecretsSheet(to)
        }
    }

    fun inSecretsRevokeQuestion(from: RevokeQuestionOfSecrets): Int {
        val name = text(from.name)
        val holder = inSecretsHolder(from.holder)
        val computer = from.computer?.let { inSecretsAt(it) } ?: 0
        FlatInSecretsRevokeQuestion.startInSecretsRevokeQuestion(to)
        FlatInSecretsRevokeQuestion.addId(to, from.id.number)
        FlatInSecretsRevokeQuestion.addName(to, name)
        FlatInSecretsRevokeQuestion.addHolder(to, holder)
        FlatInSecretsRevokeQuestion.addComputer(to, computer)
        FlatInSecretsRevokeQuestion.addIsHere(to, from.isHere)
        FlatInSecretsRevokeQuestion.addVersions(to, from.versions)
        return FlatInSecretsRevokeQuestion.endInSecretsRevokeQuestion(to)
    }

    fun inSecretsReportQuestion(from: ReportQuestionOfSecrets): Int {
        val name = text(from.name)
        val holder = inSecretsHolder(from.holder)
        val computer = inSecretsReportedComputer(from.computer)
        val vault = inSecretsAt(from.vault)
        val scope = from.scope?.let { inSecretsReportedScope(it) } ?: 0
        FlatInSecretsReportQuestion.startInSecretsReportQuestion(to)
        FlatInSecretsReportQuestion.addId(to, from.id.number)
        FlatInSecretsReportQuestion.addName(to, name)
        FlatInSecretsReportQuestion.addHolder(to, holder)
        FlatInSecretsReportQuestion.addComputer(to, computer)
        FlatInSecretsReportQuestion.addVault(to, vault)
        FlatInSecretsReportQuestion.addHasSameName(to, from.hasSameName)
        FlatInSecretsReportQuestion.addScope(to, scope)
        return FlatInSecretsReportQuestion.endInSecretsReportQuestion(to)
    }

    fun inSecretsDeleteQuestion(from: DeleteQuestionOfSecrets): Int {
        val name = text(from.name)
        val computer = inSecretsAt(from.computer)
        val ofAnother = from.ofAnother?.let { all.merge.memberComputer(it) } ?: 0
        FlatInSecretsDeleteQuestion.startInSecretsDeleteQuestion(to)
        FlatInSecretsDeleteQuestion.addId(to, from.id.number)
        FlatInSecretsDeleteQuestion.addName(to, name)
        FlatInSecretsDeleteQuestion.addComputer(to, computer)
        from.everywhere?.let { present { FlatInSecretsDeleteQuestion.addEverywhere(to, it) } }
        FlatInSecretsDeleteQuestion.addOfAnother(to, ofAnother)
        FlatInSecretsDeleteQuestion.addEndsAt(to, from.endsAt)
        FlatInSecretsDeleteQuestion.addIsSigning(to, from.isSigning)
        return FlatInSecretsDeleteQuestion.endInSecretsDeleteQuestion(to)
    }

    fun inSecretsKeepQuestion(from: KeepQuestionOfSecrets): Int {
        val name = text(from.name)
        val computers = places(from.computers) { inSecretsKeepChoice(it) }
        FlatInSecretsKeepQuestion.startInSecretsKeepQuestion(to)
        FlatInSecretsKeepQuestion.addId(to, from.id.number)
        FlatInSecretsKeepQuestion.addName(to, name)
        FlatInSecretsKeepQuestion.addComputers(to, computers)
        FlatInSecretsKeepQuestion.addCanKeep(to, from.canKeep)
        return FlatInSecretsKeepQuestion.endInSecretsKeepQuestion(to)
    }

    fun inSecretsKeepChoice(from: KeepChoiceOfSecrets): Int {
        val computer = inSecretsAt(from.computer)
        val state = inSecretsChoiceState(from.state)
        FlatInSecretsKeepChoice.startInSecretsKeepChoice(to)
        FlatInSecretsKeepChoice.addComputer(to, computer)
        FlatInSecretsKeepChoice.addIsPicked(to, from.isPicked)
        FlatInSecretsKeepChoice.addState(to, state)
        return FlatInSecretsKeepChoice.endInSecretsKeepChoice(to)
    }

    fun inSecretsChoiceState(from: ChoiceStateOfSecrets): Int = when (from) {
        ChoiceStateOfSecrets.Free -> {
            FlatInSecretsChoiceState.startInSecretsChoiceState(to)
            FlatInSecretsChoiceState.addVariant(to, FlatInSecretsChoiceStateVariant.Free)
            FlatInSecretsChoiceState.endInSecretsChoiceState(to)
        }
        ChoiceStateOfSecrets.NotConnected -> {
            FlatInSecretsChoiceState.startInSecretsChoiceState(to)
            FlatInSecretsChoiceState.addVariant(to, FlatInSecretsChoiceStateVariant.NotConnected)
            FlatInSecretsChoiceState.endInSecretsChoiceState(to)
        }
        ChoiceStateOfSecrets.NotKnownYet -> {
            FlatInSecretsChoiceState.startInSecretsChoiceState(to)
            FlatInSecretsChoiceState.addVariant(to, FlatInSecretsChoiceStateVariant.NotKnownYet)
            FlatInSecretsChoiceState.endInSecretsChoiceState(to)
        }
        is ChoiceStateOfSecrets.NoChanges -> {
            FlatInSecretsChoiceState.startInSecretsChoiceState(to)
            FlatInSecretsChoiceState.addVariant(to, FlatInSecretsChoiceStateVariant.NoChanges)
            FlatInSecretsChoiceState.addNoChanges(to, from.noChanges.ordinal)
            FlatInSecretsChoiceState.endInSecretsChoiceState(to)
        }
        ChoiceStateOfSecrets.Checking -> {
            FlatInSecretsChoiceState.startInSecretsChoiceState(to)
            FlatInSecretsChoiceState.addVariant(to, FlatInSecretsChoiceStateVariant.Checking)
            FlatInSecretsChoiceState.endInSecretsChoiceState(to)
        }
        ChoiceStateOfSecrets.Ready -> {
            FlatInSecretsChoiceState.startInSecretsChoiceState(to)
            FlatInSecretsChoiceState.addVariant(to, FlatInSecretsChoiceStateVariant.Ready)
            FlatInSecretsChoiceState.endInSecretsChoiceState(to)
        }
        is ChoiceStateOfSecrets.NotTheSame -> {
            FlatInSecretsChoiceState.startInSecretsChoiceState(to)
            FlatInSecretsChoiceState.addVariant(to, FlatInSecretsChoiceStateVariant.NotTheSame)
            FlatInSecretsChoiceState.addNotTheSame(to, from.notTheSame.ordinal)
            FlatInSecretsChoiceState.endInSecretsChoiceState(to)
        }
        is ChoiceStateOfSecrets.NoList -> {
            val why = inSecretsWhy(from.why)
            FlatInSecretsChoiceState.startInSecretsChoiceState(to)
            FlatInSecretsChoiceState.addVariant(to, FlatInSecretsChoiceStateVariant.NoList)
            FlatInSecretsChoiceState.addWhy(to, why)
            FlatInSecretsChoiceState.endInSecretsChoiceState(to)
        }
    }

    fun inSecretsFormPage(from: FormPageOfSecrets): Int {
        val computer = inSecretsAt(from.computer)
        val name = inSecretsTextField(from.name)
        val addresses = places(from.addresses) { inSecretsAddressField(it) }
        val placeName = inSecretsTextField(from.placeName)
        val sites = places(from.sites) { inSecretsTextField(it) }
        val sealed = places(from.sealed) { inSecretsSealedField(it) }
        val saving = inSecretsSaving(from.saving)
        val savingId = from.savingId?.let { text(it.text) } ?: 0
        FlatInSecretsFormPage.startInSecretsFormPage(to)
        FlatInSecretsFormPage.addId(to, from.id.number)
        FlatInSecretsFormPage.addComputer(to, computer)
        FlatInSecretsFormPage.addKind(to, from.kind.ordinal)
        FlatInSecretsFormPage.addName(to, name)
        FlatInSecretsFormPage.addAddresses(to, addresses)
        FlatInSecretsFormPage.addCanAddAddress(to, from.canAddAddress)
        FlatInSecretsFormPage.addNeedsCertificate(to, from.needsCertificate)
        FlatInSecretsFormPage.addPlace(to, from.place.ordinal)
        FlatInSecretsFormPage.addPlaceName(to, placeName)
        FlatInSecretsFormPage.addSites(to, sites)
        FlatInSecretsFormPage.addCanAddSite(to, from.canAddSite)
        FlatInSecretsFormPage.addSealed(to, sealed)
        FlatInSecretsFormPage.addCanSave(to, from.canSave)
        FlatInSecretsFormPage.addSaving(to, saving)
        FlatInSecretsFormPage.addSavingId(to, savingId)
        return FlatInSecretsFormPage.endInSecretsFormPage(to)
    }

    fun inSecretsTextField(from: TextFieldOfSecrets): Int {
        val text = text(from.text)
        val trouble = from.trouble?.let { inSecretsTextTrouble(it) } ?: 0
        FlatInSecretsTextField.startInSecretsTextField(to)
        FlatInSecretsTextField.addText(to, text)
        FlatInSecretsTextField.addTrouble(to, trouble)
        return FlatInSecretsTextField.endInSecretsTextField(to)
    }

    fun inSecretsTextTrouble(from: TextTroubleOfSecrets): Int = when (from) {
        is TextTroubleOfSecrets.Name -> {
            val nameTrouble = inSecretsNameTrouble(from.nameTrouble)
            FlatInSecretsTextTrouble.startInSecretsTextTrouble(to)
            FlatInSecretsTextTrouble.addVariant(to, FlatInSecretsTextTroubleVariant.Name)
            FlatInSecretsTextTrouble.addNameTrouble(to, nameTrouble)
            FlatInSecretsTextTrouble.endInSecretsTextTrouble(to)
        }
        is TextTroubleOfSecrets.Address -> {
            FlatInSecretsTextTrouble.startInSecretsTextTrouble(to)
            FlatInSecretsTextTrouble.addVariant(to, FlatInSecretsTextTroubleVariant.Address)
            FlatInSecretsTextTrouble.addAddressTrouble(to, from.addressTrouble.ordinal)
            FlatInSecretsTextTrouble.endInSecretsTextTrouble(to)
        }
        is TextTroubleOfSecrets.Path -> {
            FlatInSecretsTextTrouble.startInSecretsTextTrouble(to)
            FlatInSecretsTextTrouble.addVariant(to, FlatInSecretsTextTroubleVariant.Path)
            FlatInSecretsTextTrouble.addPathTrouble(to, from.pathTrouble.ordinal)
            FlatInSecretsTextTrouble.endInSecretsTextTrouble(to)
        }
        is TextTroubleOfSecrets.Place -> {
            val placeTrouble = inSecretsPlaceTrouble(from.placeTrouble)
            FlatInSecretsTextTrouble.startInSecretsTextTrouble(to)
            FlatInSecretsTextTrouble.addVariant(to, FlatInSecretsTextTroubleVariant.Place)
            FlatInSecretsTextTrouble.addPlaceTrouble(to, placeTrouble)
            FlatInSecretsTextTrouble.endInSecretsTextTrouble(to)
        }
    }

    fun inSecretsNameTrouble(from: NameTroubleOfSecrets): Int = when (from) {
        NameTroubleOfSecrets.Form -> {
            FlatInSecretsNameTrouble.startInSecretsNameTrouble(to)
            FlatInSecretsNameTrouble.addVariant(to, FlatInSecretsNameTroubleVariant.Form)
            FlatInSecretsNameTrouble.endInSecretsNameTrouble(to)
        }
        is NameTroubleOfSecrets.TooLong -> {
            FlatInSecretsNameTrouble.startInSecretsNameTrouble(to)
            FlatInSecretsNameTrouble.addVariant(to, FlatInSecretsNameTroubleVariant.TooLong)
            FlatInSecretsNameTrouble.addMost(to, from.most)
            FlatInSecretsNameTrouble.endInSecretsNameTrouble(to)
        }
        NameTroubleOfSecrets.Taken -> {
            FlatInSecretsNameTrouble.startInSecretsNameTrouble(to)
            FlatInSecretsNameTrouble.addVariant(to, FlatInSecretsNameTroubleVariant.Taken)
            FlatInSecretsNameTrouble.endInSecretsNameTrouble(to)
        }
    }

    fun inSecretsPlaceTrouble(from: PlaceTroubleOfSecrets): Int = when (from) {
        PlaceTroubleOfSecrets.Form -> {
            FlatInSecretsPlaceTrouble.startInSecretsPlaceTrouble(to)
            FlatInSecretsPlaceTrouble.addVariant(to, FlatInSecretsPlaceTroubleVariant.Form)
            FlatInSecretsPlaceTrouble.endInSecretsPlaceTrouble(to)
        }
        is PlaceTroubleOfSecrets.TooLong -> {
            FlatInSecretsPlaceTrouble.startInSecretsPlaceTrouble(to)
            FlatInSecretsPlaceTrouble.addVariant(to, FlatInSecretsPlaceTroubleVariant.TooLong)
            FlatInSecretsPlaceTrouble.addMost(to, from.most)
            FlatInSecretsPlaceTrouble.endInSecretsPlaceTrouble(to)
        }
        PlaceTroubleOfSecrets.Forbidden -> {
            FlatInSecretsPlaceTrouble.startInSecretsPlaceTrouble(to)
            FlatInSecretsPlaceTrouble.addVariant(to, FlatInSecretsPlaceTroubleVariant.Forbidden)
            FlatInSecretsPlaceTrouble.endInSecretsPlaceTrouble(to)
        }
    }

    fun inSecretsAddressField(from: AddressFieldOfSecrets): Int {
        val address = inSecretsTextField(from.address)
        val path = inSecretsTextField(from.path)
        val anyBelow = from.anyBelow?.let { text(it) } ?: 0
        FlatInSecretsAddressField.startInSecretsAddressField(to)
        FlatInSecretsAddressField.addAddress(to, address)
        FlatInSecretsAddressField.addPath(to, path)
        FlatInSecretsAddressField.addAnyBelow(to, anyBelow)
        return FlatInSecretsAddressField.endInSecretsAddressField(to)
    }

    fun inSecretsSealedField(from: SealedFieldOfSecrets): Int {
        val field = inSecretsField(from.field)
        val trouble = from.trouble?.let { inSecretsValueTrouble(it) } ?: 0
        val label = from.label?.let { text(it) } ?: 0
        FlatInSecretsSealedField.startInSecretsSealedField(to)
        FlatInSecretsSealedField.addField(to, field)
        FlatInSecretsSealedField.addIsFilled(to, from.isFilled)
        FlatInSecretsSealedField.addTrouble(to, trouble)
        FlatInSecretsSealedField.addLabel(to, label)
        FlatInSecretsSealedField.addIsAFile(to, from.isAFile)
        FlatInSecretsSealedField.addIsPlain(to, from.isPlain)
        return FlatInSecretsSealedField.endInSecretsSealedField(to)
    }

    fun inSecretsField(from: FieldOfSecrets): Int = when (from) {
        FieldOfSecrets.Key -> {
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.Key)
            FlatInSecretsField.endInSecretsField(to)
        }
        FieldOfSecrets.User -> {
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.User)
            FlatInSecretsField.endInSecretsField(to)
        }
        FieldOfSecrets.Password -> {
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.Password)
            FlatInSecretsField.endInSecretsField(to)
        }
        FieldOfSecrets.Link -> {
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.Link)
            FlatInSecretsField.endInSecretsField(to)
        }
        FieldOfSecrets.Sudo -> {
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.Sudo)
            FlatInSecretsField.endInSecretsField(to)
        }
        is FieldOfSecrets.Part -> {
            val fieldName = inSecretsFieldName(from.fieldName)
            FlatInSecretsField.startInSecretsField(to)
            FlatInSecretsField.addVariant(to, FlatInSecretsFieldVariant.Part)
            FlatInSecretsField.addFieldName(to, fieldName)
            FlatInSecretsField.endInSecretsField(to)
        }
    }

    fun inSecretsFieldName(from: FieldNameOfSecrets): Int {
        val name = text(from.name)
        FlatInSecretsFieldName.startInSecretsFieldName(to)
        FlatInSecretsFieldName.addName(to, name)
        FlatInSecretsFieldName.addMost(to, from.most)
        return FlatInSecretsFieldName.endInSecretsFieldName(to)
    }

    fun inSecretsSaving(from: SavingOfSecrets): Int = when (from) {
        is SavingOfSecrets.Editing -> {
            val why = from.why?.let { inSecretsWhy(it) } ?: 0
            FlatInSecretsSaving.startInSecretsSaving(to)
            FlatInSecretsSaving.addVariant(to, FlatInSecretsSavingVariant.Editing)
            FlatInSecretsSaving.addWhy(to, why)
            FlatInSecretsSaving.endInSecretsSaving(to)
        }
        SavingOfSecrets.Under -> {
            FlatInSecretsSaving.startInSecretsSaving(to)
            FlatInSecretsSaving.addVariant(to, FlatInSecretsSavingVariant.Under)
            FlatInSecretsSaving.endInSecretsSaving(to)
        }
        is SavingOfSecrets.Waits -> {
            val waitsWhy = inSecretsWhy(from.why)
            FlatInSecretsSaving.startInSecretsSaving(to)
            FlatInSecretsSaving.addVariant(to, FlatInSecretsSavingVariant.Waits)
            FlatInSecretsSaving.addWaitsWhy(to, waitsWhy)
            FlatInSecretsSaving.endInSecretsSaving(to)
        }
    }

    fun inSecretsEditPage(from: EditPageOfSecrets): Int {
        val seen = inSecretsSeenEdit(from.seen)
        val computer = inSecretsAt(from.computer)
        val fields = places(from.fields) { inSecretsWebsiteField(it) }
        val page = all.keyedit.inKeyeditPage(from.page)
        FlatInSecretsEditPage.startInSecretsEditPage(to)
        FlatInSecretsEditPage.addSeen(to, seen)
        FlatInSecretsEditPage.addComputer(to, computer)
        FlatInSecretsEditPage.addFields(to, fields)
        FlatInSecretsEditPage.addIsFilled(to, from.isFilled)
        FlatInSecretsEditPage.addHasTyped(to, from.hasTyped)
        FlatInSecretsEditPage.addPage(to, page)
        return FlatInSecretsEditPage.endInSecretsEditPage(to)
    }

    fun inSecretsSeenEdit(from: SeenEditOfSecrets): Int {
        FlatInSecretsSeenEdit.startInSecretsSeenEdit(to)
        FlatInSecretsSeenEdit.addSheet(to, from.sheet.number)
        FlatInSecretsSeenEdit.addState(to, from.state)
        return FlatInSecretsSeenEdit.endInSecretsSeenEdit(to)
    }

    fun inSecretsWebsiteField(from: WebsiteFieldOfSecrets): Int {
        val text = text(from.text)
        val problem = from.problem?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInSecretsWebsiteField.startInSecretsWebsiteField(to)
        FlatInSecretsWebsiteField.addId(to, from.id.number)
        FlatInSecretsWebsiteField.addText(to, text)
        FlatInSecretsWebsiteField.addProblem(to, problem)
        return FlatInSecretsWebsiteField.endInSecretsWebsiteField(to)
    }

    fun inSecretsServicePage(from: ServicePageOfSecrets): Int {
        val computer = inSecretsAt(from.computer)
        val about = from.about?.let { inSecretsAbout(it) } ?: 0
        val trouble = from.trouble?.let { inSecretsWhy(it) } ?: 0
        val sealed = places(from.sealed) { inSecretsSealedField(it) }
        val saving = inSecretsSaving(from.saving)
        val savingId = from.savingId?.let { text(it.text) } ?: 0
        FlatInSecretsServicePage.startInSecretsServicePage(to)
        FlatInSecretsServicePage.addId(to, from.id.number)
        FlatInSecretsServicePage.addComputer(to, computer)
        FlatInSecretsServicePage.addAbout(to, about)
        FlatInSecretsServicePage.addTrouble(to, trouble)
        FlatInSecretsServicePage.addSealed(to, sealed)
        FlatInSecretsServicePage.addCanSave(to, from.canSave)
        FlatInSecretsServicePage.addSaving(to, saving)
        FlatInSecretsServicePage.addSavingId(to, savingId)
        FlatInSecretsServicePage.addIsSaved(to, from.isSaved)
        return FlatInSecretsServicePage.endInSecretsServicePage(to)
    }

    fun inSecretsAbout(from: AboutOfSecrets): Int {
        val name = text(from.name)
        val keyPage = from.keyPage?.let { text(it) } ?: 0
        val note = from.note?.let { text(it) } ?: 0
        FlatInSecretsAbout.startInSecretsAbout(to)
        FlatInSecretsAbout.addName(to, name)
        FlatInSecretsAbout.addKeyPage(to, keyPage)
        FlatInSecretsAbout.addNote(to, note)
        FlatInSecretsAbout.addMediaChoice(to, from.mediaChoice)
        return FlatInSecretsAbout.endInSecretsAbout(to)
    }
}
