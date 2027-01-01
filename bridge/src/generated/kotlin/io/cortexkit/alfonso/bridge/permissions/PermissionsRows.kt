// Made by rust/phone-mirror from alfonso-rules/crates/phone-permissions/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.permissions

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.causes.Paragraph

/**
 * Something that a program on a computer wrote: what a permission covers, or what has changed with a revoke.
 *
 * It's shown as it stands and never becomes a part of the app's own sentences unmarked. Line ends and characters that
 * turn the direction of the text around are spaces, because with them one permission could read as another. The text is
 * shared, so a copy costs nothing worth counting.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class TheirWords(val text: String) {
    override fun toString() = "TheirWords(..)"
}

/**
 * What a row is known by. It stays as long as the permission does, also when a second computer sends the same one or
 * another text for it.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
@JvmInline
value class RowKey(val text: String) {
    override fun toString() = "RowKey(..)"
}

/**
 * Who may do something without asking, as the first level of the page groups them. It's the key of a [HolderRow], too,
 * and doesn't change with a name.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface HolderKey {
    /** One Fonso. What one of its workers holds is here, too. */
    data class Fonso(val fonso: FonsoId) : HolderKey {
        override fun toString() = "Fonso(..)"
    }

    /** One Fonso together with all its workers. */
    data class FonsoAndWorkers(val fonso: FonsoId) : HolderKey {
        override fun toString() = "FonsoAndWorkers(..)"
    }

    /** Every Fonso. */
    data object AnyFonso : HolderKey

    /** Everyone who works in the project in this folder, on whichever computers it is. */
    data class Project(val folder: String) : HolderKey {
        override fun toString() = "Project(..)"
    }

    /** The services of the computers. All of them are CortexKit's own. */
    data object Modules : HolderKey

    /**
     * A module that the person has installed, by its id. It isn't one of CortexKit's. **The id always has to be
     * shown,** because [the name][HolderRow.name] is only what the module says about itself.
     */
    data class Installed(val text: String) : HolderKey {
        override fun toString() = "Installed(..)"
    }

    /** The programs that the person has let in. */
    data object Programs : HolderKey

    /** Automations. */
    data object Flows : HolderKey

    /** The person's own. */
    data object Yours : HolderKey

    /** Somebody that this version of the app can't name. Never the person. */
    data object Others : HolderKey
}

/**
 * One row of the first level.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class HolderRow(
    /** Who it is. */
    val key: HolderKey,
    /**
     * The name of the Fonso or of the project, or the one that an installed module claims. `null` for a Fonso whose
     * name nobody knows, for a module that has different names, and for all kinds that have their name from the screen.
     * It's never an id.
     */
    val name: String?,
    /**
     * **The page has to show the id beside the name,** or the folder of a project, because the name doesn't say who it
     * is. It's so for a Fonso that this phone doesn't know by itself: its name is no more than the word of a computer,
     * and that can call a Fonso like another one. It's also so when the phone knows two Fonsos by one name, when two
     * projects on the page have one, for a Fonso or a project without a name, and always for an installed module. A
     * group such as [HolderKey.Programs] has no id, and there it's `false`.
     */
    val needsId: Boolean,
    /**
     * How many permissions there are, refusals too. One that is removed on its computer and only waits for the others
     * isn't among them, nor is one that [doesn't count][Row.counts] at the moment.
     */
    val count: Long,
) {
    override fun toString() = "HolderRow(..)"
}

/**
 * What the person calls a computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ComputerName(
    /** The computer. */
    val key: ComputerKey,
    /** Its name. */
    val name: String,
    /** The first characters of its key. Only there when another paired computer has the same name. */
    val mark: String?,
) {
    override fun toString() = "ComputerName(..)"
}

