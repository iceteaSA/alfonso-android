// Made by rust/phone-mirror from rust/phone-question/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.question

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.CanAdd
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.hiring.ProposalPage
import io.cortexkit.alfonso.bridge.notes.Count
import io.cortexkit.alfonso.bridge.notes.ReviewId
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.words.Written

/** The whole page. */
data class Page(
    /**
     * It goes up each time the page has changed. A tap that sends something names it, because it's an answer to what
     * the person saw.
     */
    val number: Long,
    /** The question's id. */
    val question: QuestionId,
    /** Who asks. `null` until the question has been read. */
    val who: Who?,
    /**
     * It went to this Fonso and not to the person. **Then there's only something to read:** [Can] offers nothing, all
     * fields are locked or not there, and the options just stand there. So does a [Page.proposal], whatever could be
     * done with it otherwise. When the Fonso passes it on to the person, it becomes an ordinary question on the page
     * that is open.
     */
    val recipient: Recipient?,
    /** The computer it's on, only when several are paired. */
    val computer: ComputerName?,
    /** The question's words, marks and attachments. `null` until it has been read. */
    val about: About?,
    /** It's put off, but still open. */
    val kept: Kept?,
    /** What can be done with the last outcome, if the computer says. */
    val closedActions: ClosedActions?,
    /** What happened before this reopening, only on the open question. */
    val previous: Previous?,
    /** What happens if nobody answers. Only while it's open. */
    val silence: Silence?,
    /** The document that it's about, if it asks for a verdict on one. Only while it's open. */
    val document: ReviewedDocument?,
    /** An unread reply to a review that doesn't match any of this question's attachments. */
    val reviewNews: QuestionReviewNews?,
    /**
     * The person's notes that no computer has taken yet, on every document of the question, also when the question has
     * ended.
     */
    val waiting: WaitingNotes,
    /**
     * What it proposes, if it's about hiring or retiring a Fonso, also when that has ended. Then it stands in the place
     * of the question's own words.
     */
    val proposal: ProposalPage?,
    /** How to answer. Only while it's open, also while an answer is on its way. */
    val answering: Answering?,
    /**
     * The photos beside the answer. `null` when this question takes none and none is there. If the question is
     * [gone][State.Gone], those that stand there still can be taken out, because it can turn up again.
     */
    val answerPhotos: Photos?,
    /** The talk about the question, the oldest first. */
    val thread: List<Entry>,
    /** The field for a question back. `null` if the question isn't open, or if its computer doesn't offer it. */
    val back: TextField?,
    /**
     * The photos beside the question back. It's there whenever [Page.back] is, and as long as the question is
     * [gone][State.Gone] if there are some.
     */
    val backPhotos: Photos?,
    /**
     * The field for the note with which the question is put off, up to 200 characters. `null` if it's put off already,
     * too.
     */
    val note: TextField?,
    /** What can be done now. */
    val can: Can,
    /** How it stands with the question. */
    val state: State,
    /** What the person has sent and what has no end yet. `null` also while nobody knows how it has ended. */
    val sending: Sending?,
    /** The Fonso is moving to another computer. Until it's there, nothing can be sent. */
    val moving: Boolean,
    /**
     * The first of two taps was made, and the same tap once more sends it. A second tap counts half a second after the
     * first one, and only on a page that has shown this.
     */
    val armed: Armed?,
    /** What has just happened. */
    val notice: Notice?,
    /**
     * Words that the person has typed and not sent, and for which the page has no field any more. They stay until the
     * person deletes them.
     */
    val ownWords: List<OwnWords>,
)

/** Who asks. */
data class Who(
    /** The Fonso that the question counts for. `null` if no computer lists one. */
    val fonso: Asker?,
    /** A worker asks, and not the Fonso itself. */
    val isWorker: Boolean,
)

/** The Fonso that a question went to in the person's place. */
data class Recipient(
    /** The Fonso, with its picture. `null` if no computer of this phone lists it. */
    val fonso: Asker?,
    /** What to call it: by the name on this phone, or else by the one in the record. `null` for "another Fonso". */
    val name: String?,
)

