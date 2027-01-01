// Made by rust/phone-mirror from rust/phone-core/src/pages.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.approval.RowsId
import io.cortexkit.alfonso.bridge.approval.TextId
import io.cortexkit.alfonso.bridge.chat.Aim
import io.cortexkit.alfonso.bridge.chat.Level
import io.cortexkit.alfonso.bridge.chat.Window
import io.cortexkit.alfonso.bridge.deletion.HoldId
import io.cortexkit.alfonso.bridge.devices.CardId
import io.cortexkit.alfonso.bridge.devices.Version
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.files.Limits
import io.cortexkit.alfonso.bridge.join.Secret
import io.cortexkit.alfonso.bridge.join.SignInWith
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.bridge.outbox.FileTrouble
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.question.AgainAction

/**
 * The page of one question, approval or card of the account, of a document or the notes on it, or of the permissions.
 * At most one is open at a time, except that a document and its notes are open together.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OpenPage {
    /** The page of a question. */
    data class Question(
        /** The question. Its id is the same on every computer. */
        val question: QuestionId,
        /** The computer that sent the alert, if the page is opened from one. It's asked first. */
        val sender: ComputerKey?,
    ) : OpenPage {
        override fun toString() = "Question(..)"
    }

    /** The page of an approval. */
    data class Approval(val approval: ApprovalKey) : OpenPage {
        override fun toString() = "Approval(..)"
    }

    /** The page of the notes on a document. The document lies under it, on a page of its own. */
    data class Notes(val notes: OpenNotes) : OpenPage {
        override fun toString() = "Notes(..)"
    }

    /** The page of a document: something that a chat names, that hangs on a question, or that the open notes are on. */
    data class Document(val document: OpenDocument) : OpenPage {
        override fun toString() = "Document(..)"
    }

    /**
     * The page of a new device, a removal or the deletion of the account, from its row in the bell. It's in
     * [View.Account].
     */
    data class Card(val card: CardId) : OpenPage {
        override fun toString() = "Card(..)"
    }

    /** The chat of a Fonso. */
    data class Chat(val chat: OpenChat) : OpenPage {
        override fun toString() = "Chat(..)"
    }

    /**
     * The transcript of a piece of work that a Fonso has given away. It's a chat that can only be read, on [View.Chat]
     * like every other one, and [Facts.whose][io.cortexkit.alfonso.bridge.chat.Facts.whose] says that it is. Steps and
     * documents open from it as from a chat. It has no [search][OpenPage.Search] and no commands, and whatever is said
     * about a message in it does nothing. When its computer isn't paired any more, the page is opened all the same and
     * [says so][Why.NotPaired].
     */
    data class Transcript(val transcript: OpenTranscript) : OpenPage {
        override fun toString() = "Transcript(..)"
    }

    /**
     * One step of the work in the chat that is open, over the chat. It's [Refused.Gone] when the chat isn't open any
     * more or doesn't have the call. Its page is [View.Step].
     *
     * **After the app was ended, a new core can't open it again,** and neither the search: both name an opening of the
     * chat, and that ended with the old core. Kotlin begins with the chat.
     */
    data class Step(val step: OpenStep) : OpenPage {
        override fun toString() = "Step(..)"
    }

    /**
     * The search in the open chat with this number, over the chat. Its page is [View.Search]. It's [Refused.Gone] when
     * that chat isn't open any more, and in the moment before anything of it is there.
     */
    data class Search(val chat: Long) : OpenPage {
        override fun toString() = "Search(..)"
    }

    /** What may be done without asking, in this form. Its page is [View.Permissions]. */
    data class Permissions(val form: PermissionsForm) : OpenPage {
        override fun toString() = "Permissions(..)"
    }

    /** The new-device request offered over setup, by the handle of that offer. */
    data class SetupRequest(val handle: Long) : OpenPage {
        override fun toString() = "SetupRequest(..)"
    }
}

/** Which chat is opened, and how. */
data class OpenChat(
    /** Whose chat. */
    val fonso: FonsoId,
    /** Where it opens: where the person left it, at the message of an alert, or at the end. */
    val aim: Aim,
)