/**
 * A computer as a row speaks about it. It needn't be paired with this phone.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class WhichComputer(
    /**
     * The computer, if it's paired with this phone and that is known.
     *
     * **`null` in a question or on a sheet:** the name is then only somebody's word, or there's none, so the
     * [WhichComputer.shortId] has to stand beside it. It can still be one of the paired computers. `null` everywhere
     * when two paired ones have this id.
     */
    val paired: ComputerName?,
    /**
     * The name that the row gives it. `null` if the computer that sent the row doesn't know one, and when two paired
     * computers have this id.
     */
    val name: String?,
    /** The first characters of its id, for when there's no name. */
    val shortId: String,
) {
    override fun toString() = "WhichComputer(..)"
}

/**
 * A service on a computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Module(
    /** Its id. */
    val id: String,
    /** Its name from the computer's catalog, or the id if there's none. */
    val name: String,
) {
    override fun toString() = "Module(..)"
}

/**
 * One permission: one row for the person, whichever computers have sent it.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Row(
    /** What it's known by. */
    val key: RowKey,
    /**
     * The row that this permission ends with, by the current word of each of its computers. **It's always among the
     * same rows, and this one stands below it.** `null` as well when that row isn't among them, such as in what a
     * search has found. A parent never has a parent itself.
     */
    val parent: RowKey?,
    /** Under whom it stands. */
    val holder: HolderKey,
    /**
     * The name of whoever holds it, where [Row.holder] is a whole group: the service, the program, the other person's
     * Fonso.
     */
    val heldBy: TheirWords?,
    /** A worker of the Fonso holds it, and not the Fonso itself. */
    val throughWorker: Boolean,
    /** What it covers. */
    val subject: TheirWords,
    /** The computer's own sentence about it. `null` if it says the same as [Row.subject]. */
    val sentence: TheirWords?,
    /**
     * The whole sentence about a refusal of several computers: "No Fonso may send email with Gmail to
     * press@example.com." **It stands in the place of [Row.sentence] when it's there,** because it says more. It isn't
     * signed, and the sheet of "Allow again…" makes its own from what is.
     */
    val line: TheirWords?,
    /** Phrases read in the app's language. The filed row still decides what a tap does. */
    val read: PermissionText?,
    /** The service that watches over it. */
    val module: Module,
    /**
     * What service or Catalog plugin this permission is for, only when every copy supplies the same current evidence.
     * For display only; it does not identify a grant or affect what can be done with it.
     */
    val identity: PermissionIdentity?,
    /** It allows as much as the broadest choice that there is. */
    val broad: Boolean,
    /** Whether it allows something at all. */
    val effect: Effect,
    /**
     * It's for all computers of the person, whichever there are, and not for a list of them. How it stands on each is
     * said by [Row.places] and [Row.elsewhere].
     */
    val everywhere: Boolean,
    /**
     * `false` if something keeps it from counting on each of its computers: [a refusal][Place.stoppedBy], or that it
     * [waits][Place.waiting] there. As long as it may count anywhere, also where the phone can't look, this is `true`.
     */
    val counts: Boolean,
    /** The methods that it's limited to, such as `GET`. Empty if there's no such limit, or none that can be read. */
    val methods: List<String>,
    /** For a rule about mail, whom it's about. */
    val mail: Mail?,
    /** When it ends by itself. */
    val ends: Ends,
    /** Its Fonso runs on another computer now, and this was left behind. */
    val fonsoIsOn: ComputerName?,
    /** The paired computers that have it, in the order of pairing. There's always one. */
    val places: List<Place>,
    /**
     * Computers on which it counts as well, as far as the others know, and that can't be asked themselves. A revoke
     * doesn't reach them.
     */
    val elsewhere: List<Elsewhere>,
    /**
     * It's over on every computer, each by its own word. As long as this is `false`, it may still be there somewhere,
     * whatever a single [Place] says.
     */
    val revoked: Boolean,
    /**
     * The one computer on which it was removed, if that removal was meant for this computer alone and the others keep
     * it as far as anybody knows. `null` as well while a removal is on its way to another one, or has perhaps arrived
     * there: after a revoke for all computers, the first answer speaks only about the computer that gives it.
     */
    val removedOnlyOn: ComputerKey?,
    /** What the person can do with it here. */
    val offer: Offer,
) {
    override fun toString() = "Row(..)"
}

