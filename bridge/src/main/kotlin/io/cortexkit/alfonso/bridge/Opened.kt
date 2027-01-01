package io.cortexkit.alfonso.bridge

/**
 * What the person has open, so that a core that takes the place of another one can open the same.
 *
 * The core knows by itself what stays open under what. A new one knows nothing of it, and is told only what this says.
 *
 * @property view the page that is shown.
 * @property pages what was opened and is still open, the lowest one first. Only what another core can open again.
 */
internal data class Opened(val view: View = View.App, val pages: List<OpenPage> = emptyList()) {
    /** The person looks at [view] now. [page] says what was opened with it, if something was. */
    fun after(view: View, page: OpenPage?): Opened {
        // As the core says at `View.Chat` and `View.Document`: some pages only cover others.
        val under = when (view) {
            View.Chat, View.Step, View.Search -> pages.filter { it.view == View.Chat }
            View.Document, View.Notes, View.Version -> pages.filter { it.view == View.Chat || it is OpenPage.Document || it is OpenPage.Notes }
            View.App, View.Home, View.Filter, View.Bell, View.Rooms, is View.Room, is View.Fonso, is View.Details, View.Question, View.Approval,
            View.Account, View.Permissions, is View.Share, View.Record, View.Storage,
            // Nobody ever shows these. What is open of the features, `OpenFeatures` knows.
            View.Shortcuts, View.Commands, View.Fields, View.Calls, is View.Feature,
            -> emptyList()
        }
        if (page == null) return Opened(view, under)
        val others = under.filterNot { it.view == page.view }
        return Opened(view, if (page.endsWithItsCore) others else others + page)
    }

    /** What the next core can open of it. What it can't is closed, and then the page below is shown. */
    fun forTheNextCore(): Opened {
        val isThere = when (view) {
            View.Step, View.Search, View.Version -> false
            View.Document -> pages.any { it is OpenPage.Document }
            else -> true
        }
        return if (isThere) this else copy(view = pages.lastOrNull()?.view ?: View.Home)
    }

    /** What the next core opens after its first page. That one, the lowest, is in its [Config]. */
    fun commandsAfterTheFirst(): List<Kind> {
        val more = pages.drop(1).map { Kind.Open(it) }
        val last = pages.lastOrNull() ?: return more
        return if (last.view == view) more else more + Kind.Show(view)
    }

    /** The pages that no core after this one goes on with, so nothing of them may stay on the screen. */
    fun lostPages(): List<View> =
        listOf(View.Step, View.Search, View.Version, View.Commands) + listOf(View.Document).filter { view -> pages.none { it.view == view } }
}

/** It names the number of a page of its core, and with another core that number means nothing or something else. */
internal val OpenPage.endsWithItsCore: Boolean
    get() = when (this) {
        is OpenPage.Step, is OpenPage.Search, is OpenPage.SetupRequest -> true
        is OpenPage.Document -> when (document) {
            is OpenDocument.InChat, is OpenDocument.InCall, is OpenDocument.Whole, is OpenDocument.QuestionWhole, is OpenDocument.ThreadWhole -> true
            // It names no page. But a core opens it only for a post that it has read, and one that has just been started has read no room yet.
            is OpenDocument.RoomWhole, is OpenDocument.SentWhole -> true
            is OpenDocument.Named, is OpenDocument.Linked, is OpenDocument.OnBoard, is OpenDocument.Attached, is OpenDocument.Noted -> false
        }
        is OpenPage.Question, is OpenPage.Approval, is OpenPage.Notes, is OpenPage.Card, is OpenPage.Chat, is OpenPage.Transcript, is OpenPage.Permissions -> false
    }
