// Made by rust/phone-mirror from rust/phone-all/src/folders.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.folders.RowKey
import io.cortexkit.alfonso.bridge.folders.SheetId
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** What the person does on the page. */
sealed interface OnFolders {
    /** They want the list once more: "Try again". */
    data object Look : OnFolders

    /** They have tapped "Approve…" on this row, and a sheet opens. */
    data class Press(val row: RowKey) : OnFolders

    /** They say yes on this sheet. */
    data class Approve(val sheet: SheetId) : OnFolders

    /** They have closed the sheet. */
    data object Dismiss : OnFolders
}

/** The page "Folder approvals" of one computer. */
data class FoldersPage(
    /** The computer, as the person calls it. The sheet names it, too: a yes is for a folder on this computer. */
    val on: ComputerName,
    /**
     * The services of the computer are still starting. "Not offered" anywhere on the page only means "not yet" then.
     * **So the screen shows the skeleton of the page for what isn't offered, and never says that the computer is too
     * old.**
     */
    val isStarting: Boolean,
    /** Everything else. */
    val its: io.cortexkit.alfonso.bridge.folders.Page,
    /** What the app says about [FoldersPage.its], in the person's language. */
    val words: FoldersWords,
    /**
     * Why the computer refused its list, when it has said why. It stands in the place of the general sentence for
     * [Trouble.Refused][io.cortexkit.alfonso.bridge.folders.Trouble.Refused].
     */
    val trouble: Trouble?,
    /**
     * The same for the last approval on a row, in the place of
     * [Why.Refused][io.cortexkit.alfonso.bridge.folders.Why.Refused]. Only the rows that have one, and no row stands
     * here twice.
     */
    val rowTroubles: List<FolderRowTrouble>,
    /** The same for the approvals whose folder has no row any more. */
    val tappedTroubles: List<FolderTappedTrouble>,
)

/** The app's own words on the page. The names of folders and their paths stand on it as they are. */
data class FoldersWords(
    /** The title of the page. */
    val title: Sentence,
    /** What a yes means, above the folders. */
    val warning: Sentence,
    /** Above the workspaces. */
    val workspaces: Sentence,
    /** Above the projects. */
    val projects: Sentence,
    /**
     * What has to be said about the list as a whole, one line for each thing. **Without the general sentence for a
     * refusal where [FoldersPage.trouble] takes its place.**
     */
    val notes: List<Sentence>,
    /**
     * The button for reading the list once more. It's here with every trouble, and the page knows with which of them it
     * helps.
     */
    val retry: Sentence?,
    /**
     * One for each folder of [Page.workspaces][io.cortexkit.alfonso.bridge.folders.Page.workspaces] and
     * [Page.projects][io.cortexkit.alfonso.bridge.folders.Page.projects].
     */
    val rows: List<FolderRowWords>,
    /**
     * How far each approval of [Page.tapped][io.cortexkit.alfonso.bridge.folders.Page.tapped] is, in the same order.
     */
    val tapped: List<Sentence>,
    /** Those of [Page.sheet][io.cortexkit.alfonso.bridge.folders.Page.sheet]. */
    val sheet: FolderSheetWords?,
)

/** What stands beside a folder. */
data class FolderRowWords(
    /** The folder. */
    val row: RowKey,
    /** How it stands, or the button that opens the sheet. `null` when nobody can say it yet. */
    val state: Sentence?,
    /** What became of the last approval. [FolderRowTrouble] takes the place of a refusal. */
    val why: Sentence?,
)

/** What stands on the sheet before a folder is approved. */
data class FolderSheetWords(
    /** What kind of folder it is, and on which computer. */
    val title: Sentence,
    /** What a yes means. */
    val warning: Sentence,
    /** Why there's no yes now. It can be missing although the sheet isn't [ready][SheetState.Ready]. */
    val status: Sentence?,
    /** What stands on the button for the yes, also while it can't be pressed. */
    val approve: Sentence,
)

/** Why the computer refused to approve the folder of a row. */
data class FolderRowTrouble(
    /** Which row of [FoldersPage.its]. */
    val row: RowKey,
    /** Why. */
    val trouble: Trouble,
)

/** Why the computer refused to approve a folder that has no row any more. */
data class FolderTappedTrouble(
    /**
     * The place in [Page.tapped][io.cortexkit.alfonso.bridge.folders.Page.tapped], counted from 0. **It's only right
     * for the page beside it:** the next one can have others.
     */
    val at: Long,
    /** Why. */
    val trouble: Trouble,
)