/**
 * A service or plugin named explicitly by the module that sent the permission.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface PermissionIdentity {
    /** GitHub, as named by Credential Vault or Service Connections. */
    data object GitHub : PermissionIdentity

    /** A plugin named by Service Connections. */
    data class Plugin(
        /** The full Catalog id, including its scope and name. */
        val id: String,
    ) : PermissionIdentity {
        override fun toString() = "Plugin(..)"
    }
}

/**
 * A replacement for each of the filed texts on a permission row.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PermissionText(
    /** What is allowed or refused. */
    val subject: List<Paragraph>?,
    /** How far the permission extends. */
    val scope: List<Paragraph>?,
    /** The statement made by a refusal. */
    val line: List<Paragraph>?,
    /** The reason given for removal. */
    val removalNote: List<Paragraph>?,
) {
    override fun toString() = "PermissionText(..)"
}

/**
 * Whether a permission permits.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Effect {
    /** It allows. */
    Allowed,

    /** It's a lasting refusal. */
    Refused,

    /** This version of the app can't tell. It may allow something. */
    Unknown,
}

/**
 * When a permission ends by itself. Both members can be there at once, and then it ends with whichever comes first.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Ends(
    /** At this moment. */
    val at: Long?,
    /**
     * The moment is over by the phone's clock, which may be wrong. The row stays until its computer says that it's
     * gone.
     */
    val over: Boolean,
    /** With whoever holds it. */
    val with: EndsWith?,
) {
    override fun toString() = "Ends(..)"
}

/**
 * With what a permission ends.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class EndsWith {
    /** The worker that holds it. */
    Worker,

    /** The installed version of the automation. */
    FlowVersion,

    /** Something else that ends by itself, such as one run of a program. */
    Itself,
}

/**
 * Whom a rule about mail is about. It never comes from a caption, which could say less.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Mail {
    /** The rule in full. */
    data class Rule(val rule: MailRule) : Mail {
        override fun toString() = "Rule(..)"
    }

    /** Sender and recipients can't be read. */
    data class Unreadable(
        /** The rule's id, so that the person can find it on the computer. */
        val id: String,
    ) : Mail {
        override fun toString() = "Unreadable(..)"
    }
}

/**
 * A rule about mail.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class MailRule(
    /** The address of the account. */
    val account: String,
    /** The senders, if there's more than one. Otherwise it's the account's address. */
    val from: List<String>,
    /** The recipients. */
    val to: MailTo,
    /** The id of the connection to Google. `null` for Apple Mail. */
    val connection: String?,
    /**
     * The computer that the mail goes out from, if it's another one than the one that sent the row. In the question
     * "Allow again" and on a sheet it's also there when nobody can tell whether it's another one.
     */
    val sentFrom: WhichComputer?,
    /** Another rule of this holder reads the same and has another [MailRule.connection]. */
    val readsLikeAnother: Boolean,
) {
    override fun toString() = "MailRule(..)"
}

/**
 * To whom a rule lets somebody write.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface MailTo {
    /** One address. */
    data class Address(val address: String) : MailTo {
        override fun toString() = "Address(..)"
    }

    /** Every address of a domain. */
    data class AnyoneAt(val domain: String) : MailTo {
        override fun toString() = "AnyoneAt(..)"
    }

    /** Everybody. */
    data object Anyone : MailTo

    /** Only answers to mail that was sent to this address. */
    data class RepliesTo(val address: String) : MailTo {
        override fun toString() = "RepliesTo(..)"
    }
}

