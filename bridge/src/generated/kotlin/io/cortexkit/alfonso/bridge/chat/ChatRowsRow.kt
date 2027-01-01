// Made by rust/phone-mirror from rust/phone-chat/src/rows/row.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.causes.MessageStanding
import io.cortexkit.alfonso.bridge.display.Form
import io.cortexkit.alfonso.bridge.display.RowCard
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.bridge.outbox.MessageId
import io.cortexkit.alfonso.bridge.outbox.TakingBack
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.words.Written

data class ChangedFile(val what: String, val path: String, val added: Long, val removed: Long)

/**
 * One row of a chat's page.
 *
 * It holds words that are ready to be drawn, and no size and no color. What a Fonso has written is
 * [Written][io.cortexkit.alfonso.bridge.words.Written], in blocks. What the person has typed, and the lines of the app,
 * are texts as they are. It doesn't name its stored message. `Chats::message_of` says it when it's needed.
 */
data class Row(
    /** Its name. */
    val key: String,
    /** Language of the finished app text. Drawing caches also use their stable name for this row. */
    val language: String,
    /** When it happened, in Unix milliseconds. A stretch takes its first part's moment. */
    val at: Long?,
    /** What stands between it and the row before it. */
    val above: Above,
    /** The line of the stretch that it's shown under, if it's inside an opened one. */
    val under: String?,
    /**
     * The person has stopped the Fonso in the middle of these words, and the model doesn't have them. They are drawn
     * grey and can only be copied: there's no other menu, no quote, no reply and no link. A line below the last of such
     * rows says so in words. When the chat goes on, all of them go.
     */
    val isStopped: Boolean,
    /** What it says. */
    val says: Says,
)

/** What stands between a row and the one before it. */
enum class Above {
    /** The usual room between two things of a chat. */
    Apart,

    /** The smaller room between a stretch's line and the first row under it. */
    UnderLine,

    /** Nothing. It goes on in the same block of work as the row before it. */
    SameBlock,
}

/** What a row says, by its kind. */
sealed interface Says {
    /** What the person wrote. */
    data class Person(val person: io.cortexkit.alfonso.bridge.chat.Person) : Says

    /** What the person wrote and the Fonso doesn't have yet. */
    data class Own(val own: io.cortexkit.alfonso.bridge.chat.Own) : Says

    /** What the Fonso said to the person. */
    data class Words(val words: io.cortexkit.alfonso.bridge.chat.Words) : Says

    /** What the Fonso wrote to nobody, between its calls. */
    data class Aside(
        /** The words. */
        val words: Written,
        /** How they arrive. */
        val flow: Flow,
    ) : Says

    /** The line of a stretch of work. */
    data class Stretch(val stretch: io.cortexkit.alfonso.bridge.chat.Stretch) : Says

    /** One call of a tool. */
    data class Call(val call: io.cortexkit.alfonso.bridge.chat.Call) : Says

    /** What the Fonso thought. */
    data class Thinking(
        /** The words. */
        val words: Written,
        /** They have left what the Fonso keeps in mind. */
        val dropped: Boolean,
        /** How they arrive. */
        val flow: Flow,
    ) : Says

    /** A line of the app about the chat, or a module's own line to the Fonso. */
    data class Note(val note: io.cortexkit.alfonso.bridge.chat.Note) : Says

    /** What reached the Fonso from elsewhere: posts in rooms, work that was delivered, notices. */
    data class Arrivals(
        /** How they came together, such as "Woken" and the time, when they did. */
        val delivery: Pair<String, String>?,
        /** Each of them. */
        val rows: List<Letter>,
    ) : Says

    /**
     * A message of a module that has a view of its own. It stands in the place of [Says.Arrivals], with everything that
     * is there.
     */
    data class Notice(val notice: io.cortexkit.alfonso.bridge.chat.Notice) : Says

    /** A voice call with the Fonso that is over. */
    data class VoiceCall(val voiceCall: io.cortexkit.alfonso.bridge.chat.VoiceCall) : Says

    /** A message between two Fonsos. This one has sent it or got it, and the letter says which. */
    data class BetweenFonsos(val letter: Letter) : Says

    /** A question of the Fonso to the person. */
    data class Question(val question: io.cortexkit.alfonso.bridge.chat.Question) : Says

