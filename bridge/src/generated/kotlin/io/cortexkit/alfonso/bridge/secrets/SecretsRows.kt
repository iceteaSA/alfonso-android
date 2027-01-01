// Made by rust/phone-mirror from rust/phone-secrets/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.secrets

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.MemberComputer
import io.cortexkit.alfonso.bridge.WaitingOn
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.signed.SyncedVersion

/** A computer that is paired with this phone. */
data class At(
    /** Which one. */
    val key: ComputerKey,
    /** What the person calls it. */
    val name: String,
)

/**
 * Which secret a tap on a card is about: its name, which life of that name, and at which vault. Everything on the card
 * goes there.
 */
@ConsistentCopyVisibility
data class CardKey internal constructor(
    /** Its name. */
    val name: String,
    /** The vault gives a new secret under an old name another one. */
    val incarnation: String,
    /** The computer whose list the card comes from. */
    val vault: ComputerKey,
)

/** Which permission a tap on "Revoke" is about. */
@ConsistentCopyVisibility
data class RowKey internal constructor(
    /** The vault's id for the permission. */
    val id: String,
    /** The digest of its signed record. Two versions of one permission are two rows. */
    val digest: String?,
    /** The vault for whose computer it counts. */
    val on: String,
    /** The computer whose list the row comes from. Its vault is asked to end it. */
    val vault: ComputerKey,
)

/**
 * Which sheet something is about. A question whose words change becomes another one, and a yes to the old one does
 * nothing.
 */
@JvmInline
value class SheetId internal constructor(val number: Long)

/** Which saving the open form is about. The vault sees the same id on each attempt. */
@JvmInline
value class SavingId internal constructor(val text: String)

/** The page of the secrets. */
data class Page(
    /** Where the secrets are. */
    val kept: Kept,
    /** Paired computers that are still being asked where the secrets are. */
    val asking: List<At>,
    /** Paired computers that couldn't be asked. */
    val silent: List<At>,
    /** Why nothing can be changed from this phone. Then nothing on the page offers it either. */
    val noChanges: NoChanges?,
    /** The list. `null` until there's one. */
    val list: Shown?,
    /** The list is being read. */
    val isReading: Boolean,
    /** Why the last reading has brought nothing. A list that is there stays. */
    val trouble: ListTrouble?,
    /** The "+" is there. */
    val canAdd: Boolean,
    /** What the page says about something that has ended, the oldest first. */
    val said: List<Said>,
    /** When a row changes by itself, so that the page has to be made anew. */
    val changesAt: Long?,
)

/** Why a list couldn't be read. */
sealed interface ListTrouble {
    /** The computer hasn't answered. */
    data object NoAnswer : ListTrouble

    /** It has refused. */
    data class Refused(val why: Why) : ListTrouble

    /** It has answered something that this version of the app can't read. */
    data object Unreadable : ListTrouble
}

/** The list of one vault. */
data class Shown(
    /** When it was read. */
    val checkedAt: Long,
    /**
     * The computer is still catching up with the others. Until then no permission is shown at all, because some could
     * be missing.
     */
    val isCatchingUp: Boolean,
    /**
     * One for each secret, by name. With a search only those that fit.
     *
     * A secret that is kept on another computer only has its card here, too, from the list of that computer. So one
     * name can have two cards, with two values.
     */
    val cards: List<Card>,
    /** SSH keys that somebody may use. */
    val sshKeys: List<SshKey>,
    /** Secrets that only other computers have. */
    val elsewhere: List<Elsewhere>,
    /** Passwords reported by other computers when their own lists aren't known. */
    val programsElsewhere: List<ProgramElsewhere>,
    /**
     * What other computers say that they allowed, one section for each of them. The page's vault can't check any of it,
     * so it stands apart from the permissions on the cards. **An empty list doesn't mean that there's no such
     * permission.**
     */
    val reported: List<ReportedBy>,
    /** So many rows can't be shown. */
    val unreadable: Long,
    /** There's no secret at all, whatever is searched for. */
    val isEmpty: Boolean,
    /** The page's vault couldn't read which revocations still need confirmation from another computer. */
    val shownGrantsIncomplete: Boolean,
)

