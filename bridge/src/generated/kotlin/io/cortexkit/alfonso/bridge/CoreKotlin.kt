// Made by rust/phone-mirror from rust/phone-core/src/kotlin.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.alerts.Gone
import io.cortexkit.alfonso.bridge.approval.OpenedText
import io.cortexkit.alfonso.bridge.approvalwords.CheckWords
import io.cortexkit.alfonso.bridge.approvalwords.Shown
import io.cortexkit.alfonso.bridge.approvalwords.VaultHoldWords
import io.cortexkit.alfonso.bridge.changes.Owed
import io.cortexkit.alfonso.bridge.devices.Place
import io.cortexkit.alfonso.bridge.devices.PromptFor
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.join.AndroidAnswer
import io.cortexkit.alfonso.bridge.join.GivenNames
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.bridge.outbox.FileTrouble
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.outbox.RequestTooLong
import io.cortexkit.alfonso.bridge.question.DecimalMark
import io.cortexkit.alfonso.bridge.question.NoPhoto
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.PhotosOf
import io.cortexkit.alfonso.bridge.voice.NotBegun

/**
 * Which computers a core has. **It's one or the other for as long as the core lives,** and for its files, too: those of
 * a demo lie in a folder of their own that is deleted with it.
 */
enum class Computers {
    /** The person's own. */
    Real,

    /**
     * Invented ones, for somebody who looks around without a computer. Nothing of it reaches a network, Android's
     * Keystore or the files of the real app. The core asks Android nothing, and refuses what is about the account or a
     * pairing with [Refused.Code] and `not_in_the_demo`.
     */
    Demo,
}

/** What a new core has to know at once. */
internal data class Config(
    /** The phone's boot count, or zero when Android cannot read it. */
    val starts: Long,
    /** Which computers it has. */
    val computers: Computers,
    /**
     * What Android calls the phone, unchanged. The core makes the name of it under which the account and the computers
     * see the phone, unless the person has typed one, see [Page.SignIn][io.cortexkit.alfonso.bridge.join.Page.SignIn].
     */
    val phone: GivenNames,
    /** The folder of the store. Only one core at a time can have it. */
    val folder: String,
    /**
     * Android's cache folder for the app. The finished pictures of the Fonsos are in `pictures` in it, and the rows
     * name them. The system may empty it at any time.
     */
    val cacheFolder: String,
    /** How large the pictures are on this display. The look of the app decides it. */
    val sizes: Sizes,
    /**
     * The version of the app with the number of the build, `versionName (versionCode)`, for example `1.1 (553)`. The
     * computers show it beside this phone, and what another version has kept of their answers isn't read.
     */
    val appVersion: String,
    /**
     * Throws away what the computers said last. For a start after several panics in a row, because a damaged page on
     * the storage is their most likely cause.
     */
    val freshCache: Boolean,
    /** Whether the app is in front. */
    val front: Boolean,
    /**
     * The folder for the files of messages and for the photos of answers, `files/outgoing` in the app's own folder. It
     * has to be left out of every backup.
     *
     * Kotlin only writes new files into it, each under a name that was never used before, and says so with
     * [Kind.AddFile], [Kind.Stage] or [Answer.Smaller]. **Deleting is up to the core:** a file goes when nothing needs
     * it any more, one that nobody was told of after an hour, and all of them when the phone leaves its account.
     */
    val filesFolder: String,
    /**
     * The folder for the recordings of voice messages, `files/voice` in the app's own folder. It has to be left out of
     * every backup, too, and nothing else may lie in it. Kotlin writes only the files that a [RecorderOrder] names.
     */
    val voiceFolder: String,
    /** The page that is shown. */
    val view: View,
    /**
     * The question or approval that is open, or the form of the permissions, when [Config.view] is its page. The core
     * opens it again by itself, as it was saved.
     */
    val open: OpenPage?,
    /** How this phone's person writes decimals. */
    val decimalMark: DecimalMark,
    /** The phone has a microphone. Without one no Fonso can be called. */
    val hasMicrophone: Boolean,
    /** The network that the phone is in, or `null` when it has none. A home network without internet is one. */
    val network: PhoneNetwork?,
    /**
     * Any number. It should differ from phone to phone, so that they don't all knock at a computer at the same moment
     * after it was away.
     */
    val seed: Long,
    /**
     * The tags of this app's notifications that are on the screen, as [Signal.Front] names them. For a start in front.
     */
    val onScreen: List<String>,
)

/** A page of the app. */
sealed interface View {
    /** No page of its own: the few facts that decide which screen there is at all. See [AppFacts]. */
    data object App : View

    /** The home page. */
    data object Home : View

    /** The bell. */
    data object Bell : View

    /**
     * The filter of the dock: what there is to choose, and what is chosen. The home page goes on under it and follows
     * each tap. To be [shown][Kind.Show] while its sheet is open. Then show the page of [HomeFacts.chosen] again, which
     * can be another Fonso by then.
     *
     * Each tap is a [DockCommand.Filter]. Its first batch comes at once and has all rows each time the page is shown.
     */
    data object Filter : View

    /**
     * The list of rooms, with the posts that haven't arrived for sure, for whichever room. The posts are always kept up
     * to date. What is new in the list alone comes while it's shown, or with the next news of a post.
     */
    data object Rooms : View

    /**
     * One room, in which the person reads and posts. The same rules hold as for [View.Fonso]: its first batch comes at
     * once, with what the phone has, and has all rows each time the page is shown. While it's shown it's watched, and
     * for 15 seconds after.
     */
    data class Room(val room: RoomId) : View

    /**
     * The page of this Fonso. **While the dock moves, say [DockCommand.Passes] for each one that comes into the middle,
     * and nothing else:** its page is this one then, and the core counts how long it stands there. To be
     * [shown][Kind.Show] when it's opened in any other way, for example by a tap on an alert or when a page over it is
     * closed. Then its board is brought up to date at once, and the Fonso is the chosen one, also when the filter hides
     * it.
     *
     * Its first batch comes at once, with the board as the phone has it, and has all rows each time the page is shown.
     * When another page is shown, nothing more comes for this one.
     */
    data class Fonso(val fonso: FonsoId) : View

    /**
     * The page of this Fonso's history: its work, its questions and what has happened on its board. The same rules hold
     * as for [View.Fonso]. While it's shown it's read, at once and then once a minute.
     */
    data class Details(val fonso: FonsoId) : View

    /** The page of one question. Which one, [Kind.Open] says. */
    data object Question : View

    /** The page of one approval. Which one, [Kind.Open] says. */
    data object Approval : View

    /** The notes on a document that is open. Which one, [Kind.Open] says. */
    data object Notes : View

    /**
     * An earlier version of that document, as a sheet over it. It's never shown by itself: [OnNotes.OpenVersion] opens
     * it, and it goes with the page of the notes.
     */
    data object Version : View

    /**
     * One document: a file, an artifact or a picture. Which one, [Kind.Open] says.
     *
     * **It stays open under its notes:** while [View.Notes] or [View.Version] is shown, it's kept up to date, and
     * whichever of the two is opened first, the other one can be opened beside it. Every other page closes it, and then
     * nothing more is loaded for it.
     */
    data object Document : View

    /**
     * New devices, removals and the deletion of the account: the section of the bell, the page of one card or of the
     * deletion, and what follows a tapped alert. See [AccountFacts]. It's kept up to date whatever page is shown,
     * because the bell shows a part of it.
     *
     * To be [shown][Kind.Show] for the page after a tapped alert. A card is opened with [Kind.Open].
     */
    data object Account : View

    /**
     * The chat of one Fonso. Whose, [Kind.Open] says, and only that opens one: also after another page was shown in its
     * place. Then its first batch comes at once, with what the phone has.
     *
     * **A page that only covers it doesn't take its place:** a [View.Document] with its notes, a [View.Step] and the
     * [View.Search]. Under them the chat keeps its number and its place, and its batches go on coming, fewer of them.
     * When the page over it is closed, [show][Kind.Show] the chat again, and it goes on without a whole batch.
     */
    data object Chat : View