    /** What the Fonso added to a question of its own. */
    data class Answer(val answer: io.cortexkit.alfonso.bridge.chat.Answer) : Says

    /** A set of changes that the Fonso shows the person. */
    data class Changes(val changes: io.cortexkit.alfonso.bridge.chat.Changes) : Says

    /** Pictures, videos, files and links that the Fonso sent. */
    data class Pictures(val pictures: List<Picture>) : Says

    /** The Fonso works. It's the last row while it does. */
    data class Now(
        /** What it's doing, for a page that doesn't show its work. Without the dots at the end. */
        val doing: String?,
    ) : Says
}

/**
 * Whether a text still grows, and which part of it is new.
 *
 * Words come at the pace of reading already, so the screen draws them at once. It can let the new ones fade in by
 * drawing alone: this says where they begin and when they came.
 */
data class Flow(
    /** More may come. */
    val grows: Boolean,
    /**
     * The part from here on is new to the screen, and has waited since that moment. None when all of it was there
     * before the page was opened.
     */
    val fresh: Fresh?,
)

/** Where the new part of a text begins. */
data class Fresh(
    /**
     * So many units of UTF-16 of the row's words stand before it, over all of its texts in the order in which one reads
     * (`Block::texts`).
     */
    val from: Long,
    /** When the first of these words came, on the clock of the display. */
    val since: Long,
)

/** What the person wrote. */
data class Person(
    /** The words. */
    val text: String,
    /** The Fonso's words that they quote. */
    val quote: String?,
    /** What they are about, when they weren't written to the chat itself. */
    val about: String?,
    /** What is attached. */
    val files: List<File>,
    /** How the message stands. */
    val stands: Stands,
    /**
     * The same in words, for one that hasn't reached the Fonso. The outbox of this phone doesn't have such a message:
     * it was written on another device, or the app was installed anew since.
     */
    val says: String?,
    /** Why it couldn't be sent, in words. */
    val why: String?,
    /** Whether to say so under it. Of several that wait alike only the last one does. */
    val showsStands: Boolean,
    /**
     * The message, for what the person does about one that couldn't be sent. `null` when nothing is
     * [offered][Person.offers].
     */
    val id: MessageId?,
    /**
     * What the person can do about a message that couldn't be sent, in the order of the buttons. Empty for every other
     * one.
     */
    val offers: List<OnRefused>,
    /** It waits, another device has sent it, and the person can delete it now (`Event::TakesBack`). */
    val offersDelete: Boolean,
    /** The person has deleted it, and nobody has said yet whether that has worked. The row goes when it has. */
    val isTakenBack: Boolean,
    /**
     * The person has deleted it, and it's still there. It stands here until they try it again or the message stands
     * otherwise.
     */
    val stays: Stays?,
    /** When it was sent, in words. */
    val time: String,
)

/**
 * What the person can do about a message that couldn't be sent and that this phone's outbox doesn't have: another
 * device has sent it.
 *
 * **"Send again" and "Edit" are commands about the message,** by its [Person.id], as for one of this phone. The
 * computer lets go of the message first, and only then something happens. Until then the row says [Own] with
 * [Own.takingBack], and when it comes to nothing, it's this row again.
 */
enum class OnRefused {
    /**
     * Its words go as a new message of this phone. Not offered when the list has only the beginning of them, or when
     * files belong to it, which are on the other device.
     */
    SendAgain,

    /** The Fonso's model can't answer any more: the list of models opens. That changes nothing about the message. */
    ChooseModel,

    /**
     * Its words go into the field, in front of what stands there. Files don't come along. Not offered when the list has
     * only the beginning of the words.
     */
    Edit,

    /** It goes, by `Event::TakesBack` with the key of its row. */
    Delete,
}

/** Why a message that the person has deleted is still there. */
enum class Stays {
    /** The Fonso has it already. */
    HasArrived,

    /** It didn't work, and the message goes on waiting. */
    StillWaits,

    /** The same, and no message can be taken back in this chat now. */
    CannotBe,
}

/** How a message of the person stands. */
enum class Stands {
    /** The computer has it, and the Fonso hasn't read it yet. */
    Waiting,

    /** The Fonso has it. */
    Sent,

    /** It couldn't be sent. The person can take it back (`Event::TakesBack`). */
    Failed,

    /** Nobody can say whether it arrived. The person can take it back, too. */
    Unknown,
}