/**
 * Which transcript is opened: what the row of a work, its card, one of its sessions or a step of a run names as its
 * transcript.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class OpenTranscript(
    /** The computer of the page that it's opened from. */
    val computer: ComputerKey,
    /** The program under whose name the session is known. */
    val harness: String,
    /** The session. */
    val session: String,
    /** What the work is called on that page. It's the title of this one. */
    val title: String,
    /** Who has given the work away. The way back leads there, and it's whom the worker asks. */
    val fonso: FonsoId,
) {
    override fun toString() = "OpenTranscript(..)"
}

/** Which step of the work is opened. */
data class OpenStep(
    /** The open chat, by the number that its batches have. */
    val chat: Long,
    /** The call, by the name that its row has ([Call.call][io.cortexkit.alfonso.bridge.chat.Call.call]). */
    val call: String,
)

/**
 * What the person does on an open page.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface PageInput {
    /** On the page of a question. */
    data class Question(val what: OnQuestion) : PageInput {
        override fun toString() = "Question(..)"
    }

    /** On the page of an approval. */
    data class Approval(val what: OnApproval) : PageInput {
        override fun toString() = "Approval(..)"
    }

    /** On the page of a document's notes, and on the sheet of an earlier version over it. */
    data class Notes(val what: OnNotes) : PageInput {
        override fun toString() = "Notes(..)"
    }

    /** On the page of a document. */
    data class Document(val what: OnDocument) : PageInput {
        override fun toString() = "Document(..)"
    }

    /** On the page of a card of the account. */
    data class Card(val what: OnCard) : PageInput {
        override fun toString() = "Card(..)"
    }

    /** On the page of a chat. */
    data class Chat(val what: OnChat) : PageInput {
        override fun toString() = "Chat(..)"
    }

    /** With commands in the message field of an open chat. It names the page of the chat. */
    data class Commands(val what: OnCommands) : PageInput {
        override fun toString() = "Commands(..)"
    }

    /** On the page of a step of the work. */
    data class Step(val what: OnStep) : PageInput {
        override fun toString() = "Step(..)"
    }

    /** In the search of a chat. */
    data class Search(val what: OnSearch) : PageInput {
        override fun toString() = "Search(..)"
    }

    /** On the page of the permissions. */
    data class Permissions(val what: OnPermissions) : PageInput {
        override fun toString() = "Permissions(..)"
    }
}

/** What the person does on the page of a chat. */
sealed interface OnChat {
    /**
     * They see these rows now. To be said once for each screen that is scrolled and when the page comes to rest, never
     * for each frame.
     */
    data class Sees(val window: Window) : OnChat

    /**
     * These rows are near, for the small pictures and the links in them and for the colors of their code: always both
     * lists whole. To be said when the page comes to rest and once for each screen that is scrolled, and again when the
     * screen has got other rows. Only what is near is loaded, asked about and colored. [Content.ChatPictures] says how
     * a picture looks, [Content.ChatLinks] what a link opens, and colors come as changes of the row.
     */
    data class Near(
        /** The rows of which some is on the screen, from the top to the bottom. */
        val onScreen: List<String>,
        /** Those up to a screen away, the nearest first. */
        val beside: List<String>,
    ) : OnChat

    /** They open or close a stretch of work. */
    data class Folds(
        /** The key of its line. */
        val line: String,
        /** Whether it's open now. */
        val open: Boolean,
    ) : OnChat

    /**
     * They want to see more or less of the Fonso's work. It's kept for this Fonso, and on a transcript for all
     * transcripts together.
     */
    data class Shows(val level: Level) : OnChat

    /**
     * They want to go to this place: a hit of the search, an alert, a link. The page shows the stretch of the chat
     * around it. [Batch.opens][io.cortexkit.alfonso.bridge.chat.Batch.opens] says where it is, and
     * [Facts.looking][io.cortexkit.alfonso.bridge.chat.Facts.looking] how the search for it goes. Nothing of the page
     * begins anew.
     */
    data class LookFor(
        /** The place. */
        val goal: io.cortexkit.alfonso.bridge.chat.Goal,
        /** The alert's sealed event time, if there was one: see [Aim.At][io.cortexkit.alfonso.bridge.chat.Aim.At]. */
        val sent: Long?,
    ) : OnChat

    /** "Back to newest messages". */
    data object ToEnd : OnChat