    /**
     * No page of its own, and never shown: the commands with "/" in the message field of the open [View.Chat], beside
     * it and with the number of its page. See [CommandsFacts].
     */
    data object Commands : View

    /**
     * One step of the work in the open chat, as a sheet over it. Which one, [Kind.Open] says. It stays open under a
     * [View.Document], and is closed when the chat is shown again.
     */
    data object Step : View

    /**
     * The search in the open chat. [Kind.Open] opens it. When a hit was tapped, the [View.Chat] lies over it, and
     * [showing][Kind.Show] the search again brings it back with its words and its hits. It's closed when the chat is
     * shown from here, when the person goes back to the newest messages, and when the chat is left.
     */
    data object Search : View

    /**
     * What may be done without asking, on all computers. In which form, [Kind.Open] says, and then the inputs on the
     * page. When it's only [shown][Kind.Show], it begins with who has something.
     *
     * It's read and kept up to date only while it's shown.
     */
    data object Permissions : View

    /**
     * The sheet that lies over another app from which something is shared: to whom it can go, see [ShareFacts]. It's
     * there without a network, from what the computers have said last.
     *
     * To be [shown][Kind.Show] when the sheet opens and again after each letter of the search. From then on a page is
     * shown again as with every other one, so whoever goes back to a question or an approval opens it anew.
     */
    data class Share(
        /** What stands in the search. Empty finds all. */
        val query: String,
    ) : View

    /** No page of its own, and never shown: the fields for messages that are on the screen, see [FieldsFacts]. */
    data object Fields : View

    /**
     * No page of its own, and never shown: the call with a Fonso that is there, and who can be called, see
     * [CallsFacts]. It comes whatever page is shown, because a call goes on under each of them.
     */
    data object Calls : View

    /**
     * No page of its own, and never shown: the Fonsos that stand in Android's own share sheet. They come only when they
     * are others than before, at most four, and none as soon as the phone has left its account.
     */
    data object Shortcuts : View

    /**
     * The record of what the app has done, to look at and to share, see [RecordFacts]. It's read each time that it's
     * shown, and doesn't change until then. It's there also while nothing else can be opened.
     */
    data object Record : View

    /**
     * What the app keeps on the phone and how much room that takes, see [StorageFacts]. It's counted when the page is
     * shown and after each [Kind.Clear], and each number comes as soon as it's known.
     */
    data object Storage : View

    /**
     * The page of the feature with this name. It's never [shown][Kind.Show]: [Kind.Feature] opens and closes it, beside
     * the page that is shown here.
     */
    data class Feature(val feature: String) : View
}

/** Something that has happened to the app or the phone. */
internal sealed interface Signal {
    /**
     * The app is in front now, and these are the tags of its notifications that are on the screen. The core says with
     * [Given.TakeAway] which of them are over.
     */
    data class Front(val onScreen: List<String>) : Signal

    /** The app has left the front. */
    data object Back : Signal

    /**
     * The network that the phone is in now, whole, or `null` when it has none at all. To be said after each change and
     * at each return to the front. One that is the same as before leads to nothing, so Kotlin needn't compare.
     */
    data class Network(val network: PhoneNetwork?) : Signal

    /**
     * Whether Android calls the network metered. To be said after each start of a core, and before [Signal.Network]
     * when it's another network. Until it's said, the network counts as metered.
     *
     * On such a network nothing is read that nobody has asked for.
     */
    data class Metered(val isMetered: Boolean) : Signal

    /** Somebody has changed the phone's time of day. Nothing else says so, and the pages compare moments with it. */
    data object TimeChanged : Signal

    /** The language marker from the app's own resource table, not the phone's language setting. */
    data class AppLanguage(
        /** A language tag such as `en` or `zh-Hans`. */
        val code: String,
    ) : Signal

    /**
     * Whether Android lets the app connect to devices in the network at home. To be said after each start of a core and
     * whenever the person has decided about it. Until it's said, it counts as allowed.
     *
     * It changes only what the page says when a computer couldn't be reached at a pairing.
     */
    data class LocalNetwork(val isAllowed: Boolean) : Signal

    /**
     * How alerts stand. **To be said after each start of a core, after each [Signal.Front], and when Google gives the
     * app a new address,** also when nothing has changed: each of them is an occasion to tell the account's service,
     * and it heals what was lost there. Until it's said, no computer is asked for its keys, and nobody is told an
     * address.
     */
    data class Alerts(val how: AlertsAre) : Signal

    /** An alert of the account itself has come, whether or not it was shown. */
    data object AccountAlert : Signal

    /** An alert that another device has added a computer has come, whether or not it was shown. */
    data object AdditionAlert : Signal

    /**
     * An alert about answers to notes has come for this review, whether or not it was shown. If its document is open,
     * the answers are read at once. To open it from the alert, use [Kind.Open] with [OpenNotes.Review].
     */
    data class ReviewAlert(val review: ReviewId) : Signal

    /**
     * Android takes back the time that it has given for [Kind.SendWhatWaits]. The command has its reply at once. A
     * message that is just leaving keeps its line, and the next job or the next start finds out what became of it.
     */
    data object WorkEnds : Signal

    /** The phone is short of memory. */
    data object LowMemory : Signal

    /**
     * The phone's screen lock has closed. What the person has allowed behind a check of themselves, and what hasn't
     * left yet, doesn't leave any more.
     */
    data object Locked : Signal

    /**
     * The phone's screen lock is open. **Only this ends a [Signal.Locked]:** until it's said, each computer is told
     * that the phone lies locked somewhere, also while the app is in front, because a call can lie over a closed lock.
     *
     * To be said in two cases, each of which finds what the other one misses:
     *
     * - when Android tells that the person is there (`ACTION_USER_PRESENT`);
     * - whenever a screen of the app is started or resumed and `KeyguardManager.isKeyguardLocked` is `false`. `Locked`
     *   comes as soon as the display is dark. When the person lights it again before the lock has closed, they unlock
     *   nothing, and Android tells nothing.
     *
     * Saying it again does nothing.
     */
    data object Unlocked : Signal

    /** The pictures have other sizes from now on, because the person has changed the size of what is on the display. */
    data class Sizes(val sizes: io.cortexkit.alfonso.bridge.Sizes) : Signal

    /**
     * A row names this file, and it isn't there or isn't a whole picture. The core checks the file itself, so it does
     * no harm to say it once for each view that shows the picture. The row changes as soon as it's known, and once more
     * when the picture is drawn again.
     */
    data class PictureGone(val file: String) : Signal

    /**
     * The same for a file in the folder of documents: one that the page of a document or the place of a small picture
     * names.
     */
    data class DocumentGone(val name: String) : Signal

    /** Android says something about a call. */
    data class Call(val report: CallReport) : Signal
}

/** How alerts stand on this phone. */
sealed interface AlertsAre {
    /** They can come, and Google finds this app here. */
    data class Address(val address: PushAddress) : AlertsAre

    /**
     * The person doesn't allow notifications, or has switched off both groups that wait for an answer: Asks and
     * Approvals.
     */
    data object NotAllowed : AlertsAre

    /** The phone has no Google services, or this build of the app has no address there. */
    data object NotAvailable : AlertsAre
}

/**
 * Where Google finds this app: its Firebase Installation ID, as Google gives it. Whoever has it and the right to send
 * could reach this phone, so it isn't in any record.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class PushAddress(val text: String) {
    override fun toString() = "PushAddress(..)"
}

/** The network that new connections of the app use, also when it doesn't reach the internet. */
internal data class PhoneNetwork(
    /**
     * Android's numbers for this network and, when it's a VPN, for the ones below it. A network that was left and
     * joined again has another number, also when the phone gets the same addresses in it.
     */
    val connections: Set<Long>,
    /** The phone's own addresses in these networks, those of a VPN and of Tailscale included, in any order. */
    val addresses: List<PhoneAddress>,
    /**
     * What `ConnectivityManager.getDefaultProxy()` says, asked after the news about the network and not in its
     * callback. **`null` says that there is no proxy.** Nothing goes to the internet before the first network was told,
     * so a phone that can't say it yet says nothing at all.
     */
    val proxy: PhoneProxy?,
)