/**
 * A message of the person that hasn't reached the Fonso, as the outbox has it.
 *
 * When the Fonso has it, the same row says [Person], with the same words and files.
 */
data class Own(
    /** The message, for whatever the person does with it. */
    val id: MessageId,
    /** The words. */
    val text: String,
    /** The Fonso's words that they quote. */
    val quote: String?,
    /** What is attached. */
    val files: List<File>,
    /** What the row says and does while the message is still in the outbox. */
    val standing: MessageStanding,
    /** The computer on which the reason's action would be taken. */
    val helpOn: ComputerKey?,
    /** The program card to show in place of the usual reason, when one can be read. */
    val programCard: ProgramCard?,
    /**
     * The person has taken it back while it waited at its computer, and nobody has said yet whether that has worked.
     */
    val takingBack: TakingBack?,
    /** Whether to say so under it. Of several that wait alike only the last one does. */
    val showsState: Boolean,
    /** What the shared account-wait rules say under it, when it needs an account. */
    val accountWait: String?,
    /** The explanation stands below the row, not just behind the warning mark. */
    val showsWaitStrip: Boolean,
    /** The timed account or spending wait stands below the row without opening an action card. */
    val showsWaitSummary: Boolean,
    /** Edit or Delete first asks the computer to release the message. */
    val takeBackFirst: Boolean,
    /** Finish an interrupted Edit when the chat opens again. */
    val finishEdit: Boolean,
    /** Editing the words is the primary way to recover. */
    val editFirst: Boolean,
    /** A second copy may arrive if the person sends this again. */
    val warnTwoCopies: Boolean,
    /**
     * It has stopped because the Fonso's model can't answer any more, so beside the others there's the way to the list
     * of models.
     */
    val offersModels: Boolean,
    /** When it was written, in words. */
    val time: String,
)

/** Identifies the program that a computer couldn't use to receive a message. */
data class ProgramCard(
    /** The computer that refused it. It may not be the Fonso's current computer. */
    val computer: ComputerKey,
    /** The program named in the refusal, if any. */
    val program: Program?,
    /** The program used by the refused chat. */
    val harness: String,
    /** A copy is installed but can't run. */
    val isBroken: Boolean,
    /** A retry can result in a fresh refusal for the same program. */
    val since: Long,
)

/** A file with a message of the person. */
data class File(
    /** Its name. */
    val name: String,
    /** Its type, when it's known. */
    val mime: String?,
    /** Its size. */
    val bytes: Long?,
    /** How large it's drawn, for a picture or a video, so that its place can be kept before it's there. */
    val size: Pair<Long, Long>?,
    /** By which its picture is fetched from the computer. */
    val sha256: String?,
    /**
     * The phone's own copy, as long as the page knows it. It's shown until the computer's picture is there, so nothing
     * blinks.
     */
    val own: FileId?,
    /** How much of it the computer has, in bytes, while it's on its way there. */
    val sent: Long?,
    /**
     * What a tap on it opens. None when nobody can give it out: it has gone into the project as a file, or it's still
     * on its way.
     */
    val opens: FileOpens?,
)

/**
 * What a tap on a file of a chat opens. **The screen only hands it back as it is.**
 *
 * It doesn't name the computer, because the chat can have moved since the row was made. Whoever opens it asks where the
 * chat is at that moment (`Chats::drawn_at`).
 */
data class FileOpens(
    /** By what the computer knows it. */
    val by: FileKey,
    /** What the row calls it. */
    val name: String?,
    /** Its type, when the row says it. */
    val mime: String?,
)

/** By what a file of a chat is known. */
sealed interface FileKey {
    /** The SHA-256 of its bytes: something that the person has sent or that a tool has returned. */
    data class Checksum(val text: String) : FileKey

    /** The artifact as which the Fonso has sent it. */
    data class Artifact(
        /** Its id. */
        val id: String,
        /** The stored message that sent it. A small picture of it is asked for with both. */
        val message: String?,
    ) : FileKey
}

/** What the Fonso said to the person. */
data class Words(
    /** The words. */
    val words: Written,
    /** They were sent as a message and stand in a bubble. Others stand on the page. */
    val bubble: Boolean,
    /** The person's words that they answer. */
    val quote: String?,
    /** What they are about, when that isn't the chat itself. */
    val about: String?,
    /** When they were said, in words. Empty while they are being written. */
    val time: String,
    /** How they arrive. */
    val flow: Flow,
)

