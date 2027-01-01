// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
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
import io.cortexkit.alfonso.bridge.flat.InSignedSyncedVersion as FlatInSignedSyncedVersion
import io.cortexkit.alfonso.bridge.secrets.CardKey as CardKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Edit as EditOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ElsewhereKey as ElsewhereKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.Field as FieldOfSecrets
import io.cortexkit.alfonso.bridge.secrets.FieldId as FieldIdOfSecrets
import io.cortexkit.alfonso.bridge.secrets.FieldName as FieldNameOfSecrets
import io.cortexkit.alfonso.bridge.secrets.OnEdit as OnEditOfSecrets
import io.cortexkit.alfonso.bridge.secrets.PlaceKind as PlaceKindOfSecrets
import io.cortexkit.alfonso.bridge.secrets.ReportKey as ReportKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.RowKey as RowKeyOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SecretKind as SecretKindOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SeenEdit as SeenEditOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SheetId as SheetIdOfSecrets

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class SecretsUpReader(private val all: UpReader) {
    private val inSecretsElsewhereKeyItems = FlatInSignedSyncedVersion()
    private val inSecretsFieldPartFieldName = FlatInSecretsFieldName()

    fun inSecretsCardKey(from: FlatInSecretsCardKey): CardKeyOfSecrets = CardKeyOfSecrets(
        name = from.name(),
        incarnation = from.incarnation(),
        vault = ComputerKey(from.vault()),
    )

    fun inSecretsSecretKind(number: Int): SecretKindOfSecrets = SecretKindOfSecrets.entries[number]

    fun inSecretsRowKey(from: FlatInSecretsRowKey): RowKeyOfSecrets = RowKeyOfSecrets(
        id = from.id(),
        digest = from.digest(),
        on = from.on(),
        vault = ComputerKey(from.vault()),
    )

    fun inSecretsElsewhereKey(from: FlatInSecretsElsewhereKey): ElsewhereKeyOfSecrets = ElsewhereKeyOfSecrets(
        vault = ComputerKey(from.vault()),
        computer = from.computer(),
        name = from.name(),
        items = list(from.itemsLength()) { all.signed.inSignedSyncedVersion(from.items(inSecretsElsewhereKeyItems, it)) },
    )

    fun inSecretsReportKey(from: FlatInSecretsReportKey): ReportKeyOfSecrets = ReportKeyOfSecrets(
        vault = ComputerKey(from.vault()),
        reading = from.reading(),
        computer = from.computer(),
        id = from.id(),
        digest = from.digest(),
    )

    fun inSecretsPlaceKind(number: Int): PlaceKindOfSecrets = PlaceKindOfSecrets.entries[number]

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

    fun inSecretsSeenEdit(from: FlatInSecretsSeenEdit): SeenEditOfSecrets = SeenEditOfSecrets(
        sheet = SheetIdOfSecrets(from.sheet()),
        state = from.state(),
    )

    fun inSecretsOnEdit(from: FlatInSecretsOnEdit): OnEditOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsOnEditVariant.Website -> OnEditOfSecrets.Website(field = FieldIdOfSecrets(from.field()), text = from.text())
        FlatInSecretsOnEditVariant.Left -> OnEditOfSecrets.Left(field = FieldIdOfSecrets(from.field()))
        FlatInSecretsOnEditVariant.Add -> OnEditOfSecrets.Add
        FlatInSecretsOnEditVariant.Remove -> OnEditOfSecrets.Remove(field = FieldIdOfSecrets(from.field()))
        FlatInSecretsOnEditVariant.CancelWebsites -> OnEditOfSecrets.CancelWebsites
        FlatInSecretsOnEditVariant.Replace -> OnEditOfSecrets.Replace
        FlatInSecretsOnEditVariant.CancelReplace -> OnEditOfSecrets.CancelReplace
        FlatInSecretsOnEditVariant.SaveWebsites -> OnEditOfSecrets.SaveWebsites
        FlatInSecretsOnEditVariant.ReplaceKey -> OnEditOfSecrets.ReplaceKey
        else -> throw BadBytes("OnEditOfSecrets $variant")
    }

    fun inSecretsEdit(from: FlatInSecretsEdit): EditOfSecrets = when (val variant = from.variant()) {
        FlatInSecretsEditVariant.Kind -> EditOfSecrets.Kind(secretKind = inSecretsSecretKind(from.secretKind()))
        FlatInSecretsEditVariant.Name -> EditOfSecrets.Name(text = from.text())
        FlatInSecretsEditVariant.Address -> EditOfSecrets.Address(number = from.number(), text = from.text())
        FlatInSecretsEditVariant.Path -> EditOfSecrets.Path(number = from.number(), text = from.text())
        FlatInSecretsEditVariant.LeftAddress -> EditOfSecrets.LeftAddress(number = from.number())
        FlatInSecretsEditVariant.AddAddress -> EditOfSecrets.AddAddress
        FlatInSecretsEditVariant.RemoveAddress -> EditOfSecrets.RemoveAddress(number = from.number())
        FlatInSecretsEditVariant.Place -> EditOfSecrets.Place(placeKind = inSecretsPlaceKind(from.placeKind()))
        FlatInSecretsEditVariant.PlaceName -> EditOfSecrets.PlaceName(text = from.text())
        FlatInSecretsEditVariant.Site -> EditOfSecrets.Site(number = from.number(), text = from.text())
        FlatInSecretsEditVariant.LeftSite -> EditOfSecrets.LeftSite(number = from.number())
        FlatInSecretsEditVariant.AddSite -> EditOfSecrets.AddSite
        FlatInSecretsEditVariant.RemoveSite -> EditOfSecrets.RemoveSite(number = from.number())
        else -> throw BadBytes("EditOfSecrets $variant")
    }
}