/** What a version of the question says. The four texts are Markdown, and here they are as they're drawn. */
data class About(
    /** The question, or the title of a form. `null` if it can't be read. */
    val question: Written?,
    /** What one has to know for it. */
    val context: Written?,
    /** Why it matters. */
    val why: Written?,
    /** What it touches. */
    val scope: Written?,
    /** Whoever asks stands still until it's answered. */
    val stops: Boolean,
    /** A wrong answer does material damage. */
    val damage: Boolean,
    /** What follows from the answer is hard to undo. */
    val hardToUndo: Boolean,
    /** How urgent it is, in the service's word. `null` if it's an ordinary one. */
    val urgency: String?,
    /** When it was asked. */
    val askedAt: Long?,
    /** What the Fonso does by itself if nobody answers and it may go ahead. */
    val defaultDecision: String?,
    /** The files, artifacts and links. */
    val attachments: List<Attachment>,
)

/** A text on the question's page whose blocks can be opened as documents. */
sealed interface QuestionText {
    /** The question's own words. */
    data object Question : QuestionText

    /** What one has to know for it. */
    data object Context : QuestionText

    /** Why it matters, also shown as the reason for a proposal. */
    data object Why : QuestionText

    /** What it touches. */
    data object Scope : QuestionText

    /** An entry written by the Fonso, by its zero-based index in the shown talk. */
    data class Thread(val index: Long) : QuestionText
}

/** The document that a question wants a verdict on, and the person's notes on it. */
data class ReviewedDocument(
    /** The review, which leads to the document. */
    val review: ReviewId,
    /** So much isn't sent, for the document's own row: "2 notes not sent". */
    val unsent: Count,
    /** So many notes have no words, or can't be sent for another reason: "1 note can't be sent". */
    val cannot: Long,
    /** So many answers of the Fonso are new: "1 new answer". */
    val newAnswers: Long,
    /** What becomes of the notes with the next answer. It stands above the button, before anything is sent. */
    val along: Along,
)

/**
 * The person's notes on the documents of a question that no computer has taken yet. What is on its way counts, and what
 * has no words doesn't.
 */
data class WaitingNotes(
    /**
     * The documents that have any, on the version that hangs on the question now or on an earlier one. Each stands here
     * once, in the order in which the page shows them.
     */
    val documents: List<DocumentNotes>,
    /**
     * So much is on documents that don't hang on the question any more: "2 notes are on an earlier version of a
     * document."
     */
    val onRemoved: Count,
)

/** The person's notes on one document of a question, for the row of that document. */
data class DocumentNotes(
    /** Which document: the artifact in the [Attachment.opens] of its row. */
    val artifact: String,
    /** So much is on the version that hangs on the question now: "1 note not sent". */
    val here: Count,
    /** What is on the versions before it, if anything is. */
    val earlier: EarlierNotes?,
)

/** The person's notes on versions of a document that the Fonso has replaced. They never go with the answer. */
data class EarlierNotes(
    /** So much is on all of them together: "2 notes are on an earlier version". */
    val count: Count,
    /** The artifact that a tap opens: the newest of them that has any. */
    val opens: String,
)

/** What becomes of the notes on a document when its question is answered. */
sealed interface Along {
    /** There are none, or nobody knows yet. */
    data object Nothing : Along

    /** They go along, or are just going: "2 notes go with your answer", "Send answer with 2 notes". */
    data class Go(val count: Count) : Along

    /**
     * They couldn't be sent, and so the answer wasn't sent either. The next tap on "Send" tries both again, and beside
     * it `Event::WithoutNotes` is offered.
     */
    data class NotSent(
        /** So much would go. */
        val count: Count,
        /** Why the computer doesn't take them, if it has said so. */
        val problem: io.cortexkit.alfonso.bridge.notes.Problem?,
    ) : Along

    /** The person has chosen to answer without them: "Your answer goes without these notes." */
    data class Stay(val count: Count) : Along

    /** Everything was sent before the answer, and the answer wasn't: "Your notes are sent. Your answer isn't yet." */
    data object Sent : Along
}