/** The line of a stretch of work. */
data class Stretch(
    /** What was done: "Read 3 files", "Ran 2 commands". */
    val done: List<String>,
    /** How many of its calls failed. */
    val failed: Long,
    /** How long it took, in words. */
    val took: String,
    /** From when to when it went on, in milliseconds since 1970, if it was long. */
    val fromTo: Pair<Long, Long>?,
    /** What its results cost the Fonso, in tokens. */
    val tokens: Long?,
    /** Whether its rows are shown under it. */
    val open: Boolean,
)

/** One call of a tool. */
data class Call(
    /** What stands before it. */
    val sign: Sign,
    /** What it did it to: a file's name, a command. */
    val title: String,
    /** The quieter second part: a file's folder, an app's name. */
    val detail: String,
    /** The title is code. */
    val code: Boolean,
    /** A title that is too long is cut in its middle, so that its end stays. */
    val cutMiddle: Boolean,
    /** How it stands. */
    val state: CallState,
    /** It failed. */
    val failed: Boolean,
    /** It ended without a result, rather than returning an error. */
    val unanswered: Boolean,
    /** Its result has left what the Fonso keeps in mind, or is about to. */
    val dropped: Boolean,
    /** What it has to say under its line: the question that it asked, the post that it wrote. */
    val body: Written?,
    /** How long it took, in words. */
    val took: String,
    /** When it began, in milliseconds since 1970. Zero when it isn't running or the start isn't known. */
    val began: Long,
    /**
     * How high the row is: its line, and the box below. **It stays for as long as the row is on the screen,** whatever
     * comes meanwhile, and it's the same for the card and for the plain form.
     */
    val form: Form,
    /**
     * How the tool's maker draws this call. `null` is the plain form, which everything else here is for. A card can
     * leave parts of it to the plain form, too: the end of the line, and what stands below.
     */
    val card: RowCard?,
    /**
     * The name with which its page is opened (`StepAct::Open`). None when there is nothing to open: the call has no id,
     * or its message has two with the same.
     */
    val call: String?,
)

/** A message of a module that has a view of its own. */
data class Notice(
    /** How it came, such as "Woken" and the time, when that is said. */
    val delivery: Pair<String, String>?,
    /** The message in its plain form. */
    val letter: Letter,
    /** How high the row is, as for a [Call]. */
    val form: Form,
    /** How the module draws it. `null` is the plain form. */
    val card: RowCard?,
    /** The name with which its page is opened (`StepAct::Open`). */
    val call: String,
)

/** A voice call with the Fonso that is over. */
data class VoiceCall(
    /** "Call · 6 min". */
    val title: String,
    /** When it began, and what a tap opens, or why there's nothing to open. */
    val under: String,
    /**
     * The name with which the page with the whole conversation is opened (`StepAct::Open`). `null` when nothing of it
     * was kept: then the row has no arrow.
     */
    val call: String?,
)

/** How a call stands. */
sealed interface CallState {
    /** It's over, and there's nothing more to say. */
    data object Over : CallState

    /** It runs. */
    data object Runs : CallState

    /** It runs on in the background. */
    data object RunsBehind : CallState

    /** It changed lines of a file. */
    data class Changed(
        /** Lines that are new. */
        val added: Long,
        /** Lines that went. */
        val removed: Long,
    ) : CallState

    /** It ended in a way that has a word. */
    data class Ended(val remark: Remark) : CallState
}

/** A few words and what they mean. */
data class Remark(
    /** The words. */
    val text: String,
    /** What they mean. */
    val tone: Tone,
)

/** What a few words mean, for their color. */
enum class Tone {
    /** Nothing much. */
    Quiet,

    /** Ordinary words. */
    Plain,

    /** It went well. */
    Good,

    /** It waits, or needs a look. */
    Careful,

    /** It went wrong. */
    Bad,

    /** Another model has answered. */
    Model,
}

/** A line of the app about the chat, or a module's own line to the Fonso. */
data class Note(
    /** The module that said it. None for a line of the app. */
    val from: String?,
    /** The line. */
    val text: String,
    /** What it means. */
    val tone: Tone,
    /** A second sentence. */
    val more: String?,
    /** What somebody else said about it, and who. It stays folded until the person asks for it. */
    val said: Pair<String, String>?,
    /** When, in words. */
    val time: String,
)