/** A password row reported by another vault, identified by both computer and name. */
data class ProgramElsewhere(
    /** The computer where the password works. */
    val computer: MemberComputer,
    /** The name on that computer's list. */
    val name: String,
    /** The program and users for which it can be used. */
    val targets: List<Program>,
    /** What a tap must name to delete this exact row; absent when the reporting vault can't do that. */
    val delete: ElsewhereKey?,
)

/** The versions shown by one vault for a password saved on another computer. */
data class ElsewhereKey(
    /** The vault from whose list the row came. */
    val vault: ComputerKey,
    /** The id where the password works. */
    val computer: String,
    /** What the password is called on that computer. */
    val name: String,
    /** Exactly the versions in the reporting vault's list, sorted by item id. */
    val items: List<SyncedVersion>,
)

/** One secret. */
data class Card(
    /** For every tap on it. */
    val key: CardKey,
    /** What it is. */
    val kind: SecretKind,
    /** Where it's used. */
    val used: Used,
    /** The computer can't use it any more. */
    val broken: Broken?,
    /** It's kept on this computer only. */
    val onlyOn: At?,
    /**
     * The computer that has it is another one than the page lives from, and doesn't answer. What stands here is its
     * last word, and nothing can be done with it.
     */
    val isSilent: Boolean,
    /** Its computer is still catching up with the others, so no permission is shown. */
    val isCatchingUp: Boolean,
    /**
     * Paired computers that don't have it yet, because CortexKit there is too old. `null` in the list: one that isn't
     * paired with this phone.
     */
    val waiting: List<WaitingOn>,
    /** The permissions on the vault's own computer. */
    val here: List<Row>,
    /** The permissions on other computers. */
    val others: List<OnOther>,
    /** So many permissions can't be shown. Then nobody can say that no Fonso may use it. */
    val unreadable: Long,
    /** Computers that still have an older value of it, or the one that this computer waits for. */
    val onTheWay: List<Sentence>,
    /** "Edit…". `null` if this phone can't change it at all. */
    val edit: EditButton?,
    /** "Keep on one computer" and "Share again". */
    val keeping: Keeping,
    /** "Delete". */
    val delete: Delete,
)

/** The button that opens the page of a saved key. */
data class EditButton(
    /** What it says. */
    val label: Sentence,
    /** It can be tapped now. */
    val can: Boolean,
    /** Why not, if there's something to say about it. */
    val why: Sentence?,
)

/** How it stands with keeping a secret on one computer only, and with sharing it again. */
data class Keeping(
    /** What the card offers. */
    val offers: KeepOffer,
    /** It can be tapped now, or why not. */
    val works: Allowed<ChangeBlocked>,
    /** What becomes of such a change. Until it's over, nothing else is offered for this secret, not even "Delete". */
    val change: KeepChange?,
)

/** What a card offers about where the secret is kept. */
sealed interface KeepOffer {
    /** Nothing. */
    data object Nothing : KeepOffer

    /**
     * The computers have different values under this name. One has to be chosen first, at a computer: keeping the
     * secret on one of them would delete the other value everywhere.
     */
    data object ChooseVersionFirst : KeepOffer

    /** Several computers could keep it: `Secrets::press_keep` opens the sheet for it. */
    data object Choose : KeepOffer

    /** Only this one could, so there's no sheet: `Secrets::keep_on`. */
    data class KeepOn(val at: At) : KeepOffer

    /** It's kept on one computer, and can be shared with all of them again: `Secrets::share`. */
    data object Share : KeepOffer
}