/**
 * The proxy over which everything to the internet has to go, as Android's `ProxyInfo` says it. For a script that
 * chooses one, that is Android's own small helper on this phone.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PhoneProxy(
    /** Its name or its address. */
    val host: String,
    /**
     * Its port. 0 for one that Android gives no port for, as it does while its helper is starting. Such a proxy can't
     * be used, and the word before it goes on counting.
     */
    val port: Long,
    /** For whom it isn't, in Android's own form: `intranet.example`, `*.intranet.example`, `10.*`. */
    val exceptions: List<String>,
) {
    override fun toString() = "PhoneProxy(..)"
}

/**
 * One address of the phone.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
internal data class PhoneAddress(
    /** The address. */
    val address: Bytes,
    /** How many of its first bits name the network. */
    val prefix: Long,
) {
    override fun toString() = "PhoneAddress(..)"
}

/**
 * Something that the person has done, or an answer of Android.
 *
 * A command gets one [Reply] unless its kind says otherwise. A command still waiting for a reply when its core ends is
 * given to the next core with `again` set.
 */
internal data class Command(
    /** Its number. */
    val id: Long,
    /** An earlier core has got it, too, and hasn't replied. */
    val again: Boolean,
    /** The computer of the row that the person has touched, for a command about something of one computer. */
    val computer: ComputerKey?,
    /**
     * The revision of the page that the person saw. Only where the answer depends on what they saw. Such a command
     * never runs when it's given again, because the page may be another one by now.
     */
    val seenRevision: Long?,
    /** What to do. */
    val kind: Kind,
)