/**
 * A permission on one computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Place(
    /** The computer. */
    val computer: ComputerName,
    /** How old this is. */
    val seen: Seen,
    /** How it stands there. */
    val state: PlaceState,
    /** It doesn't count there at the moment, by the newest word of the computer: a refusal covers all of it. */
    val stoppedBy: StoppedBy?,
    /** It doesn't count there yet, by the newest word of the computer. It can be revoked like any other. */
    val waiting: Waiting?,
    /** The person can confirm it for this computer. */
    val canConfirm: Boolean,
    /**
     * It's in force there, and something keeps it from working at the moment: the computer's own sentence, by its
     * newest word. **It stands below the row as a warning,** and the row can be revoked as ever. Of several places,
     * only one may have it.
     */
    val problem: TheirWords?,
    /** This computer's own warning read in the app's language. */
    val readProblem: List<Paragraph>?,
) {
    override fun toString() = "Place(..)"
}

/**
 * Why something is on a computer and doesn't count there yet.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Waiting {
    /** It was allowed with a tap, and this computer wants to know that it was the person. */
    NeedsCheck,

    /** For a reason that this version doesn't know. */
    Other,
}

/**
 * What keeps a permission from counting.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface StoppedBy {
    /** This refusal, which is on the page itself. */
    data class Refusal(val otherRow: OtherRow) : StoppedBy {
        override fun toString() = "Refusal(..)"
    }

    /** One that isn't on the page, or that nobody can tell. */
    data object Another : StoppedBy
}

/**
 * Another row that a row or a question speaks about, and the way to it.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class OtherRow(
    /** Which row. */
    val row: RowKey,
    /** Under whom it stands. It can be another holder than that of the row that speaks about it. */
    val holder: HolderKey,
    /** Its words: [the whole sentence][Row.line], the computer's own one, or what it covers if there's none. */
    val words: TheirWords,
    /**
     * The words are only the English names of what a signed permission of the vault allows, such as "Read, Send".
     * `permission-words` says them in the person's language.
     */
    val namesActions: Boolean,
    /** For a rule about mail, whom it's about. The words may say less. */
    val mail: Mail?,
) {
    override fun toString() = "OtherRow(..)"
}

/**
 * How old something is.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Seen {
    /** As old as the whole list of its computer, and that one still answers. */
    data object WithTheList : Seen

    /** It wasn't checked since this moment. `null` if the moment isn't known. */
    data class NotSince(val at: Long?) : Seen {
        override fun toString() = "NotSince(..)"
    }
}

/**
 * How a row stands on one computer. It's still in force there in every state but [PlaceState.Revoked] and
 * [PlaceState.Kept]: a permission still allows, and **a refusal still forbids**.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface PlaceState {
    /** The list has it, and nothing is under way. Of a refusal this means that it's in force. */
    data object Allowed : PlaceState

    /** The removal is on its way. */
    data class Revoking(
        /** The computer wants to know who asks before it does that, and waits for it. So it is for every refusal. */
        val asksThePerson: Boolean,
    ) : PlaceState {
        override fun toString() = "Revoking(..)"
    }

    /** The computer has said that it's over. The row goes with the next list. */
    data class Revoked(
        /** What was running with it is being stopped. */
        val stopping: Boolean,
    ) : PlaceState {
        override fun toString() = "Revoked(..)"
    }

    /** The revoke is kept until the module can do it. */
    data class Pending(
        /** Since when, if the computer says it. */
        val since: Long?,
        /** What the module says about it. */
        val message: TheirWords?,
    ) : PlaceState {
        override fun toString() = "Pending(..)"
    }

    /** Nobody knows whether it was revoked. The next list says it. */
    data object NotKnown : PlaceState

    /** The computer didn't answer, so nothing was sent. */
    data object NotReached : PlaceState

    /**
     * It wasn't revoked. Beside that stands the reason that the computer gave. For [NotRevoked.NotVerified] there's
     * never one, because that is the reason already.
     */
    data class NotRevoked(val why: io.cortexkit.alfonso.bridge.permissions.NotRevoked) : PlaceState {
        override fun toString() = "NotRevoked(..)"
    }

    /** It's removed on this computer, and the row only says how far it is on the others. */
    data class Kept(val kept: io.cortexkit.alfonso.bridge.permissions.Kept) : PlaceState {
        override fun toString() = "Kept(..)"
    }

    /** The person has signed something for it. */
    data class Signed(
        /** What. */
        val change: SignedChange,
        /**
         * How far that is. **Until a list says otherwise, everything is as before:** a permission still waits, and a
         * refusal still forbids.
         */
        val state: SignedState,
    ) : PlaceState {
        override fun toString() = "Signed(..)"
    }
}