/** A secret is being kept on one computer, or shared again. */
data class KeepChange(
    /** The computer that keeps it, or that shares it. */
    val computer: At,
    /** It's kept there only. Otherwise it's shared. */
    val isKept: Boolean,
    /** How far it is. */
    val howFar: HowFar,
)

/** How far a [KeepChange] is. */
sealed interface HowFar {
    /** Nothing has left yet: that computer is asked for its own row. */
    data object Checking : HowFar

    /** It's on its way. */
    data class UnderWay(
        /** The computer has asked on this phone who is there, and waits for that. */
        val waitsForPerson: Boolean,
    ) : HowFar

    /** The computer has done it. Its list is read anew. */
    data object Done : HowFar

    /** The computer keeps it, and the one that this card comes from hasn't heard of that yet. It still has its copy. */
    data object NotHeardHere : HowFar

    /** Nobody knows whether it has arrived. The next list says it. */
    data object NotKnown : HowFar
}

/** What a secret is. */
enum class SecretKind {
    /** A key for a service. */
    Key,

    /** A login for a website. */
    Login,

    /** The password for `sudo`. */
    Sudo,

    /** Something that this version doesn't know. */
    Other,
}

/** Where a secret is used. */
sealed interface Used {
    /** A key. */
    data class Key(
        /** Where it may be sent to. */
        val to: List<Destination>,
        /** Where in the request it goes. `null`: a place that this version doesn't know. */
        val place: Place?,
    ) : Used

    /** A login for these websites. */
    data class Login(val list: List<String>) : Used

    /** `sudo` as these users. */
    data class Sudo(val list: List<String>) : Used

    /** This version can't show it. */
    data object Unreadable : Used
}

/** One place that a key may be sent to. */
data class Destination(
    /** The address as a person reads it, with its port if it isn't the usual one. */
    val address: String,
    /** The path that it's limited to. */
    val path: String?,
    /** It counts for any one name directly below this one. */
    val anyBelow: String?,
)

/** Why the computer can't use a secret any more. */
sealed interface Broken {
    /** It can't read it. It has to be deleted and saved again. */
    data object CantRead : Broken

    /** It doesn't send a key to such an address any more. It has to be deleted and saved again, too. */
    data object AddressRefused : Broken

    /** The password was restored on a computer where it can't be used. */
    data object OtherComputer : Broken

    /** It says why, in a word that this version doesn't know. For the record. */
    data class Because(val text: String) : Broken
}

/** The permissions that count on another computer. */
data class OnOther(
    /** Which one. `null` if it isn't paired with this phone. */
    val computer: At?,
    /** The secret of this name there may be another one. */
    val mayDiffer: Boolean,
    /** The permissions. */
    val rows: List<Row>,
    /** So many can't be shown. */
    val unreadable: Long,
)

/** A secret that only other computers have. There's nothing to delete here. */
data class Elsewhere(
    /** Its name. */
    val name: String,
    /** Who may use it there. */
    val others: List<OnOther>,
)

/** An SSH key that somebody may use. */
data class SshKey(
    /** The vault's name for it. */
    val id: String,
    /** Its fingerprint, as SSH shows it. */
    val fingerprint: String,
    /** Who may use it. */
    val rows: List<Row>,
    /** So many permissions can't be shown. */
    val unreadable: Long,
)

/** One permission. */
data class Row(
    /** For "Revoke". */
    val key: RowKey,
    /** Who may use the secret. */
    val holder: Holder,
    /** For how long. */
    val lasts: Lasts,
    /** When it ends. */
    val endsAt: Long?,
    /**
     * That moment has passed, and the next list may not have the row any more. The page changes by itself then, see
     * [Page.changesAt].
     */
    val hasEnded: Boolean,
    /** When it was used last. `null`: not yet, or the computer can't say. */
    val usedAt: Long?,
    /** The HTTP methods that an automation is limited to. */
    val methods: List<String>,
    /**
     * It covers fewer websites than the secret does, because some were added since. This names those that it covers.
     */
    val covers: Sentence?,
    /** The permission covers signing in, not only filling the login. */
    val signIn: Boolean,
    /** The program that it's for. */
    val program: Program?,
    /** How it stands. */
    val state: RowState,
    /** "Revoke" is there. */
    val canRevoke: Boolean,
)

