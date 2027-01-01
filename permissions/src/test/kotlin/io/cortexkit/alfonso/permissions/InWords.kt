package io.cortexkit.alfonso.permissions

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalConfiguration
import io.cortexkit.alfonso.bridge.AlsoEnds
import io.cortexkit.alfonso.bridge.ApprovalCheck
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.LinkedHeading
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.PagesInWords
import io.cortexkit.alfonso.bridge.PermissionWarning
import io.cortexkit.alfonso.bridge.PermissionsFacts
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.permissions.Asking
import io.cortexkit.alfonso.bridge.permissions.HolderPage
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.words.Means

// The screens with the sentences that the core really has for these pages, in the language of the phone. So no test writes them down a second time.

// The moment of all pictures, on both clocks.
private const val NOW = 1_798_034_760_000L
private const val STEADY = 86_400_000L

private val names = mapOf(harbour to "Harbour", juniper to "Juniper", tally to "Tally")

/**
 * The page as it comes from the core: without the note that already stands in the place of an empty list.
 *
 * @param language that of the phone, or another one. Then the page looks as on a phone with it but for the few words that Android has itself.
 */
@Composable
internal fun inWords(
    shown: PermissionsShown, asking: Asking? = null, cannotSign: NotHere? = null, check: ApprovalCheck = ApprovalCheck.Fingerprint,
    language: String = LocalConfiguration.current.locales[0].toLanguageTag(),
): PermissionsFacts = remember(shown, asking, cannotSign, check, language) {
    PagesInWords(language, check).permissions(shown, NOW, STEADY, asking, cannotSign, names)
}

@Composable
internal fun PermissionsScreen(
    shown: PermissionsShown?, faces: Map<FonsoId, Face>, does: (OnPermissions) -> Unit, goes: (ToPermissions) -> Unit, reasons: Reasons = NoReasons,
    headings: List<LinkedHeading> = emptyList(),
) {
    val its = shown?.let { inWords(it) }
    PermissionsScreen(its?.shown, its?.words, faces, does, goes, reasons, headings)
}

@Composable
internal fun HolderScreen(
    page: HolderPage?, face: Face?, row: RowKey?, does: (OnPermissions) -> Unit, goes: (ToPermissions) -> Unit, reasons: Reasons = NoReasons,
    headings: List<LinkedHeading> = emptyList(),
) {
    val its = page?.let { inWords(PermissionsShown.Holder(it)) }
    HolderScreen((its?.shown as? PermissionsShown.Holder)?.page, its?.words, face, row, does, goes, reasons, headings)
}

@Composable
internal fun AskingSheet(
    asking: Asking, cannotSign: NotHere?, check: ApprovalCheck, reasons: Reasons = NoReasons, alsoEnds: AlsoEnds? = null, warnings: List<PermissionWarning> = emptyList(),
    does: (OnPermissions) -> Unit,
) = AskingSheet(asking, inWords(PermissionsShown.Question, asking, cannotSign, check).words.asking, cannotSign, Means.valueOf(check.name), reasons, alsoEnds, warnings, does)
