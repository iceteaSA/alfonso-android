// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InNotesAnswerRow as FlatInNotesAnswerRow
import io.cortexkit.alfonso.bridge.flat.InNotesAuthor as FlatInNotesAuthor
import io.cortexkit.alfonso.bridge.flat.InNotesAuthorVariant as FlatInNotesAuthorVariant
import io.cortexkit.alfonso.bridge.flat.InNotesBar as FlatInNotesBar
import io.cortexkit.alfonso.bridge.flat.InNotesBefore as FlatInNotesBefore
import io.cortexkit.alfonso.bridge.flat.InNotesCannotShow as FlatInNotesCannotShow
import io.cortexkit.alfonso.bridge.flat.InNotesCannotShowVariant as FlatInNotesCannotShowVariant
import io.cortexkit.alfonso.bridge.flat.InNotesCopy as FlatInNotesCopy
import io.cortexkit.alfonso.bridge.flat.InNotesCopyVariant as FlatInNotesCopyVariant
import io.cortexkit.alfonso.bridge.flat.InNotesCount as FlatInNotesCount
import io.cortexkit.alfonso.bridge.flat.InNotesDocument as FlatInNotesDocument
import io.cortexkit.alfonso.bridge.flat.InNotesDocumentVariant as FlatInNotesDocumentVariant
import io.cortexkit.alfonso.bridge.flat.InNotesField as FlatInNotesField
import io.cortexkit.alfonso.bridge.flat.InNotesFieldVariant as FlatInNotesFieldVariant
import io.cortexkit.alfonso.bridge.flat.InNotesKind as FlatInNotesKind
import io.cortexkit.alfonso.bridge.flat.InNotesKindVariant as FlatInNotesKindVariant
import io.cortexkit.alfonso.bridge.flat.InNotesLastCopy as FlatInNotesLastCopy
import io.cortexkit.alfonso.bridge.flat.InNotesLineRow as FlatInNotesLineRow
import io.cortexkit.alfonso.bridge.flat.InNotesMark as FlatInNotesMark
import io.cortexkit.alfonso.bridge.flat.InNotesNotBegun as FlatInNotesNotBegun
import io.cortexkit.alfonso.bridge.flat.InNotesNotBegunVariant as FlatInNotesNotBegunVariant
import io.cortexkit.alfonso.bridge.flat.InNotesNotSent as FlatInNotesNotSent
import io.cortexkit.alfonso.bridge.flat.InNotesOwnMark as FlatInNotesOwnMark
import io.cortexkit.alfonso.bridge.flat.InNotesPlace as FlatInNotesPlace
import io.cortexkit.alfonso.bridge.flat.InNotesProblem as FlatInNotesProblem
import io.cortexkit.alfonso.bridge.flat.InNotesProblemVariant as FlatInNotesProblemVariant
import io.cortexkit.alfonso.bridge.flat.InNotesRow as FlatInNotesRow
import io.cortexkit.alfonso.bridge.flat.InNotesRowIs as FlatInNotesRowIs
import io.cortexkit.alfonso.bridge.flat.InNotesRowIsVariant as FlatInNotesRowIsVariant
import io.cortexkit.alfonso.bridge.flat.InNotesRowWindow as FlatInNotesRowWindow
import io.cortexkit.alfonso.bridge.flat.InNotesSpot as FlatInNotesSpot
import io.cortexkit.alfonso.bridge.flat.InNotesSpotVariant as FlatInNotesSpotVariant
import io.cortexkit.alfonso.bridge.flat.InNotesState as FlatInNotesState
import io.cortexkit.alfonso.bridge.flat.InNotesStateVariant as FlatInNotesStateVariant
import io.cortexkit.alfonso.bridge.flat.InNotesVersion as FlatInNotesVersion
import io.cortexkit.alfonso.bridge.flat.InNotesVersionNote as FlatInNotesVersionNote
import io.cortexkit.alfonso.bridge.flat.InNotesWay as FlatInNotesWay
import io.cortexkit.alfonso.bridge.flat.InNotesWayVariant as FlatInNotesWayVariant
import io.cortexkit.alfonso.bridge.flat.InNotesWhere as FlatInNotesWhere
import io.cortexkit.alfonso.bridge.flat.InNotesWhereVariant as FlatInNotesWhereVariant
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32
import io.cortexkit.alfonso.bridge.notes.AnswerRow as AnswerRowOfNotes
import io.cortexkit.alfonso.bridge.notes.Author as AuthorOfNotes
import io.cortexkit.alfonso.bridge.notes.Bar as BarOfNotes
import io.cortexkit.alfonso.bridge.notes.Before as BeforeOfNotes
import io.cortexkit.alfonso.bridge.notes.CannotShow as CannotShowOfNotes
import io.cortexkit.alfonso.bridge.notes.Copy as CopyOfNotes
import io.cortexkit.alfonso.bridge.notes.Count as CountOfNotes
import io.cortexkit.alfonso.bridge.notes.Document as DocumentOfNotes
import io.cortexkit.alfonso.bridge.notes.Field as FieldOfNotes
import io.cortexkit.alfonso.bridge.notes.Kind as KindOfNotes
import io.cortexkit.alfonso.bridge.notes.LastCopy as LastCopyOfNotes
import io.cortexkit.alfonso.bridge.notes.LineRow as LineRowOfNotes
import io.cortexkit.alfonso.bridge.notes.Mark as MarkOfNotes
import io.cortexkit.alfonso.bridge.notes.NotBegun as NotBegunOfNotes
import io.cortexkit.alfonso.bridge.notes.NotSent as NotSentOfNotes
import io.cortexkit.alfonso.bridge.notes.OwnMark as OwnMarkOfNotes
import io.cortexkit.alfonso.bridge.notes.Place as PlaceOfNotes
import io.cortexkit.alfonso.bridge.notes.Problem as ProblemOfNotes
import io.cortexkit.alfonso.bridge.notes.Row as RowOfNotes
import io.cortexkit.alfonso.bridge.notes.RowIs as RowIsOfNotes
import io.cortexkit.alfonso.bridge.notes.RowWindow as RowWindowOfNotes
import io.cortexkit.alfonso.bridge.notes.Spot as SpotOfNotes
import io.cortexkit.alfonso.bridge.notes.State as StateOfNotes
import io.cortexkit.alfonso.bridge.notes.Version as VersionOfNotes
import io.cortexkit.alfonso.bridge.notes.VersionNote as VersionNoteOfNotes
import io.cortexkit.alfonso.bridge.notes.Way as WayOfNotes
import io.cortexkit.alfonso.bridge.notes.Where as WhereOfNotes