/** The permissions that one other computer says it allowed. */
data class ReportedBy(
    /** The computer that says so. */
    val computer: ReportedComputer,
    /** The secrets there, by name. One with the same name on a card is another one. */
    val secrets: List<ReportedSecret>,
)

/** A computer that reports permissions. */
data class ReportedComputer(
    /** Which one, with its name from the pairing or from the account. It needn't be paired with this phone. */
    val member: MemberComputer,
    /** The end of its fingerprint. It's there when the computer has no name, or when another one has the same. */
    val mark: String?,
)

/** One secret of a computer that reports permissions for it. */
data class ReportedSecret(
    /** Its name there. */
    val name: String,
    /** The permissions, each in a row of its own. */
    val rows: List<ReportedRow>,
)

/** Which report a tap on "Revoke" is about, and in which reading of which vault it stood. */
@ConsistentCopyVisibility
data class ReportKey internal constructor(
    /** The computer from whose list the report comes. Its vault is asked to end the permission. */
    val vault: ComputerKey,
    /** The reading of that list. A tap on a row of an earlier one does nothing. */
    val reading: Long,
    /** The vault of the computer that says it allowed this. */
    val computer: String,
    /** The id of the permission. */
    val id: String,
    /** The digest of its signed record. */
    val digest: String,
)

/** One permission that another computer says it allowed. */
data class ReportedRow(
    /** For "Revoke". */
    val key: ReportKey,
    /** Who may use the secret there. */
    val holder: Holder,
    /** What for, and for how long. */
    val scope: ReportedScope,
    /** What is known of ending it. */
    val state: ReportState,
    /** "Revoke" is there. */
    val canRevoke: Boolean,
)

/** How far a reported permission reaches. */
data class ReportedScope(
    /** For how long. */
    val lasts: Lasts,
    /** When it ends. */
    val endsAt: Long?,
    /** The HTTP methods that it's limited to. Empty without a limit. */
    val methods: List<String>,
    /** It covers signing in. */
    val signIn: Boolean,
    /** The program that it's for. */
    val program: Program?,
    /**
     * The installation of the automation, only when nothing else tells this permission from another one on the page.
     */
    val install: String?,
)

/**
 * What is known of ending a reported permission. **None of these says that it has ended:** only its own computer could.
 */
enum class ReportState {
    /** Nobody has asked for it, as far as this phone knows. */
    Reported,

    /** The request is on its way. */
    Asking,

    /** The vault has begun to end it. It may still work on the other computer. */
    Started,

    /** Nobody knows whether the request has arrived. */
    NotKnown,
}

/** Who may use a secret. A name for the id has the caller. */
sealed interface Holder {
    /** A Fonso. */
    data class Fonso(
        /** Which one. `null` if the computer has named none. */
        val id: FonsoId?,
        /** Its workers may, too. */
        val workers: Boolean,
    ) : Holder

    /** One worker of a Fonso. */
    data class Worker(
        /** Of which Fonso. */
        val of: FonsoId?,
    ) : Holder

    /**
     * One version of an automation. It ends with that version, so there's no "Revoke", only the way to the automation.
     */
    data class Automation(
        /** Its id. */
        val id: String,
        /** The version. */
        val version: Long,
    ) : Holder

    /** Something that this version doesn't know. */
    data object Other : Holder
}

/** How long a permission lasts. */
enum class Lasts {
    /** For one use. */
    Once,

    /** For an hour. */
    Hour,

    /** For a day. */
    Day,

    /** Until it's revoked. */
    UntilRevoked,

    /** As long as this version of the automation is installed. */
    Version,

    /** Something that this version doesn't know. */
    Other,
}

