// Made by rust/phone-mirror from rust/phone-all/src/catalog.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.approval.RowsId
import io.cortexkit.alfonso.bridge.catalog.Package
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.catalog.SwitchId
import io.cortexkit.alfonso.bridge.catalog.View
import io.cortexkit.alfonso.bridge.install.Asked
import io.cortexkit.alfonso.bridge.install.ChoicesVersion
import io.cortexkit.alfonso.bridge.install.Text
import io.cortexkit.alfonso.bridge.install.UnderWay
import io.cortexkit.alfonso.bridge.install.Version

/**
 * What is on the screen when the page opens. A new core knows nothing of the last one, so everything that the person
 * sees is here.
 */
data class OpenCatalog(
    /** What they search for, the filter, and the row at the top. The default is for a catalog that is opened afresh. */
    val view: View,
    /** The package whose page lies over the list. */
    val `package`: PackageId?,
    /**
     * The sheet that lies over it, by the [Page.asked][io.cortexkit.alfonso.bridge.install.Page.asked] of the last one.
     */
    val sheet: Asked?,
)

/** What the person does. */
sealed interface OnCatalog {
    /** They search, filter, or have stopped moving in the list. */
    data class Looks(val view: View) : OnCatalog

    /** These rows are on the screen now, always all of them. Their pictures are fetched. */
    data class InSight(
        /** What is in them. */
        val packages: List<PackageId>,
    ) : OnCatalog

    /** Everything is to be read once more. */
    data object TryAgain : OnCatalog

    /** They open the page of this package. */
    data class OpenPackage(val `package`: PackageId) : OnCatalog

    /** They leave it. A sheet over it stays until it's closed itself. */
    data object ClosePackage : OnCatalog

    /** They have tapped the switch for automatic updates. */
    data class TapSwitch(
        /** The [Switch.tap][io.cortexkit.alfonso.bridge.catalog.Switch.tap] that was on the screen. */
        val seen: SwitchId,
        /** Where they want it. */
        val on: Boolean,
    ) : OnCatalog

    /**
     * They want to see the review of this: the [PackagePage.review] of a package's page, or one of its
     * [PackagePage.approvals]. Nothing is installed by that.
     */
    data class Review(val asked: Asked) : OnCatalog

    /** They close the sheet. A request that is under way goes on. */
    data object CloseSheet : OnCatalog

    /** They say yes to what is on the sheet. */
    data class Yes(val drawn: Drawn) : OnCatalog

    /** They choose a thing on the sheet, or take it back. */
    data class Choose(
        /** The version of the sheet on which it was done. */
        val version: Version,
        /** The key of the list. */
        val list: String,
        /** The id of the thing. */
        val choice: String,
        /** Whether it's chosen now. */
        val on: Boolean,
    ) : OnCatalog

    /** They tick or untick the extra access for an automation in the review. */
    data class TickAccess(
        /** The version of the sheet on which it was done. */
        val version: Version,
        /** The flow's package. */
        val `package`: String,
        /** Whether the box is ticked now. */
        val on: Boolean,
    ) : OnCatalog

    /**
     * The last one of the rows that the ticks allow was on the screen, see
     * [Page.rows][io.cortexkit.alfonso.bridge.install.Page.rows].
     */
    data class RowsWereRead(val rows: RowsId) : OnCatalog

    /** "Try again" where the sheet couldn't read what the ticks allow. */
    data object ReadTicksAgain : OnCatalog

    /** The button of the sheet that asks once more. It never installs anything. */
    data object CheckAgain : OnCatalog

    /** They want to read the program of a flow. */
    data class OpenSource(
        /** The version of the sheet on which it was tapped. */
        val version: Version,
        /** The flow's package. */
        val `package`: String,
    ) : OnCatalog

    /** They want to compare the files of an update. */
    data class OpenFiles(
        /** The version of the sheet on which it was tapped. */
        val version: Version,
        /** The package. */
        val `package`: String,
    ) : OnCatalog

    /** They want another try at a text that didn't come. */
    data object ReadAgain : OnCatalog

    /** They go back from a text to the review. */
    data object CloseText : OnCatalog
}

/** What was on the sheet when the person said yes, **as it was drawn** and not as the newest page has it. */
data class Drawn(
    /** The version of the sheet. */
    val version: Version,
    /** The version of what was chosen on it. */
    val choices: ChoicesVersion,
    /** The number of the review. */
    val review: String,
    /** Its digest. */
    val digest: String,
)

/** The page. */
data class CatalogPage(
    /** The list, as the person wants to see it. */
    val list: io.cortexkit.alfonso.bridge.catalog.List,
    /** The page of a package over it. */
    val `package`: PackagePage?,
    /** The sheet over that. */
    val sheet: io.cortexkit.alfonso.bridge.install.Page?,
    /**
     * The program or the comparison that the sheet [names][Page.text], once it's there. The same number is always the
     * same text.
     */
    val text: Text?,
    /**
     * The pictures of the packages in sight and of the open one, as far as they're there. A row whose picture isn't
     * among them has the sign of its kind.
     */
    val pictures: List<PackagePicture>,
    /** The faces of all Fonsos that the open package and the sheet name. */
    val faces: List<Pair<FonsoId, Face>>,
    /** What the computers are called, in the order of pairing. The sheet only has their keys and names. */
    val computers: List<Pair<ComputerKey, ComputerName>>,
    /** Words made from the same facts as the controls and the rows. */
    val words: CatalogWords,
)

/** The page of one package. */
data class PackagePage(
    /** Which one. */
    val id: PackageId,
    /** What is known about it. `null` when neither the public list nor a computer has it, or not any more. */
    val its: Package?,
    /** What the [button][Package.button] asks for, if there is one. */
    val review: Asked?,
    /** What can be approved, for each computer where that's [needed][OnComputer.approve]. */
    val approvals: List<Pair<ComputerKey, Asked>>,
    /** The requests for this package that aren't over. One for an approval is only about its computer. */
    val underWay: List<UnderWay>,
)