/**
 * What a command does.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed class Kind {
    /** The person looks at this page now. A question, an approval or a card that was open is closed with it. */
    data class Show(val view: View) : Kind() {
        override fun toString() = "Show(..)"
    }

    /** Ask an existing link to try reaching this computer now. */
    data object CheckComputer : Kind()

    /**
     * The person opens the page of a question, an approval, a card or the permissions, and looks at it now. One that
     * was open is closed.
     *
     * It's done as soon as the core knows of it. The first batch of the page can come a moment later, when what was
     * half written has been read.
     */
    data class Open(val page: OpenPage) : Kind() {
        override fun toString() = "Open(..)"
    }

    /**
     * The person has done something on an open page: a letter, a choice, a tap.
     *
     * **It gets no reply. The page is the answer:** its next batch shows what has come of it, also "sending", "sent"
     * and "not done, because …". Don't give it to the next core. When a core has ended before it has read one, nothing
     * of it has happened, and the page comes back as it was saved.
     */
    data class OnPage(val page: Long, val input: PageInput) : Kind() {
        override fun toString() = "OnPage(..)"
    }

    /**
     * The person has done something on the page [View.Details] of this Fonso. It's done at once, and what comes of it
     * is on the page. Nothing happens if another page is shown by now.
     */
    data class OnDetails(val fonso: FonsoId, val what: io.cortexkit.alfonso.bridge.OnDetails) : Kind() {
        override fun toString() = "OnDetails(..)"
    }

    /**
     * The person has done something on the page [View.Room] of this room: they want older posts, follow a quote, or
     * have read up to a row. It's done at once, and what comes of it is on the page. Nothing happens if another page is
     * shown by now.
     *
     * What a computer has to do comes as something else: a [Kind.Post], or the [Kind.Tap]
     * [Tap.AgreeToPost][io.cortexkit.alfonso.bridge.changes.Tap.AgreeToPost]. Both name the computer of the page, see
     * [RoomPageFacts.computer].
     */
    data class OnRoom(val room: RoomId, val what: io.cortexkit.alfonso.bridge.OnRoom) : Kind() {
        override fun toString() = "OnRoom(..)"
    }

    /**
     * A tap that a [Command.computer] does something for. The reply comes at its end, up to two minutes later.
     *
     * Not for answering, dismissing or asking back about a question, and not for approvals. Those come from their pages
     * alone, which ask for a second tap and for the person, and are malformed here.
     *
     * For a tap on a row, [Command.seenRevision] names the revision of the page. If the row has changed since, nothing
     * is sent. On the page of a Fonso that counts for what waits there. A tap about the Fonso itself, whose page is
     * open, names none.
     */
    data class Tap(val tap: io.cortexkit.alfonso.bridge.changes.Tap) : Kind() {
        override fun toString() = "Tap(..)"
    }

    /** Something small that the [Command.computer] only has to hear some time. It's done at once. */
    data class Owe(val owed: Owed) : Kind() {
        override fun toString() = "Owe(..)"
    }

    /**
     * The person does something about new devices or the deletion of the account that belongs to no open card. It's
     * done at once, and what comes of it is on the page [View.Account].
     */
    data class Account(val what: OnAccount) : Kind() {
        override fun toString() = "Account(..)"
    }

    /** The person has read that a command from before the start may have run, see [AppFacts.untold]. */
    data class Told(val command: Long) : Kind() {
        override fun toString() = "Told(..)"
    }

    /** The person posts something in a room. */
    data class Post(val post: io.cortexkit.alfonso.bridge.Post) : Kind() {
        override fun toString() = "Post(..)"
    }

    /** The person sends a message to a Fonso. */
    data class Send(val message: ToFonso) : Kind() {
        override fun toString() = "Send(..)"
    }

    /**
     * The person does something with a message or a post that hasn't arrived for sure.
     *
     * **The reply to an [OnMessage.Edit] or a [OnMessage.Delete] can take hours,** when the message waits at its
     * computer: nobody may read that it has worked before that computer has said so. In the meantime
     * [Own.takingBack][io.cortexkit.alfonso.bridge.chat.Own.takingBack] says what is under way.
     *
     * **Also "Edit" and "Send again" for a refused message of another device,** when its row [offers][Person.offers]
     * them, by the row's [id][Person.id] and while its chat is open. The reply comes in the same way after the computer
     * has let go of the message. After [Refused.NotTakenBack] or [Refused.HasArrived] nothing has changed, and nothing
     * was sent. After an "Edit" that is done, the screen gives the second one, as for a message of this phone.
     */
    data class OnMessage(val message: MessageId, val what: io.cortexkit.alfonso.bridge.OnMessage) : Kind() {
        override fun toString() = "OnMessage(..)"
    }

    /** The person does something with the dock. */
    data class Dock(val command: DockCommand) : Kind() {
        override fun toString() = "Dock(..)"
    }

    /** The person has chosen the order of the bell. */
    data class BellOrder(val order: io.cortexkit.alfonso.bridge.BellOrder) : Kind() {
        override fun toString() = "BellOrder(..)"
    }

    /**
     * Delete what these rows of [View.Storage] are about: "Clear" with one row, and "Clear all" with all that [can be
     * cleared][StorageLine.canBeCleared]. The reply comes when it's done and the page has the new numbers. What is on
     * the screen at that moment stays, and so do keys, pairings, everything that the person has written, and all that
     * waits to be sent: [StorageRow.WaitingToSend] among them makes the command a [Refused.Malformed].
     */
    data class Clear(val rows: List<StorageRow>) : Kind() {
        override fun toString() = "Clear(..)"
    }

    /**
     * Something about the page of the record with this number. A number that isn't that of the open page is
     * [Refused.Gone].
     */
    data class OnRecord(val page: Long, val what: io.cortexkit.alfonso.bridge.OnRecord) : Kind() {
        override fun toString() = "OnRecord(..)"
    }

    /**
     * "Alert me when it isn't answering", for one [Command.computer]. The reply comes when it's on the storage, and the
     * bell and [PairedRow.alerts] change at that same moment. [Refused.NotPaired] for a computer that isn't paired.
     * When the same computer is paired once more the choice stays, and it goes when the computer is removed.
     */
    data class AlertsOf(val isOn: Boolean) : Kind() {
        override fun toString() = "AlertsOf(..)"
    }

    /**
     * The words of a field that weren't sent yet, after each pause in typing. Empty words delete the draft, unless it
     * has files or answers a post. It names the [Command.computer] where the Fonso or the room is.
     *
     * **[Refused.Changed] when the core has changed the words of the field since the screen has read them.** Nothing is
     * written then, and the screen reads the field anew with [Kind.ReadDraft], as it does when [View.Fields] names a
     * higher edition than its own.
     */
    data class Draft(
        /** The field. */
        val field: Field,
        /** The words. */
        val text: String,
        /**
         * The edition of the words that the screen has read last, from an [InField]. Typing doesn't change it. A field
         * that was never read has none, which is 0.
         */
        val edition: Long,
        /** Where the cursor is, in UTF-16 units, or `null` when the person isn't in the field. */
        val cursor: Long?,
        /**
         * For a room: the number of the post that is answered. It's here from the tap on "Reply" on, and `null` again
         * after the cross above the field. **Save the draft at once after both,** because the page of the room says
         * only after that what stands above the field. An answer is kept also without words.
         *
         * It and [Kind.Draft.urgent] count for nothing in the field of a Fonso.
         */
        val answers: Long?,
        /** For a room: the switch "Urgent" is on. It's kept as long as there are words. */
        val urgent: Boolean,
    ) : Kind() {
        override fun toString() = "Draft(..)"
    }

    /**
     * The person has attached a file to the message in a field, and it lies in [Config.filesFolder] as a whole. It
     * stands behind those that are there. It names the [Command.computer] where the Fonso is, as a [Kind.Draft] does.
     *
     * **In the chat of a Fonso, or beside an answer or a question back.** A room takes no files, so there it's
     * malformed.
     *
     * Beside an answer it names no computer, and the question's page has to be open. It's [Refused.Photo] when it may
     * not stand there. The reply comes when the photo is on the storage together with what is half written, and until
     * then no tap sends anything without it.
     */
    data class AddFile(
        /** The field. */
        val field: FileField,
        /** The file. Its id is a new one that no other file has ever had. */
        val file: File,
    ) : Kind() {
        override fun toString() = "AddFile(..)"
    }

    /**
     * The person takes a file out of a field again. The file is deleted. Beside an answer that is on its way, it's
     * [Refused.NotNow].
     */
    data class RemoveFile(
        /** The field. */
        val field: FileField,
        /** The file. */
        val file: FileId,
    ) : Kind() {
        override fun toString() = "RemoveFile(..)"
    }

    /**
     * Another app has shared a file, and it lies in [Config.filesFolder] as a whole. It stands behind those that the
     * share has already. **A name may be empty,** and then it gets one.
     *
     * What was staged and not sent is deleted a day later, at the next start.
     */
    data class Stage(
        /** The share. */
        val staged: Long,
        /** The file. Its id is a new one that no other file has ever had. */
        val file: File,
    ) : Kind() {
        override fun toString() = "Stage(..)"
    }

    /**
     * The person has cancelled the sheet: everything that was staged for it is deleted. A share that was sent stays.
     */
    data class Unstage(
        /** The share. */
        val staged: Long,
    ) : Kind() {
        override fun toString() = "Unstage(..)"
    }

    /**
     * Read what stands in a share, when Android has brought its window back, and to be said to each new core while the
     * sheet is open, after its page is [shown][Kind.Show]. The answer is an [End.Staged]. If it was sent already,
     * [View.Share] shows from now on what became of it.
     */
    data class ReadStaged(
        /** The share. */
        val staged: Long,
    ) : Kind() {
        override fun toString() = "ReadStaged(..)"
    }

    /**
     * The person has tapped "Send" in the sheet. [End.Done] says that **all** messages are on the disk; any other end,
     * that none is, and that the share is as it was. What becomes of each target then stands in [ShareFacts.sent].
     *
     * **A share is sent once.** The same number a second time is answered with [End.Done] and sends nothing, whatever
     * it says by then, because the app may have ended before the person has seen the answer to the first one.
     */
    data class Share(val share: ToShare) : Kind() {
        override fun toString() = "Share(..)"
    }

    /**
     * Read what stands in a field, when it's opened and after an [OnMessage.Edit]. The answer is an [End.Draft].
     *
     * Save what was just typed there with a [Kind.Draft] first. Everything happens in the order in which it's given.
     */
    data class ReadDraft(val field: Field) : Kind() {
        override fun toString() = "ReadDraft(..)"
    }

    /**
     * The person says something into a field, or the recorder has something to say. What comes of it stands in
     * [View.Fields].
     */
    data class Voice(val what: OnVoice) : Kind() {
        override fun toString() = "Voice(..)"
    }

    /** The person does something about the call with this number. */
    data class Call(val call: CallNumber, val what: OnCall) : Kind() {
        override fun toString() = "Call(..)"
    }

    /** The person has read what was lost, see [AppFacts.lost] and [AppFacts.signedOut]. */
    data object ForgetLost : Kind()

    /**
     * The person signs in, pairs a computer, or goes on with it, see [AppFacts.joining]. It's done at once, and what
     * comes of it is on the page. **It can hold secrets: keep it out of every record.**
     */
    data class Joining(val what: OnJoining) : Kind() {
        override fun toString() = "Joining(..)"
    }

    /**
     * Open, refresh or close the phone's sign-out sheet, or take its numbered local sign-out offer. "Sign in again"
     * opens the same sheet.
     *
     * Given to the next core, a [OnLeaving.Yes] and an [OnLeaving.Anyway] are only an [OnLeaving.Ask] again: the person
     * decides about what is true then.
     */
    data class Leave(val step: OnLeaving) : Kind() {
        override fun toString() = "Leave(..)"
    }

    /** Confirm only the phone removal shown by this review. A press repeated to a new core only opens the sheet. */
    data class RemovePhone(val review: Long) : Kind() {
        override fun toString() = "RemovePhone(..)"
    }

    /**
     * The same for removing one [Command.computer] from the phone. The reply to [OnLeaving.Yes] comes when it's on the
     * storage; it's [Refused.Changed] when the page names something more now.
     */
    data class Unpair(val step: OnLeaving) : Kind() {
        override fun toString() = "Unpair(..)"
    }

    /**
     * The person does something about removing a computer from their account, or about a list of the keys that one had,
     * see [AppFacts.removal]. **Never give it to the next core:** it names what the last one had shown.
     */
    data class Removing(val onRemoval: OnRemoval) : Kind() {
        override fun toString() = "Removing(..)"
    }

    /** An input to the add-computer sheet. It can contain a code: never record or replay it. */
    data class Adding(val onAdding: OnAdding) : Kind() {
        override fun toString() = "Adding(..)"
    }

    /** Something about the page of a feature. */
    data class Feature(val what: OnFeature) : Kind() {
        override fun toString() = "Feature(..)"
    }

    /** "Try again", after the storage or the keys couldn't be opened. */
    data object KeysAgain : Kind()

    /**
     * Android has started a job for what waits, see [AppFacts.waits]. The core connects to the computers of that whose
     * time has come, lets out what waits, and closes the connections. **Nothing else leaves in it:** a tap, a yes and a
     * signature are over for the person, who has long looked away.
     *
     * The reply is [End.Done]: when nothing waits any more that could go now, when nobody can be reached (after 40
     * seconds), after four minutes, after [Signal.WorkEnds], and at once when the app is in front, shows a demo, isn't
     * signed in, or can't be opened. **It comes behind the page that says what still waits.** Whether the job has to
     * run again is what that page says, and nothing else.
     *
     * A core that gets it as one that an earlier core has had already replies [End.NotSent] and does nothing: the job
     * was over with that core. So whoever waits for the end hears of it, too.
     */
    data object SendWhatWaits : Kind()

    /** An answer to a [Question]. */
    internal data class Answer(val question: Long, val answer: io.cortexkit.alfonso.bridge.Answer) : Kind() {
        override fun toString() = "Answer(..)"
    }

    /**
     * It couldn't be read. Whoever turns bytes into commands sends this with the id that could still be read, so that
     * even such a command is refused by name.
     */
    internal data object Malformed : Kind()

    /**
     * How the open pages fit in the window. Send at the start of each core and whenever it changes. It is not saved and
     * gets no reply.
     */
    data class Layout(val layout: io.cortexkit.alfonso.bridge.Layout) : Kind() {
        override fun toString() = "Layout(..)"
    }

    /** What Android knows about how the phone should word its pages. This does not change what an approval can do. */
    data class PhoneSpeech(val phoneSpeech: io.cortexkit.alfonso.bridge.PhoneSpeech) : Kind() {
        override fun toString() = "PhoneSpeech(..)"
    }

    /**
     * Send only the words and note the person chose to report. This is not a tap on a live row: send it without a
     * computer or page revision. Never give it to the next core.
     */
    data class ReportContent(val contentReport: ContentReport) : Kind() {
        override fun toString() = "ReportContent(..)"
    }
}

