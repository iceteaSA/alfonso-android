// Made by rust/phone-mirror from rust/phone-all/src/secrets.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.TypedSecret
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.programs.Line
import io.cortexkit.alfonso.bridge.secrets.CardKey
import io.cortexkit.alfonso.bridge.secrets.ElsewhereKey
import io.cortexkit.alfonso.bridge.secrets.Field
import io.cortexkit.alfonso.bridge.secrets.ReportKey
import io.cortexkit.alfonso.bridge.secrets.RowKey
import io.cortexkit.alfonso.bridge.secrets.SavingId
import io.cortexkit.alfonso.bridge.secrets.SeenEdit
import io.cortexkit.alfonso.bridge.secrets.Sheet
import io.cortexkit.alfonso.bridge.secrets.SheetId

/** What the page is opened for. */
sealed interface OpenSecrets {
    /** The saved keys of all computers. */
    data object List : OpenSecrets

    /** The key that an automation waits for. It's a page of its own, without the list. */
    data class Service(
        /** The computer of the automation. */
        val computer: ComputerKey,
        /** The service, as the computer calls it. */
        val provider: String,
        /** The connection of the automation that waits, as the computer calls it. */
        val connection: String,
    ) : OpenSecrets
}

/** What the person does on the page. */
sealed interface OnSecrets {
    /** They pull the page down to read everything anew. */
    data object Read : OnSecrets

    /** They have tried to allow vault use and want this computer to be asked again. */
    data class RetryVault(val computer: ComputerKey) : OnSecrets

    /** They want only the rows with these words. An empty text brings all of them back. */
    data class Search(val text: String) : OnSecrets

    /** They put away a sentence about something that has ended. */
    data class PutAway(val number: Long) : OnSecrets

    /** They tap "Revoke" on this row. Then the sheet has the question. */
    data class Revoke(val row: RowKey) : OnSecrets

    /** They tap "Revoke" on a permission that another computer reports. Then the sheet has the question. */
    data class RevokeReported(val report: ReportKey) : OnSecrets

    /**
     * They tap "Delete" on this card. The sheet has the question as soon as the computer has said what it would delete.
     */
    data class Delete(val card: CardKey) : OnSecrets

    /** They tap "Delete" on a password that only another computer can use. */
    data class DeleteElsewhere(val key: ElsewhereKey) : OnSecrets

    /** They tap "Keep on one computer" on this card. Then the sheet has the computers. */
    data class Keep(val card: CardKey) : OnSecrets

    /** They tap the button with the name of this computer, the only one that could keep it. */
    data class KeepOn(val card: CardKey, val computer: ComputerKey) : OnSecrets

    /** They pick this computer on the sheet. */
    data class Pick(val sheet: SheetId, val computer: ComputerKey) : OnSecrets

    /** They tap the button of the sheet, and it had the name of this computer. */
    data class KeepPicked(val sheet: SheetId, val computer: ComputerKey) : OnSecrets

    /** They want to share a secret again that is kept on one computer. */
    data class Share(val card: CardKey) : OnSecrets

    /** They tap "Edit…" on this card. Then its page takes the place of the list. */
    data class Edit(val card: CardKey) : OnSecrets

    /** They do this on that page, as they had it in front of them. */
    data class OnEdit(val seenEdit: SeenEdit, val onEdit: io.cortexkit.alfonso.bridge.secrets.OnEdit) : OnSecrets

    /** They want to save a new one. */
    data object Add : OnSecrets

    /** They say yes to the question on this sheet. */
    data class Confirm(val sheet: SheetId) : OnSecrets

    /** They close this sheet. */
    data class Dismiss(val sheet: SheetId) : OnSecrets

    /**
     * They write or choose something on this sheet, and the page says what is wrong with it. `Edit::Sealed` comes from
     * no screen and does nothing here: what stands in a sealed field comes as [OnSecrets.Types].
     */
    data class Edits(val sheet: SheetId, val edit: io.cortexkit.alfonso.bridge.secrets.Edit) : OnSecrets

    /** This stands in a sealed field now: the whole of it, after each change. Nothing empties the field. */
    data class Types(val sheet: SheetId, val field: Field, val typed: TypedSecret) : OnSecrets

    /** They tap "Save". */
    data class Save(val sheet: SheetId) : OnSecrets

    /** They want the same bytes to go once more. */
    data class TryAgain(val saving: SavingId) : OnSecrets

    /** They give up on what was sealed, and type it anew. */
    data class StartOver(val saving: SavingId) : OnSecrets

    /** The computer hasn't said what the service is, and they want it to be asked again. */
    data class AskAgain(val sheet: SheetId) : OnSecrets

    /** They want to go to the page in the web where somebody gets such a key. */
    data class GetKey(val sheet: SheetId) : OnSecrets
}

/** A Fonso that may use something on the page. */
data class SecretsFonso(
    /** Which one, as the rows name it. */
    val id: FonsoId,
    /** Its name. `null` when no paired computer knows it. */
    val name: String?,
    /** Its project, because two can have the same name. */
    val project: String?,
    /** Its face, in the size of a row. */
    val face: Face,
)

/** All that the page shows. */
data class SecretsPage(
    /** The list with everything around it. `null` on the page for the key of an automation. */
    val list: io.cortexkit.alfonso.bridge.secrets.Page?,
    /** The paired computers that keep their vaults from this phone, on the list only. */
    val vaultHolds: List<VaultHold>,
    /** The words that the list was searched for. */
    val search: String,
    /**
     * The sheet over it. On the page for the key of an automation it's all that there is, and `null` there means that
     * the computer isn't paired any more.
     */
    val sheet: Sheet?,
    /** Every Fonso that a row or the sheet names, each once. */
    val fonsos: List<SecretsFonso>,
    /**
     * What the paired computers are called everywhere in the app. The rows name one without its mark, and two can have
     * the same name.
     */
    val computers: List<Pair<ComputerKey, ComputerName>>,
    /**
     * Why this phone can't sign for the vault that the list comes from, or not yet. Then a "Delete" would come to
     * nothing, and everything else works. `null` also while there's no list.
     */
    val cantSign: NotHere?,
    /** The same for the other computers from which a card comes, each that has a reason. */
    val cantSignBeside: List<Pair<ComputerKey, NotHere>>,
    /** What the newly saved sign-in needs on its computer, as on the sign-ins page. */
    val savedPrograms: List<Line>,
)