/** What a permission for a program lets it do. */
sealed interface Program {
    /** Run `sudo` as this user. */
    data class Sudo(
        /** The user. */
        val user: String,
    ) : Program

    /** Log in to another computer. */
    data class Ssh(
        /** The user there. */
        val user: String,
        /** The other computer, as a person reads it, with its port if it isn't the usual one. */
        val address: String,
    ) : Program
}

/** How a permission stands. */
sealed interface RowState {
    /** It counts. */
    data object Active : RowState

    /** It's there and doesn't count yet. */
    data object NotYet : RowState

    /** It's for another computer, and that one hasn't said lately that it has it. */
    data object NotConfirmed : RowState

    /** The person has just taken it back, and it's on its way. */
    data object Revoking : RowState

    /** It's being removed. On another computer it still counts until that one has heard of it. */
    data object Removing : RowState

    /** The other computer hasn't confirmed the removal for ten minutes. "Revoke" is there again. */
    data object RemovalNotConfirmed : RowState

    /** The computer has said that it doesn't count any more. */
    data object Removed : RowState

    /** Nobody knows whether the "Revoke" has arrived. */
    data object NotKnown : RowState

    /** The "Revoke" came to nothing, for this reason. It still counts. */
    data class NotRevoked(val why: Why) : RowState

    /** A word that this version doesn't know. */
    data object Other : RowState
}

/** How it stands with "Delete" on a card. */
sealed interface Delete {
    /** It's there. */
    data object Offered : Delete

    /** Not at the moment, for this reason. */
    data class NotNow(val why: ChangeBlocked) : Delete

    /** The vault is asked what it would delete. */
    data object Checking : Delete

    /** It's being deleted. */
    data object Deleting : Delete

    /** Nobody knows whether it was deleted. The next list says it. */
    data object NotKnown : Delete
}

/** Why a card doesn't offer a change now. */
sealed interface ChangeBlocked {
    /** A delete is under way. */
    data object Deleting : ChangeBlocked

    /** A change to keep the secret on one computer is under way. */
    data object Keeping : ChangeBlocked

    /** A change to share the secret again is under way. */
    data object Sharing : ChangeBlocked

    /** The computer isn't answering. */
    data object NoAnswer : ChangeBlocked

    /** The phone is still waiting for its first reading of the vault. */
    data object Reading : ChangeBlocked

    /** The phone still doesn't know enough about this vault to make the change. */
    data object NotKnownYet : ChangeBlocked

    /** The computer doesn't allow changes from this phone. */
    data class NoChanges(val noChanges: io.cortexkit.alfonso.bridge.secrets.NoChanges) : ChangeBlocked

    /** Nothing on the card can be tapped for this change. */
    data object NotOffered : ChangeBlocked

    /** The person must first choose which version of this secret to keep. */
    data object ChooseVersionFirst : ChangeBlocked
}

/** Something that has ended, for the page to say once. */
data class Said(
    /** For `Secrets::put_away`. */
    val id: Long,
    /** The secret. For an SSH key its id. */
    val name: String,
    /** The computer that it was about. */
    val computer: String,
    /** What has ended. */
    val what: Ended,
)

/** How something has ended. */
sealed interface Ended {
    /** The vault has deleted the secret, on all computers that had it. */
    data object Deleted : Ended

    /** Nothing was deleted, because the secret isn't what the person had in front of them any more. */
    data object NotDeletedChanged : Ended

    /** Nothing was deleted, because of this. */
    data class NotDeleted(val why: Why) : Ended

    /** Nothing was deleted, because the check of the person didn't complete. */
    data object NotDeletedNotVerified : Ended

    /** Nothing was deleted, because this phone couldn't sign. */
    data object NotDeletedNotSigned : Ended

    /** The computer hasn't confirmed it, and the secret is still there. */
    data object NotConfirmedStillThere : Ended

    /** Nobody can say whether it was deleted. */
    data object NotKnown : Ended