/**
 * A report the person has explicitly submitted. It must not be written to the record or to restart storage.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ContentReport(
    /** A fresh 16-byte random identifier encoded as 32 lowercase hexadecimal characters. */
    val id: String,
    /** The reason the person selected. */
    val reason: ReportReason,
    /** The selected text exactly as it is to be sent, at most 2,000 Unicode code points and not blank. */
    val words: String,
    /** The optional explanation exactly as entered, at most 1,000 Unicode code points. Empty if none was entered. */
    val note: String,
) {
    override fun toString() = "ContentReport(..)"
}

/** Why the person chose to report the selected text. */
enum class ReportReason {
    /** Sexual content. */
    Sexual,

    /** Hateful content. */
    Hate,

    /** Violent content. */
    Violence,

    /** Illegal content. */
    Illegal,

    /** Deceptive content. */
    Deceptive,

    /** None of the other reasons fit. */
    Other,
}

/** The service's answer, without any text from it. */
enum class ReportStatus {
    /** The service acknowledged the report. */
    Sent,

    /** The service refused a report with a retry delay of at least one hour. */
    Limited,

    /** The service is temporarily unavailable or refused a report with no long retry delay. */
    Later,

    /** The report was not allowed locally, was refused by the service, or was not acknowledged. */
    Failed,
}

/** Device information used only when writing app sentences. */
data class PhoneSpeech(
    /** How Android checks the person, if it has said so. */
    val check: ApprovalCheck?,
)

/** What Android uses in a prompt, for wording only. */
enum class ApprovalCheck {
    /** A fingerprint. */
    Fingerprint,

    /** A face scan. */
    Face,

    /** The phone's screen lock. */
    ScreenLock,
}

/** How many pages the window can show together. */
sealed interface Layout {
    /** One page at a time. */
    data object One : Layout

    /** The board and chat can stand beside each other. */
    data class Desk(
        /** The chat field has the cursor, or the person touched or scrolled the chat in the last two minutes. */
        val atChat: Boolean,
    ) : Layout
}

/** A field that a file stands beside. */
sealed interface FileField {
    /** A message that isn't sent yet. */
    data class Draft(val field: Field) : FileField

    /** The answer to a question, or the question back about it. */
    data class Question(val question: QuestionId, val of: PhotosOf) : FileField
}

/**
 * What Android has answered.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
internal sealed interface Answer {
    /** The key, unwrapped or wrapped as it was asked for. It's wiped from memory when it's dropped. */
    data class Key(val key: Bytes) : Answer {
        override fun toString() = "Key(..)"
    }

    /** It didn't work this time. */
    data object Failed : Answer

    /**
     * Android doesn't have its own key any more, so what was wrapped with it can never be opened again. Only to be said
     * when Android says exactly this: the person has to sign in again after it.
     */
    data object Gone : Answer

    /** How the check of the person has ended. */
    data class Checked(val checked: io.cortexkit.alfonso.bridge.approval.Checked) : Answer {
        override fun toString() = "Checked(..)"
    }

    /** What has come of [Ask.SignIn]. */
    data class SignIn(val answer: AndroidAnswer) : Answer {
        override fun toString() = "SignIn(..)"
    }

    /**
     * A signature or the certificates of a new key. [Answer.Failed] or [Answer.Gone] when there is none; then
     * everything goes on without the proof.
     */
    data class Proof(val answer: ProofAnswer) : Answer {
        override fun toString() = "Proof(..)"
    }

    /** The key isn't there any more. Also to be said when there was none with this name. */
    data object Deleted : Answer

    /**
     * The smaller photo, whole and **under another name in the folder** than the one that it was made of, with the same
     * id. `null` when it can't be made smaller, and then it goes as it is.
     */
    data class Smaller(val file: File?) : Answer {
        override fun toString() = "Smaller(..)"
    }

    /**
     * What there is of the approval key, for [Ask.LookAtApprovalKey] and [Ask.ApprovalKey], or the key that was made
     * for [Ask.TapKey].
     */
    data class ApprovalKey(val key: ApprovalKeyIs) : Answer {
        override fun toString() = "ApprovalKey(..)"
    }

    /**
     * The signature of the approval key, in the binary form in which Android gives it (DER). For [Ask.SignApproval], as
     * the two below, and for [Ask.SignByTap].
     */
    data class Signed(val signature: Bytes) : Answer {
        override fun toString() = "Signed(..)"
    }

    /** The person has closed Android's prompt. When the key can't be used any more, it's [Answer.Gone]. */
    data object Cancelled : Answer

    /** How the page has ended that [Ask.ForAFeature] has asked for. */
    data class ForAFeature(val end: AndroidEnd) : Answer {
        override fun toString() = "ForAFeature(..)"
    }
}

/**
 * What Android says about the approval key.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface ApprovalKeyIs {
    /** It's there and can be used. */
    data class There(
        /** Its public half as Android encodes it: `PublicKey.getEncoded()`, which is X.509. */
        val key: Bytes,
        /**
         * Its certificates in Android's order, the key's own first, as `KeyStore.getCertificateChain` gives them.
         * They're there as long as the key is, so also for one that was made long ago. Not a byte of them may be
         * changed.
         */
        val chain: List<Bytes>,
    ) : ApprovalKeyIs {
        override fun toString() = "There(..)"
    }

    /** There's none, or it can't be used any more because the person has changed the phone's lock. */
    data object Missing : ApprovalKeyIs

    /** There is no screen lock, so the phone cannot make or use the key. */
    data object NoScreenLock : ApprovalKeyIs

    /** Android 10 has a screen lock but no fingerprint or face is enrolled. */
    data object NoFinger : ApprovalKeyIs

    /** Android 10 has a screen lock but no sensor for the check. */
    data object NoSensor : ApprovalKeyIs
}

/** Something that only Android can do. The answer is a [Kind.Answer] with the same number. */
internal data class Question(
    /** Its number. */
    val number: Long,
    /** What to do. */
    val ask: Ask,
)