    /**
     * They take back a message that couldn't be sent, or of which nobody knows whether it arrived, by the key of its
     * row. It's for a row that says [Says.Person][io.cortexkit.alfonso.bridge.chat.Says.Person]. One that says
     * [Says.Own][io.cortexkit.alfonso.bridge.chat.Says.Own] is still in the outbox, and [Kind.OnMessage] is for that.
     *
     * Also "Delete" for one that waits, when its row [offers][Person.offersDelete] it.
     */
    data class TakesBack(val key: String) : OnChat
}

/**
 * What the person does on the page of a new device or a removal. The meaning of each stands at the event of the same
 * name in `phone_devices::Event`.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnCard {
    data class Tap(val tap: io.cortexkit.alfonso.bridge.devices.Tap) : OnCard {
        override fun toString() = "Tap(..)"
    }
    data object CloseField : OnCard

    /** After each keystroke, with the whole text of the field. **Keep it out of every record.** */
    data class Typed(val version: Version, val text: io.cortexkit.alfonso.bridge.devices.Typed) : OnCard {
        override fun toString() = "Typed(..)"
    }
    data class Confirm(val version: Version) : OnCard {
        override fun toString() = "Confirm(..)"
    }
}

/**
 * What the person does on the page on which they ask for the deletion of the account. The meaning of each stands at the
 * event of the same name in `phone_deletion::Event`. One for a step that has just ended does nothing.
 */
sealed interface OnDeleting {
    /** The row in the settings was tapped. */
    data object Open : OnDeleting

    /** "Continue", below what is deleted and what stays. */
    data object Continue : OnDeleting

    /**
     * The person has chosen a way to sign in. On the page after the request it's the second step, and only Apple's
     * counts there.
     */
    data class SignIn(val way: SignInWith) : OnDeleting

    /** The code from the mail. */
    data class EnterCode(val code: Secret) : OnDeleting

    /** The person wants another mail. */
    data object SendAgain : OnDeleting

    /** **The person has held the button for its whole time.** Only this sends the request. */
    data class Held(val hold: HoldId) : OnDeleting

    /** "Check again", when nobody knows what has become of the request. */
    data object LookAgain : OnDeleting

    /** One step back. */
    data object Back : OnDeleting
}

/** What the person does about new devices beside the page of a card, and about the deletion of the account. */
sealed interface OnAccount {
    /**
     * An alert of the account was tapped. Show [View.Account], which says how far it is, and go where [Given.Show]
     * says.
     */
    data object AlertTapped : OnAccount

    /**
     * An alert that a computer was added was tapped. Show the bell. Its card comes over it if exactly one addition
     * waits.
     */
    data object AdditionTapped : OnAccount

    /** "Try again" or "Check again", also on the page of a card. */
    data object LookAgain : OnAccount

    /** "Set up approvals", on the page of a card or in the settings. */
    data object SetUp : OnAccount

    /** The settings with "Set up approvals" are left. The page of a card needs none. */
    data object LeaveSetUp : OnAccount

    /**
     * "Cancel deletion", in the bell or on the page of the deletion, with its [id][Deletion.id]. It goes out at once.
     */
    data class CancelDeletion(val deletion: CardId) : OnAccount

    /**
     * Something on the page on which the person asks for the deletion, or its row in the settings. **It can hold
     * secrets: keep it out of every record.** The return from the browser is the same command as for the first sign-in,
     * [OnJoining.Returned].
     */
    data class Delete(val what: OnDeleting) : OnAccount

    /** An account alert was tapped over setup. It can only lead to a new-device request, not the bell. */
    data object SetupAlertTapped : OnAccount

    /** The phone returned to setup after really leaving the app. */
    data class SetupReturned(
        /** Distinguishes the list of this visit from older ones. */
        val visit: Long,
    ) : OnAccount
}

