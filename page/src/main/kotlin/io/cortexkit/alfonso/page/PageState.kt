package io.cortexkit.alfonso.page

import android.os.Bundle

/** What the screen of a page shows. The app says it, and may say it again whenever something changes. */
sealed interface PageState {
    /** The computer puts the page together, or the phone fetches the list of its files. */
    data object Preparing : PageState

    /**
     * The list is there. The page opens at once, and each file is waited for when the page asks for it. Said again, it
     * opens the page anew.
     */
    class Ready(
        val files: List<PageFile>,
        /** The number of the file that is the page itself. */
        val entry: Long,
        /** Whether the page may use the network. */
        val network: Boolean,
        /** Whether the person has allowed 3D graphics and WebAssembly for exactly these files. */
        val fully: Boolean,
        /** The finished sentence about files that are missing, or null. */
        val leftOut: String? = null,
        /** The line below the title, now that somebody knows how many files there are. Null leaves the one from the opening. */
        val detail: String? = null,
    ) : PageState {
        init {
            require(files.any { it.number == entry }) { "the page itself isn't in the list" }
        }

        internal fun withoutNetwork() = Ready(files, entry, network = false, fully, leftOut, detail)
    }

    /** It can't be shown, and asking again gives the same answer. [reason] is a finished sentence. */
    class Refused(val reason: String?) : PageState

    /** It didn't work this time. */
    class Failed(val reason: String?) : PageState
}

/** What a person can ask the app for, from the page. */
enum class PageWish {
    /** The text of the file. The page has closed itself already. */
    SOURCE,
    SHARE,
    SAVE,

    /** The person has said yes to 3D graphics and WebAssembly for this page. The page does it by itself; the app only remembers it. */
    FULLY,
    TRY_AGAIN,

    /** "Leave" in the line above a page of the demo. The page has closed itself already. */
    LEAVE_DEMO,
}

private const val KIND = "kind"
private const val REASON = "reason"

internal fun PageState.written() = Bundle().also {
    when (this) {
        PageState.Preparing -> it.putString(KIND, "preparing")
        is PageState.Refused -> { it.putString(KIND, "refused"); it.putString(REASON, reason) }
        is PageState.Failed -> { it.putString(KIND, "failed"); it.putString(REASON, reason) }
        is PageState.Ready -> {
            it.putString(KIND, "ready")
            it.putLongArray("numbers", files.map(PageFile::number).toLongArray())
            it.putStringArray("paths", files.map(PageFile::path).toTypedArray())
            it.putStringArray("mimes", files.map(PageFile::mime).toTypedArray())
            it.putLong("entry", entry)
            it.putBoolean("network", network)
            it.putBoolean("fully", fully)
            it.putString("leftOut", leftOut)
            it.putString("detail", detail)
        }
    }
}

internal fun Bundle.readPageState(): PageState = when (getString(KIND)) {
    "ready" -> {
        val numbers = getLongArray("numbers")!!
        val mimes = getStringArray("mimes")!!
        PageState.Ready(
            getStringArray("paths")!!.mapIndexed { at, path -> PageFile(numbers[at], path, mimes[at]) },
            getLong("entry"), getBoolean("network"), getBoolean("fully"), getString("leftOut"), getString("detail"),
        )
    }
    "refused" -> PageState.Refused(getString(REASON))
    "failed" -> PageState.Failed(getString(REASON))
    else -> PageState.Preparing
}