/**
 * What a signature does.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class SignedChange {
    /** It confirms permissions that wait, so that they count on all their computers. */
    Confirm,

    /** It takes refusals away on all their computers. **More is allowed then.** */
    AllowAgain,
}

/**
 * How far something is that the person has signed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class SignedState {
    /** It goes to a computer as soon as that one is there. */
    UnderWay,

    /** It may have arrived, and goes again to find out. */
    Unsure,

    /** A computer has it and tells the others. That doesn't mean that it counts anywhere. */
    Telling,

    /** The computer hasn't taken it. */
    Refused,

    /** It never reached the computer and won't any more. */
    NotReached,

    /** Nobody knows whether it has arrived. The next list says it. */
    NotKnown,
}

/**
 * Why a permission wasn't revoked.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface NotRevoked {
    /** The computer wanted to know who asks, and that didn't complete. */
    data object NotVerified : NotRevoked

    /** Another permission stands under the same id now. The new row says which. */
    data object RowChanged : NotRevoked

    /** Approvals can't look at the modules for the moment. It has sent nothing. */
    data object Unavailable : NotRevoked

    /** The computer refused it. */
    data class Refused(
        /** Its code, for the record and not for the person. `null` if there's none that can be read. */
        val code: String?,
    ) : NotRevoked {
        override fun toString() = "Refused(..)"
    }
}

/**
 * How far a removal is that began on this computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Kept {
    /** It was only removed here. Where it's still allowed is said by the other places of the row. */
    data object Here : Kept

    /** It's being removed on the others. */
    data class Removing(
        /** How far each computer is. */
        val on: List<RemovalOn>,
    ) : Kept {
        override fun toString() = "Removing(..)"
    }

    /** It's removed on all computers. */
    data class Everywhere(
        /** The computers. */
        val on: List<RemovalOn>,
    ) : Kept {
        override fun toString() = "Everywhere(..)"
    }

    /**
     * It's removed here, and nobody has confirmed it for the others. The person can remove it there. If the row offers
     * [Offer.Revoke], they can also ask this computer to tell the others once more.
     */
    data class Failed(
        /** How it stands on each. */
        val on: List<AllowedOn>,
    ) : Kept {
        override fun toString() = "Failed(..)"
    }

    /** How far it is can't be read. */
    data object Unreadable : Kept
}

/**
 * How far a removal is on one computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class RemovalOn(
    /** The computer. */
    val computer: WhichComputer,
    /** How far. */
    val state: RemovalState,
) {
    override fun toString() = "RemovalOn(..)"
}

/**
 * The state of a removal on another computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class RemovalState {
    /** Done. */
    Removed,

    /** It waits for the computer. */
    Queued,

    /** The computer has it. */
    Pending,

    /** The computer hasn't said anything. */
    NotConfirmed,

    /** A word that this version doesn't know. */
    Other,
}

/**
 * How a permission stands on one computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class AllowedOn(
    /** The computer. */
    val computer: WhichComputer,
    /** How it stands. */
    val state: AllowedState,
) {
    override fun toString() = "AllowedOn(..)"
}

/**
 * The state of a permission on another computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class AllowedState {
    /** It counts there. */
    Active,

    /** It was removed there. */
    Removed,

    /** Its time is over there. */
    Expired,

    /** Another one has taken its place there. */
    Replaced,

    /** It waits for the computer. */
    Queued,

    /** The computer has it. */
    Pending,

    /** The computer hasn't said anything. */
    NotConfirmed,

    /** The computer doesn't take it. */
    Refused,

    /** A word that this version doesn't know. */
    Other,
}