/**
 * What the person does on the page of a question. The meaning of each stands at the event of the same name in
 * `phone_question::Event`.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnQuestion {
    /** The text in a field has changed. */
    data class Typed(
        val field: io.cortexkit.alfonso.bridge.question.Field,
        val number: Long,
        val text: String,
    ) : OnQuestion {
        override fun toString() = "Typed(..)"
    }

    /**
     * The person has picked an option of a question to which there is one answer. For a plain question it's the first
     * of the two taps that send it.
     */
    data class Chose(val question: String?, val option: String) : OnQuestion {
        override fun toString() = "Chose(..)"
    }

    /** The person has ticked an option of a form's question with several answers, or has taken the tick back. */
    data class Ticked(val question: String, val option: String, val on: Boolean) : OnQuestion {
        override fun toString() = "Ticked(..)"
    }

    /** The person wants to answer in their own words, or not any more. What was typed there stays. */
    data class OwnWords(val question: String?, val on: Boolean) : OnQuestion {
        override fun toString() = "OwnWords(..)"
    }

    /** The person has pressed one of the two buttons beside a number. */
    data class Stepped(val question: String, val up: Boolean) : OnQuestion {
        override fun toString() = "Stepped(..)"
    }

    /** The person sends the answer. The first tap only makes the page ask for the second one. */
    data class Send(val page: Long) : OnQuestion {
        override fun toString() = "Send(..)"
    }

    /**
     * The person sends what stands in [Field.Words][io.cortexkit.alfonso.bridge.question.Field.Words], with the button
     * beside it. An option that is chosen is taken back: the first tap on it doesn't count for the words, so they need
     * two of their own.
     */
    data class SendWords(val page: Long) : OnQuestion {
        override fun toString() = "SendWords(..)"
    }

    /** The person says yes to a proposal. One press is enough, and for a retirement the screen makes it a long one. */
    data class Approve(val page: Long) : OnQuestion {
        override fun toString() = "Approve(..)"
    }

    /**
     * The person says no to a proposal, with what stands in
     * [Field.Reply][io.cortexkit.alfonso.bridge.question.Field.Reply].
     */
    data class Decline(val page: Long) : OnQuestion {
        override fun toString() = "Decline(..)"
    }

    /**
     * The person sends what stands in [Field.Back][io.cortexkit.alfonso.bridge.question.Field.Back], with the photos
     * beside it. Nothing is sent when that page had other words or photos than there are now.
     */
    data class AskBack(val page: Long) : OnQuestion {
        override fun toString() = "AskBack(..)"
    }

    /**
     * The person puts the question off, with what stands in
     * [Field.Note][io.cortexkit.alfonso.bridge.question.Field.Note].
     */
    data object Keep : OnQuestion

    /** The person doesn't want to put it off any more. */
    data object TakeBack : OnQuestion

    /** Show the note field for an action on a closed question, or confirm it once the field is shown. */
    data class Again(val page: Long, val action: AgainAction, val confirm: Boolean) : OnQuestion {
        override fun toString() = "Again(..)"
    }

    /** Close the note field without sending. */
    data class CancelAgain(val page: Long) : OnQuestion {
        override fun toString() = "CancelAgain(..)"
    }

    /** The person dismisses the question. It takes two taps, like the answer. */
    data class Dismiss(val page: Long) : OnQuestion {
        override fun toString() = "Dismiss(..)"
    }

    /**
     * The person takes back what is on its way: the answer, the question back or the dismissal. Only while
     * [Sending.canBeTakenBack][io.cortexkit.alfonso.bridge.question.Sending.canBeTakenBack] says so.
     */
    data object Recall : OnQuestion

    /** The person deletes the words in [Page.ownWords][io.cortexkit.alfonso.bridge.question.Page.ownWords]. */
    data class DeleteWords(val page: Long) : OnQuestion {
        override fun toString() = "DeleteWords(..)"
    }

    /**
     * "Answer without the notes": the next answer leaves them on the phone. Nothing is sent by it. It ends as soon as
     * the person writes, changes or deletes a note.
     */
    data object WithoutNotes : OnQuestion

    /** The person wants to look for the question again now. */
    data object TryNow : OnQuestion
}