/**
 * What Android has to do.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
internal sealed interface Ask {
    /** Open the key of the store with the key that never leaves Android. */
    data class UnwrapKeys(val wrapped: Bytes) : Ask {
        override fun toString() = "UnwrapKeys(..)"
    }

    /** Wrap a new key for the store, or for the file of the alerts. Both with the same key of Android's. */
    data class WrapKey(val key: Bytes) : Ask {
        override fun toString() = "WrapKey(..)"
    }

    /**
     * Find out whether it's the person: by a fingerprint, a face or the screen lock. They take as long as they like.
     * The words for Android's page are those that the person has on the screen. [Given.TakeBack] closes it.
     */
    data class Check(
        /** The check the page has asked for. */
        val check: io.cortexkit.alfonso.bridge.approval.Check,
        /** The title and second line to show in Android's prompt. */
        val words: CheckWords,
    ) : Ask {
        override fun toString() = "Check(..)"
    }

    /** The same for something on the open page of a feature, with what it's for. The app has a sentence for each. */
    data class CheckFor(val checkFor: io.cortexkit.alfonso.bridge.CheckFor) : Ask {
        override fun toString() = "CheckFor(..)"
    }

    /** Check the person for an addition without using the account's signing key. */
    data class CheckAdding(val addingPrompt: AddingPrompt) : Ask {
        override fun toString() = "CheckAdding(..)"
    }

    /**
     * Open one of Android's own pages for the open page of a feature: a passkey, a new file, or a file that the person
     * chooses. The answer is an [Answer.ForAFeature].
     *
     * **It's the one question that wants its answer also after [Given.TakeBack].** That only closes the page, and
     * somebody may have made a passkey or written the file a moment before. So say what really happened, and
     * [AndroidEnd.Cancelled] only when nothing did. The bytes in both directions are secret: they're overwritten after
     * use, and stand in no log.
     */
    data class ForAFeature(val what: AskAndroid) : Ask {
        override fun toString() = "ForAFeature(..)"
    }

    /**
     * The same check before a command runs in a chat that costs something or can't be undone. It has the command's
     * title in the words of its service; the preview stands behind Android's page. The answer is an [Answer.Checked],
     * too, and [Given.TakeBack] closes it.
     */
    data class CheckToRun(val title: String) : Ask {
        override fun toString() = "CheckToRun(..)"
    }

    /**
     * Sign in with a passkey or with Google, or open the browser. Each is a page over the app, at the person's pace.
     * The answer is [Answer.SignIn].
     *
     * **The browser's own way back is a command of its own,** [OnJoining.Returned], because it may come to a new
     * process. The question gets an answer only when the browser can't be opened or the person has come back without
     * it. When the return address has arrived, [Given.TakeBack] ends the question.
     */
    data class SignIn(val ask: io.cortexkit.alfonso.bridge.join.Ask) : Ask {
        override fun toString() = "SignIn(..)"
    }

    /**
     * Make a new key in Android's Keystore that proves to a computer that this is the genuine app. The answer is a
     * [ProofAnswer.Chain]. **Answer in any case, also late:** the pairing waits 15 seconds, and a key that comes too
     * late is deleted again only when somebody hears of it.
     */
    data class NewProofKey(
        /** Its name. Should there be one with it already, it's replaced. */
        val key: String,
        /** The attestation challenge, unchanged. */
        val challenge: Bytes,
    ) : Ask {
        override fun toString() = "NewProofKey(..)"
    }

    /**
     * Sign with such a key, `SHA256withECDSA`. The answer is a [ProofAnswer.Signature]. A new session waits two seconds
     * for it.
     */
    data class Sign(
        /** The name of the key. */
        val key: String,
        /** What has to be signed. */
        val challenge: Bytes,
    ) : Ask {
        override fun toString() = "Sign(..)"
    }

    /**
     * Delete such a key. Nobody needs it any more. The answer is [Answer.Deleted]; after any other one, the same is
     * asked again some time later. **Never delete a key that isn't named here or in [Given.DeleteTheOld].**
     */
    data class DeleteKey(val key: String) : Ask {
        override fun toString() = "DeleteKey(..)"
    }

    /**
     * Say whether the approval key with this name is there and can be used, **without a prompt.** The answer is an
     * [Answer.ApprovalKey]. When Android can't say it, [Answer.Failed].
     */
    data class LookAtApprovalKey(val key: String) : Ask {
        override fun toString() = "LookAtApprovalKey(..)"
    }

    /**
     * Make the approval key with this name **if there's none yet that can be used,** and say its public half and its
     * certificates. It's a key on P-256 that never leaves Android and signs only after a check of the person, one check
     * for each signature. The answer is the same. Nobody sees anything of it, and it can take seconds on a cheap phone:
     * never do it on the main thread.
     *
     * The name is another one for each account that the phone has belonged to. Never keep it as a constant.
     */
    data class ApprovalKey(
        /** The name of the key. */
        val key: String,
        /**
         * The attestation challenge, unchanged. Android writes it into the certificate when it makes the key, and never
         * later. It's the same each time for this name, and with another one no computer would take the key.
         */
        val challenge: Bytes,
    ) : Ask {
        override fun toString() = "ApprovalKey(..)"
    }

    /**
     * Show Android's prompt and sign with the approval key, `SHA256withECDSA`. The approval page supplies prompt
     * wording from what is signed and the app's computer names; other prompts use fixed app sentences. The answer is
     * [Answer.Signed], [Answer.Cancelled], [Answer.Gone] when the key can't be used any more, or [Answer.Failed]. The
     * person takes as long as they like, and [Given.TakeBack] closes the prompt.
     */
    data class SignApproval(
        /** The name of the key. */
        val key: String,
        /** What the prompt is for. */
        val what: Prompt,
        /** The wording of a signed approval card, if it supplied the request. */
        val words: CheckWords?,
        /** What has to be signed, unchanged. */
        val message: Bytes,
    ) : Ask {
        override fun toString() = "SignApproval(..)"
    }

    /**
     * Make a second key on P-256 with this name that signs **without asking the person,** and say its public half and
     * its certificates. It signs everyday approvals after a tap. **Always make a new one,** also when there's one with
     * this name: that one is replaced. The answer is an [Answer.ApprovalKey]. Nobody sees anything of it, and a slow
     * answer only means that the finger is asked for once more.
     */
    data class TapKey(
        /** The name of the key. */
        val key: String,
        /** The attestation challenge, unchanged. */
        val challenge: Bytes,
    ) : Ask {
        override fun toString() = "TapKey(..)"
    }

    /**
     * Sign with that key, `SHA256withECDSA`, **without a prompt.** The answer is [Answer.Signed], [Answer.Gone] when
     * the key can't be used any more, or [Answer.Failed]. Mostly the person has tapped and waits for it. It also comes
     * once right after [Ask.TapKey], when nobody has tapped anything: the new key shows with it that this phone has it.
     */
    data class SignByTap(
        /** The name of the key. */
        val key: String,
        /** What has to be signed, unchanged. */
        val message: Bytes,
    ) : Ask {
        override fun toString() = "SignByTap(..)"
    }

    /**
     * Make a smaller one of a photo, because the model of its Fonso takes no larger one. The answer is an
     * [Answer.Smaller]. The message waits five minutes for it, and then the photo goes as it is. Leave the old file
     * where it is.
     */
    data class MakeSmaller(val photo: SmallerPhoto) : Ask {
        override fun toString() = "MakeSmaller(..)"
    }
}

/** A photo that has to be made smaller. */
data class SmallerPhoto(
    /** The photo as it is now. */
    val file: File,
    /** The new one has at most so many bytes. */
    val maxBytes: Long?,
    /** Its longest side has at most so many pixels. */
    val maxSide: Long?,
)

/** What a signature of the approval key is for. Android's prompt has a sentence of the app for each. */
sealed interface Prompt {
    /**
     * Something about the account's devices, with fixed wording. A device's own name could otherwise misrepresent what
     * the person is approving.
     */
    data class Account(val what: PromptFor) : Prompt

    /** The addition is the exception: the remote name is quoted only in the question. */
    data class Adding(val addingPrompt: AddingPrompt) : Prompt

    /**
     * The yes to a card of this kind. What it allows stands on the page behind the prompt. A card takes one prompt,
     * whatever it asks for.
     */
    data class Card(val kind: CardPrompt) : Prompt

    /** Something that a feature wants signed, on its open page. */
    data class Feature(val sentence: Sentence) : Prompt
}

/** The kinds of cards whose yes is a signature. */
enum class CardPrompt {
    /** A permission. */
    Permission,

    /** A Fonso wants to use saved keys, `sudo` or SSH. */
    SavedKey,

    /** The settings of the computer change. */
    Settings,

    /** An automation is installed. */
    Automation,

    /** A program wants into the vault. */
    VaultAccess,
}

/** The answer to a command. */
internal data class Reply(
    /** The command. */
    val id: Long,
    /** What became of it. */
    val end: End,
)

/** What became of a command. */
sealed interface End {
    /** It's done, and what has to outlast the app is on the storage. */
    data object Done : End

    /**
     * A tap is done, and there's something to say about it. Never
     * [Done.Plain][io.cortexkit.alfonso.bridge.changes.Done.Plain].
     */
    data class Did(val done: io.cortexkit.alfonso.bridge.changes.Done) : End

    /** What stands in the field, the answer to [Kind.ReadDraft]. */
    data class Draft(val draft: InField) : End

    /** What stands in a share, the answer to [Kind.ReadStaged]. */
    data class Staged(val share: InShare) : End