    /** The permission had ended already. */
    data object RevokedBefore : Ended

    /** The vault surely hasn't begun to end a permission that another computer reports. */
    data object RevocationNotStarted : Ended

    /** After the last attempt ended, the vault's list didn't have the secret. */
    data object NotSaved : Ended

    /** It was saved, and somebody has deleted it since. */
    data object DeletedSince : Ended

    /** The person has left its page, and then the vault refused it. The bytes are gone. */
    data class SavingRefused(val why: Why) : Ended

    /** The person has left the page of a saved key, and nobody knows whether their change was saved. */
    data class LeftUnclear(val sentence: Sentence) : Ended

    /** Keeping it on this computer only has ended like this. */
    data class KeptOnOne(val end: KeepEnd) : Ended

    /** Sharing it with all computers again has ended like this. */
    data class SharedAgain(val end: KeepEnd) : Ended
}

/** How keeping a secret on one computer has ended, or sharing it again. */
sealed interface KeepEnd {
    /** The computer has done it. */
    data object Done : KeepEnd

    /** The answer was lost, and the list shows that nothing has happened. */
    data object NotConfirmedStillAsBefore : KeepEnd

    /** Nothing has happened, because the secret isn't what the person had in front of them any more. */
    data object RowChanged : KeepEnd

    /** Nothing has left, because that computer's own row is another one. */
    data class NotTheSame(val notTheSame: io.cortexkit.alfonso.bridge.secrets.NotTheSame) : KeepEnd

    /** Nothing has happened: the computer doesn't have the secret any more. */
    data object Gone : KeepEnd

    /** Nothing has happened, because of this. */
    data class NotDone(val why: Why) : KeepEnd

    /** Nobody can say what became of it. */
    data object NotKnown : KeepEnd
}

/** Why the row of a computer isn't the one on the page. */
enum class NotTheSame {
    /** It doesn't have the secret. */
    Gone,

    /** It has something else under this name, or another version of it. */
    Another,

    /** It's kept only there already. */
    OnlyThereAlready,

    /** It sees different values under this name. */
    ChooseVersionFirst,

    /**
     * It has it and can't use it, or this version of the app can't read what it says. The others would delete their
     * good copies.
     */
    CantBeRead,
}

/** The sheet over the page. */
sealed interface Sheet {
    /** The question before a "Revoke". */
    data class Revoke(val revokeQuestion: RevokeQuestion) : Sheet

    /** The question before a "Revoke" of a permission that another computer reports. */
    data class RevokeReported(val reportQuestion: ReportQuestion) : Sheet

    /** The question before a "Delete". */
    data class Delete(val deleteQuestion: DeleteQuestion) : Sheet

    /** Which computer keeps the secret. */
    data class Keep(val keepQuestion: KeepQuestion) : Sheet

    /** A new secret. */
    data class Add(val formPage: FormPage) : Sheet

    /** Changing the websites of a saved key, or the key itself. It takes the place of the whole page. */
    data class Edit(val editPage: EditPage) : Sheet

    /** The key that an automation waits for. */
    data class Service(val servicePage: ServicePage) : Sheet
}

/** The question before a permission is taken back. */
data class RevokeQuestion(
    /** For `Secrets::confirm`. */
    val id: SheetId,
    /** The secret, or the id of the SSH key. */
    val name: String,
    /** Who loses it. */
    val holder: Holder,
    /** Where it counts. `null` for a computer that isn't paired with this phone. */
    val computer: At?,
    /** It counts on the computer whose vault is asked, so it ends at once. */
    val isHere: Boolean,
    /** So many versions of it end together. */
    val versions: Long,
)

