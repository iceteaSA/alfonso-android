// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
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
import io.cortexkit.alfonso.bridge.notes.CannotOpen as CannotOpenOfNotes
import io.cortexkit.alfonso.bridge.notes.CannotQuote as CannotQuoteOfNotes
import io.cortexkit.alfonso.bridge.notes.CannotShow as CannotShowOfNotes
import io.cortexkit.alfonso.bridge.notes.Copy as CopyOfNotes
import io.cortexkit.alfonso.bridge.notes.Count as CountOfNotes
import io.cortexkit.alfonso.bridge.notes.Document as DocumentOfNotes
import io.cortexkit.alfonso.bridge.notes.DraftId as DraftIdOfNotes
import io.cortexkit.alfonso.bridge.notes.Earlier as EarlierOfNotes
import io.cortexkit.alfonso.bridge.notes.Field as FieldOfNotes
import io.cortexkit.alfonso.bridge.notes.Kept as KeptOfNotes
import io.cortexkit.alfonso.bridge.notes.Kind as KindOfNotes
import io.cortexkit.alfonso.bridge.notes.LastCopy as LastCopyOfNotes
import io.cortexkit.alfonso.bridge.notes.LineRow as LineRowOfNotes
import io.cortexkit.alfonso.bridge.notes.Mark as MarkOfNotes
import io.cortexkit.alfonso.bridge.notes.NotBegun as NotBegunOfNotes
import io.cortexkit.alfonso.bridge.notes.NotSent as NotSentOfNotes
import io.cortexkit.alfonso.bridge.notes.NoteKey as NoteKeyOfNotes
import io.cortexkit.alfonso.bridge.notes.OwnMark as OwnMarkOfNotes
import io.cortexkit.alfonso.bridge.notes.Place as PlaceOfNotes
import io.cortexkit.alfonso.bridge.notes.Problem as ProblemOfNotes
import io.cortexkit.alfonso.bridge.notes.Row as RowOfNotes
import io.cortexkit.alfonso.bridge.notes.RowIs as RowIsOfNotes
import io.cortexkit.alfonso.bridge.notes.RowWindow as RowWindowOfNotes
import io.cortexkit.alfonso.bridge.notes.SetNumber as SetNumberOfNotes
import io.cortexkit.alfonso.bridge.notes.Spot as SpotOfNotes
import io.cortexkit.alfonso.bridge.notes.Stands as StandsOfNotes
import io.cortexkit.alfonso.bridge.notes.State as StateOfNotes
import io.cortexkit.alfonso.bridge.notes.Takes as TakesOfNotes
import io.cortexkit.alfonso.bridge.notes.TooLong as TooLongOfNotes
import io.cortexkit.alfonso.bridge.notes.Version as VersionOfNotes
import io.cortexkit.alfonso.bridge.notes.VersionNote as VersionNoteOfNotes
import io.cortexkit.alfonso.bridge.notes.Way as WayOfNotes
import io.cortexkit.alfonso.bridge.notes.WayOut as WayOutOfNotes
import io.cortexkit.alfonso.bridge.notes.Where as WhereOfNotes

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class NotesReader(private val all: DownReader) {
    private val inNotesAnswerRowAuthor = FlatInNotesAuthor()
    private val inNotesAnswerRowProblem = FlatInNotesProblem()
    private val inNotesBarNotSent = FlatInNotesNotSent()
    private val inNotesBarOnTheirWay = FlatInNotesCount()
    private val inNotesBarToSend = FlatInNotesCount()
    private val inNotesBarUnfinished = FlatInNotesCount()
    private val inNotesBarWay = FlatInNotesWay()
    private val inNotesBeforeCopy = FlatInNotesCopy()
    private val inNotesBeforeLines = FlatPairOfU32AndU32()
    private val inNotesCannotShowNoCopyCopy = FlatInNotesCopy()
    private val inNotesLastCopyCopy = FlatInNotesCopy()
    private val inNotesLineRowIsIt = FlatInNotesRowIs()
    private val inNotesMarkBy = FlatInNotesAuthor()
    private val inNotesMarkState = FlatInNotesState()
    private val inNotesNotSentProblem = FlatInNotesProblem()
    private val inNotesOwnMarkProblem = FlatInNotesProblem()
    private val inNotesOwnMarkState = FlatInNotesState()
    private val inNotesRowAnswers = FlatInNotesAnswerRow()
    private val inNotesRowAuthor = FlatInNotesAuthor()
    private val inNotesRowBefore = FlatInNotesBefore()
    private val inNotesRowKind = FlatInNotesKind()
    private val inNotesRowMark = FlatInNotesMark()
    private val inNotesRowOwnMark = FlatInNotesOwnMark()
    private val inNotesRowPlace = FlatInNotesSpot()
    private val inNotesRowProblem = FlatInNotesProblem()
    private val inNotesRowWindowRows = FlatInNotesLineRow()
    private val inNotesSpotAtPlace = FlatInNotesPlace()
    private val inNotesVersionCopy = FlatInNotesCopy()
    private val inNotesVersionNotePlace = FlatInNotesWhere()
    private val inNotesVersionNotes = FlatInNotesVersionNote()
    private val inNotesWayWaitsHolds = FlatInNotesCount()

    fun inNotesDocument(from: FlatInNotesDocument): DocumentOfNotes = when (val variant = from.variant()) {
        FlatInNotesDocumentVariant.File -> DocumentOfNotes.File(fonso = FonsoId(from.fonso()), path = from.path())
        FlatInNotesDocumentVariant.Attachment -> DocumentOfNotes.Attachment(question = QuestionId(from.question()), artifact = from.artifact())
        else -> throw BadBytes("DocumentOfNotes $variant")
    }

    fun inNotesCount(from: FlatInNotesCount): CountOfNotes = CountOfNotes(
        notes = from.notes(),
        answers = from.answers(),
        marks = from.marks(),
    )

    fun inNotesProblem(from: FlatInNotesProblem): ProblemOfNotes = when (val variant = from.variant()) {
        FlatInNotesProblemVariant.TooLong -> ProblemOfNotes.TooLong(
            what = if (from.hasWhat()) inNotesTooLong(from.what()) else null,
            limit = if (from.hasLimit()) from.limit() else null,
        )
        FlatInNotesProblemVariant.NoteGone -> ProblemOfNotes.NoteGone
        FlatInNotesProblemVariant.ReviewGone -> ProblemOfNotes.ReviewGone
        FlatInNotesProblemVariant.MarkUnknown -> ProblemOfNotes.MarkUnknown
        FlatInNotesProblemVariant.AttachmentChanged -> ProblemOfNotes.AttachmentChanged
        FlatInNotesProblemVariant.NotText -> ProblemOfNotes.NotText
        FlatInNotesProblemVariant.WhichQuestion -> ProblemOfNotes.WhichQuestion
        FlatInNotesProblemVariant.NotStored -> ProblemOfNotes.NotStored
        FlatInNotesProblemVariant.NotWithTheAnswer -> ProblemOfNotes.NotWithTheAnswer
        FlatInNotesProblemVariant.Refused -> ProblemOfNotes.Refused(code = from.code())
        else -> throw BadBytes("ProblemOfNotes $variant")
    }

    fun inNotesTooLong(number: Int): TooLongOfNotes = TooLongOfNotes.entries[number]

    fun inNotesCannotOpen(number: Int): CannotOpenOfNotes = CannotOpenOfNotes.entries[number]

    fun inNotesTakes(number: Int): TakesOfNotes = TakesOfNotes.entries[number]

    fun inNotesEarlier(number: Int): EarlierOfNotes = EarlierOfNotes.entries[number]

    fun inNotesKept(number: Int): KeptOfNotes = KeptOfNotes.entries[number]

    fun inNotesLastCopy(from: FlatInNotesLastCopy): LastCopyOfNotes = LastCopyOfNotes(
        version = from.version(),
        copy = inNotesCopy(from.copy(inNotesLastCopyCopy)),
    )

    fun inNotesCopy(from: FlatInNotesCopy): CopyOfNotes = when (val variant = from.variant()) {
        FlatInNotesCopyVariant.Stored -> CopyOfNotes.Stored(
            artifact = from.artifact(),
            sha256 = from.sha256(),
            bytes = from.bytes(),
        )
        FlatInNotesCopyVariant.TooLarge -> CopyOfNotes.TooLarge
        FlatInNotesCopyVariant.None -> CopyOfNotes.None(why = from.why())
        else -> throw BadBytes("CopyOfNotes $variant")
    }

    fun inNotesNotBegun(from: FlatInNotesNotBegun): NotBegunOfNotes = when (val variant = from.variant()) {
        FlatInNotesNotBegunVariant.Passage -> NotBegunOfNotes.Passage(why = inNotesCannotQuote(from.why()))
        FlatInNotesNotBegunVariant.OtherVersion -> NotBegunOfNotes.OtherVersion
        FlatInNotesNotBegunVariant.TakesNone -> NotBegunOfNotes.TakesNone
        FlatInNotesNotBegunVariant.WholeDocument -> NotBegunOfNotes.WholeDocument
        else -> throw BadBytes("NotBegunOfNotes $variant")
    }

    fun inNotesCannotQuote(number: Int): CannotQuoteOfNotes = CannotQuoteOfNotes.entries[number]

    fun inNotesBar(from: FlatInNotesBar): BarOfNotes = BarOfNotes(
        notes = from.notes(),
        open = from.open(),
        newAnswers = from.newAnswers(),
        onTheirWay = inNotesCount(from.onTheirWay(inNotesBarOnTheirWay)),
        toSend = inNotesCount(from.toSend(inNotesBarToSend)),
        unfinished = inNotesCount(from.unfinished(inNotesBarUnfinished)),
        way = from.way(inNotesBarWay)?.let { inNotesWay(it) },
        notSent = from.notSent(inNotesBarNotSent)?.let { inNotesNotSent(it) },
        isSent = from.isSent(),
    )

    fun inNotesWay(from: FlatInNotesWay): WayOfNotes = when (val variant = from.variant()) {
        FlatInNotesWayVariant.Sending -> WayOfNotes.Sending
        FlatInNotesWayVariant.Waits -> WayOfNotes.Waits(
            number = SetNumberOfNotes(from.number()),
            end = inNotesWayOut(from.end()),
            holds = inNotesCount(from.holds(inNotesWayWaitsHolds)),
            isMoving = from.isMoving(),
        )
        FlatInNotesWayVariant.NotChecked -> WayOfNotes.NotChecked(number = SetNumberOfNotes(from.number()))
        FlatInNotesWayVariant.Unsure -> WayOfNotes.Unsure(
            number = SetNumberOfNotes(from.number()),
            question = QuestionId(from.question()),
        )
        else -> throw BadBytes("WayOfNotes $variant")
    }

    fun inNotesWayOut(number: Int): WayOutOfNotes = WayOutOfNotes.entries[number]

    fun inNotesNotSent(from: FlatInNotesNotSent): NotSentOfNotes = NotSentOfNotes(
        problem = inNotesProblem(from.problem(inNotesNotSentProblem)),
        isMarked = from.isMarked(),
    )

    fun inNotesRow(from: FlatInNotesRow): RowOfNotes = RowOfNotes(
        key = NoteKeyOfNotes(from.key()),
        kind = inNotesKind(from.kind(inNotesRowKind)),
        author = inNotesAuthor(from.author(inNotesRowAuthor)),
        stands = inNotesStands(from.stands()),
        place = inNotesSpot(from.place(inNotesRowPlace)),
        quote = from.quote(),
        text = from.text(),
        wording = from.wording(),
        edition = from.edition(),
        at = if (from.hasAt()) from.at() else null,
        answers = list(from.answersLength()) { inNotesAnswerRow(from.answers(inNotesRowAnswers, it)) },
        mark = inNotesMark(from.mark(inNotesRowMark)),
        ownMark = from.ownMark(inNotesRowOwnMark)?.let { inNotesOwnMark(it) },
        problem = from.problem(inNotesRowProblem)?.let { inNotesProblem(it) },
        isUnfinished = from.isUnfinished(),
        isNew = from.isNew(),
        isGone = from.isGone(),
        canAnswer = from.canAnswer(),
        canMark = from.canMark(),
        before = from.before(inNotesRowBefore)?.let { inNotesBefore(it) },
    )

    fun inNotesKind(from: FlatInNotesKind): KindOfNotes = when (val variant = from.variant()) {
        FlatInNotesKindVariant.Comment -> KindOfNotes.Comment
        FlatInNotesKindVariant.Question -> KindOfNotes.Question
        FlatInNotesKindVariant.Change -> KindOfNotes.Change
        FlatInNotesKindVariant.Finding -> KindOfNotes.Finding
        FlatInNotesKindVariant.Other -> KindOfNotes.Other(word = from.word())
        else -> throw BadBytes("KindOfNotes $variant")
    }

    fun inNotesAuthor(from: FlatInNotesAuthor): AuthorOfNotes = when (val variant = from.variant()) {
        FlatInNotesAuthorVariant.Person -> AuthorOfNotes.Person
        FlatInNotesAuthorVariant.Fonso -> AuthorOfNotes.Fonso(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInNotesAuthorVariant.Other -> AuthorOfNotes.Other(word = from.word())
        else -> throw BadBytes("AuthorOfNotes $variant")
    }

    fun inNotesStands(number: Int): StandsOfNotes = StandsOfNotes.entries[number]

    fun inNotesSpot(from: FlatInNotesSpot): SpotOfNotes = when (val variant = from.variant()) {
        FlatInNotesSpotVariant.At -> SpotOfNotes.At(place = inNotesPlace(from.place(inNotesSpotAtPlace)))
        FlatInNotesSpotVariant.Whole -> SpotOfNotes.Whole
        FlatInNotesSpotVariant.NotInThisVersion -> SpotOfNotes.NotInThisVersion
        FlatInNotesSpotVariant.NoText -> SpotOfNotes.NoText
        else -> throw BadBytes("SpotOfNotes $variant")
    }

    fun inNotesPlace(from: FlatInNotesPlace): PlaceOfNotes = PlaceOfNotes(
        firstLine = from.firstLine(),
        lastLine = from.lastLine(),
    )

    fun inNotesAnswerRow(from: FlatInNotesAnswerRow): AnswerRowOfNotes = AnswerRowOfNotes(
        draft = from.draft()?.let { DraftIdOfNotes(it) },
        author = inNotesAuthor(from.author(inNotesAnswerRowAuthor)),
        stands = inNotesStands(from.stands()),
        text = from.text(),
        edition = from.edition(),
        at = if (from.hasAt()) from.at() else null,
        problem = from.problem(inNotesAnswerRowProblem)?.let { inNotesProblem(it) },
        isNew = from.isNew(),
    )

    fun inNotesMark(from: FlatInNotesMark): MarkOfNotes = MarkOfNotes(
        state = inNotesState(from.state(inNotesMarkState)),
        reason = from.reason(),
        by = from.by(inNotesMarkBy)?.let { inNotesAuthor(it) },
        at = if (from.hasAt()) from.at() else null,
    )

    fun inNotesState(from: FlatInNotesState): StateOfNotes = when (val variant = from.variant()) {
        FlatInNotesStateVariant.Open -> StateOfNotes.Open
        FlatInNotesStateVariant.Done -> StateOfNotes.Done
        FlatInNotesStateVariant.WontFix -> StateOfNotes.WontFix
        FlatInNotesStateVariant.Other -> StateOfNotes.Other(word = from.word())
        else -> throw BadBytes("StateOfNotes $variant")
    }

    fun inNotesOwnMark(from: FlatInNotesOwnMark): OwnMarkOfNotes = OwnMarkOfNotes(
        state = inNotesState(from.state(inNotesOwnMarkState)),
        stands = inNotesStands(from.stands()),
        problem = from.problem(inNotesOwnMarkProblem)?.let { inNotesProblem(it) },
    )

    fun inNotesBefore(from: FlatInNotesBefore): BeforeOfNotes = BeforeOfNotes(
        number = from.number(),
        version = from.version(),
        copy = inNotesCopy(from.copy(inNotesBeforeCopy)),
        lines = from.lines(inNotesBeforeLines)?.let { pairOfU32AndU32(it) },
    )

    fun inNotesVersion(from: FlatInNotesVersion): VersionOfNotes = VersionOfNotes(
        number = from.number(),
        version = from.version(),
        at = if (from.hasAt()) from.at() else null,
        copy = inNotesCopy(from.copy(inNotesVersionCopy)),
        notes = list(from.notesLength()) { inNotesVersionNote(from.notes(inNotesVersionNotes, it)) },
    )

    fun inNotesVersionNote(from: FlatInNotesVersionNote): VersionNoteOfNotes = VersionNoteOfNotes(
        note = NoteKeyOfNotes(from.note()),
        place = inNotesWhere(from.place(inNotesVersionNotePlace)),
    )

    fun inNotesWhere(from: FlatInNotesWhere): WhereOfNotes = when (val variant = from.variant()) {
        FlatInNotesWhereVariant.Lines -> WhereOfNotes.Lines(first = from.first(), last = from.last())
        FlatInNotesWhereVariant.Whole -> WhereOfNotes.Whole
        FlatInNotesWhereVariant.NotPlaced -> WhereOfNotes.NotPlaced
        else -> throw BadBytes("WhereOfNotes $variant")
    }

    fun inNotesCannotShow(from: FlatInNotesCannotShow): CannotShowOfNotes = when (val variant = from.variant()) {
        FlatInNotesCannotShowVariant.NoCopy -> CannotShowOfNotes.NoCopy(copy = inNotesCopy(from.copy(inNotesCannotShowNoCopyCopy)))
        FlatInNotesCannotShowVariant.Mismatch -> CannotShowOfNotes.Mismatch
        FlatInNotesCannotShowVariant.NotText -> CannotShowOfNotes.NotText
        FlatInNotesCannotShowVariant.TooLarge -> CannotShowOfNotes.TooLarge
        FlatInNotesCannotShowVariant.Gone -> CannotShowOfNotes.Gone
        FlatInNotesCannotShowVariant.NotShared -> CannotShowOfNotes.NotShared
        FlatInNotesCannotShowVariant.Refused -> CannotShowOfNotes.Refused
        FlatInNotesCannotShowVariant.NotReachable -> CannotShowOfNotes.NotReachable
        FlatInNotesCannotShowVariant.Interrupted -> CannotShowOfNotes.Interrupted
        else -> throw BadBytes("CannotShowOfNotes $variant")
    }

    fun inNotesRowWindow(from: FlatInNotesRowWindow): RowWindowOfNotes = RowWindowOfNotes(
        first = from.first(),
        rows = list(from.rowsLength()) { inNotesLineRow(from.rows(inNotesRowWindowRows, it)) },
    )

    fun inNotesLineRow(from: FlatInNotesLineRow): LineRowOfNotes = LineRowOfNotes(
        `is` = inNotesRowIs(from.isIt(inNotesLineRowIsIt)),
        text = from.text(),
        missing = from.missing(),
        isNoted = from.isNoted(),
        notes = list(from.notesLength()) { from.notes(it) },
    )

    fun inNotesRowIs(from: FlatInNotesRowIs): RowIsOfNotes = when (val variant = from.variant()) {
        FlatInNotesRowIsVariant.Line -> RowIsOfNotes.Line(number = from.number())
        FlatInNotesRowIsVariant.Same -> RowIsOfNotes.Same(old = from.old(), new = from.newIt())
        FlatInNotesRowIsVariant.Gone -> RowIsOfNotes.Gone(number = from.number())
        FlatInNotesRowIsVariant.New -> RowIsOfNotes.New(number = from.number())
        FlatInNotesRowIsVariant.Folded -> RowIsOfNotes.Folded(first = from.first(), count = from.count())
        else -> throw BadBytes("RowIsOfNotes $variant")
    }

    fun inNotesField(from: FlatInNotesField): FieldOfNotes = when (val variant = from.variant()) {
        FlatInNotesFieldVariant.Words -> FieldOfNotes.Words(note = NoteKeyOfNotes(from.note()))
        FlatInNotesFieldVariant.Wording -> FieldOfNotes.Wording(note = NoteKeyOfNotes(from.note()))
        FlatInNotesFieldVariant.Answer -> FieldOfNotes.Answer(draft = DraftIdOfNotes(from.draft()))
        else -> throw BadBytes("FieldOfNotes $variant")
    }

    private fun pairOfU32AndU32(from: FlatPairOfU32AndU32) = Pair(from.first(), from.second())
}