/** Something that reached the Fonso or that it sent. */
data class Letter(
    /** Names it among those that came together. */
    val key: String,
    /** Who it's from. */
    val from: Who,
    /** Who it's to, when that is said. */
    val to: Who?,
    /** What it's about: a room's name, the title of a piece of work. */
    val subject: String?,
    /** What its words begin with, such as who wrote a post. */
    val lead: String?,
    /** The words. */
    val words: Written,
    /** When, in words. */
    val time: String,
    /** It was sent as urgent. */
    val urgent: Boolean,
    /** How the thing ended that it's about. */
    val ended: Remark?,
    /** How it stands now. */
    val status: Remark?,
    /** Where a tap leads. */
    val opens: ArrivalOpens,
    /** The conversation a tap opens, if both Fonsos can be identified. */
    val peer: PeerThread?,
)

/** A conversation linked from a message card. The chat supplies the first Fonso and computer. */
data class PeerThread(
    /** The stable agent id of the other Fonso, not its display name. */
    val other: String,
    /** The peer message id to open at, if known. */
    val message: String?,
)

/** Who has sent something or gets it. */
sealed interface Who {
    /** A Fonso, by its name, and by its id when that is known. */
    data class Fonso(val name: String, val id: String?) : Who

    /** A worker, by its kind. */
    data class Worker(val kind: String) : Who

    /** Something else: what it is, and its name. */
    data class Other(val what: String, val name: String?) : Who

    /** An envelope with the complete notice in the letter itself, not a sender to open. */
    data object Mail : Who
}

/** A question of the Fonso, to the person or to the Fonso that it reports to. */
data class Question(
    /**
     * Its id, with which its page is opened, also to read one that has ended or that went to another Fonso. `null`
     * while nobody has said how it stands, or when its computer doesn't keep it any more: then a tap opens nothing.
     */
    val id: String?,
    /**
     * Whom the Fonso asks or has asked, over the question: "Asks you", "Asked you", "Asked Ada". An
     * [earlier][Question.isEarlier] card is one line, and this is all of it, with the question: "Asked Ada: Which
     * build?".
     */
    val heading: String,
    /** The question on one line, without the marks of its Markdown. */
    val question: String,
    /**
     * The newer card of the same question stands further down, so this one is a quiet line, with the words of the
     * [Question.heading].
     */
    val isEarlier: Boolean,
    /** How many questions it holds, in words, when it's more than one. */
    val count: String?,
    /** The answers, each with its own question for a form. */
    val answers: List<Pair<String?, String>>,
    /** Whether it waits for the person, when that is known. One that waits for another Fonso doesn't. */
    val waits: Boolean?,
    /** How it stands, in words, when it has no answer. Empty when the heading has said all that is known. */
    val stands: String,
)

/** What the Fonso added to a question of its own. */
data class Answer(
    /** The question's id. */
    val question: String?,
    /** The words that were added. */
    val words: Written?,
    /** The question itself, if the chat still has it. */
    val earlier: String?,
)

/** A set of changes. */
data class Changes(
    /** The repository. */
    val repo: String,
    /** Which change: "Commit 5d20c8a". */
    val change: String,
    /** Lines that are new. */
    val added: Long,
    /** Lines that went. */
    val removed: Long,
    /** The first files, each with a letter for what happened to it, its path, and its new and removed lines. */
    val files: List<ChangedFile>,
    /** How many files aren't listed, in words. */
    val more: String?,
    /** By which the changes themselves are read. */
    val artifact: String?,
)

/** A picture, a video, a file or a link that the Fonso sent. */
data class Picture(
    /** The kind, as the service names it: `image`, `video`, `file`, `link`, or one that this app doesn't know. */
    val kind: String,
    /** What to call it. */
    val name: String?,
    /** Its type. */
    val mime: String?,
    /** Its size in bytes. */
    val bytes: Long?,
    /** How large it's drawn, so that its place can be kept before it's there. */
    val size: Pair<Long, Long>?,
    /** How long a video is. */
    val length: Long?,
    /** Where a link leads. */
    val url: String?,
    /** By which its bytes are read. */
    val artifact: String?,
    /** What a tap on it opens. None for a link, which opens in the browser. */
    val opens: FileOpens?,
    /** A few words of the app about it. */
    val note: String?,
)