/**
 * A computer on which a permission counts as far as another one knows.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Elsewhere(
    /** The computer. */
    val computer: WhichComputer,
    /** What is said about it. Never a state that is over. */
    val state: AllowedState,
    /** Why it's not one of the [Row.places]. */
    val why: NotHere,
) {
    override fun toString() = "Elsewhere(..)"
}

/**
 * Why a computer can't be asked about a permission.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class NotHere {
    /** It isn't paired with this phone. */
    NotPaired,

    /** It's paired, and its own list can't be read or is old. */
    NotRead,

    /** The phone doesn't know the ids of all its computers, so this may be one of them. */
    NotKnown,

    /**
     * Only for a refusal: it's paired, and its own complete list doesn't have it, so nothing is forbidden there yet. A
     * permission that a computer doesn't have is left out instead, because nobody has to be warned of it.
     */
    NotThereYet,
}

/**
 * What the person can do with a row on the phone.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Offer {
    /** End the permission, on at least one computer. */
    Revoke,

    /** Take the refusal away, on at least one computer. */
    AllowAgain,

    /** Nothing here. It can be changed on a computer. */
    OnComputer,

    /** Nothing, because it's being removed, is removed, or can't be read for the moment. */
    Nothing,
}

/**
 * Something that the person has to know about what the page shows. Each names a computer, and most a module.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Note {
    /** It hasn't answered since the app was started. Its rows are the last ones. */
    data class NotYetRead(
        /** The computer. */
        val computer: ComputerName,
        /** When it was read last. `null` if there is nothing of it. */
        val since: Long?,
    ) : Note {
        override fun toString() = "NotYetRead(..)"
    }

    /** It doesn't answer, or its answer can't be read. */
    data class Silent(
        /** The computer. */
        val computer: ComputerName,
        /** When it was read last. `null` if nothing of it is on the page. */
        val since: Long?,
    ) : Note {
        override fun toString() = "Silent(..)"
    }

    /** It doesn't show its permissions to this phone. */
    data class NotAllowed(
        /** The computer. */
        val computer: ComputerName,
    ) : Note {
        override fun toString() = "NotAllowed(..)"
    }

    /**
     * It has just started, and its newest list said that some of its modules aren't there yet. It can't name them. What
     * was known of them before stays on the page, and what wasn't is missing without a trace, so **an empty list
     * doesn't mean then that nothing is allowed.** `Permissions::wake` reads it again by itself.
     */
    data class StillStarting(
        /** The computer. */
        val computer: ComputerName,
        /**
         * It's been so for more than five minutes. Maybe a module never comes up, so it isn't called a start any more.
         */
        val takesLong: Boolean,
    ) : Note {
        override fun toString() = "StillStarting(..)"
    }

    /** The module is off, and its rows are those from the last time that Approvals could read them. */
    data class ModuleOff(
        /** The computer. */
        val computer: ComputerName,
        /** The module. */
        val module: Module,
        /** When that was. */
        val readAt: Long?,
    ) : Note {
        override fun toString() = "ModuleOff(..)"
    }

    /** What the module allows couldn't be read. */
    data class ModuleUnread(
        /** The computer. */
        val computer: ComputerName,
        /** The module. */
        val module: Module,
        /**
         * Rows from an earlier reading of this module stand on the same page. They can be out of date. Without them,
         * everything that the module allows may be missing. On the page of one holder only the rows of that holder
         * count.
         */
        val hasOlderRows: Boolean,
    ) : Note {
        override fun toString() = "ModuleUnread(..)"
    }

    /**
     * The phone doesn't keep the module's rows about mail when the app ends, so they're missing until the next reading.
     */
    data class NotKept(
        /** The computer. */
        val computer: ComputerName,
        /** The module. */
        val module: Module,
        /** How many. */
        val count: Long,
    ) : Note {
        override fun toString() = "NotKept(..)"
    }

    /** The module couldn't read some of its permissions. They don't apply until it can. */
    data class ModuleIncomplete(
        /** The computer. */
        val computer: ComputerName,
        /** The module. */
        val module: Module,
    ) : Note {
        override fun toString() = "ModuleIncomplete(..)"
    }

    /** This version of the app can't show some of the module's rows. */
    data class RowsUnreadable(
        /** The computer. */
        val computer: ComputerName,
        /** The module. */
        val module: Module,
        /** How many. */
        val count: Long,
    ) : Note {
        override fun toString() = "RowsUnreadable(..)"
    }
}