    /** A piece of the record, the answer to [OnRecord.Piece]. */
    data class RecordPiece(val text: String) : End

    /**
     * The file with the record is here, for another app. The answer to [OnRecord.Share]. It lies where the copies of
     * documents lie, see [CopyIs.There], and goes after a day.
     */
    data class Shared(val file: String) : End

    /** It wasn't done. */
    data class Refused(val why: io.cortexkit.alfonso.bridge.Refused) : End

    /** Surely nothing has happened. The person may try again. */
    data object NotSent : End

    /**
     * Surely nothing has happened: the computer is being brought back from a backup and takes nothing until that's
     * done. The person may try again then.
     */
    data object Restoring : End

    /** Nobody can say whether a tap was done. The page of the thing shows how it is. */
    data class MaybeArrived(
        /** The computer was asked after the last try, and it wasn't done there. It could still be done later. */
        val looked: Boolean,
        /** A code or a word with which the computer has answered, and which doesn't settle it. */
        val word: String?,
    ) : End

    /** The end of an explicit content report, whether or not a request went out. */
    data class ContentReported(val reportStatus: ReportStatus) : End
}

/** Why a command was refused. The screens have the sentences. */
sealed interface Refused {
    /** It couldn't be read, or something in it is missing. That's a mistake in the app. */
    data object Malformed : Refused

    /** The phone's storage is full. */
    data object StorageFull : Refused

    /** The storage has refused for another reason. */
    data object Storage : Refused

    /** The question that it answers isn't open any more. */
    data object TooLate : Refused

    /**
     * The row isn't what the person saw any more, so nothing was sent. They decide again. The same when the core has
     * changed the words of a field: nothing was saved or sent, and the screen reads the field anew.
     */
    data object Changed : Refused

    /** Its computer isn't paired. */
    data object NotPaired : Refused

    /**
     * The Fonso that it's about is moving to another computer, and that has taken longer than anybody waits. Nothing
     * was sent.
     */
    data object Moving : Refused

    /** The Fonso that it's about runs on a computer now that this phone isn't paired with. Nothing was sent. */
    data object MovedAway : Refused

    /** Its photos couldn't be brought to the computer, so nothing was sent. */
    data object WithoutPhotos : Refused

    /** The computer has said no, with this code. */
    data class Code(val code: String) : Refused

    /**
     * These files can't go in one message to this Fonso, or one of them isn't on the phone. Nothing was sent, and the
     * words and the files are still in the field.
     */
    data class Files(val why: FileTrouble) : Refused

    /** This photo can't stand beside the answer or the question back, or no more can. */
    data class Photo(val why: NoPhoto) : Refused

    /**
     * The words are too long for one message: more than 100,000 characters to a Fonso, or more than 16 KB in a room.
     * Nothing was sent, and they stay in the field. For a share it's what the other app has given together with the
     * note.
     */
    data object TooLong : Refused

    /** The chat message is larger than the computer takes as a JSON request. */
    data class MessageTooLong(val size: RequestTooLong) : Refused

    /**
     * The message or post doesn't offer this just now, for example because it has just left. Or the phone is being
     * taken off its account, and nothing new goes out.
     */
    data object NotNow : Refused

    /**
     * There's no such message or post any more. It has arrived, or another command has ended it. Also when nothing
     * waits any more behind a row of a feature in the bell.
     */
    data object Gone : Refused

    /**
     * To [OnMessage.Edit] and [OnMessage.Delete] of a message that waited at its computer: "The Fonso has it already."
     * Nothing has come into the field.
     */
    data object HasArrived : Refused

    /** To [OnVoice.Begin]: nothing is recorded, for this reason. */
    data class Voice(val why: NotBegun) : Refused

    /**
     * The same as [Refused.HasArrived], but it goes on waiting, as far as anybody knows. The person can try again when
     * it's offered.
     */
    data object NotTakenBack : Refused

    /** The computer could not recover the complete message. This retry did not send anything. */
    data object RetryIncomplete : Refused
}

/** What is new on a page. */
internal data class Batch(
    /** The page. */
    val view: View,
    /** Rises with each batch of the page in one core. */
    val revision: Long,
    /** The news. */
    val content: Content,
)

/** The content of a page, or what has changed in it. */
internal sealed interface Content {
    /** For [View.App]. Always whole. */
    data class App(val facts: AppFacts) : Content

    /** For [View.Home]. */
    data class Home(val rows: ListChange<HomeRow>, val facts: HomeFacts) : Content

    /** For [View.Bell]. */
    data class Bell(val rows: ListChange<NeedsRow>, val facts: BellFacts) : Content

    /** For [View.Filter]. */
    data class Filter(val news: FilterNews) : Content

    /** For [View.Fonso]. */
    data class Fonso(val news: FonsoNews) : Content

    /** For [View.Details]. */
    data class Details(val news: DetailsNews) : Content

    /** For [View.Rooms]. */
    data class Rooms(
        /** The rooms. */
        val rooms: ListChange<RoomLine>,
        /** What stands beside them. */
        val facts: RoomListFacts,
        /**
         * The person's posts that haven't arrived for sure. Always all of them, also of rooms that aren't in the list.
         * Those of one room stand in that room, too.
         */
        val posts: RoomsFacts,
    ) : Content

    /** For [View.Room]. */
    data class Room(val news: RoomNews) : Content

    /**
     * For [View.Room], too: what the links to files, artifacts and questions in its posts open now, for the posts that
     * were near ([OnRoom.Near]). It has only posts of which something is new, each with all of its links. **After a
     * whole batch of the room nothing counts any more that was said before,** and it's said again.
     */
    data class RoomLinks(val links: io.cortexkit.alfonso.bridge.RoomLinks) : Content

    /** For [View.Question], with the number that each input on this page gives back. Always whole. */
    data class Question(val number: Long, val page: Page) : Content

    /** For [View.Approval]. Always whole. */
    data class Approval(
        /** Each input on this page gives it back. */
        val number: Long,
        /**
         * The computer and the card, exactly as [Kind.Open] named them. It's always there: also while the card is being
         * read, when it's gone, and when it can't be read. **A screen draws only a page that was opened with its own
         * card.** There's a yes on it, and a page that comes late must not stand in the place of the next one, not even
         * for a moment.
         *
         * It never changes, while [Page.id][io.cortexkit.alfonso.bridge.approval.Page.id] names the card that is on the
         * page now: when somebody changes the settings once more, a newer card takes over the page.
         */
        val opened: ApprovalKey,
        /** The page. */
        val page: io.cortexkit.alfonso.bridge.approval.Page,
        /** The app's wording, separate from the page's facts and actions. */
        val words: Shown,
        /** How to allow this phone to use the vault, when the approval needs that first. */
        val vaultHold: VaultHoldWords?,
        /**
         * The face of the Fonso that asks, or for whose worker it is. It has nothing to do with the version of the
         * page, so a new face never refuses a tap.
         */
        val face: Face,
        /**
         * The text that has to be read before a yes. **It comes once for each opening,** together with the first page
         * that names its number, and again only when the page was lost. Keep it as long as the page names this number,
         * and drop it then, also from the screen. It's in memory only: no file, no log, no state that Android saves, no
         * clipboard.
         */
        val text: OpenedText?,
        /** The computer said that it no longer knows this phone when the app tried to answer. */
        val computerRefusesPhone: Boolean,
    ) : Content

    /** For [View.Notes]. The first one is whole, and later ones have only what is new. */
    data class Notes(val news: NotesNews) : Content

    /** For [View.Version]. Always whole. */
    data class Version(val page: VersionContent) : Content

    /** For [View.Document]. Only rows of its text come piece by piece, everything else is always there. */
    data class Document(val news: DocumentNews) : Content

    /** For [View.Account]. Always whole. */
    data class Account(val facts: AccountFacts) : Content

    /**
     * For [View.Chat], with the number that each input on this page gives back. It's a whole page when it [says
     * so][Batch.isNew], and else the steps that lead on from the last one. **A batch with another number than the page
     * on the screen belongs to a chat that was open before,** and nothing is done with it.
     */
    data class Chat(val number: Long, val batch: io.cortexkit.alfonso.bridge.chat.Batch) : Content