/** Something that hangs on the question or on an entry of the talk. */
data class Attachment(
    /** Its title. */
    val title: String?,
    /** What it is. */
    val kind: AttachmentKind,
    /** The type of its content, as in `image/png`. */
    val mime: String?,
    /** Its size. */
    val bytes: Long?,
    /**
     * The width and height of a picture in pixels, turned as it's shown. With them the page can keep a place for the
     * picture before it has come. `null` if the computer doesn't know them, and for everything that isn't a picture.
     */
    val pixels: Pair<Long, Long>?,
    /** How to open it. `null` if the record doesn't say it, or if it's no address on the web. */
    val opens: Opens?,
    /** What is new on this document. Only attachments of the question itself have this line. */
    val reviewNews: AttachmentNews?,
)

/** A review update on an attachment. */
data class AttachmentNews(
    /** The line below the attachment. */
    val sentence: Sentence,
    /** The exact artifact that a tap on the line opens, which may be an earlier version. */
    val opens: String,
)

/** A review update that belongs to the whole question, not an attachment row. */
data class QuestionReviewNews(
    /** The line on the question. */
    val sentence: Sentence,
    /** The review that a tap opens, if the question says enough to offer navigation. */
    val review: ReviewId?,
)

/** What an attachment is. */
sealed interface AttachmentKind {
    /** A file. */
    data object File : AttachmentKind

    /** Something that the Fonso has made. */
    data object Artifact : AttachmentKind

    /** An address on the web. */
    data object Link : AttachmentKind

    /** A word that this version doesn't know. */
    data class Other(val word: String) : AttachmentKind
}

/** What is needed to open an attachment. */
sealed interface Opens {
    /** Read the artifact with this id. */
    data class Artifact(val text: String) : Opens

    /** Read the attachment with this place in the question. */
    data class Inline(val number: Long) : Opens

    /** Open this address. It begins with `http://` or `https://`. */
    data class Web(val text: String) : Opens
}

/** The person has put the question off. */
data class Kept(
    /** When. */
    val at: Long?,
    /** The note that they wrote for it. */
    val note: String?,
)

/**
 * What happens if nobody answers.
 *
 * The words for what the Fonso would do then are in [About.defaultDecision]. A form has none: it goes ahead with the
 * recommended answers.
 */
sealed interface Silence {
    /** Nothing. It waits. */
    data object Waits : Silence

    /** It never goes ahead by itself, because it could do material damage. */
    data object NeverAhead : Silence

    /** It goes ahead at this moment, in Unix milliseconds. */
    data class AheadAt(val at: Long) : Silence

    /** That moment is over, and it can go ahead any time. */
    data object AheadAnyTime : Silence
}

/** How the question is answered. */
sealed interface Answering {
    /** With one of the options or in one's own words. Without options there are only the words. */
    data class Plain(
        /** The options. */
        val options: List<OptionRow>,
        /** The field for the own words. They count when no option is chosen. */
        val words: TextField,
    ) : Answering

    /** With a form. */
    data class Form(
        /** The questions. */
        val questions: List<FormRow>,
        /** The rounds that were answered before. */
        val earlier: List<Round>,
    ) : Answering

    /** With a yes or a no to [Page.proposal]. Whether a yes can be given stands there. */
    data class Proposal(
        /** "Tell Juniper why (optional)". */
        val reply: TextField,
        /** The longest reply the computer takes, in Unicode scalars after trimming. */
        val replyLimit: Long,
        /** It has more characters than go along. */
        val replyIsTooLong: Boolean,
    ) : Answering

    /** Not on this page. */
    data class Cannot(val cannotAnswer: CannotAnswer) : Answering
}

/** Why a question can't be answered on this page. It can still be read and dismissed. */
sealed interface CannotAnswer {
    /** This version can't read how it's answered. */
    data object Unreadable : CannotAnswer

    /** It's about hiring or retiring a Fonso, and this version can't read the proposal. */
    data object Hiring : CannotAnswer

    /** It has a purpose that this version doesn't know. */
    data class OtherPurpose(val text: String) : CannotAnswer
}

/** One option of a plain question. */
data class OptionRow(
    /** Its name, which is the answer, too. */
    val label: String,
    /** What it means. */
    val description: String?,
    /** What it costs. */
    val tradeoff: String?,
    /** The Fonso recommends it. */
    val isRecommended: Boolean,
    /** The person has chosen it. */
    val isChosen: Boolean,
    /** What a second tap on this option would leave behind or send with it. */
    val leaves: Leaves?,
)