/**
 * What the person does on the page of an approval. Android shows the options that allow more unfolded, so it never
 * sends `phone_approval::Event::Folded`.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface OnApproval {
    /** They tap an option. */
    data class Tap(val tap: io.cortexkit.alfonso.bridge.approval.Tap) : OnApproval {
        override fun toString() = "Tap(..)"
    }

    /** What size the editor holds, without its value. */
    data class FieldChanged(
        /** The version shown on the field, not the page version. */
        val version: io.cortexkit.alfonso.bridge.approval.Version,
        /** The editor's UTF-8 byte count. */
        val bytes: Long,
    ) : OnApproval {
        override fun toString() = "FieldChanged(..)"
    }

    /** The person submits the sealed field. The carrier is emptied as soon as the event is handled. */
    data class Send(val tap: io.cortexkit.alfonso.bridge.approval.Tap, val typed: TypedSecret) : OnApproval {
        override fun toString() = "Send(..)"
    }

    /** They choose a thing, or take it back. */
    data class Pick(
        /** The version of the page on which it was done. */
        val version: io.cortexkit.alfonso.bridge.approval.Version,
        /** The section's key. */
        val section: String,
        /** The thing's id. */
        val thing: String,
        /** Whether it's chosen now. */
        val on: Boolean,
    ) : OnApproval {
        override fun toString() = "Pick(..)"
    }

    /** They tap the yes of a card whose yes is a signature. It names what the button said. */
    data class Allow(val allow: io.cortexkit.alfonso.bridge.approval.Allow) : OnApproval {
        override fun toString() = "Allow(..)"
    }

    /** They switch one of several requests on or off. */
    data class Switch(
        /** The version of the page on which it was done. */
        val version: io.cortexkit.alfonso.bridge.approval.Version,
        /** The request's id. */
        val thing: String,
        /** Whether it's on now. */
        val on: Boolean,
    ) : OnApproval {
        override fun toString() = "Switch(..)"
    }

    /** They choose how long. */
    data class Length(
        /** The version of the page on which it was done. */
        val version: io.cortexkit.alfonso.bridge.approval.Version,
        /** The id of the length. */
        val length: String,
    ) : OnApproval {
        override fun toString() = "Length(..)"
    }

    /** They tick the box "Also in this project's other worktrees", or take the tick back. */
    data class Worktrees(
        /** The version of the page on which it was done. */
        val version: io.cortexkit.alfonso.bridge.approval.Version,
        /** Whether it's ticked now. */
        val on: Boolean,
    ) : OnApproval {
        override fun toString() = "Worktrees(..)"
    }

    /**
     * The end of the text with this number is on the screen, or was. Until it's said, no yes to its card can be tapped.
     * The page names the number in [ToRead][io.cortexkit.alfonso.bridge.approval.ToRead]. Once is enough, and it's said
     * only of a text that is drawn.
     */
    data class TextWasRead(val text: TextId) : OnApproval {
        override fun toString() = "TextWasRead(..)"
    }

    /**
     * The last one of these rows is on the screen, or was, on the page or on a sheet of their own. Until it's said, the
     * yes that signs them can't be tapped. The number is in [Rows][io.cortexkit.alfonso.bridge.approval.Rows].
     */
    data class RowsWereRead(val rows: RowsId) : OnApproval {
        override fun toString() = "RowsWereRead(..)"
    }

    /**
     * They want the card to be read again, its text to be opened again, or what the ticks allow to be asked for again.
     */
    data object LookAgain : OnApproval

    /** They choose a folder without answering the card. */
    data class ChooseFolder(
        /** The version of the page on which the folder was shown. */
        val version: io.cortexkit.alfonso.bridge.approval.Version,
        /** The option id for the folder. */
        val option: String,
    ) : OnApproval {
        override fun toString() = "ChooseFolder(..)"
    }
}

/**
 * A post in a room. The [Command.id] of its command is its id for ever, so the same command twice is one post. It names
 * the [Command.computer] through which the person reads the room.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Post(
    /** The room. */
    val room: RoomId,
    /** The words. With them the draft of this room ends. */
    val text: String,
    /**
     * The edition of the field that the words come from, as for a [Kind.Draft]. When the core has changed the field
     * since, it's [Refused.Changed], and nothing is sent.
     */
    val edition: Long,
    /**
     * It wakes those whom it addresses at once, also at night: the switch above the field was on. The core sends it
     * only for words with which [FieldInRoom.mayBeUrgent] is true, whatever stands here.
     */
    val urgent: Boolean,
    /**
     * The post that it answers, by its [number][PostRow.seq], as the field of the room has it. It goes out also when
     * that post is gone or can't be read any more.
     */
    val answers: Long?,
) {
    override fun toString() = "Post(..)"
}

