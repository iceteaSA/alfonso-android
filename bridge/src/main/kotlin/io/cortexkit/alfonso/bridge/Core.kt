package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.alerts.Tells
import io.cortexkit.alfonso.bridge.bytes.Reader
import io.cortexkit.alfonso.bridge.bytes.write
import io.cortexkit.alfonso.bridge.devices.Place
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.bridge.join.GivenNames
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.question.DecimalMark
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.host.NetworkState
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.getAndUpdate
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.flow.update
import java.io.File
import java.io.IOException
import java.security.Signature
import java.util.concurrent.Executor
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.random.Random
import io.cortexkit.alfonso.host.Answer as PhoneAnswer
import io.cortexkit.alfonso.host.GivenNames as PhoneNames
import io.cortexkit.alfonso.host.Question as PhoneQuestion
import io.cortexkit.alfonso.host.Signal as PhoneSignal

/**
 * The Rust core as the screens have it: pages, commands and their ends. There is one in the process.
 *
 * The core can panic, hang or be frozen by Android. Whatever happens, the pages stay, and every command gets exactly one
 * [End]. A core that has panicked is replaced by the next one. A hang ends the process, because a thread that hangs can't
 * be ended from outside; the next process goes on where this one was, see [before].
 *
 * Two threads work for it. The *reader* waits for what the core gives, and makes all rows, so that nothing of that happens
 * on the main thread. The *watcher* looks at the clock, because the reader may be the one that nothing reaches any more.
 * It also writes the note for the next process. The thread of `host/` brings the answers of Android.
 *
 * From the main thread, only [command] and [signal] go to the core. Both put a few bytes into a list and return.
 */