/** What happens to the person's text and document notes when an option is confirmed. */
data class Leaves(
    /** Their text stays on the phone and isn't sent with the option. */
    val text: Boolean,
    /** Notes, answers to notes and marks that go with the answer. */
    val notes: Count,
)

/** One question of a form. */
data class FormRow(
    /** Its id, for the events. */
    val id: String,
    /** The question. */
    val title: String,
    /** What stands below it. */
    val subtitle: String?,
    /** Its fields. */
    val field: FormField,
    /** Why its answer can't go as it is. */
    val problem: Problem?,
)

/** The fields of a form's question. */
sealed interface FormField {
    /** Options, and beside them the person's own words. */
    data class Options(
        /** The options. */
        val options: List<FormOption>,
        /** More than one can be ticked. */
        val several: Boolean,
        /** The person wants to answer in their own words. */
        val ownIsOn: Boolean,
        /** The field for them, up to 200 characters. */
        val own: TextField,
    ) : FormField

    /** A text. */
    data class Text(
        /** The field. */
        val field: TextField,
        /** The longest text it takes. Above 200 it's meant for several lines. */
        val limit: Long,
    ) : FormField

    /** A number. */
    data class Number(
        /** The field. */
        val field: TextField,
        /** What the number counts. */
        val unit: String?,
        /** There is a next step up. */
        val canGoUp: Boolean,
        /** There is a next step down. */
        val canGoDown: Boolean,
    ) : FormField

    /** A kind that this version doesn't know. The computer takes the recommended answer, which is this. */
    data class Recommended(val text: String) : FormField
}

/** One option of a form's question. */
data class FormOption(
    /** Its id, for the events. */
    val id: String,
    /** Its name. */
    val label: String,
    /** What it means. */
    val detail: String?,
    /** It's chosen now, by the person or because the Fonso recommends it. */
    val isChosen: Boolean,
)

/** A field in which a person types. */
data class TextField(
    /**
     * **The screen writes the text into its field only when this number has gone up.** Otherwise the text is what the
     * screen itself has reported, perhaps a moment late, and writing it back would take letters from under a finger.
     */
    val number: Long,
    /** The text. */
    val text: String,
    /** It's on its way, so nobody can type here for the moment. */
    val locked: Boolean,
)

/** The photos beside a field. */
data class Photos(
    /** They go in this order. */
    val photos: List<PhotoRow>,
    /** So many more can be added, or why none can. */
    val canAdd: CanAdd,
    /** Each of them can be taken out. While they are on their way with an answer, they stand still. */
    val canRemove: Boolean,
)

/** One photo beside a field. */
data class PhotoRow(
    /** Its id, for the command that takes it out. */
    val id: String,
    /** Its name. */
    val name: String,
    /** Its name in the app's folder for files. The small picture is made from there. */
    val storedAs: String,
    /** Why it couldn't go the last time. It's tried again with the next tap, and the person can take it out. */
    val problem: PhotoProblem?,
)

/** Why no photo can be added, or not this one. */
sealed interface NoPhoto {
    /** The question isn't open, or it can't be answered or asked back about on this page. */
    data object NotOpen : NoPhoto

    /** The answer to this kind of question can't have photos. */
    data object NotForThisQuestion : NoPhoto

    /** Four are the most, and they are there. */
    data object Enough : NoPhoto

    /** The answer or the question back is on its way with the photos that are there. */
    data object OnItsWay : NoPhoto

    /** It's no photo of a kind that can go: PNG, JPEG, WebP or GIF. */
    data object NotAPhoto : NoPhoto

    /** It has too many bytes. */
    data class TooLarge(
        /** The most bytes that a photo can have. */
        val limit: Long,
    ) : NoPhoto
}

/** Why a photo couldn't be brought to the computer. */
sealed interface PhotoProblem {
    /** It isn't on the phone any more. */
    data object NotOnThePhone : PhotoProblem

    /** It arrived with other bytes each time. */
    data object Damaged : PhotoProblem

    /** The computer takes only smaller ones. */
    data object TooLarge : PhotoProblem

    /** The computer doesn't take a photo of this kind. */
    data object NotTaken : PhotoProblem