/**
 * A message to a Fonso, wherever it lives. The [Command.id] of its command is its id for ever, so the same command
 * twice is one message.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class ToFonso(
    /** The Fonso. */
    val fonso: FonsoId,
    /** The words. With them the draft of this Fonso ends. */
    val text: String,
    /** The edition of the field that they come from, as for a [Post]. */
    val edition: Long,
    /** The files that go with them, in their order, out of those that the draft has. Files alone are a message, too. */
    val files: List<FileId>,
) {
    override fun toString() = "ToFonso(..)"
}

/**
 * What stands in a field and wasn't sent.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class InField(
    /** The words. */
    val text: String,
    /** When they were saved, in Unix milliseconds. `null` when nothing stands there. */
    val at: Long?,
    /**
     * The edition of the words. It goes up whenever the core itself changes them, and whoever saves or sends the words
     * of this field names it. Words that a screen has kept itself, with a lower one, count for nothing against these,
     * whatever [InField.at] says.
     */
    val edition: Long,
    /** Where the cursor goes, in UTF-16 units. `null` for the end. */
    val cursor: Long?,
    /**
     * For a room: the number of the post that the words answer. The page of the room says what stands above the field
     * for it, see [RoomPageFacts.answers].
     */
    val answers: Long?,
    /** For a room: the switch "Urgent" is on. */
    val urgent: Boolean,
    /** The files, in their order. */
    val files: List<File>,
    /**
     * What the chat takes in one message, as far as its computer has said it. `null` for a room, which takes no files.
     */
    val takes: Limits?,
    /**
     * Why these files couldn't be sent together now. Words and files that come back after an [OnMessage.Edit] can be
     * more than one message carries, and nothing of them is thrown away.
     */
    val trouble: FileTrouble?,
) {
    override fun toString() = "InField(..)"
}

/**
 * What the person does with a message or a post that hasn't arrived for sure. Its `offers` say which of them there are.
 */
enum class OnMessage {
    /** Don't wait for the next try. */
    TryNow,

    /**
     * Send it again after it has stopped. If the computer keeps a final answer under its id, it gets that of this
     * command.
     */
    SendAgain,

    /**
     * Give the words back to the field that they came from, and end the message. Words that stand there by now stay
     * below them. With a post its choices come back, too: which post it answers, unless the field answers another one
     * by now, and that it's urgent, unless there are other words.
     *
     * **For a message that waits at its computer it takes two.** The first one asks the computer to let go of it. When
     * its reply is [End.Done], the message has only stopped, and nothing has touched the field. The screen then gives
     * the second one by itself, as if the person had tapped it. So the words come at a moment that the screen knows,
     * and can't be overwritten by what the person types meanwhile. **It does the same when it opens a chat with a
     * message that has stopped as `TakenBack`:** the app had ended in between.
     */
    Edit,

    /** End the message. One that waits at its computer goes only when that one has let go of it. */
    Delete,
}

/** The content of [View.Rooms]: what the person has posted and what the rooms don't show yet. */
data class RoomsFacts(
    /** The posts in their order. */
    val posts: List<RoomPost>,
    /** Posts of another version of the app, whose words this one can't read. They can only be deleted. */
    val unreadable: List<MessageId>,
)

/**
 * A command from before the start that may have run. Nobody can ask what became of it, so the person has to be told.
 */
data class MayHaveRun(
    /** The command. [Kind.Told] names it. */
    val id: Long,
    /** What it does. */
    val kind: io.cortexkit.alfonso.bridge.changes.Kind,
    /** The computer it went to. `null` if it isn't paired any more. */
    val computer: ComputerKey?,
)

/**
 * Messages, posts, notes or the ends of calls still wait although the app has left the front. For half a minute the
 * core stays connected and brings them on their way by itself, so nothing here has an earlier time than the end of
 * that.
 */
data class Waits(
    /**
     * The computers that have to be reached for them, each with the time of day in Unix milliseconds before which
     * nothing can go there. It's in the past when something could go at once. For a message whose Fonso has no known
     * chat it's the computer that says where the Fonso is.
     */
    val computers: List<Pair<ComputerKey, Long>>,
)
