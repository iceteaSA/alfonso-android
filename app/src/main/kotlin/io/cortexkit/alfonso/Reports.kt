package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.ui.LONGEST_REPORT_NOTE
import io.cortexkit.alfonso.ui.ReportReason
import io.cortexkit.alfonso.ui.ReportSheet
import io.cortexkit.alfonso.ui.ReportStands
import io.cortexkit.alfonso.ui.reportText
import java.security.SecureRandom

/**
 * A report as the person sends it. It says nothing about where the words stood or who wrote them. Whoever sends it adds what the service wants to have
 * besides: the app's version, and "own model" for the model, because no phone has the list of the names that may be sent.
 *
 * @property id 32 hexadecimal digits by chance. The same for another try of the same report, so that the service can tell the two from two reports.
 * @property words exactly those that the form shows.
 * @property note what the person has added. Empty when that's nothing.
 */
internal data class ReportDraft(val id: String, val reason: ReportReason, val words: String, val note: String) {
    override fun toString() = "ReportDraft(..)"
}

/** How sending a report has ended. */
internal enum class ReportEnd(val stands: ReportStands) {
    /** The service has it, from this try or from an earlier one with the same id. */
    Sent(ReportStands.Sent),

    /** No more on this day. */
    Limited(ReportStands.Limited),

    /** Not just now, but soon. */
    Later(ReportStands.Later),

    /** There was no answer, or none that this version understands. */
    Failed(ReportStands.Failed),
    InDemo(ReportStands.InDemo),
}

/**
 * Sends a report once and never by itself again, so that nobody's words leave the phone later than they think.
 *
 * `then` has to be called on the main thread, once, and in any case: the form can't be closed before.
 */
internal fun interface SendsReport {
    fun send(draft: ReportDraft, then: (ReportEnd) -> Unit)
}

/** The app shows invented Fonsos, so there's nobody to tell, and the form says so. */
internal val InTheDemo = SendsReport { _, then -> then(ReportEnd.InDemo) }

/**
 * How a report goes out in this app, or null where the pages don't offer it.
 *
 * No released app offers it as long as there is no way to the service here and the privacy page says nothing about reports. A debug app shows the form
 * with invented Fonsos only: with those of a real computer it would look as if something were sent.
 */
internal fun sendsReport(isDebug: Boolean, isTestWorld: Boolean, isDemo: Boolean): SendsReport? = InTheDemo.takeIf { isDebug && (isTestWorld || isDemo) }

/** The same for the app as it is now. */
@Composable
internal fun sendsReport(core: Core): SendsReport? {
    val isDemo by core.isDemo.collectAsStateWithLifecycle()
    return sendsReport(BuildConfig.DEBUG, BuildConfig.WORLD != null, isDemo)
}

/** One report while a person fills it in, and until they close it. */
@Stable
internal class OpenReport(val words: String, private val by: SendsReport, private val owner: Reports) {
    var reason by mutableStateOf<ReportReason?>(null)
        private set
    var note by mutableStateOf("")
        private set
    var stands by mutableStateOf(ReportStands.ToFillIn)
        private set

    /** What was sent last, whatever became of it. */
    private var last: ReportDraft? = null

    /** While it's under way or there, what is on the screen stays what was sent. */
    private val canChange get() = owner.open.value === this && stands != ReportStands.UnderWay && stands != ReportStands.Sent

    fun chooses(reason: ReportReason) {
        if (canChange) this.reason = reason
    }

    fun writes(note: String) {
        if (canChange) this.note = note.reportText(LONGEST_REPORT_NOTE)
    }

    fun sends() {
        val reason = reason ?: return
        // A second tap can come before the button has changed.
        if (!canChange) return
        // An earlier try can have arrived although its answer got lost. With another content under the same id the service would keep the old one.
        val draft = last?.takeIf { it.reason == reason && it.note == note } ?: ReportDraft(newReportId(), reason, words, note)
        last = draft
        stands = ReportStands.UnderWay
        var isAnswered = false
        by.send(draft) { end ->
            if (!isAnswered) stands = end.stands
            isAnswered = true
        }
    }

    override fun toString() = "OpenReport(..)"
}

private fun newReportId(): String = ByteArray(16).also(SecureRandom()::nextBytes).toHexString()

/**
 * The form for a report, over whatever page asked for it. For the main thread.
 *
 * It outlives the activity, so a phone that is turned loses nothing. It never outlives the app: what was reported isn't written anywhere.
 */
internal class Reports {
    private val openNow = mutableStateOf<OpenReport?>(null)
    val open: State<OpenReport?> get() = openNow

    /** Somebody wants to report these words. A form that is open already stays as it is. */
    fun begins(words: String, by: SendsReport) {
        if (openNow.value != null) return
        val shown = words.reportText(LONGEST_REPORT)
        if (shown.isNotBlank()) openNow.value = OpenReport(shown, by, this)
    }

    /** The form asks by itself before something is lost. */
    fun closes(report: OpenReport) {
        if (openNow.value === report && report.stands != ReportStands.UnderWay) openNow.value = null
    }

    /** The phone has left its account. */
    fun forget() {
        openNow.value = null
    }
}

/** So many of the marked words can be reported at once, counted in code points as the service does. */
internal const val LONGEST_REPORT = 2_000

@Composable
internal fun ReportOver(reports: Reports) {
    val report = reports.open.value ?: return
    // Account replacement can close one draft and open another before the next frame.
    key(report) {
        ReportSheet(report.words, report.reason, report.note, report.stands, report::chooses, report::writes, report::sends) { reports.closes(report) }
    }
}