    /** The computer has said no, with this code. */
    data class Refused(val code: String) : PhotoProblem
}

/** How far the photos of a tap are. */
data class HowFar(
    /** The one that is on its way, counted from one. */
    val number: Long,
    /** So many are there altogether. */
    val of: Long,
    /** How much of all their bytes the computer has, from 0 to 100. */
    val percent: Long,
)

/** Why an answer can't go as it is. */
sealed interface Problem {
    /** One option has to be chosen. */
    data object ChooseOne : Problem

    /** The text is too long. */
    data class TooLong(
        /** The most characters it may have. */
        val limit: Long,
    ) : Problem

    /** It's no number. */
    data object NotANumber : Problem

    /** The number is too small or too large. */
    data class OutOfRange(
        /** The smallest one. */
        val min: Double?,
        /** The largest one. */
        val max: Double?,
    ) : Problem

    /** The number isn't on a step. */
    data class OffStep(
        /** The distance of the steps. */
        val step: Double,
        /** Where they begin. */
        val from: Double,
    ) : Problem

    /** It has to be a whole number. */
    data object NotWhole : Problem

    /** The own words are wanted, but there are none. */
    data object OwnEmpty : Problem

    /** The own words are too long. */
    data class OwnTooLong(
        /** The most characters they may have. */
        val limit: Long,
    ) : Problem

    /** The computer says: more than one answer in one's own words. */
    data object OwnRepeated : Problem

    /** The computer can't take answers in one's own words yet. */
    data object OwnNotTaken : Problem

    /** The computer says that this option isn't there any more. */
    data object NotAnOption : Problem

    /** The computer has refused it for a reason that this version doesn't know. */
    data class Refused(val code: String) : Problem
}

/** One entry of the talk. */
data class Entry(
    /** Who has written it. */
    val who: Speaker,
    /** The words. */
    val says: Says,
    /** When. */
    val at: Long?,
    /** Pictures and files. */
    val attachments: List<Attachment>,
    /** How far it has got. Only for the person's own. */
    val way: Way?,
)

/** The words of an entry. */
sealed interface Says {
    /** Somebody has typed them, and they are shown as they are. */
    data class Typed(val text: String) : Says

    /** A Fonso has written them, in Markdown. */
    data class Written(val written: io.cortexkit.alfonso.bridge.words.Written) : Says
}

/** Who has written an entry. */
sealed interface Speaker {
    /** The person, here or on another device. */
    data object Person : Speaker

    /** The Fonso. */
    data object Fonso : Speaker

    /** Somebody else, in the service's word. */
    data class Other(val word: String) : Speaker
}

/** How far a question back has got. */
sealed interface Way {
    /** It's on its way to the computer. */
    data object OnItsWay : Way

    /** The computer has it. */
    data object Sent : Way

    /** The Fonso got it at this moment. */
    data class Reached(val at: Long) : Way
}

/** What can be done now, or why not yet. */
data class Can(
    /** Send the answer. For a proposal, a yes and a no. */
    val send: Allowed<NotYet>,
    /**
     * Send what stands in the field of a plain question, whether an option is chosen or not. A form and a proposal have
     * no such field, and for them it's [NotYet.NotOffered].
     */
    val sendWords: Allowed<NotYet>,
    /** Ask back. With [NotYet.NotOffered] the page has no field for it. */
    val askBack: Allowed<NotYet>,
    /** Put the question off, or take that back when [Page.kept] is there. */
    val keep: Allowed<NotYet>,
    /** Dismiss the question. */
    val dismiss: Allowed<NotYet>,
)

/** Something that is on its way to the computer. */
data class Sending(
    /** What it is. */
    val what: What,
    /**
     * The Fonso is moving to another computer. As soon as it's there, this goes on by itself, and nobody has to tap
     * again. Most moves are over before this is said.
     */
    val waitsForAMove: Boolean,
    /** Its photos are on their way to the computer, and so far. What the tap is for goes behind them. */
    val bringsPhotos: HowFar?,
    /** The person can still take it back. */
    val canBeTakenBack: Boolean,
)

/** Why something can't be done now. */
enum class NotYet {
    /** The question isn't open. */
    NotOpen,

    /** It went to another Fonso, see [Page.recipient]. */
    ForAnotherFonso,