    /**
     * For [View.Chat], too: how the small pictures of rows look now, with the number of the page. It has only rows
     * whose pictures look different, each with all of its pictures. A row that was named by no [OnChat.Near] has empty
     * places, in the form that its files say.
     */
    data class ChatPictures(val number: Long, val rows: List<RowPictures>) : Content

    /**
     * For [View.Chat], too: how the Fonsos look that are named in the rows
     * ([Facts.fonsos][io.cortexkit.alfonso.bridge.chat.Facts.fonsos]), with the number of the page. It has all of them
     * each time, and comes when something in it is new, and once more after a whole page. One without a finished
     * picture has its color, if that is known, and the screen draws the quiet circle in its place.
     */
    data class ChatFaces(val number: Long, val faces: List<Pair<FonsoId, Face>>) : Content

    /**
     * For [View.Chat], too: what the links to files, artifacts and questions open now, with the number of the page. It
     * has only what is new or different, and names a link by what it leads to, wherever that stands in the chat.
     */
    data class ChatLinks(val number: Long, val links: io.cortexkit.alfonso.bridge.ChatLinks) : Content

    /**
     * For [View.Commands], with the number of the chat's page, which each [OnCommands] gives back. Always whole. As
     * long as none has come for a page, there's nothing to show. One with another number than the chat on the screen
     * belongs to a chat that was open before.
     */
    data class Commands(val number: Long, val facts: CommandsFacts) : Content

    /** For [View.Step]. Only the lines of its texts come piece by piece, everything else is always there. */
    data class Step(val news: StepNews) : Content

    /** For [View.Search]. Only its hits come piece by piece. */
    data class Search(val news: SearchNews) : Content

    /** For [View.Permissions], with the number that each input on this page gives back. Always whole. */
    data class Permissions(val number: Long, val facts: PermissionsFacts) : Content

    /** For [View.Share]. Always whole. */
    data class Share(val facts: ShareFacts) : Content

    /** For [View.Fields]. Always whole. */
    data class Fields(val facts: FieldsFacts) : Content

    /** For [View.Calls]. Always whole. */
    data class Calls(val facts: CallsFacts) : Content

    /**
     * For [View.Shortcuts]. Always whole. They take the place of all that Kotlin has given to Android, and an empty
     * list takes them away.
     */
    data class Shortcuts(val shortcuts: List<Shortcut>) : Content

    /** For [View.Record]. Always whole. */
    data class Record(val facts: RecordFacts) : Content

    /** For [View.Storage]. Always whole. */
    data class Storage(val facts: StorageFacts) : Content

    /** For [View.Feature]. Always whole. */
    data class Feature(
        /** The number of the page. When it isn't that of the page on the screen, nothing is done with it. */
        val number: Long,
        /**
         * The page has ended by itself. What stands in `page` then is its last word, if it has one. It's closed in the
         * core.
         */
        val isOver: Boolean,
    ) : Content
}

/** What `Cores::next_batch` returns. */
internal data class Next(
    /** What there is. */
    val given: Given,
    /**
     * When the work loop last ran, on `Time::awake`. When the newest one that the app has heard of is more than 40
     * seconds old while the app is in front, the loop hangs.
     */
    val loopRan: Long,
)

/** One thing for the app. */
internal sealed interface Given {
    /** A question to Android. It comes once. */
    data class Question(val question: io.cortexkit.alfonso.bridge.Question) : Given

    /**
     * The answer to this question isn't needed any more. Close what is on the screen for it. No answer is expected,
     * except for [Ask.ForAFeature].
     */
    data class TakeBack(val question: Long) : Given

    /** The answer to a command. */
    data class Reply(val reply: io.cortexkit.alfonso.bridge.Reply) : Given

    /** News of a page. */
    data class Batch(val batch: io.cortexkit.alfonso.bridge.Batch) : Given

    /**
     * Something for the recorder. Each comes once, in its order. **When a core ends, its recorder has to be off,**
     * because nobody would tell it to stop: the next core offers what was said until then.
     */
    data class Recorder(val order: RecorderOrder) : Given

    /**
     * Something for Android about a call. Each comes once, in its order. **What waits here must never wait behind a
     * slow page:** give each one on at once.
     */
    data class Call(val order: CallOrder) : Given

    /**
     * Go there: a tapped alert of the account has led to one card or to several. A card's page is open in the core by
     * then, and its batch, see [AccountFacts.card], can come just before this or right behind it. It comes once and
     * needs no answer.
     */
    data class Show(val place: Place) : Given

    /**
     * Go to this page, because the person has tapped something on the page of a feature. It comes once and needs no
     * answer. Opening the page is a command, as always.
     */
    data class GoTo(val goTo: io.cortexkit.alfonso.bridge.GoTo) : Given

    /**
     * A place the add-computer sheet leads to. When `destination` is absent, discard any pending place of that life.
     */
    data class AddingPlace(
        /** The addition that requested the move. */
        val life: Long,
        /** Where the app goes next, if the request still stands. */
        val destination: AddingDestination?,
    ) : Given

    /**
     * This feature wants its page opened now, over whatever is there. **Open it with a command, `OnFeature::Open`,** as
     * if the person had. It comes once.
     */
    data class Opens(
        /** The name of the feature. */
        val feature: String,
    ) : Given

    /**
     * These alerts are over: what they were about doesn't wait any more, or its computer isn't paired any more. Take
     * each from the screen **only if the notification with this tag still carries this ticket.** Otherwise a new alert
     * has taken its place a moment ago. Some of them may be gone already. No answer is needed.
     */
    data class TakeAway(val gone: List<Gone>) : Given

    /**
     * An alert that the app makes itself: a message to a Fonso has stopped for good, and the person doesn't have its
     * chat in front. Show it like one that has come through Google. **Only after that** say so, with the receipt, to
     * the one `Alerts` of the process. If the app ends before, the next core gives it once more.
     */
    data class Alert(
        /** What to show. */
        val show: io.cortexkit.alfonso.bridge.alerts.Show,
        /** For `Alerts::done_with`. */
        val receipt: Long,
    ) : Given

    /**
     * This phone belongs to no account, or doesn't any more. Whatever Kotlin still has of an earlier one has to go now:
     * the alerts on the screen, pictures in memory, and these keys in Android's Keystore. **Do it before the next
     * call.** The file of the alerts is deleted by then: the core and the alerts share one `Alerts`. Nobody waits for
     * an answer.
     *
     * It comes when the phone has signed out, when a `sent.db` was put aside, and at each start without an account,
     * because the app may have ended in the middle of the last time. Then the list of keys is empty. A key that stays
     * costs nothing.
     */
    data class DeleteTheOld(
        /**
         * The names of the keys: those of the proof, the approval key, and the one that signs after a tap if there may
         * be one.
         */
        val keys: List<String>,
    ) : Given

    /**
     * The phone has left its account, and this core has ended. Close it and open the next one at once, with the home
     * page. This counts as no failure.
     *
     * **Forget everything that Kotlin has of this core:** its pages, all words in fields, and all commands, also those
     * without a reply. Nothing of the old account may appear in the new one.
     */
    data object StartOver : Given

    /** Nothing has happened. Only the time of the work loop is news. */
    data object Nothing : Given

    /** The core has stopped after a panic and does nothing any more. */
    data class Stopped(
        /** All of its threads have ended. Close it and open the next one. Until then this one may still write. */
        val gone: Boolean,
        /** What the panic said, for the record. */
        val why: String,
    ) : Given

    /** There's no core with this number, or it was closed. */
    data object Closed : Given
}

/** Where the app goes when the person leaves the addition sheet by one of its buttons. */
sealed interface AddingDestination {
    /** Permissions for this app in Android's settings. */
    data object AndroidSettings : AddingDestination

    /** The account's list of computers. */
    data object Computers : AddingDestination

    /** The page of the exact computer from the addition. */
    data class Computer(val computer: ComputerKey) : AddingDestination
}