/** The question before the page's vault is asked to end a permission that another computer reports. */
data class ReportQuestion(
    /** For `Secrets::confirm`. */
    val id: SheetId,
    /** The secret on the other computer. */
    val name: String,
    /** Who loses it. */
    val holder: Holder,
    /** The computer that says it allowed this. */
    val computer: ReportedComputer,
    /** The computer whose vault is asked. */
    val vault: At,
    /** That vault has a secret of its own with the same name, and nothing happens to it. */
    val hasSameName: Boolean,
    /**
     * Which one it is, when the page has another report for the same secret and holder. `null` when there's nothing to
     * confuse.
     */
    val scope: ReportedScope?,
)

/** The question before a secret is deleted. */
data class DeleteQuestion(
    /** For `Secrets::confirm`. */
    val id: SheetId,
    /** The secret. */
    val name: String,
    /** The computer whose vault does it. */
    val computer: At,
    /** All computers remove it, and so many saved versions of it go. `null`: only this one has it. */
    val everywhere: Long?,
    /** The computer where the password works, if it isn't the vault doing the deletion. */
    val ofAnother: MemberComputer?,
    /** When the vault forgets that it was asked, by its own clock. */
    val endsAt: Long,
    /** The person has said yes, and the check is open. */
    val isSigning: Boolean,
)

/** The question which computer keeps a secret. All others delete theirs. */
data class KeepQuestion(
    /** For `Secrets::pick` and `Secrets::keep_picked`. */
    val id: SheetId,
    /** The secret. */
    val name: String,
    /** The computers, in the order of pairing. Nothing is picked before the person has done so. */
    val computers: List<KeepChoice>,
    /** The picked one can keep it, and the button works. It's called by that computer. */
    val canKeep: Boolean,
)

/** One computer that could keep a secret. */
data class KeepChoice(
    /** Which one. */
    val computer: At,
    /** The person has picked it. */
    val isPicked: Boolean,
    /** How it stands with it. */
    val state: ChoiceState,
)

/** How it stands with a computer that could keep a secret. */
sealed interface ChoiceState {
    /** It can be picked. What it has is looked at then. */
    data object Free : ChoiceState

    /** It isn't connected, so it can't be picked. */
    data object NotConnected : ChoiceState

    /** It's connected and hasn't said yet whether it can do this. */
    data object NotKnownYet : ChoiceState

    /** Nothing can be changed there from this phone. */
    data class NoChanges(val noChanges: io.cortexkit.alfonso.bridge.secrets.NoChanges) : ChoiceState

    /** It's picked, and is asked for its own row. */
    data object Checking : ChoiceState

    /** It's picked, and has the same as the page. It can keep it. */
    data object Ready : ChoiceState

    /** It's picked, and its row isn't the one on the page. Nothing goes out. */
    data class NotTheSame(val notTheSame: io.cortexkit.alfonso.bridge.secrets.NotTheSame) : ChoiceState

    /** It's picked, and hasn't said what it has. Picking it once more asks again. */
    data class NoList(val why: Why) : ChoiceState
}

/** A text field whose content isn't sealed. */
data class TextField(
    /** What stands in it. */
    val text: String,
    /** What is wrong with it. An empty field isn't wrong, but nothing can be saved without it. */
    val trouble: TextTrouble?,
)

/** What is wrong with a text, by what the field is for. */
sealed interface TextTrouble {
    /** It's the field for a name. */
    data class Name(val nameTrouble: NameTrouble) : TextTrouble

    /** For an address or a website. */
    data class Address(val addressTrouble: AddressTrouble) : TextTrouble

    /** For the path below an address. */
    data class Path(val pathTrouble: PathTrouble) : TextTrouble

    /** For the name of the place that a key goes to. */
    data class Place(val placeTrouble: PlaceTrouble) : TextTrouble
}

/** What is wrong with a name. */
sealed interface NameTrouble {
    /** It doesn't begin with a letter or a digit, or it holds more than these, dots, hyphens and underscores. */
    data object Form : NameTrouble

    /** It's too long. */
    data class TooLong(
        /** So many characters are taken. */
        val most: Long,
    ) : NameTrouble