class Core internal constructor(
    private val library: () -> Library,
    private val phone: Phone,
    private val setup: Setup,
    private val record: Record,
) {
    /**
     * @property folder the app's own folder for the note, which is about the real app and never about a demo.
     * @property own the folders of the real app.
     * @property demoFolder the one folder for everything of a demo. It has to be called `demo`, or Rust opens none in it. It's deleted
     *   when the demo ends and at each start of the app.
     * @property sizes how large the pictures are on the display now, see [sizesAre].
     * @property decimalMark how this phone's person writes decimals.
     * @property hasMicrophone the phone has one, whether or not the person has allowed it to the app.
     * @property world which way of the test world to play in the place of real computers. Only a debug build has one.
     * @property notifications what is on the screen of the app's notifications.
     * @property appLanguage the language of the app's resource table at this moment.
     * @property deliver runs what waits for the end of a command. In the app that's the main thread.
     */
    internal class Setup(
        val folder: File,
        val own: Folders,
        val demoFolder: File,
        val sizes: Sizes,
        val decimalMark: DecimalMark,
        val appVersion: String,
        val hasMicrophone: Boolean,
        val world: String?,
        val notifications: Notifications,
        val appLanguage: (() -> String)? = null,
        val deliver: Executor,
    )

    /**
     * Where a core has its files.
     *
     * @property store the store. Only one core at a time can have it.
     * @property alerts what is needed for an alert while no core runs.
     * @property cache Android's cache folder for the app. The finished pictures are in it, in [picturesFolder].
     * @property outgoing see [outgoingFolder].
     * @property voice the recordings of voice messages. The core names each file in it, see [RecorderOrder.Record].
     */
    internal class Folders(val store: File, val alerts: File, val cache: File, val outgoing: File, val voice: File) {
        /** All of them below this one. */
        constructor(home: File) :
            this(File(home, "store"), File(home, "alerts"), File(home, "cache"), File(home, "outgoing"), File(home, "voice"))
    }

    private val demoFolders = Folders(setup.demoFolder)
    private val isDemoNow = MutableStateFlow(false)

    /**
     * The person looks around in a demo: all computers and Fonsos are invented. For as long as this is true, the frame of the app shows a
     * slim line that says so, over every page. It's true before the first page of the demo is there, and until its last one is gone.
     */
    val isDemo: StateFlow<Boolean> get() = isDemoNow

    private val folders get() = if (isDemoNow.value) demoFolders else setup.own

    /** A demo shows none and takes none away: the ones on the screen belong to the real app. */
    private val notifications get() = if (isDemoNow.value) NoneInADemo else setup.notifications

    /** The pages, each with a flow of its own. Which screen there is at all, [Pages.app] says. */
    val pages = Pages()

    /** The finished pictures that the rows name, see [Face.file]. */
    val picturesFolder get() = File(folders.cache, "pictures")

    private val documentsFolder get() = File(folders.cache, "documents")

    /**
     * The files that go with messages. Whoever attaches one writes it here, under a name that was never used before, and then says so with
     * [Kind.AddFile]. Only the core deletes them.
     */
    val outgoingFolder: File get() = folders.outgoing

    private val openSheets = MutableStateFlow(emptyList<Sheet>())

    /** What Android has to show over the app now. Several can be open at once. */
    val sheets: StateFlow<List<Sheet>> get() = openSheets

    private val sheetsOfFeatures = Channel<Sheet.ForAFeature>(Channel.UNLIMITED)

    /**
     * Each [Sheet.ForAFeature] once, in the order in which the core has asked, for the one who opens them.
     *
     * [sheets] only has what is open now. One that the core takes back at once may never be seen there, and it wants its answer all the same.
     */
    val featureSheets: Flow<Sheet.ForAFeature> = sheetsOfFeatures.receiveAsFlow()

    /** Whoever makes a photo smaller. Without one, each goes as it is. */
    @Volatile var photoMaker: PhotoMaker? = null

    private val wantedPlace = MutableStateFlow<Place?>(null)

    /**
     * Where a tapped alert of the account has led: to the page of a card, which is open by then, or to the bell. The screen goes there
     * and says [went]. Until then it stays, so that a screen that Android makes anew just then finds it, too.
     */
    val goTo: StateFlow<Place?> get() = wantedPlace

    /** The screen has gone there. */
    fun went(place: Place) {
        wantedPlace.compareAndSet(place, null)
    }

    /** A place the add-computer sheet leads to, valid until the core takes it back. */
    data class AddingPlace(val life: Long, val destination: AddingDestination)

    private val pendingAddingPlace = MutableStateFlow<AddingPlace?>(null)

    /** The navigation consumes each place once with [takeAddingPlace]. */
    val addingPlace: StateFlow<AddingPlace?> get() = pendingAddingPlace

    /** Returns false if the core took the place back or the navigation already consumed it. */
    fun takeAddingPlace(place: AddingPlace): Boolean = pendingAddingPlace.compareAndSet(place, null)

    private val openLeads = MutableStateFlow(emptyList<Lead>())

    /**
     * Where the pages of the features lead now, the oldest first: usually nothing. The navigation goes there and says [followed]. Until
     * then each of them stays, so that a screen that Android makes anew just then finds it, too.
     */
    val leads: StateFlow<List<Lead>> get() = openLeads

    /** The navigation has gone there. */
    fun followed(lead: Lead) = openLeads.update { it - lead }

    private val ordersToRecorder = Channel<RecorderOrder>(Channel.UNLIMITED)

    /**
     * What the recorder for voice messages has to do, each order once and in its order. No newer one takes the place of an older one: a
     * recording that nobody begins, or that nobody stops, would be lost or go on for ever.
     *
     * The `Recorder` of the module `:voice` will do them, for as long as the process lives. **Only one may collect,** because each order goes
     * to one collector. Until somebody does, they wait here. When a core ends in the middle of a recording, its stop comes from here.
     */
    val recorderOrders: Flow<RecorderOrder> = ordersToRecorder.receiveAsFlow()

    /** The recording that runs, by the orders. Only the reader has to do with it. */
    private var recording: RecordingId? = null

    private val ordersToCalls = Channel<CallOrder>(Channel.UNLIMITED)

    /**
     * What Android has to do for a call with a Fonso, each order once and in its order. None waits behind a page, and none is left out:
     * until somebody collects, they wait here.
     *
     * The module `:call` will do them, for as long as the process lives. **Only one may collect,** because each order goes to one collector.
     *
     * [CallOrder.HangUpAll] is the first word of each core. It also comes from here when a core ends in the middle of a call, because nobody
     * knows when the next one begins, and a call costs money. **After it, nothing may be [said][says] any more about a call from before.**
     */
    val callOrders: Flow<CallOrder> = ordersToCalls.receiveAsFlow()

    /** By the orders, a call may be there. Only the reader has to do with it. */
    private var mayCall = false

    /** Android says something about a call. Without a core nobody has to hear it: the call has ended with its core. */
    fun says(report: CallReport) = synchronized(lock) { tell(Signal.Call(report)) }

    private val accountsLeft = MutableStateFlow(0)

    /**
     * Rises when the phone has left its account, and when a demo has begun or ended. **Then nothing of the old one may stay on a
     * screen:** the words in all fields, the places of the lists, the pictures in memory, and the function in [onScreen], which has to
     * be set anew. The pages are empty by then. Commands that had no end yet never get one, because nobody of the new account has
     * given them.
     */
    val leftAccounts: StateFlow<Int> get() = accountsLeft

    private val restartOffered = MutableStateFlow(false)

    /** The core can't be helped, and the app won't end itself again so soon. The page stays and offers [restart]. */
    val offersRestart: StateFlow<Boolean> get() = restartOffered

    private val screenBefore = MutableStateFlow<Before?>(null)

    /** Where the person was when the last process ended. Null until the note about it was looked for. */
    val before: StateFlow<Before?> get() = screenBefore

    /**
     * What the last process has left.
     *
     * @property screen where the person was. Null when nothing is known.
     * @property endedItself the app had ended itself then, because the core was hanging. It's false when the person has tapped "Restart",
     *   when Android has ended the app, and after an update of the app, which reads only the words.
     * @property at when that was written down, to be compared with [timeOfDay]. Null when it isn't known, as after an update.
     * @property again the commands that had no reply then and that this process gives once more. Each gets its end in [ends].
     */
    class Before internal constructor(val screen: ScreenNote?, val endedItself: Boolean, val at: Long?, val again: Set<Long> = emptySet()) {
        internal val endsNow = MutableStateFlow(emptyMap<Long, End>())

        /** What became of the commands that had no reply when it ended. Whoever has given them is gone. */
        val ends: StateFlow<Map<Long, End>> get() = endsNow
    }

    /**
     * Where the person is now. The screens give a function for it. It's called on another thread than the main one, also
     * while the main thread is busy, so it must only read what is ready.
     */
    @Volatile var onScreen: () -> ScreenNote? = { null }

    private val noteFile = NoteFile(setup.folder, setup.appVersion)
    private val reader = Thread(::read, "core-reader")
    private val watcher = Thread(::watch, "core-watcher")
    private val hasBegun = AtomicBoolean()

    /** By how much the core's time of day is ahead of the phone's. */
    @Volatile private var ahead = 0L

    /** Held only while something is put in or taken out, never while anybody works or waits for the core. */
    @Suppress("PLATFORM_CLASS_MAPPED_TO_KOTLIN") // Kotlin's own class can't wait and wake.
    private val lock = Object()

    // Every variable from here down to `isClosed` is read and changed only with the lock.

    /** The open core, or 0. */
    private var handle = 0L

    /** There is a library whenever there is a [handle]. */
    private lateinit var its: Library

    /** Rises with each core. */
    private var core = 0

    /** A core is just being opened. What Android signals after the question for its state has to reach it, too. */
    private var isOpening = false
    private val signalsMeanwhile = ArrayList<PhoneSignal>()

    /** What was said about alerts since the last core has begun to open. It's newer than what that one asked for. */
    private var alertsMeanwhile: AlertsAre? = null

    /** How the pages fit into the window, as the app has said it last. The window stays when a core ends, so the next one has to hear it from here. */
    private var layout: Kind.Layout? = null
    private var phoneSpeech: Kind.PhoneSpeech? = null
    private val kept = KeptCommands()

    /** How often the screens have given a command. */
    private var taps = 0
    private var opened = Opened()
    private val features = OpenFeatures()
    private var sizes = setup.sizes
    private var inFront = false

    /** Rises with each way to the front and each to the back. */
    private var moves = 0
    private var watch: CoreWatch? = null

    /** When the app last ended itself, for the next note. */
    private var restartedAt: Note.Moment? = null

    /** The commands in the file of the note. As long as one of them has no reply, the file stays. */
    private val noted = HashSet<Long>()
    private var noteJob: NoteJob? = null

    /** The app had to end itself and couldn't write the note. It holds until the core is well again. */
    private var cantWriteNote = false
    private var personRestarts = false

    /** The next core is one for a demo, or for the real app again. Null while the person stays where they are. */
    private var turnsToDemo: Boolean? = null

    /** The core with this handle has to end, because of [turnsToDemo]. The watcher does it, because it can take two seconds. */
    private var ends = 0L

    /** The watcher is waiting for the last thread of that core. */
    private var isEnding = false

    /** Whether the next core is one for another account, and what the present one still does is of no interest. */
    private var startsOver = false

    /** No core will be opened any more. */
    private var isOver = false
    private var isClosed = false

    /** What the watcher has to do with the file of the note. */
    private enum class NoteJob { Write, Delete }

    // ---- For the screens ----

    /**
     * Gives the core a command. It returns at once, also when no core is open: then the next one gets it.
     * A content report needs a core already open in front and never starts one.
     *
     * @param computer the computer of the row that the person has touched, for a command about something of one computer.
     * @param seen the page that the person saw. Only where the answer depends on what they saw.
     * @param then gets the end of the command, exactly once, wherever the app wants its replies to be delivered. **An input on an
     *   open page has none,** neither [Kind.OnPage] nor [OnFeature.Input]: the page is the answer.
     * @return the number of the command. A row or a post that it makes carries the same one.
     */
    fun command(kind: Kind, computer: ComputerKey? = null, seen: Page? = null, then: (End) -> Unit = {}): Long {
        val id = newId()
        if (kind is Kind.ReportContent) {
            val sent = Sent(Command(id, again = false, computer, seen?.revision, kind), then)
            val given = synchronized(lock) {
                if (handle == 0L || ends == handle || isClosed || startsOver || !inFront) false
                else {
                    kept.add(sent)
                    taps++
                    give(sent)
                    true
                }
            }
            if (!given) end(sent, End.ContentReported(ReportStatus.Failed))
            return id
        }
        val replaced = synchronized(lock) {
            val forCore = if (kind is Kind.Feature) Kind.Feature(features.forCore(id, kind.what, pages::leave)) else kind
            val sent = Sent(Command(id, again = false, computer, seen?.revision, forCore), then)
            if (kind is Kind.Layout) layout = kind
            if (kind is Kind.PhoneSpeech) phoneSpeech = kind
            if (kind is Kind.Show) isShown(kind.view, null)
            if (kind is Kind.Open) isShown(kind.page.view, kind.page)
            // The core shows the page of the Fonso that comes into the middle of the dock.
            ((kind as? Kind.Dock)?.command as? DockCommand.Passes)?.let { isShown(View.Fonso(it.fonso), null) }
            // The page of an earlier core. The core knows what to do with a command that belongs to one.
            if (seen != null) sent.core = seen.core
            val replaced = if (sent.keep is Keep.Never) emptyList() else kept.add(sent)
            taps++
            if (handle != 0L) give(sent)
            if (!inFront) {
                // The note for the case that Android ends the app here was written without it.
                noteJob = NoteJob.Write
                lock.notifyAll()
            }
            replaced
        }
        replaced.forEach { end(it, End.Done) }
        // A command can come without a screen. Then it's the first thing that needs a core.
        start()
        return id
    }

    /**
     * "Look around first": the core of the real app ends, and one with invented computers takes its place. All pages come anew, and
     * [isDemo] becomes true. Nothing of the demo reaches a network, Android's key store or the files of the real app.
     *
     * Only where [AppFacts.offersDemo] says so. Everywhere else, and in a demo, nothing happens.
     *
     * As when the phone has left its account, commands that had no end yet never get one, and [leftAccounts] rises.
     *
     * @return whether a demo begins.
     */
    fun beginDemo(): Boolean = synchronized(lock) {
        val isOffered = pages.app.value?.facts?.offersDemo == true
        (isOffered && !isOver && !isClosed && !isDemoNow.value && turnsToDemo == null).also { if (it) turns(toDemo = true) }
    }

    /** "Leave": the demo is over, everything of it is deleted, and the first page of the real app comes. Without a demo nothing happens. */
    fun endDemo() = synchronized(lock) { if (isDemoNow.value) turns(toDemo = false) }

    /** The pictures have other sizes from now on, because the person has changed the size of what is on the display. */
    fun sizesAre(sizes: Sizes) = synchronized(lock) {
        this.sizes = sizes
        tell(Signal.Sizes(sizes))
    }

    /** A row names this file, and it isn't there or isn't a whole picture. To be said once for each view that shows it. */
    fun pictureIsGone(file: String) = synchronized(lock) { tell(Signal.PictureGone(file)) }

    /**
     * Where a file of a document lies. Android can delete it at any time, see [documentIsGone]. Null for [Stored.Memory], which is no file: the
     * page itself has all of its text.
     */
    fun placeOf(file: Stored): File? = when (file) {
        Stored.Memory -> null
        is Stored.Folder -> File(documentsFolder, file.name)
        is Stored.Own -> File(file.path)
    }

    /** A page or a row names this file, and it isn't there or can't be read. To be said once for each view that shows it. */
    fun documentIsGone(file: Stored) {
        if (file is Stored.Folder) synchronized(lock) { tell(Signal.DocumentGone(file.name)) }
    }

    /**
     * Waits for a file of the page of the web that is open, and opens it. **Never on the main thread:** it can take 30 seconds, or twice
     * as long when Android has deleted the file.
     *
     * @param page the page as it was shown. One of an earlier core gets nothing: the numbers of its files can mean others by now.
     * @param file the number of the file in [WebPage.files][io.cortexkit.alfonso.bridge.documents.WebPage.files].
     * @param open opens it. An [IOException] says that the file isn't there. Then the core brings it once more.
     * @return null when it isn't to be had. The page gets the same empty answer for every reason.
     */
    fun <T : Any> pageFile(page: DocumentPage, file: Long, open: (File) -> T): T? = pageFile(page.core, page.number, file, open)

    internal fun <T : Any> pageFile(core: Int, page: Long, file: Long, open: (File) -> T): T? {
        repeat(2) {
            val handle = handleOf(core)
            val bytes = if (handle == 0L) NO_PAGE else its.pageFile(handle, page, file)
            if (bytes.isEmpty()) return null
            val stored = Reader().stored(bytes)
            try {
                return open(placeOf(stored) ?: return null)
            } catch (_: IOException) {
                documentIsGone(stored)
            }
        }
        return null
    }

    /**
     * The video of the document that is open, for the player, as soon as the page says that it can be played. Null when there's none. After
     * a "Try again" it's another one, so ask anew for each player. Not on the main thread.
     */
    fun video(page: DocumentPage): LoadingVideo? = video(page.core, page.number)

    internal fun video(core: Int, page: Long): LoadingVideo? {
        val handle = handleOf(core)
        val number = if (handle == 0L) 0 else its.video(handle, page)
        return if (number == 0L) null else LoadingVideo(its, number)
    }

    /** Of this core and no other one. 0 when it has ended. */
    private fun handleOf(core: Int) = synchronized(lock) { if (core == this.core) handle else 0 }

    /**
     * Another process of the app shows a screen now, or doesn't any more, as `page/` does it for a page of the web. For Android the app
     * itself is in the back then. Main thread.
     */
    fun isShownElsewhere(isShown: Boolean) {
        if (isShown) start()
        phone.isShownElsewhere(isShown)
    }

    /**
     * Something has to reach a computer from now on although nobody may look at the app: a job of Android for what waits, or a call. The core
     * hears of the networks and of their proxy then, which it otherwise doesn't in the back. To be said before the work begins, and with `false`
     * at its end. **It's counted, so each `true` needs its `false`,** also when the work has failed or was stopped.
     */
    fun isWorking(works: Boolean) = phone.isWorking(works)

    /**
     * How alerts stand now. To be said when Google has told the address under which it finds this app, and when the person has allowed or
     * forbidden notifications. A core that begins asks for it by itself.
     */
    fun alertsAre(alerts: AlertsAre) = synchronized(lock) {
        alertsMeanwhile = alerts
        tell(Signal.Alerts(alerts))
    }

    /** Android takes back the time that it has given for [Kind.SendWhatWaits]. The command has its end at once. Without a core it has none to end. */
    fun workEnds() = synchronized(lock) { tell(Signal.WorkEnds) }

    /** An alert has come, whether it was shown or not. Without a core nobody has to hear it. */
    fun hears(of: Tells) = synchronized(lock) {
        tell(
            when (of) {
                Tells.Account -> Signal.AccountAlert
                Tells.Additions -> Signal.AdditionAlert
                is Tells.Review -> Signal.ReviewAlert(ReviewId(of.review))
            },
        )
    }

    /** The time of day that the moments in the rows are to be compared with. It's the phone's own, but for the demo. */
    fun timeOfDay(): Long = phone.timeOfDay() + ahead

    /** The person has tapped "Restart". */
    fun restart() = synchronized(lock) {
        personRestarts = true
        lock.notifyAll()
    }

    // ---- For Android ----

    /**
     * Opens the first core, if that hasn't happened yet. It's said by the first screen, or by the first command. Google wakes the process for
     * each alert, and opening the files and connecting to the computers for that would cost an old phone a second and its battery.
     */
    internal fun start() {
        if (!hasBegun.compareAndSet(false, true)) return
        reader.start()
        watcher.start()
    }

    /** Something has happened to the app or the phone. */
    internal fun signal(signal: PhoneSignal) = synchronized(lock) {
        when (signal) {
            PhoneSignal.Front -> isInFront(true)
            PhoneSignal.Back -> isInFront(false)
            is PhoneSignal.Network, is PhoneSignal.LocalNetwork, PhoneSignal.Locked, PhoneSignal.Unlocked, PhoneSignal.TimeChanged,
            PhoneSignal.LowMemory,
            -> {}
        }
        // No core of a demo hears of the networks or the locks of the phone. The next real one begins with the state as it is then.
        if (isDemoNow.value && !signal.isForDemo) return@synchronized
        // Between two cores nobody has to hear it: the next one begins with the state of the phone as it is then.
        if (isOpening) signalsMeanwhile += signal else pass(signal)
    }

    /** For tests, which have more than one in a process. Returns when both threads are gone. */
    internal fun close() {
        val open = synchronized(lock) {
            isClosed = true
            lock.notifyAll()
            handle
        }
        if (open != 0L) its.close(open)
        reader.join()
        watcher.join()
    }

    // ---- With the lock ----

    private fun turns(toDemo: Boolean) {
        turnsToDemo = toDemo
        ends = handle
        lock.notifyAll()
    }

    private fun tell(signal: Signal) {
        if (handle != 0L) its.signal(handle, signal.write())
    }

    /** A resource configuration change can change the language while the core stays alive. */
    fun appLanguageChanged() = synchronized(lock) { tellAppLanguage() }

    private fun tellAppLanguage() {
        setup.appLanguage?.let { tell(Signal.AppLanguage(it())) }
    }

    private fun pass(signal: PhoneSignal) {
        signal.forCore().forEach(::tell)
        if (signal != PhoneSignal.Front) return
        val (core, move) = core to moves
        notifications.look { display ->
            synchronized(lock) {
                // The app may have left again, and another core has looked by itself.
                if (this.core == core && moves == move) {
                    tell(Signal.Front(display.tags))
                    display.alerts?.let { tell(Signal.Alerts(it)) }
                }
            }
        }
    }

    private fun isShown(view: View, open: OpenPage?) {
        opened = opened.after(view, open)
        // It can hold a text that may stay nowhere.
        if (view != View.Approval) pages.leave(View.Approval)
    }

    private fun take(core: Int, batch: Batch, feature: OfFeature?) {
        if (batch.content is Content.Feature) return takeOfFeature(core, batch, batch.content, feature)
        if (batch.view != View.Approval) return pages.take(core, batch)
        // One that was on its way when the person left the page. With the lock, so that they can't leave it in this very moment.
        synchronized(lock) { if (opened.view == View.Approval) pages.take(core, batch) }
    }

    private fun takeOfFeature(core: Int, batch: Batch, content: Content.Feature, feature: OfFeature?) {
        synchronized(lock) {
            // Nothing is open under this number any more when the person has left the page while this batch was on its way.
            val its = features.withNumber(content.number) ?: return
            its.isOver = content.isOver
            val page = (feature as? OfFeature.Page)?.page
            its.shows(page)
            pages.take(Made(core, batch, null), its.opening, its.open, page)
        }
    }

    private fun isInFront(now: Boolean) {
        if (now) watch?.front() else watch?.back()
        if (inFront != now) {
            inFront = now
            moves++
            if (now && handle != 0L) tellsRestoredForms()
            // In the back, Android may end the app without a word, and then only the note knows where the person was.
            noteJob = if (!now) NoteJob.Write else if (noted.isEmpty()) NoteJob.Delete else null
        }
        lock.notifyAll()
    }

    private fun tellsRestoredForms() {
        if (features.formsAreRestored) give(Sent(Command(newId(), again = false, null, null, Kind.Feature(OnFeature.Restored))) {})
    }

    private fun give(sent: Sent) {
        val bytes = sent.write(sent.core != 0 && sent.core != core)
        sent.core = core
        its.command(handle, sent.id, bytes)
        // It can hold words of the person or a key, and the library has a copy of its own.
        bytes.fill(0)
    }

    private fun coreIsGone() {
        handle = 0
        watch?.closed()
    }

    // ---- The reader ----

    private fun read() {
        val library = library()
        synchronized(lock) { its = library }
        // Android can have ended the app in the middle of a demo. That one is over.
        setup.demoFolder.deleteRecursively()
        begin(noteFile.read())
        var panics = Panics()
        var next: Reopening = Reopening.Open(wait = 0, freshCache = false)
        while (next is Reopening.Open) {
            if (!pause(next.wait)) return
            if (turnsOver()) {
                panics = Panics()
                next = Reopening.Open(wait = 0, freshCache = false)
            }
            if (!open(next.freshCache) || !readUntilGone()) return
            if (synchronized(lock) { turnsToDemo != null }) {
                next = Reopening.Open(wait = 0, freshCache = false)
                continue
            }
            if (synchronized(lock) { startsOver }) {
                forget()
                panics = Panics()
                next = Reopening.Open(wait = 0, freshCache = false)
                record.line("the phone has left its account")
                continue
            }
            next = panics.next(phone.steady())
            record.line("the core has stopped, next: $next")
            if (next == Reopening.Stay && isDemoNow.value) {
                // Nobody has to restart the app for a demo. The first page is there again, and offers another one.
                synchronized(lock) { turnsToDemo = false }
                next = Reopening.Open(wait = 0, freshCache = false)
            }
        }
        synchronized(lock) {
            isOver = true
            lock.notifyAll()
        }
    }

    /** Takes over what the last process has left. */
    private fun begin(old: Note?) {
        val again = old?.commands.orEmpty().mapTo(HashSet()) { it.id }
        val before = Before(old?.let { ScreenNote(it.page, it.place, it.words) }, old?.endsItself == true, old?.writtenAt, again)
        fun ends(id: Long, end: End) {
            before.endsNow.update { it + (id to end) }
        }
        val (known, secret) = old?.commands.orEmpty().partition { it.bytes != null }
        val sent = known.map { command ->
            val bytes = checkNotNull(command.bytes)
            // An earlier core has got them, and they were written down that way.
            Sent(command.id, Keep.Always, isSecret = false, endsWithItsCore = false, { bytes.copyOf() }, { ends(command.id, it) }).also { it.core = ANOTHER_PROCESS }
        }
        synchronized(lock) {
            restartedAt = old?.restartedAt?.takeIf { it.starts == phone.starts() }
            watch = CoreWatch(phone, restartedAt?.steady).also { if (inFront) it.front() }
            kept.addFirst(sent)
            sent.mapTo(noted) { it.id }
            lock.notifyAll()
        }
        secret.forEach { ends(it.id, End.NotSent) }
        screenBefore.value = before
    }

    /**
     * Goes into the demo or out of it, if the person wants that, and says whether it has. Nothing of the demo stays for the real app, and
     * nothing of the real app is seen in the demo.
     */
    private fun turnsOver(): Boolean {
        var hasTurned = false
        while (true) {
            val toDemo = synchronized(lock) {
                // The threads of the last core finish what they have begun, such as a picture. A file of theirs would make the folder of
                // a demo anew after it was deleted.
                while (!isClosed && (ends != 0L || isEnding)) phone.wait(lock, null)
                turnsToDemo
            } ?: return hasTurned
            if (toDemo) isDemoNow.value = true
            phone.rests(toDemo)
            forget()
            // Also before it begins: whatever may lie there is older.
            if (!setup.demoFolder.deleteRecursively()) record.line("something of a demo can't be deleted now")
            synchronized(lock) {
                isDemoNow.value = toDemo
                // "Leave" can be tapped as soon as `isDemo` is true, so the person may already want out again.
                if (turnsToDemo == toDemo) turnsToDemo = null
            }
            record.line(if (toDemo) "a demo begins" else "the demo is over")
            hasTurned = true
        }
    }

    /** The phone has left its account. Nothing of it may reach the next core or a screen. */
    private fun forget() {
        onScreen = { null }
        synchronized(lock) {
            startsOver = false
            kept.forget()
            noted.clear()
            noteJob = NoteJob.Delete
            isShown(View.Home, null)
            features.forget()
            lock.notifyAll()
        }
        screenBefore.value = Before(null, endedItself = false, at = null)
        wantedPlace.value = null
        pendingAddingPlace.value = null
        openLeads.value = emptyList()
        pages.forget()
        accountsLeft.update { it + 1 }
        // Now and not only by the watcher, because the process can end at any moment.
        noteFile.delete()
    }

    /** Returns false when the test is over. */
    private fun pause(time: Long): Boolean = synchronized(lock) {
        val until = phone.awake() + time
        while (!isClosed && turnsToDemo == null && phone.awake() < until) phone.wait(lock, until)
        !isClosed
    }

    private fun open(freshCache: Boolean): Boolean {
        synchronized(lock) {
            signalsMeanwhile.clear()
            alertsMeanwhile = null
            isOpening = true
            // A wait in the opening can hang like the core itself.
            watch?.opened()
            lock.notifyAll()
        }
        val isDemo = isDemoNow.value
        val looked = LinkedBlockingQueue<OnDisplay>()
        // Beside the question about the phone, so that nobody waits for both one after the other.
        notifications.look(looked::put)
        val state = if (isDemo) stateForDemo() else openingState()
        synchronized(lock) {
            // A signal that came meanwhile is newer than the answer. Before the next wait, because the watcher counts only in front.
            if (inFront != state.inFront && signalsMeanwhile.none { it == PhoneSignal.Front || it == PhoneSignal.Back }) isInFront(state.inFront)
        }
        val display = looked.take()
        var atOpening = Opened()
        val opening = synchronized(lock) {
            atOpening = opened.forTheNextCore()
            opened = atOpening
            Opening(
                Config(
                    starts = phone.starts().toLong(),
                    phone = state.names.run { GivenNames(byPerson, maker, model) },
                    computers = if (isDemo) Computers.Demo else Computers.Real,
                    folder = folders.store.path,
                    cacheFolder = folders.cache.path,
                    sizes = sizes,
                    appVersion = setup.appVersion,
                    freshCache = freshCache,
                    filesFolder = folders.outgoing.path,
                    voiceFolder = folders.voice.path,
                    // Nothing is recorded in a demo, so no field of it offers to speak into it.
                    hasMicrophone = setup.hasMicrophone && !isDemo,
                    front = inFront,
                    view = atOpening.pages.firstOrNull()?.view ?: atOpening.view,
                    open = atOpening.pages.firstOrNull(),
                    decimalMark = setup.decimalMark,
                    network = state.network.forCore(),
                    seed = Random.nextLong(),
                    onScreen = display.tags,
                ),
                alertsFolder = folders.alerts.path,
                world = setup.world,
            )
        }
        val new = its.open(opening.write())
        val ended = synchronized(lock) {
            isOpening = false
            if (isClosed) return false.also { its.close(new) }
            handle = new
            // The person has turned round while it was being opened.
            if (turnsToDemo != null) ends = new
            core += 1
            watch?.opened()
            // Each core has to hear these. The other facts are in what it was opened with.
            state.network.isMetered?.let { tell(Signal.Metered(it)) }
            tell(Signal.LocalNetwork(state.isLocalNetworkAllowed))
            tellAppLanguage()
            (alertsMeanwhile ?: display.alerts)?.let { tell(Signal.Alerts(it)) }
            signalsMeanwhile.forEach(::pass)
            signalsMeanwhile.clear()
            // Before the pages, because it decides which of them are up to date together.
            for (kind in listOfNotNull(layout, phoneSpeech) + atOpening.commandsAfterTheFirst()) give(Sent(Command(newId(), again = false, null, null, kind)) {})
            for ((id, what) in features.forTheNextCore(::newId)) give(Sent(Command(id, again = false, null, null, Kind.Feature(what))) {})
            if (inFront) tellsRestoredForms()
            val toldAnew = kept.endWhatIsToldAnew()
            val refused = if (core > 1) kept.endWithTheirCore() else emptyList()
            kept.unanswered.forEach(::give)
            lock.notifyAll()
            toldAnew.map { it to End.Done } + refused.map { it to End.Refused(Refused.Gone) }
        }
        ended.forEach { (sent, end) -> end(sent, end) }
        if (core > 1) atOpening.lostPages().forEach(pages::leave)
        return true
    }

    /** Android isn't asked for anything in a demo. Its computers are reached over a network that is always there. */
    private fun stateForDemo() = PhoneAnswer.OpeningState(
        NO_NAMES, synchronized(lock) { inFront }, NetworkState.Connected(emptySet(), emptySet(), isMetered = false, proxy = null), isLocalNetworkAllowed = true,
    )

    /** What a new core has to know about the phone. Without an answer the app would stay empty, so it goes on with a guess. */
    private fun openingState(): PhoneAnswer.OpeningState {
        repeat(3) { round ->
            val answers = LinkedBlockingQueue<PhoneAnswer>()
            phone.ask(PhoneQuestion.OpeningState, answers::put)
            val answer = answers.take()
            if (answer is PhoneAnswer.OpeningState) return answer
            record.line("the state of the phone, try ${round + 1}: $answer")
            pause(1_000)
        }
        // Any network here would say that there's no proxy, and the app would go past the one that there may be. `host/` tells the real one as
        // soon as it knows it.
        return PhoneAnswer.OpeningState(NO_NAMES, inFront = true, NetworkState.None, isLocalNetworkAllowed = true)
    }

    /** Takes what the core gives, until nothing of it is left. Returns false when the test is over. */
    private fun readUntilGone(): Boolean {
        val reader = Reader()
        val (handle, core) = synchronized(lock) { handle to core }
        // The page that was asked for as a whole, because a batch of it couldn't be read.
        var lost: View? = null
        var again = NO_PAGE
        while (true) {
            val bytes = try {
                its.nextBatch(handle, again)
            } catch (e: RuntimeException) {
                // A panic in the bridge itself. What the call was about to give is lost, so this core can't go on.
                record.line("nextBatch: ${e.javaClass.name}")
                return isGone(handle)
            }
            again = NO_PAGE
            try {
                val down = reader.next(bytes)
                ahead = down.ahead
                heard(down.next.loopRan)
                when (val given = down.next.given) {
                    is Given.Batch -> {
                        take(core, given.batch, down.feature)
                        if (given.batch.view == lost) lost = null
                    }
                    is Given.Reply -> {
                        replied(given.reply)
                        // Nothing comes any more for a page that the core has closed, so the reader needn't keep it.
                        synchronized(lock) { features.closedBy(given.reply.id) }?.let(reader::forget)
                    }
                    is Given.Question -> ask(given.question, core)
                    is Given.TakeBack -> openSheets.update { open -> open.filterNot { it.number == given.question } }
                    is Given.DeleteTheOld -> {
                        notifications.takeAllAway()
                        phone.deleteTheOld(given.keys)
                    }
                    is Given.Recorder -> order(given.order)
                    is Given.Call -> order(given.order)
                    is Given.Show -> goThere(given.place)
                    is Given.GoTo -> leads(Lead.To(given.goTo)) { it is Lead.To }
                    is Given.AddingPlace -> pendingAddingPlace.update { old ->
                        given.destination?.let { AddingPlace(given.life, it) } ?: old?.takeUnless { it.life == given.life }
                    }
                    is Given.Opens -> (down.feature as? OfFeature.Opens)?.let { opens ->
                        leads(Lead.Opens(opens.open)) { it is Lead.Opens && it.page.javaClass == opens.open.javaClass }
                    }
                    is Given.TakeAway -> notifications.takeAway(given.gone)
                    is Given.Alert -> notifications.show(given.show, given.receipt)
                    Given.StartOver -> {
                        synchronized(lock) { startsOver = true }
                        return isGone(handle)
                    }
                    Given.Nothing -> {}
                    is Given.Stopped -> if (given.gone) return isGone(handle) else isStopping()
                    Given.Closed -> return isGone(handle)
                }
            } catch (e: RuntimeException) {
                val view = reader.viewOf(bytes)
                record.line("a batch of ${view?.javaClass?.simpleName} can't be read: ${e.javaClass.name}")
                // When the whole page can't be read either, asking for it once more would go on for ever.
                if (view != null && view != lost) again = view.write()
                lost = if (view == lost) null else view ?: lost
            }
            // They may have held a key, a whole file or somebody's words. Everything that is still needed has been copied out of them.
            bytes.fill(0)
        }
    }

    private fun isGone(handle: Long): Boolean {
        val isClosed = synchronized(lock) {
            coreIsGone()
            isClosed
        }
        openSheets.value = emptyList()
        pendingAddingPlace.value = null
        // A feature that still wants its page opened says so again in the next core.
        openLeads.update { leads -> leads.filterNot { it is Lead.Opens } }
        // The next core knows only of the file, and can't stop what it hasn't begun.
        recording?.let { order(RecorderOrder.Stop(it)) }
        if (mayCall) order(CallOrder.HangUpAll)
        its.close(handle)
        return !isClosed
    }

    private fun order(order: RecorderOrder) {
        recording = (order as? RecorderOrder.Record)?.recording
        ordersToRecorder.trySend(order)
    }

    private fun order(order: CallOrder) {
        if (order is CallOrder.Prepare) mayCall = true
        if (order == CallOrder.HangUpAll) mayCall = false
        ordersToCalls.trySend(order)
    }

    private fun heard(loopRan: Long) = synchronized(lock) {
        watch?.heard(loopRan)
        // Otherwise the watcher looks by itself when the time has come, and needn't be woken for each batch.
        if (restartOffered.value) lock.notifyAll()
    }

    private fun isStopping() = synchronized(lock) {
        watch?.stopped()
        lock.notifyAll()
    }

    private fun replied(reply: Reply) {
        synchronized(lock) { kept.answered(reply.id) }?.let { end(it, reply.end) }
        if (reply.end == End.Refused(Refused.Malformed)) record.line("the core couldn't read a command")
    }

    private fun end(sent: Sent, end: End) = setup.deliver.execute {
        synchronized(lock) {
            kept.remove(sent.id)
            if (noted.remove(sent.id)) {
                noteJob = if (!inFront) NoteJob.Write else if (noted.isEmpty()) NoteJob.Delete else noteJob
                lock.notifyAll()
            }
        }
        sent.then(end)
    }

    /** As in the core, only the newest place counts, and the newest word of each feature. */
    private fun leads(lead: Lead, replaces: (Lead) -> Boolean) = openLeads.update { it.filterNot(replaces) + lead }

    private fun goThere(place: Place) {
        // The core has opened the card by itself, so the next core has to open it, too.
        if (place is Place.Page) synchronized(lock) { isShown(View.Account, OpenPage.Card(place.card)) }
        wantedPlace.value = place
    }

    private fun ask(question: Question, core: Int) {
        val (number, ask) = question
        val forPhone = ask.forPhone()
        if (forPhone != null) {
            return phone.ask(forPhone) { given ->
                // The name of a class and nothing else, see `host/`.
                if (given is PhoneAnswer.Failed) record.line("${ask.javaClass.simpleName}: ${given.exception}")
                val answer = given.forCore(ask)
                answer(core, number, answer)
                answer.wipe()
                ask.wipe()
            }
        }
        lateinit var sheet: Sheet
        /**
         * Only the first answer counts, and none for a sheet that the core has taken back. The number wouldn't do here: the next core counts
         * from the beginning again, and a late answer to a sheet of the last one must not close another one.
         */
        fun closes() = openSheets.getAndUpdate { it - sheet }.contains(sheet)
        val answered = { answer: Answer -> if (closes()) answer(core, number, answer) }

        /** What a prompt for a finger needs. [heard] says what the core hears of the phone's answers. */
        fun prompt(begins: PhoneQuestion, finishes: (Signature) -> PhoneQuestion, heard: (PhoneAnswer) -> Answer) = PromptKey(
            begin = { then ->
                phone.ask(begins) { given ->
                    val begun = (given as? PhoneAnswer.SignatureBegun)?.begun
                    if (begun == null) {
                        if (given is PhoneAnswer.Failed) record.line("${begins.javaClass.simpleName}: ${given.exception}")
                        answered(heard(given))
                    }
                    setup.deliver.execute { then(begun) }
                }
            },
            finish = { signature ->
                // The secure hardware takes a while, so it isn't done on the main thread. The sheet closes at once.
                if (closes()) {
                    val question = finishes(signature)
                    phone.ask(question) { given ->
                        if (given is PhoneAnswer.Failed) record.line("${question.javaClass.simpleName}: ${given.exception}")
                        answer(core, number, heard(given))
                    }
                }
            },
            answered,
        )
        fun check() = prompt(PhoneQuestion.BeginCheck, PhoneQuestion::FinishCheck, PhoneAnswer::forCheck)
        sheet = when (ask) {
            is Ask.Check -> Sheet.CheckPerson(number, ask.words, check())
            is Ask.CheckFor -> Sheet.CheckFor(number, ask.checkFor, check())
            is Ask.CheckAdding -> Sheet.CheckAdding(number, ask.addingPrompt, check())
            is Ask.CheckToRun -> Sheet.CheckToRun(number, ask.title, check())
            is Ask.SignIn -> Sheet.SignIn(number, ask.ask, answered)
            is Ask.ForAFeature -> Sheet.ForAFeature(number, ask.what, endsWith(core, number, ask, ::closes))
            is Ask.SignApproval -> Sheet.SignApproval(
                number, ask.what, ask.words,
                prompt(PhoneQuestion.BeginApproval(ask.key), { PhoneQuestion.FinishApproval(it, ask.message.array) }, PhoneAnswer::forCore),
            )
            is Ask.MakeSmaller -> return photoMaker.makeOnce(ask.photo) { answer(core, number, Answer.Smaller(it)) }
            else -> error("${ask.javaClass.simpleName} is for host/")
        }
        openSheets.update { it + sheet }
        val asked = sheet
        if (asked is Sheet.ForAFeature) sheetsOfFeatures.trySend(asked)
    }

    /**
     * Unlike other sheets, this one can still answer when the core has closed its page. When the core itself has ended, nobody hears it.
     *
     * @param closes takes this very sheet from the list, if it's still there.
     */
    private fun endsWith(core: Int, number: Long, ask: Ask.ForAFeature, closes: () -> Unit): (AndroidEnd) -> Unit {
        val isOpen = AtomicBoolean(true)
        return { end ->
            val answer = Answer.ForAFeature(end)
            if (isOpen.getAndSet(false)) {
                closes()
                answer(core, number, answer)
                ask.wipe()
            }
            answer.wipe()
        }
    }

    /** Also a late answer goes to the core: a key that nobody hears of could never be deleted. */
    private fun answer(core: Int, question: Long, answer: Answer) {
        val command = Sent(Command(newId(), again = false, null, null, Kind.Answer(question, answer))) {}
        synchronized(lock) {
            // The question has died with its core, and the next one asks anew.
            if (this.core == core && handle != 0L) give(command)
        }
    }

    // ---- The watcher ----

    private fun watch() {
        while (true) {
            var restarts = false
            var byPerson = false
            var job: NoteJob? = null
            var ending = 0L
            synchronized(lock) {
                while (true) {
                    if (isClosed) return
                    ending = ends
                    if (ending != 0L) break
                    val verdict = watch?.verdict() ?: Verdict.Fine
                    if (verdict == Verdict.Fine) cantWriteNote = false
                    restartOffered.value = isOver || verdict == Verdict.GiveUp || verdict == Verdict.Restart && cantWriteNote
                    byPerson = personRestarts
                    restarts = byPerson || verdict == Verdict.Restart && !cantWriteNote
                    job = noteJob
                    if (restarts || job != null) break
                    phone.wait(lock, if (verdict == Verdict.Fine) watch?.due() else null)
                }
                if (ending == 0L) {
                    noteJob = null
                } else {
                    ends = 0
                    isEnding = true
                }
            }
            if (ending != 0L) {
                // The reader hears of it at once, and waits for the end of this call before it opens the next one.
                its.close(ending)
                synchronized(lock) {
                    isEnding = false
                    lock.notifyAll()
                }
            } else if (restarts) {
                if (endProcess(byPerson)) return
            } else if (job == NoteJob.Write) {
                writeNote()
            } else {
                noteFile.delete()
            }
        }
    }

    /** Ends the process, and Android makes the screen again. Returns only when that isn't possible, and in tests. */
    private fun endProcess(byPerson: Boolean): Boolean {
        record.line(if (byPerson) "the person restarts the app" else "the core hangs, so the app ends itself")
        if (!byPerson) synchronized(lock) { restartedAt = Note.Moment(phone.steady(), phone.starts()) }
        while (true) {
            val before = synchronized(lock) { taps }
            // Without the note, words and taps would be lost, and the next process wouldn't know that it's the second. So
            // only the person may do it then.
            if (!writeNote(endsItself = !byPerson) && !byPerson) {
                synchronized(lock) { cantWriteNote = true }
                return false
            }
            synchronized(lock) {
                // Writing takes a while on a slow phone. With the lock, no further tap can get lost before the end.
                if (taps == before) {
                    phone.end()
                    return true
                }
            }
        }
    }

    /** [endsItself] when the app ends itself right after it, because the core hangs. */
    private fun writeNote(endsItself: Boolean = false): Boolean {
        // With the end of the process the demo is over, too, and nothing of it is worth keeping.
        if (isDemoNow.value) return true
        val account = accountsLeft.value
        val screen = try {
            onScreen()
        } catch (e: RuntimeException) {
            record.line("the place of the person: ${e.javaClass.name}")
            null
        } ?: screenBefore.value?.screen // The screens haven't taken it over yet, so it's still the newest.
        val note = synchronized(lock) {
            val commands = kept.all.map { NotedCommand(it.id, if (it.isSecret) null else it.write(true)) }
            noted.clear()
            commands.mapTo(noted) { it.id }
            Note(
                screen?.words.orEmpty(), setup.appVersion, screen?.page.orEmpty(), screen?.place.orEmpty(), timeOfDay(), endsItself,
                restartedAt, commands,
            )
        }
        return try {
            noteFile.write(note)
            // The phone has left its account meanwhile, and this is still about the old one.
            if (accountsLeft.value != account) noteFile.delete()
            true
        } catch (e: IOException) {
            // It holds a path in the app's own folder and what the system says, and nothing of the note.
            record.line("the note can't be written: ${e.message}")
            false
        }
    }

    private companion object {
        /** The core of a command from the last process. No core here has this number. */
        const val ANOTHER_PROCESS = -1

        val NO_PAGE = ByteArray(0)

        /** Never 0, so that nobody takes a missing number for one. */
        fun newId(): Long = generateSequence { Random.nextLong() }.first { it != 0L }
    }
}

/** For a core that can't be told what Android calls the phone. */
private val NO_NAMES = PhoneNames(byPerson = null, maker = "", model = "")