    /** This page can't answer it; [Answering.Cannot] says why. */
    CannotAnswer,

    /** The computer doesn't offer it. */
    NotOffered,

    /** Something else is on its way. */
    Busy,

    /** The Fonso is moving. */
    Moving,

    /** The question is gone from the list, and its computer is being asked what has become of it. */
    Checking,

    /** Its computer doesn't answer. */
    Unreachable,

    /** Its computer said that it no longer knows this phone. */
    NotPaired,

    /** There is nothing to send. */
    Nothing,

    /** Something in it has to be changed first. For a form, each question says what. */
    HasProblems,

    /**
     * There are photos, and an answer to this question can't have any. It never goes without them in silence, so the
     * person has to take them out.
     */
    PhotosNotTaken,

    /** There are more photos than can go at once, and the person has to take some out. */
    TooManyPhotos,
}

/** How it stands with the question. */
sealed interface State {
    /** It's being looked for. */
    data object Looking : State

    /** It couldn't be read, because a computer doesn't answer. The page opens by itself when it does. */
    data class Away(
        /** The computer, if it's certain which one. */
        val computer: ComputerName?,
    ) : State

    /** Every computer has said that it doesn't have it. */
    data class Gone(
        /** The computer that had it or should have had it. */
        val computer: ComputerName?,
    ) : State

    /** It waits for the person, or for the Fonso in [Page.recipient]. */
    data object Open : State

    /** The answer is on its way. */
    data object Sending : State

    /** Nobody knows whether the answer has arrived. */
    data object Unsure : State

    /** It's over. It can open again, with a new round or when the Fonso asks anew. */
    data class Settled(val settled: io.cortexkit.alfonso.bridge.question.Settled) : State
}

/** How a question has ended. */
sealed interface Settled {
    /** With an answer. */
    data class Answered(
        /** By whom. `null` if it was answered before this page was opened. */
        val by: AnsweredBy?,
        /** The answer. */
        val answer: RecordedWhole?,
        /** The Fonso has it. */
        val isDelivered: Boolean,
    ) : Settled

    /** The Fonso went ahead without one. */
    data class WentAhead(
        /** For a form, the recommended answers that were taken. Otherwise it's [About.defaultDecision]. */
        val answer: RecordedWhole?,
    ) : Settled

    /** The person has dismissed it. */
    data class Dismissed(
        /** The note with it. */
        val note: String?,
    ) : Settled

    /** It's not needed any more. */
    data class Canceled(val canceled: io.cortexkit.alfonso.bridge.question.Canceled) : Settled
}

/** Who has answered. */
enum class AnsweredBy {
    /** The person, on this page. */
    Here,

    /** Somebody else, or the person on another device. */
    Elsewhere,

    /** The Fonso that it went to, see [Page.recipient]. */
    AnotherFonso,
}

/** Why a question isn't needed any more. */
sealed interface Canceled {
    /** The work it was for has ended. */
    data object WorkEnded : Canceled

    /** The computer doesn't say why. */
    data object Unsaid : Canceled

    /** A word that this version doesn't know. */
    data class Other(val word: String) : Canceled
}

/** An answer as the computer has recorded it. */
sealed interface RecordedWhole {
    /** To a plain question. */
    data class Words(val text: String) : RecordedWhole

    /** To a form. */
    data class Rounds(val rounds: List<Round>) : RecordedWhole
}

/** One round of a form with its answers. */
data class Round(
    /** Its number. */
    val round: Long,
    /** Its questions in their order. */
    val items: List<RecordedItem>,
)

/** One question of a form with its answer. */
data class RecordedItem(
    /** The question. */
    val title: String,
    /** The answer, if there is one. */
    val answer: RecordedAnswer?,
    /** Who chose it. */
    val by: ChosenBy?,
)

/** The answer to one question of a form. */
sealed interface RecordedAnswer {
    /** Options by their names, and words of one's own. Both can be missing: then nothing was ticked. */
    data class Options(
        /** The names of the options. */
        val labels: List<String>,
        /** The own words. */
        val own: String?,
    ) : RecordedAnswer

    /** A text. It can be empty. */
    data class Text(val text: String) : RecordedAnswer