    /** The vault has a secret with this name, or is about to get one. */
    data object Taken : NameTrouble
}

/** One address of a key, with its path. */
data class AddressField(
    /** The address. */
    val address: TextField,
    /** The path that it's limited to. */
    val path: TextField,
    /** It counts for any one name directly below this one. */
    val anyBelow: String?,
)

/** A field whose content is sealed. */
sealed interface Field {
    /** The API key. */
    data object Key : Field

    /** The user name of a login. */
    data object User : Field

    /** The password of a login. */
    data object Password : Field

    /** The link for one-time codes. It may stay empty. */
    data object Link : Field

    /** The password for `sudo`. */
    data object Sudo : Field

    /** A field of a service's key. */
    data class Part(val fieldName: FieldName) : Field
}

/** A field of a service's key. The vault says which there are. */
data class FieldName(
    /** Its name for the vault. */
    val name: String,
    /** So many bytes are taken. */
    val most: Long,
)

/** What the page knows of a sealed field. */
data class SealedField(
    /** Which one. */
    val field: Field,
    /** Something stands in it. */
    val isFilled: Boolean,
    /** What is wrong with it. */
    val trouble: ValueTrouble?,
    /** The vault's own word for it, for a field of a service. */
    val label: String?,
    /** It takes a file, for example a private key. */
    val isAFile: Boolean,
    /** The vault describes it as text, so it can be read while editing it. */
    val isPlain: Boolean,
)

/** How far a saving is. */
sealed interface Saving {
    /** The fields can be edited. If something came to nothing before, this is why. */
    data class Editing(val why: Why?) : Saving

    /** It's being saved. */
    data object Under : Saving

    /** The save wasn't confirmed. "Try again" sends the same bytes; "Start over" throws them away. */
    data class Waits(val why: Why) : Saving
}

/** The form for a new secret. */
data class FormPage(
    /** For all calls about it. */
    val id: SheetId,
    /** The computer whose vault gets it. */
    val computer: At,
    /** What it is. */
    val kind: SecretKind,
    /** Its name. */
    val name: TextField,
    /** Where a key is used. */
    val addresses: List<AddressField>,
    /** There can be one more. */
    val canAddAddress: Boolean,
    /** One of the addresses is a number. The computer there needs a certificate that this one trusts. */
    val needsCertificate: Boolean,
    /** Where a key goes. */
    val place: PlaceKind,
    /** The name of the place. Nothing for a bearer token. */
    val placeName: TextField,
    /** The websites of a login. */
    val sites: List<TextField>,
    /** There can be one more. */
    val canAddSite: Boolean,
    /** The fields that are sealed. */
    val sealed: List<SealedField>,
    /** "Save" can be tapped. */
    val canSave: Boolean,
    /** How far it is. */
    val saving: Saving,
    /** For "Try again" and "Start over". */
    val savingId: SavingId?,
)

/** The sheet for the key that an automation waits for. */
data class ServicePage(
    /** For all calls about it. */
    val id: SheetId,
    /** The computer whose vault gets it. */
    val computer: At,
    /** What the vault says about the service. `null` until it has. */
    val about: About?,
    /** Why it hasn't. */
    val trouble: Why?,
    /** The fields that are sealed. */
    val sealed: List<SealedField>,
    /** "Save" can be tapped. */
    val canSave: Boolean,
    /** How far it is. */
    val saving: Saving,
    /** For "Try again" and "Start over". */
    val savingId: SavingId?,
    /** The vault has it, and the sheet can be closed. */
    val isSaved: Boolean,
)

/** A service, in the vault's words. */
data class About(
    /** Its name. */
    val name: String,
    /** The page where somebody gets such a key. Always `https`. */
    val keyPage: String?,
    /** The vault's own sentence for the place above the field, whole and word for word. */
    val note: String?,
    /** Voice and media can't use this key until the person allows it on the computer. */
    val mediaChoice: Boolean,
)