/** Each function puts one value into the buffer and returns its place there. */
internal class NotesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inNotesDocument(from: DocumentOfNotes): Int = when (from) {
        is DocumentOfNotes.File -> {
            val fonso = text(from.fonso.text)
            val path = text(from.path)
            FlatInNotesDocument.startInNotesDocument(to)
            FlatInNotesDocument.addVariant(to, FlatInNotesDocumentVariant.File)
            FlatInNotesDocument.addFonso(to, fonso)
            FlatInNotesDocument.addPath(to, path)
            FlatInNotesDocument.endInNotesDocument(to)
        }
        is DocumentOfNotes.Attachment -> {
            val question = text(from.question.text)
            val artifact = text(from.artifact)
            FlatInNotesDocument.startInNotesDocument(to)
            FlatInNotesDocument.addVariant(to, FlatInNotesDocumentVariant.Attachment)
            FlatInNotesDocument.addQuestion(to, question)
            FlatInNotesDocument.addArtifact(to, artifact)
            FlatInNotesDocument.endInNotesDocument(to)
        }
    }

    fun inNotesCount(from: CountOfNotes): Int {
        FlatInNotesCount.startInNotesCount(to)
        FlatInNotesCount.addNotes(to, from.notes)
        FlatInNotesCount.addAnswers(to, from.answers)
        FlatInNotesCount.addMarks(to, from.marks)
        return FlatInNotesCount.endInNotesCount(to)
    }

    fun inNotesProblem(from: ProblemOfNotes): Int = when (from) {
        is ProblemOfNotes.TooLong -> {
            FlatInNotesProblem.startInNotesProblem(to)
            FlatInNotesProblem.addVariant(to, FlatInNotesProblemVariant.TooLong)
            from.what?.let { present { FlatInNotesProblem.addWhat(to, it.ordinal) } }
            from.limit?.let { present { FlatInNotesProblem.addLimit(to, it) } }
            FlatInNotesProblem.endInNotesProblem(to)
        }
        ProblemOfNotes.NoteGone -> {
            FlatInNotesProblem.startInNotesProblem(to)
            FlatInNotesProblem.addVariant(to, FlatInNotesProblemVariant.NoteGone)
            FlatInNotesProblem.endInNotesProblem(to)
        }
        ProblemOfNotes.ReviewGone -> {
            FlatInNotesProblem.startInNotesProblem(to)
            FlatInNotesProblem.addVariant(to, FlatInNotesProblemVariant.ReviewGone)
            FlatInNotesProblem.endInNotesProblem(to)
        }
        ProblemOfNotes.MarkUnknown -> {
            FlatInNotesProblem.startInNotesProblem(to)
            FlatInNotesProblem.addVariant(to, FlatInNotesProblemVariant.MarkUnknown)
            FlatInNotesProblem.endInNotesProblem(to)
        }
        ProblemOfNotes.AttachmentChanged -> {
            FlatInNotesProblem.startInNotesProblem(to)
            FlatInNotesProblem.addVariant(to, FlatInNotesProblemVariant.AttachmentChanged)
            FlatInNotesProblem.endInNotesProblem(to)
        }
        ProblemOfNotes.NotText -> {
            FlatInNotesProblem.startInNotesProblem(to)
            FlatInNotesProblem.addVariant(to, FlatInNotesProblemVariant.NotText)
            FlatInNotesProblem.endInNotesProblem(to)
        }
        ProblemOfNotes.WhichQuestion -> {
            FlatInNotesProblem.startInNotesProblem(to)
            FlatInNotesProblem.addVariant(to, FlatInNotesProblemVariant.WhichQuestion)
            FlatInNotesProblem.endInNotesProblem(to)
        }
        ProblemOfNotes.NotStored -> {
            FlatInNotesProblem.startInNotesProblem(to)
            FlatInNotesProblem.addVariant(to, FlatInNotesProblemVariant.NotStored)
            FlatInNotesProblem.endInNotesProblem(to)
        }
        ProblemOfNotes.NotWithTheAnswer -> {
            FlatInNotesProblem.startInNotesProblem(to)
            FlatInNotesProblem.addVariant(to, FlatInNotesProblemVariant.NotWithTheAnswer)
            FlatInNotesProblem.endInNotesProblem(to)
        }
        is ProblemOfNotes.Refused -> {
            val code = text(from.code)
            FlatInNotesProblem.startInNotesProblem(to)
            FlatInNotesProblem.addVariant(to, FlatInNotesProblemVariant.Refused)
            FlatInNotesProblem.addCode(to, code)
            FlatInNotesProblem.endInNotesProblem(to)
        }
    }

    fun inNotesLastCopy(from: LastCopyOfNotes): Int {
        val version = text(from.version)
        val copy = inNotesCopy(from.copy)
        FlatInNotesLastCopy.startInNotesLastCopy(to)
        FlatInNotesLastCopy.addVersion(to, version)
        FlatInNotesLastCopy.addCopy(to, copy)
        return FlatInNotesLastCopy.endInNotesLastCopy(to)
    }

    fun inNotesCopy(from: CopyOfNotes): Int = when (from) {
        is CopyOfNotes.Stored -> {
            val artifact = text(from.artifact)
            val sha256 = text(from.sha256)
            FlatInNotesCopy.startInNotesCopy(to)
            FlatInNotesCopy.addVariant(to, FlatInNotesCopyVariant.Stored)
            FlatInNotesCopy.addArtifact(to, artifact)
            FlatInNotesCopy.addSha256(to, sha256)
            FlatInNotesCopy.addBytes(to, from.bytes)
            FlatInNotesCopy.endInNotesCopy(to)
        }
        CopyOfNotes.TooLarge -> {
            FlatInNotesCopy.startInNotesCopy(to)
            FlatInNotesCopy.addVariant(to, FlatInNotesCopyVariant.TooLarge)
            FlatInNotesCopy.endInNotesCopy(to)
        }
        is CopyOfNotes.None -> {
            val why = from.why?.let { text(it) } ?: 0
            FlatInNotesCopy.startInNotesCopy(to)
            FlatInNotesCopy.addVariant(to, FlatInNotesCopyVariant.None)
            FlatInNotesCopy.addWhy(to, why)
            FlatInNotesCopy.endInNotesCopy(to)
        }
    }

    fun inNotesNotBegun(from: NotBegunOfNotes): Int = when (from) {
        is NotBegunOfNotes.Passage -> {
            FlatInNotesNotBegun.startInNotesNotBegun(to)
            FlatInNotesNotBegun.addVariant(to, FlatInNotesNotBegunVariant.Passage)
            FlatInNotesNotBegun.addWhy(to, from.why.ordinal)
            FlatInNotesNotBegun.endInNotesNotBegun(to)
        }
        NotBegunOfNotes.OtherVersion -> {
            FlatInNotesNotBegun.startInNotesNotBegun(to)
            FlatInNotesNotBegun.addVariant(to, FlatInNotesNotBegunVariant.OtherVersion)
            FlatInNotesNotBegun.endInNotesNotBegun(to)
        }
        NotBegunOfNotes.TakesNone -> {
            FlatInNotesNotBegun.startInNotesNotBegun(to)
            FlatInNotesNotBegun.addVariant(to, FlatInNotesNotBegunVariant.TakesNone)
            FlatInNotesNotBegun.endInNotesNotBegun(to)
        }
        NotBegunOfNotes.WholeDocument -> {
            FlatInNotesNotBegun.startInNotesNotBegun(to)
            FlatInNotesNotBegun.addVariant(to, FlatInNotesNotBegunVariant.WholeDocument)
            FlatInNotesNotBegun.endInNotesNotBegun(to)
        }
    }

    fun inNotesBar(from: BarOfNotes): Int {
        val onTheirWay = inNotesCount(from.onTheirWay)
        val toSend = inNotesCount(from.toSend)
        val unfinished = inNotesCount(from.unfinished)
        val way = from.way?.let { inNotesWay(it) } ?: 0
        val notSent = from.notSent?.let { inNotesNotSent(it) } ?: 0
        FlatInNotesBar.startInNotesBar(to)
        FlatInNotesBar.addNotes(to, from.notes)
        FlatInNotesBar.addOpen(to, from.open)
        FlatInNotesBar.addNewAnswers(to, from.newAnswers)
        FlatInNotesBar.addOnTheirWay(to, onTheirWay)
        FlatInNotesBar.addToSend(to, toSend)
        FlatInNotesBar.addUnfinished(to, unfinished)
        FlatInNotesBar.addWay(to, way)
        FlatInNotesBar.addNotSent(to, notSent)
        FlatInNotesBar.addIsSent(to, from.isSent)
        return FlatInNotesBar.endInNotesBar(to)
    }

    fun inNotesWay(from: WayOfNotes): Int = when (from) {
        WayOfNotes.Sending -> {
            FlatInNotesWay.startInNotesWay(to)
            FlatInNotesWay.addVariant(to, FlatInNotesWayVariant.Sending)
            FlatInNotesWay.endInNotesWay(to)
        }
        is WayOfNotes.Waits -> {
            val number = text(from.number.text)
            val holds = inNotesCount(from.holds)
            FlatInNotesWay.startInNotesWay(to)
            FlatInNotesWay.addVariant(to, FlatInNotesWayVariant.Waits)
            FlatInNotesWay.addNumber(to, number)
            FlatInNotesWay.addEnd(to, from.end.ordinal)
            FlatInNotesWay.addHolds(to, holds)
            FlatInNotesWay.addIsMoving(to, from.isMoving)
            FlatInNotesWay.endInNotesWay(to)
        }
        is WayOfNotes.NotChecked -> {
            val number = text(from.number.text)
            FlatInNotesWay.startInNotesWay(to)
            FlatInNotesWay.addVariant(to, FlatInNotesWayVariant.NotChecked)
            FlatInNotesWay.addNumber(to, number)
            FlatInNotesWay.endInNotesWay(to)
        }
        is WayOfNotes.Unsure -> {
            val number = text(from.number.text)
            val question = text(from.question.text)
            FlatInNotesWay.startInNotesWay(to)
            FlatInNotesWay.addVariant(to, FlatInNotesWayVariant.Unsure)
            FlatInNotesWay.addNumber(to, number)
            FlatInNotesWay.addQuestion(to, question)
            FlatInNotesWay.endInNotesWay(to)
        }
    }

    fun inNotesNotSent(from: NotSentOfNotes): Int {
        val problem = inNotesProblem(from.problem)
        FlatInNotesNotSent.startInNotesNotSent(to)
        FlatInNotesNotSent.addProblem(to, problem)
        FlatInNotesNotSent.addIsMarked(to, from.isMarked)
        return FlatInNotesNotSent.endInNotesNotSent(to)
    }

    fun inNotesRow(from: RowOfNotes): Int {
        val key = text(from.key.text)
        val kind = inNotesKind(from.kind)
        val author = inNotesAuthor(from.author)
        val place = inNotesSpot(from.place)
        val quote = from.quote?.let { text(it) } ?: 0
        val text = text(from.text)
        val wording = from.wording?.let { text(it) } ?: 0
        val answers = places(from.answers) { inNotesAnswerRow(it) }
        val mark = inNotesMark(from.mark)
        val ownMark = from.ownMark?.let { inNotesOwnMark(it) } ?: 0
        val problem = from.problem?.let { inNotesProblem(it) } ?: 0
        val before = from.before?.let { inNotesBefore(it) } ?: 0
        FlatInNotesRow.startInNotesRow(to)
        FlatInNotesRow.addKey(to, key)
        FlatInNotesRow.addKind(to, kind)
        FlatInNotesRow.addAuthor(to, author)
        FlatInNotesRow.addStands(to, from.stands.ordinal)
        FlatInNotesRow.addPlace(to, place)
        FlatInNotesRow.addQuote(to, quote)
        FlatInNotesRow.addText(to, text)
        FlatInNotesRow.addWording(to, wording)
        FlatInNotesRow.addEdition(to, from.edition)
        from.at?.let { present { FlatInNotesRow.addAt(to, it) } }
        FlatInNotesRow.addAnswers(to, answers)
        FlatInNotesRow.addMark(to, mark)
        FlatInNotesRow.addOwnMark(to, ownMark)
        FlatInNotesRow.addProblem(to, problem)
        FlatInNotesRow.addIsUnfinished(to, from.isUnfinished)
        FlatInNotesRow.addIsNew(to, from.isNew)
        FlatInNotesRow.addIsGone(to, from.isGone)
        FlatInNotesRow.addCanAnswer(to, from.canAnswer)
        FlatInNotesRow.addCanMark(to, from.canMark)
        FlatInNotesRow.addBefore(to, before)
        return FlatInNotesRow.endInNotesRow(to)
    }

    fun inNotesKind(from: KindOfNotes): Int = when (from) {
        KindOfNotes.Comment -> {
            FlatInNotesKind.startInNotesKind(to)
            FlatInNotesKind.addVariant(to, FlatInNotesKindVariant.Comment)
            FlatInNotesKind.endInNotesKind(to)
        }
        KindOfNotes.Question -> {
            FlatInNotesKind.startInNotesKind(to)
            FlatInNotesKind.addVariant(to, FlatInNotesKindVariant.Question)
            FlatInNotesKind.endInNotesKind(to)
        }
        KindOfNotes.Change -> {
            FlatInNotesKind.startInNotesKind(to)
            FlatInNotesKind.addVariant(to, FlatInNotesKindVariant.Change)
            FlatInNotesKind.endInNotesKind(to)
        }
        KindOfNotes.Finding -> {
            FlatInNotesKind.startInNotesKind(to)
            FlatInNotesKind.addVariant(to, FlatInNotesKindVariant.Finding)
            FlatInNotesKind.endInNotesKind(to)
        }
        is KindOfNotes.Other -> {
            val word = text(from.word)
            FlatInNotesKind.startInNotesKind(to)
            FlatInNotesKind.addVariant(to, FlatInNotesKindVariant.Other)
            FlatInNotesKind.addWord(to, word)
            FlatInNotesKind.endInNotesKind(to)
        }
    }

    fun inNotesAuthor(from: AuthorOfNotes): Int = when (from) {
        AuthorOfNotes.Person -> {
            FlatInNotesAuthor.startInNotesAuthor(to)
            FlatInNotesAuthor.addVariant(to, FlatInNotesAuthorVariant.Person)
            FlatInNotesAuthor.endInNotesAuthor(to)
        }
        is AuthorOfNotes.Fonso -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInNotesAuthor.startInNotesAuthor(to)
            FlatInNotesAuthor.addVariant(to, FlatInNotesAuthorVariant.Fonso)
            FlatInNotesAuthor.addFonso(to, fonso)
            FlatInNotesAuthor.endInNotesAuthor(to)
        }
        is AuthorOfNotes.Other -> {
            val word = text(from.word)
            FlatInNotesAuthor.startInNotesAuthor(to)
            FlatInNotesAuthor.addVariant(to, FlatInNotesAuthorVariant.Other)
            FlatInNotesAuthor.addWord(to, word)
            FlatInNotesAuthor.endInNotesAuthor(to)
        }
    }

    fun inNotesSpot(from: SpotOfNotes): Int = when (from) {
        is SpotOfNotes.At -> {
            val place = inNotesPlace(from.place)
            FlatInNotesSpot.startInNotesSpot(to)
            FlatInNotesSpot.addVariant(to, FlatInNotesSpotVariant.At)
            FlatInNotesSpot.addPlace(to, place)
            FlatInNotesSpot.endInNotesSpot(to)
        }
        SpotOfNotes.Whole -> {
            FlatInNotesSpot.startInNotesSpot(to)
            FlatInNotesSpot.addVariant(to, FlatInNotesSpotVariant.Whole)
            FlatInNotesSpot.endInNotesSpot(to)
        }
        SpotOfNotes.NotInThisVersion -> {
            FlatInNotesSpot.startInNotesSpot(to)
            FlatInNotesSpot.addVariant(to, FlatInNotesSpotVariant.NotInThisVersion)
            FlatInNotesSpot.endInNotesSpot(to)
        }
        SpotOfNotes.NoText -> {
            FlatInNotesSpot.startInNotesSpot(to)
            FlatInNotesSpot.addVariant(to, FlatInNotesSpotVariant.NoText)
            FlatInNotesSpot.endInNotesSpot(to)
        }
    }

    fun inNotesPlace(from: PlaceOfNotes): Int {
        FlatInNotesPlace.startInNotesPlace(to)
        FlatInNotesPlace.addFirstLine(to, from.firstLine)
        FlatInNotesPlace.addLastLine(to, from.lastLine)
        return FlatInNotesPlace.endInNotesPlace(to)
    }

    fun inNotesAnswerRow(from: AnswerRowOfNotes): Int {
        val draft = from.draft?.let { text(it.text) } ?: 0
        val author = inNotesAuthor(from.author)
        val text = text(from.text)
        val problem = from.problem?.let { inNotesProblem(it) } ?: 0
        FlatInNotesAnswerRow.startInNotesAnswerRow(to)
        FlatInNotesAnswerRow.addDraft(to, draft)
        FlatInNotesAnswerRow.addAuthor(to, author)
        FlatInNotesAnswerRow.addStands(to, from.stands.ordinal)
        FlatInNotesAnswerRow.addText(to, text)
        FlatInNotesAnswerRow.addEdition(to, from.edition)
        from.at?.let { present { FlatInNotesAnswerRow.addAt(to, it) } }
        FlatInNotesAnswerRow.addProblem(to, problem)
        FlatInNotesAnswerRow.addIsNew(to, from.isNew)
        return FlatInNotesAnswerRow.endInNotesAnswerRow(to)
    }

    fun inNotesMark(from: MarkOfNotes): Int {
        val state = inNotesState(from.state)
        val reason = from.reason?.let { text(it) } ?: 0
        val by = from.by?.let { inNotesAuthor(it) } ?: 0
        FlatInNotesMark.startInNotesMark(to)
        FlatInNotesMark.addState(to, state)
        FlatInNotesMark.addReason(to, reason)
        FlatInNotesMark.addBy(to, by)
        from.at?.let { present { FlatInNotesMark.addAt(to, it) } }
        return FlatInNotesMark.endInNotesMark(to)
    }

    fun inNotesState(from: StateOfNotes): Int = when (from) {
        StateOfNotes.Open -> {
            FlatInNotesState.startInNotesState(to)
            FlatInNotesState.addVariant(to, FlatInNotesStateVariant.Open)
            FlatInNotesState.endInNotesState(to)
        }
        StateOfNotes.Done -> {
            FlatInNotesState.startInNotesState(to)
            FlatInNotesState.addVariant(to, FlatInNotesStateVariant.Done)
            FlatInNotesState.endInNotesState(to)
        }
        StateOfNotes.WontFix -> {
            FlatInNotesState.startInNotesState(to)
            FlatInNotesState.addVariant(to, FlatInNotesStateVariant.WontFix)
            FlatInNotesState.endInNotesState(to)
        }
        is StateOfNotes.Other -> {
            val word = text(from.word)
            FlatInNotesState.startInNotesState(to)
            FlatInNotesState.addVariant(to, FlatInNotesStateVariant.Other)
            FlatInNotesState.addWord(to, word)
            FlatInNotesState.endInNotesState(to)
        }
    }

    fun inNotesOwnMark(from: OwnMarkOfNotes): Int {
        val state = inNotesState(from.state)
        val problem = from.problem?.let { inNotesProblem(it) } ?: 0
        FlatInNotesOwnMark.startInNotesOwnMark(to)
        FlatInNotesOwnMark.addState(to, state)
        FlatInNotesOwnMark.addStands(to, from.stands.ordinal)
        FlatInNotesOwnMark.addProblem(to, problem)
        return FlatInNotesOwnMark.endInNotesOwnMark(to)
    }

    fun inNotesBefore(from: BeforeOfNotes): Int {
        val version = text(from.version)
        val copy = inNotesCopy(from.copy)
        val lines = from.lines?.let { pairOfU32AndU32(it) } ?: 0
        FlatInNotesBefore.startInNotesBefore(to)
        FlatInNotesBefore.addNumber(to, from.number)
        FlatInNotesBefore.addVersion(to, version)
        FlatInNotesBefore.addCopy(to, copy)
        FlatInNotesBefore.addLines(to, lines)
        return FlatInNotesBefore.endInNotesBefore(to)
    }

    fun inNotesVersion(from: VersionOfNotes): Int {
        val version = text(from.version)
        val copy = inNotesCopy(from.copy)
        val notes = places(from.notes) { inNotesVersionNote(it) }
        FlatInNotesVersion.startInNotesVersion(to)
        FlatInNotesVersion.addNumber(to, from.number)
        FlatInNotesVersion.addVersion(to, version)
        from.at?.let { present { FlatInNotesVersion.addAt(to, it) } }
        FlatInNotesVersion.addCopy(to, copy)
        FlatInNotesVersion.addNotes(to, notes)
        return FlatInNotesVersion.endInNotesVersion(to)
    }

    fun inNotesVersionNote(from: VersionNoteOfNotes): Int {
        val note = text(from.note.text)
        val place = inNotesWhere(from.place)
        FlatInNotesVersionNote.startInNotesVersionNote(to)
        FlatInNotesVersionNote.addNote(to, note)
        FlatInNotesVersionNote.addPlace(to, place)
        return FlatInNotesVersionNote.endInNotesVersionNote(to)
    }

    fun inNotesWhere(from: WhereOfNotes): Int = when (from) {
        is WhereOfNotes.Lines -> {
            FlatInNotesWhere.startInNotesWhere(to)
            FlatInNotesWhere.addVariant(to, FlatInNotesWhereVariant.Lines)
            FlatInNotesWhere.addFirst(to, from.first)
            FlatInNotesWhere.addLast(to, from.last)
            FlatInNotesWhere.endInNotesWhere(to)
        }
        WhereOfNotes.Whole -> {
            FlatInNotesWhere.startInNotesWhere(to)
            FlatInNotesWhere.addVariant(to, FlatInNotesWhereVariant.Whole)
            FlatInNotesWhere.endInNotesWhere(to)
        }
        WhereOfNotes.NotPlaced -> {
            FlatInNotesWhere.startInNotesWhere(to)
            FlatInNotesWhere.addVariant(to, FlatInNotesWhereVariant.NotPlaced)
            FlatInNotesWhere.endInNotesWhere(to)
        }
    }

    fun inNotesCannotShow(from: CannotShowOfNotes): Int = when (from) {
        is CannotShowOfNotes.NoCopy -> {
            val copy = inNotesCopy(from.copy)
            FlatInNotesCannotShow.startInNotesCannotShow(to)
            FlatInNotesCannotShow.addVariant(to, FlatInNotesCannotShowVariant.NoCopy)
            FlatInNotesCannotShow.addCopy(to, copy)
            FlatInNotesCannotShow.endInNotesCannotShow(to)
        }
        CannotShowOfNotes.Mismatch -> {
            FlatInNotesCannotShow.startInNotesCannotShow(to)
            FlatInNotesCannotShow.addVariant(to, FlatInNotesCannotShowVariant.Mismatch)
            FlatInNotesCannotShow.endInNotesCannotShow(to)
        }
        CannotShowOfNotes.NotText -> {
            FlatInNotesCannotShow.startInNotesCannotShow(to)
            FlatInNotesCannotShow.addVariant(to, FlatInNotesCannotShowVariant.NotText)
            FlatInNotesCannotShow.endInNotesCannotShow(to)
        }
        CannotShowOfNotes.TooLarge -> {
            FlatInNotesCannotShow.startInNotesCannotShow(to)
            FlatInNotesCannotShow.addVariant(to, FlatInNotesCannotShowVariant.TooLarge)
            FlatInNotesCannotShow.endInNotesCannotShow(to)
        }
        CannotShowOfNotes.Gone -> {
            FlatInNotesCannotShow.startInNotesCannotShow(to)
            FlatInNotesCannotShow.addVariant(to, FlatInNotesCannotShowVariant.Gone)
            FlatInNotesCannotShow.endInNotesCannotShow(to)
        }
        CannotShowOfNotes.NotShared -> {
            FlatInNotesCannotShow.startInNotesCannotShow(to)
            FlatInNotesCannotShow.addVariant(to, FlatInNotesCannotShowVariant.NotShared)
            FlatInNotesCannotShow.endInNotesCannotShow(to)
        }
        CannotShowOfNotes.Refused -> {
            FlatInNotesCannotShow.startInNotesCannotShow(to)
            FlatInNotesCannotShow.addVariant(to, FlatInNotesCannotShowVariant.Refused)
            FlatInNotesCannotShow.endInNotesCannotShow(to)
        }
        CannotShowOfNotes.NotReachable -> {
            FlatInNotesCannotShow.startInNotesCannotShow(to)
            FlatInNotesCannotShow.addVariant(to, FlatInNotesCannotShowVariant.NotReachable)
            FlatInNotesCannotShow.endInNotesCannotShow(to)
        }
        CannotShowOfNotes.Interrupted -> {
            FlatInNotesCannotShow.startInNotesCannotShow(to)
            FlatInNotesCannotShow.addVariant(to, FlatInNotesCannotShowVariant.Interrupted)
            FlatInNotesCannotShow.endInNotesCannotShow(to)
        }
    }

    fun inNotesRowWindow(from: RowWindowOfNotes): Int {
        val rows = places(from.rows) { inNotesLineRow(it) }
        FlatInNotesRowWindow.startInNotesRowWindow(to)
        FlatInNotesRowWindow.addFirst(to, from.first)
        FlatInNotesRowWindow.addRows(to, rows)
        return FlatInNotesRowWindow.endInNotesRowWindow(to)
    }

    fun inNotesLineRow(from: LineRowOfNotes): Int {
        val isIt = inNotesRowIs(from.`is`)
        val text = text(from.text)
        val notes = smallNumbers(from.notes)
        FlatInNotesLineRow.startInNotesLineRow(to)
        FlatInNotesLineRow.addIsIt(to, isIt)
        FlatInNotesLineRow.addText(to, text)
        FlatInNotesLineRow.addMissing(to, from.missing)
        FlatInNotesLineRow.addIsNoted(to, from.isNoted)
        FlatInNotesLineRow.addNotes(to, notes)
        return FlatInNotesLineRow.endInNotesLineRow(to)
    }

    fun inNotesRowIs(from: RowIsOfNotes): Int = when (from) {
        is RowIsOfNotes.Line -> {
            FlatInNotesRowIs.startInNotesRowIs(to)
            FlatInNotesRowIs.addVariant(to, FlatInNotesRowIsVariant.Line)
            FlatInNotesRowIs.addNumber(to, from.number)
            FlatInNotesRowIs.endInNotesRowIs(to)
        }
        is RowIsOfNotes.Same -> {
            FlatInNotesRowIs.startInNotesRowIs(to)
            FlatInNotesRowIs.addVariant(to, FlatInNotesRowIsVariant.Same)
            FlatInNotesRowIs.addOld(to, from.old)
            FlatInNotesRowIs.addNewIt(to, from.new)
            FlatInNotesRowIs.endInNotesRowIs(to)
        }
        is RowIsOfNotes.Gone -> {
            FlatInNotesRowIs.startInNotesRowIs(to)
            FlatInNotesRowIs.addVariant(to, FlatInNotesRowIsVariant.Gone)
            FlatInNotesRowIs.addNumber(to, from.number)
            FlatInNotesRowIs.endInNotesRowIs(to)
        }
        is RowIsOfNotes.New -> {
            FlatInNotesRowIs.startInNotesRowIs(to)
            FlatInNotesRowIs.addVariant(to, FlatInNotesRowIsVariant.New)
            FlatInNotesRowIs.addNumber(to, from.number)
            FlatInNotesRowIs.endInNotesRowIs(to)
        }
        is RowIsOfNotes.Folded -> {
            FlatInNotesRowIs.startInNotesRowIs(to)
            FlatInNotesRowIs.addVariant(to, FlatInNotesRowIsVariant.Folded)
            FlatInNotesRowIs.addFirst(to, from.first)
            FlatInNotesRowIs.addCount(to, from.count)
            FlatInNotesRowIs.endInNotesRowIs(to)
        }
    }

    fun inNotesField(from: FieldOfNotes): Int = when (from) {
        is FieldOfNotes.Words -> {
            val note = text(from.note.text)
            FlatInNotesField.startInNotesField(to)
            FlatInNotesField.addVariant(to, FlatInNotesFieldVariant.Words)
            FlatInNotesField.addNote(to, note)
            FlatInNotesField.endInNotesField(to)
        }
        is FieldOfNotes.Wording -> {
            val note = text(from.note.text)
            FlatInNotesField.startInNotesField(to)
            FlatInNotesField.addVariant(to, FlatInNotesFieldVariant.Wording)
            FlatInNotesField.addNote(to, note)
            FlatInNotesField.endInNotesField(to)
        }
        is FieldOfNotes.Answer -> {
            val draft = text(from.draft.text)
            FlatInNotesField.startInNotesField(to)
            FlatInNotesField.addVariant(to, FlatInNotesFieldVariant.Answer)
            FlatInNotesField.addDraft(to, draft)
            FlatInNotesField.endInNotesField(to)
        }
    }

    private fun pairOfU32AndU32(from: Pair<Long, Long>): Int {
        FlatPairOfU32AndU32.startPairOfU32AndU32(to)
        FlatPairOfU32AndU32.addFirst(to, from.first)
        FlatPairOfU32AndU32.addSecond(to, from.second)
        return FlatPairOfU32AndU32.endPairOfU32AndU32(to)
    }
}