/**
 * Something that a module said after a revoke. The row that it belongs to is gone by then.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Said(
    /** For `Permissions::put_away`. Each has another one. */
    val id: Long,
    /** The computer. */
    val computer: ComputerName,
    /** The module. */
    val module: Module,
    /** What was revoked. */
    val subject: TheirWords,
    /** The module's sentence. */
    val message: TheirWords,
) {
    override fun toString() = "Said(..)"
}

/**
 * The first level: who has something.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Page(
    /**
     * The holders: the Fonsos in the order of their names, each followed by itself with its workers, then the others.
     */
    val holders: List<HolderRow>,
    /**
     * Whether the page may say that nothing is allowed without asking. Only when every computer has answered
     * completely.
     */
    val nothing: Boolean,
    /** The oldest reading on the steady clock of the computers that answer in this run. The others have a [Note]. */
    val checkedAt: Long?,
    /** What isn't known. */
    val notes: List<Note>,
    /** What modules said after a revoke. */
    val said: List<Said>,
    /** Notices of restored permissions, in pairing order. */
    val wentBack: List<WentBackNotice>,
) {
    override fun toString() = "Page(..)"
}

/**
 * A computer restored an older copy of its permissions.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class WentBackNotice(
    /** The paired computer named on the card. */
    val computer: ComputerName,
    /** The day of the restored copy, in Unix milliseconds. */
    val toMs: Long,
    /** When the computer noticed the restore, in Unix milliseconds. This identifies the notice. */
    val noticedAtMs: Long,
    /** The computer offers the operation that acknowledges this notice. */
    val canDismiss: Boolean,
) {
    override fun toString() = "WentBackNotice(..)"
}

/**
 * The second level: the permissions of one holder.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class HolderPage(
    /** The holder. Its count is 0 when it has nothing any more. */
    val holder: HolderRow,
    /**
     * The broad ones first, then by name. Those with a [Row.parent] stand directly below it, in the same order among
     * themselves.
     */
    val rows: List<Row>,
    /**
     * The oldest known reading in Unix milliseconds from the computers that answer, including readings restored from
     * disk. Its presence says whether any of them has a list, even if it gives this holder nothing.
     */
    val checkedAt: Long?,
    /**
     * As in [Page.notes]. What isn't known may belong to this holder, too. Only [Note.ModuleUnread] can differ, because
     * it says whether this very page has older rows.
     */
    val notes: List<Note>,
    /** As in [Page.said]. */
    val said: List<Said>,
    /** The next moment at which the rows are other ones although nothing has happened. */
    val changesAt: Long?,
    /** Where several of these permissions can be confirmed with one press. */
    val confirmAll: List<ConfirmAll>,
) {
    override fun toString() = "HolderPage(..)"
}

/**
 * Several permissions of a holder wait for the person on this computer.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ConfirmAll(
    /** The computer. */
    val computer: ComputerName,
    /**
     * How many can be confirmed there, at least two. Rows that were allowed together are confirmed together and count
     * as one. One press takes `MAX_CONFIRMED` of them.
     */
    val count: Long,
) {
    override fun toString() = "ConfirmAll(..)"
}

/**
 * What a search has found below one holder.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Found(
    /** The holder, with the number of all its permissions. */
    val holder: HolderRow,
    /**
     * Those that were found, ordered like the rows of a [HolderPage]. There's at least one. One whose [Row.parent]
     * wasn't found stands where it would without a parent.
     */
    val rows: List<Row>,
) {
    override fun toString() = "Found(..)"
}