    /** A number. */
    data class Number(
        /** The number as the person writes it. */
        val number: String,
        /** What it counts. */
        val unit: String?,
    ) : RecordedAnswer

    /** The answer to a kind of question that this version doesn't know, as JSON. */
    data class Other(val word: String) : RecordedAnswer
}

/** Who chose an answer of a form. */
sealed interface ChosenBy {
    /** The person. */
    data object Person : ChosenBy

    /** Nobody, so the recommended one was taken. */
    data object Recommended : ChosenBy

    /** A word that this version doesn't know. */
    data class Other(val word: String) : ChosenBy
}

/** What the next tap would send. */
enum class Armed {
    /** The answer. */
    Answer,

    /** The dismissal. */
    Dismiss,
}

/** What has just happened. There is one at a time, the newest, and it's gone when the page closes. */
sealed interface Notice {
    /** The answer was recorded. */
    data object AnswerSent : Notice

    /** Another answer was recorded before this one. The page shows it. */
    data object AlreadyAnswered : Notice

    /** There is a new version of the question, and the person has to look at it again. */
    data object Updated : Notice

    /** The computer couldn't take the answers because the form is another one now. */
    data object FormChanged : Notice

    /** Nobody knows yet whether it was done. */
    data class Settling(val what: What) : Notice

    /** It wasn't done. */
    data class NotDone(val what: What, val why: Why) : Notice
}

/** What a tap was for. */
enum class What {
    /** To answer. */
    Answer,

    /** To ask back. */
    AskBack,

    /** To put the question off. */
    Keep,

    /** Not to put it off any more. */
    TakeBack,

    /** To reopen a closed question. */
    OpenAgain,

    /** To reopen a closed question and park it in the same step. */
    ParkAgain,

    /** To dismiss it. */
    Dismiss,
}

/** Why something wasn't done. */
sealed interface Why {
    /** The question cannot be opened again. */
    data class AgainBlocked(val reason: io.cortexkit.alfonso.bridge.question.AgainBlocked) : Why

    /** The computer couldn't be reached. */
    data object Unreachable : Why

    /** The computer said that it no longer knows this phone. */
    data object NotPaired : Why

    /** The computer is being updated. */
    data object Updating : Why

    /** The computer is being brought back from a backup and takes nothing until that's done, which can be hours. */
    data object Restoring : Why

    /** This phone couldn't write it down. */
    data object NotStored : Why

    /** The Fonso is moving to another computer, and that has taken too long. */
    data object Moving : Why

    /** The Fonso runs on a computer now that this phone isn't paired with. */
    data object MovedAway : Why

    /**
     * Its photos couldn't be brought to the computer. If it's because of one of them, that one says why, see
     * [PhotoRow.problem].
     */
    data object WithoutPhotos : Why

    /** The computer takes only photos with it, and one of these isn't one. */
    data object OnlyPhotos : Why

    /** The computer takes no photos with an answer to this kind of question. */
    data object TakesNoPhotos : Why

    /** Nobody could say what became of it, and the question doesn't show it. It could still arrive. */
    data object Unknown : Why

    /** Some answers of the form need a change. */
    data object NeedsChanges : Why

    /** The question had ended before. */
    data object Ended : Why

    /**
     * The notes on the document couldn't be sent, so the answer wasn't sent either. The page has the reason in
     * [Along.NotSent].
     */
    data object Notes : Why

    /** There are notes that the page hadn't named before the tap. It names them now, and the person decides again. */
    data object NewNotes : Why

    /** The computer has said no, with this code. */
    data class Refused(val code: String) : Why
}

/** Words of the person that were never sent. */
data class OwnWords(
    /** What they were for. */
    val what: OwnWordsFor,
    /** The words. */
    val text: String,
)

/** What the words were for. */
sealed interface OwnWordsFor {
    /** The answer to a plain question. */
    data object Answer : OwnWordsFor

    /** What they say about a no to a proposal. */
    data object Reply : OwnWordsFor

    /** The answer to a question of a form. */
    data class Question(
        /** The question, if it's still known. */
        val title: String?,
    ) : OwnWordsFor

    /** A question back. */
    data object Back : OwnWordsFor

    /** A note for later. */
    data object Note : OwnWordsFor
}
