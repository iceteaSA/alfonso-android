// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InSecretsCardKey as FlatInSecretsCardKey
import io.cortexkit.alfonso.bridge.flat.InSecretsEdit as FlatInSecretsEdit
import io.cortexkit.alfonso.bridge.flat.InSecretsEditVariant as FlatInSecretsEditVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsElsewhereKey as FlatInSecretsElsewhereKey
import io.cortexkit.alfonso.bridge.flat.InSecretsField as FlatInSecretsField
import io.cortexkit.alfonso.bridge.flat.InSecretsFieldName as FlatInSecretsFieldName
import io.cortexkit.alfonso.bridge.flat.InSecretsFieldVariant as FlatInSecretsFieldVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsOnEdit as FlatInSecretsOnEdit
import io.cortexkit.alfonso.bridge.flat.InSecretsOnEditVariant as FlatInSecretsOnEditVariant
import io.cortexkit.alfonso.bridge.flat.InSecretsReportKey as FlatInSecretsReportKey
import io.cortexkit.alfonso.bridge.flat.InSecretsRowKey as FlatInSecretsRowKey
import io.cortexkit.alfonso.bridge.flat.InSecretsSeenEdit as FlatInSecretsSeenEdit
import io.cortexkit.alfonso.bridge.secrets.CardKey as CardKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Edit as EditOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ElsewhereKey as ElsewhereKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Field as FieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.FieldName as FieldNameOfSecrets
import io.cortexkit.alfonso.bridge.secrets.OnEdit as OnEditOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportKey as ReportKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.RowKey as RowKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SeenEdit as SeenEditOfSecrets

/** Each function puts one value into the buffer and returns its place there. */
internal class SecretsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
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

    fun inSecretsSeenEdit(from: SeenEditOfSecrets): Int {
        FlatInSecretsSeenEdit.startInSecretsSeenEdit(to)
        FlatInSecretsSeenEdit.addSheet(to, from.sheet.number)
        FlatInSecretsSeenEdit.addState(to, from.state)
        return FlatInSecretsSeenEdit.endInSecretsSeenEdit(to)
    }

    fun inSecretsOnEdit(from: OnEditOfSecrets): Int = when (from) {
        is OnEditOfSecrets.Website -> {
            val text = text(from.text)
            FlatInSecretsOnEdit.startInSecretsOnEdit(to)
            FlatInSecretsOnEdit.addVariant(to, FlatInSecretsOnEditVariant.Website)
            FlatInSecretsOnEdit.addField(to, from.field.number)
            FlatInSecretsOnEdit.addText(to, text)
            FlatInSecretsOnEdit.endInSecretsOnEdit(to)
        }
        is OnEditOfSecrets.Left -> {
            FlatInSecretsOnEdit.startInSecretsOnEdit(to)
            FlatInSecretsOnEdit.addVariant(to, FlatInSecretsOnEditVariant.Left)
            FlatInSecretsOnEdit.addField(to, from.field.number)
            FlatInSecretsOnEdit.endInSecretsOnEdit(to)
        }
        OnEditOfSecrets.Add -> {
            FlatInSecretsOnEdit.startInSecretsOnEdit(to)
            FlatInSecretsOnEdit.addVariant(to, FlatInSecretsOnEditVariant.Add)
            FlatInSecretsOnEdit.endInSecretsOnEdit(to)
        }
        is OnEditOfSecrets.Remove -> {
            FlatInSecretsOnEdit.startInSecretsOnEdit(to)
            FlatInSecretsOnEdit.addVariant(to, FlatInSecretsOnEditVariant.Remove)
            FlatInSecretsOnEdit.addField(to, from.field.number)
            FlatInSecretsOnEdit.endInSecretsOnEdit(to)
        }
        OnEditOfSecrets.CancelWebsites -> {
            FlatInSecretsOnEdit.startInSecretsOnEdit(to)
            FlatInSecretsOnEdit.addVariant(to, FlatInSecretsOnEditVariant.CancelWebsites)
            FlatInSecretsOnEdit.endInSecretsOnEdit(to)
        }
        OnEditOfSecrets.Replace -> {
            FlatInSecretsOnEdit.startInSecretsOnEdit(to)
            FlatInSecretsOnEdit.addVariant(to, FlatInSecretsOnEditVariant.Replace)
            FlatInSecretsOnEdit.endInSecretsOnEdit(to)
        }
        OnEditOfSecrets.CancelReplace -> {
            FlatInSecretsOnEdit.startInSecretsOnEdit(to)
            FlatInSecretsOnEdit.addVariant(to, FlatInSecretsOnEditVariant.CancelReplace)
            FlatInSecretsOnEdit.endInSecretsOnEdit(to)
        }
        OnEditOfSecrets.SaveWebsites -> {
            FlatInSecretsOnEdit.startInSecretsOnEdit(to)
            FlatInSecretsOnEdit.addVariant(to, FlatInSecretsOnEditVariant.SaveWebsites)
            FlatInSecretsOnEdit.endInSecretsOnEdit(to)
        }
        OnEditOfSecrets.ReplaceKey -> {
            FlatInSecretsOnEdit.startInSecretsOnEdit(to)
            FlatInSecretsOnEdit.addVariant(to, FlatInSecretsOnEditVariant.ReplaceKey)
            FlatInSecretsOnEdit.endInSecretsOnEdit(to)
        }
    }

    fun inSecretsEdit(from: EditOfSecrets): Int = when (from) {
        is EditOfSecrets.Kind -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Kind)
            FlatInSecretsEdit.addSecretKind(to, from.secretKind.ordinal)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.Name -> {
            val text = text(from.text)
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Name)
            FlatInSecretsEdit.addText(to, text)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.Address -> {
            val text = text(from.text)
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Address)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.addText(to, text)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.Path -> {
            val text = text(from.text)
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Path)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.addText(to, text)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.LeftAddress -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.LeftAddress)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        EditOfSecrets.AddAddress -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.AddAddress)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.RemoveAddress -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.RemoveAddress)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.Place -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Place)
            FlatInSecretsEdit.addPlaceKind(to, from.placeKind.ordinal)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.PlaceName -> {
            val text = text(from.text)
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.PlaceName)
            FlatInSecretsEdit.addText(to, text)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.Site -> {
            val text = text(from.text)
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.Site)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.addText(to, text)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.LeftSite -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.LeftSite)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        EditOfSecrets.AddSite -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.AddSite)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
        is EditOfSecrets.RemoveSite -> {
            FlatInSecretsEdit.startInSecretsEdit(to)
            FlatInSecretsEdit.addVariant(to, FlatInSecretsEditVariant.RemoveSite)
            FlatInSecretsEdit.addNumber(to, from.number)
            FlatInSecretsEdit.endInSecretsEdit(to)
        }
    }
}
