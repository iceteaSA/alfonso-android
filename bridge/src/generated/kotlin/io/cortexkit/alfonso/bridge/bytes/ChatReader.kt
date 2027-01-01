// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.chat.Above as AboveOfChat
import io.cortexkit.alfonso.bridge.chat.Admission as AdmissionOfChat
import io.cortexkit.alfonso.bridge.chat.AdmissionPage as AdmissionPageOfChat
import io.cortexkit.alfonso.bridge.chat.Answer as AnswerOfChat
import io.cortexkit.alfonso.bridge.chat.ArrivalOpens as ArrivalOpensOfChat
import io.cortexkit.alfonso.bridge.chat.Batch as BatchOfChat
import io.cortexkit.alfonso.bridge.chat.Call as CallOfChat
import io.cortexkit.alfonso.bridge.chat.CallState as CallStateOfChat
import io.cortexkit.alfonso.bridge.chat.Change as ChangeOfChat
import io.cortexkit.alfonso.bridge.chat.ChangedFile as ChangedFileOfChat
import io.cortexkit.alfonso.bridge.chat.Changes as ChangesOfChat
import io.cortexkit.alfonso.bridge.chat.Conversation as ConversationOfChat
import io.cortexkit.alfonso.bridge.chat.DetailState as DetailStateOfChat
import io.cortexkit.alfonso.bridge.chat.Edge as EdgeOfChat
import io.cortexkit.alfonso.bridge.chat.Facts as FactsOfChat
import io.cortexkit.alfonso.bridge.chat.Field as FieldOfChat
import io.cortexkit.alfonso.bridge.chat.File as FileOfChat
import io.cortexkit.alfonso.bridge.chat.FileChange as FileChangeOfChat
import io.cortexkit.alfonso.bridge.chat.FileKey as FileKeyOfChat
import io.cortexkit.alfonso.bridge.chat.FileOpens as FileOpensOfChat
import io.cortexkit.alfonso.bridge.chat.Finding as FindingOfChat
import io.cortexkit.alfonso.bridge.chat.First as FirstOfChat
import io.cortexkit.alfonso.bridge.chat.Flow as FlowOfChat
import io.cortexkit.alfonso.bridge.chat.Fresh as FreshOfChat
import io.cortexkit.alfonso.bridge.chat.Hit as HitOfChat
import io.cortexkit.alfonso.bridge.chat.Letter as LetterOfChat
import io.cortexkit.alfonso.bridge.chat.Level as LevelOfChat
import io.cortexkit.alfonso.bridge.chat.Looking as LookingOfChat
import io.cortexkit.alfonso.bridge.chat.NamedFonso as NamedFonsoOfChat
import io.cortexkit.alfonso.bridge.chat.Note as NoteOfChat
import io.cortexkit.alfonso.bridge.chat.Notice as NoticeOfChat
import io.cortexkit.alfonso.bridge.chat.OnRefused as OnRefusedOfChat
import io.cortexkit.alfonso.bridge.chat.Opens as OpensOfChat
import io.cortexkit.alfonso.bridge.chat.Origin as OriginOfChat
import io.cortexkit.alfonso.bridge.chat.Own as OwnOfChat
import io.cortexkit.alfonso.bridge.chat.PassedOn as PassedOnOfChat
import io.cortexkit.alfonso.bridge.chat.PeerThread as PeerThreadOfChat
import io.cortexkit.alfonso.bridge.chat.Person as PersonOfChat
import io.cortexkit.alfonso.bridge.chat.Picture as PictureOfChat
import io.cortexkit.alfonso.bridge.chat.Place as PlaceOfChat
import io.cortexkit.alfonso.bridge.chat.Printing as PrintingOfChat
import io.cortexkit.alfonso.bridge.chat.ProgramCard as ProgramCardOfChat
import io.cortexkit.alfonso.bridge.chat.Question as QuestionOfChat
import io.cortexkit.alfonso.bridge.chat.Remark as RemarkOfChat
import io.cortexkit.alfonso.bridge.chat.Row as RowOfChat
import io.cortexkit.alfonso.bridge.chat.Says as SaysOfChat
import io.cortexkit.alfonso.bridge.chat.Shows as ShowsOfChat
import io.cortexkit.alfonso.bridge.chat.Sign as SignOfChat
import io.cortexkit.alfonso.bridge.chat.Speaker as SpeakerOfChat
import io.cortexkit.alfonso.bridge.chat.SpokenLine as SpokenLineOfChat
import io.cortexkit.alfonso.bridge.chat.Stands as StandsOfChat
import io.cortexkit.alfonso.bridge.chat.Stays as StaysOfChat
import io.cortexkit.alfonso.bridge.chat.Step as StepOfChat
import io.cortexkit.alfonso.bridge.chat.StepPage as StepPageOfChat
import io.cortexkit.alfonso.bridge.chat.Stops as StopsOfChat
import io.cortexkit.alfonso.bridge.chat.Stretch as StretchOfChat
import io.cortexkit.alfonso.bridge.chat.Tone as ToneOfChat
import io.cortexkit.alfonso.bridge.chat.VoiceCall as VoiceCallOfChat
import io.cortexkit.alfonso.bridge.chat.Who as WhoOfChat
import io.cortexkit.alfonso.bridge.chat.Whole as WholeOfChat
import io.cortexkit.alfonso.bridge.chat.Whose as WhoseOfChat
import io.cortexkit.alfonso.bridge.chat.Why as WhyOfChat
import io.cortexkit.alfonso.bridge.chat.Words as WordsOfChat
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsGlanceWords as FlatInApprovalwordsGlanceWords
import io.cortexkit.alfonso.bridge.flat.InCausesMessageStanding as FlatInCausesMessageStanding
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble
import io.cortexkit.alfonso.bridge.flat.InChatAdmission as FlatInChatAdmission
import io.cortexkit.alfonso.bridge.flat.InChatAdmissionPage as FlatInChatAdmissionPage
import io.cortexkit.alfonso.bridge.flat.InChatAdmissionPageVariant as FlatInChatAdmissionPageVariant
import io.cortexkit.alfonso.bridge.flat.InChatAdmissionVariant as FlatInChatAdmissionVariant
import io.cortexkit.alfonso.bridge.flat.InChatAnswer as FlatInChatAnswer
import io.cortexkit.alfonso.bridge.flat.InChatArrivalOpens as FlatInChatArrivalOpens
import io.cortexkit.alfonso.bridge.flat.InChatArrivalOpensVariant as FlatInChatArrivalOpensVariant
import io.cortexkit.alfonso.bridge.flat.InChatBatch as FlatInChatBatch
import io.cortexkit.alfonso.bridge.flat.InChatCall as FlatInChatCall
import io.cortexkit.alfonso.bridge.flat.InChatCallState as FlatInChatCallState
import io.cortexkit.alfonso.bridge.flat.InChatCallStateVariant as FlatInChatCallStateVariant
import io.cortexkit.alfonso.bridge.flat.InChatChange as FlatInChatChange
import io.cortexkit.alfonso.bridge.flat.InChatChangeVariant as FlatInChatChangeVariant
import io.cortexkit.alfonso.bridge.flat.InChatChangedFile as FlatInChatChangedFile
import io.cortexkit.alfonso.bridge.flat.InChatChanges as FlatInChatChanges
import io.cortexkit.alfonso.bridge.flat.InChatConversation as FlatInChatConversation
import io.cortexkit.alfonso.bridge.flat.InChatFacts as FlatInChatFacts
import io.cortexkit.alfonso.bridge.flat.InChatField as FlatInChatField
import io.cortexkit.alfonso.bridge.flat.InChatFile as FlatInChatFile
import io.cortexkit.alfonso.bridge.flat.InChatFileChange as FlatInChatFileChange
import io.cortexkit.alfonso.bridge.flat.InChatFileKey as FlatInChatFileKey
import io.cortexkit.alfonso.bridge.flat.InChatFileKeyVariant as FlatInChatFileKeyVariant
import io.cortexkit.alfonso.bridge.flat.InChatFileOpens as FlatInChatFileOpens
import io.cortexkit.alfonso.bridge.flat.InChatFirst as FlatInChatFirst
import io.cortexkit.alfonso.bridge.flat.InChatFirstVariant as FlatInChatFirstVariant
import io.cortexkit.alfonso.bridge.flat.InChatFlow as FlatInChatFlow
import io.cortexkit.alfonso.bridge.flat.InChatFresh as FlatInChatFresh
import io.cortexkit.alfonso.bridge.flat.InChatHit as FlatInChatHit
import io.cortexkit.alfonso.bridge.flat.InChatLetter as FlatInChatLetter
import io.cortexkit.alfonso.bridge.flat.InChatNamedFonso as FlatInChatNamedFonso
import io.cortexkit.alfonso.bridge.flat.InChatNote as FlatInChatNote
import io.cortexkit.alfonso.bridge.flat.InChatNotice as FlatInChatNotice
import io.cortexkit.alfonso.bridge.flat.InChatOpens as FlatInChatOpens
import io.cortexkit.alfonso.bridge.flat.InChatOwn as FlatInChatOwn
import io.cortexkit.alfonso.bridge.flat.InChatPassedOn as FlatInChatPassedOn
import io.cortexkit.alfonso.bridge.flat.InChatPeerThread as FlatInChatPeerThread
import io.cortexkit.alfonso.bridge.flat.InChatPerson as FlatInChatPerson
import io.cortexkit.alfonso.bridge.flat.InChatPicture as FlatInChatPicture
import io.cortexkit.alfonso.bridge.flat.InChatPlace as FlatInChatPlace
import io.cortexkit.alfonso.bridge.flat.InChatPlaceVariant as FlatInChatPlaceVariant
import io.cortexkit.alfonso.bridge.flat.InChatPrinting as FlatInChatPrinting
import io.cortexkit.alfonso.bridge.flat.InChatProgramCard as FlatInChatProgramCard
import io.cortexkit.alfonso.bridge.flat.InChatQuestion as FlatInChatQuestion
import io.cortexkit.alfonso.bridge.flat.InChatRemark as FlatInChatRemark
import io.cortexkit.alfonso.bridge.flat.InChatRow as FlatInChatRow
import io.cortexkit.alfonso.bridge.flat.InChatSays as FlatInChatSays
import io.cortexkit.alfonso.bridge.flat.InChatSaysVariant as FlatInChatSaysVariant
import io.cortexkit.alfonso.bridge.flat.InChatShows as FlatInChatShows
import io.cortexkit.alfonso.bridge.flat.InChatShowsVariant as FlatInChatShowsVariant
import io.cortexkit.alfonso.bridge.flat.InChatSpokenLine as FlatInChatSpokenLine
import io.cortexkit.alfonso.bridge.flat.InChatStep as FlatInChatStep
import io.cortexkit.alfonso.bridge.flat.InChatStepPage as FlatInChatStepPage
import io.cortexkit.alfonso.bridge.flat.InChatStepPageVariant as FlatInChatStepPageVariant
import io.cortexkit.alfonso.bridge.flat.InChatStops as FlatInChatStops
import io.cortexkit.alfonso.bridge.flat.InChatStretch as FlatInChatStretch
import io.cortexkit.alfonso.bridge.flat.InChatVoiceCall as FlatInChatVoiceCall
import io.cortexkit.alfonso.bridge.flat.InChatWho as FlatInChatWho
import io.cortexkit.alfonso.bridge.flat.InChatWhoVariant as FlatInChatWhoVariant
import io.cortexkit.alfonso.bridge.flat.InChatWhose as FlatInChatWhose
import io.cortexkit.alfonso.bridge.flat.InChatWhoseVariant as FlatInChatWhoseVariant
import io.cortexkit.alfonso.bridge.flat.InChatWhy as FlatInChatWhy
import io.cortexkit.alfonso.bridge.flat.InChatWhyVariant as FlatInChatWhyVariant
import io.cortexkit.alfonso.bridge.flat.InChatWords as FlatInChatWords
import io.cortexkit.alfonso.bridge.flat.InDisplayForm as FlatInDisplayForm
import io.cortexkit.alfonso.bridge.flat.InDisplayOpens as FlatInDisplayOpens
import io.cortexkit.alfonso.bridge.flat.InDisplayPageCard as FlatInDisplayPageCard
import io.cortexkit.alfonso.bridge.flat.InDisplayRowCard as FlatInDisplayRowCard
import io.cortexkit.alfonso.bridge.flat.InDocumentsPicture as FlatInDocumentsPicture
import io.cortexkit.alfonso.bridge.flat.InProgramsProgram as FlatInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.InShellsEnd as FlatInShellsEnd
import io.cortexkit.alfonso.bridge.flat.InShellsText as FlatInShellsText
import io.cortexkit.alfonso.bridge.flat.InWordsChange as FlatInWordsChange
import io.cortexkit.alfonso.bridge.flat.InWordsWritten as FlatInWordsWritten
import io.cortexkit.alfonso.bridge.flat.PairOfI64AndI64 as FlatPairOfI64AndI64
import io.cortexkit.alfonso.bridge.flat.PairOfMaybeTextPlainAndText as FlatPairOfMaybeTextPlainAndText
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndInApprovalwordsGlanceWords as FlatPairOfTextAndInApprovalwordsGlanceWords
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32
import io.cortexkit.alfonso.bridge.flat.PairOfU64AndMaybeWholeu64 as FlatPairOfU64AndMaybeWholeu64
import io.cortexkit.alfonso.bridge.outbox.FileId as FileIdOfOutbox
import io.cortexkit.alfonso.bridge.outbox.MessageId as MessageIdOfOutbox

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ChatReader(private val all: DownReader) {
    private val inChatAdmissionExplainedHelp = FlatInSentencesSentence()
    private val inChatAdmissionExplainedOpens = FlatInChatAdmissionPage()
    private val inChatAdmissionExplainedSays = FlatInSentencesSentence()
    private val inChatAnswerWords = FlatInWordsWritten()
    private val inChatBatchChanges = FlatInChatChange()
    private val inChatBatchFacts = FlatInChatFacts()
    private val inChatBatchOpens = FlatInChatOpens()
    private val inChatCallBody = FlatInWordsWritten()
    private val inChatCallCard = FlatInDisplayRowCard()
    private val inChatCallForm = FlatInDisplayForm()
    private val inChatCallState = FlatInChatCallState()
    private val inChatCallStateEndedRemark = FlatInChatRemark()
    private val inChatChangeBesideRow = FlatInChatRow()
    private val inChatChangePutRow = FlatInChatRow()
    private val inChatChangeReplaceRow = FlatInChatRow()
    private val inChatChangeWordsChanges = FlatInWordsChange()
    private val inChatChangeWordsFlow = FlatInChatFlow()
    private val inChatChangesFiles = FlatInChatChangedFile()
    private val inChatConversationLines = FlatInChatSpokenLine()
    private val inChatConversationPassedOn = FlatInChatPassedOn()
    private val inChatFactsAdmission = FlatInChatAdmission()
    private val inChatFactsApprovals = FlatPairOfTextAndInApprovalwordsGlanceWords()
    private val inChatFactsFonsos = FlatInChatNamedFonso()
    private val inChatFactsShows = FlatInChatShows()
    private val inChatFactsStops = FlatInChatStops()
    private val inChatFactsTrouble = FlatInCausesTrouble()
    private val inChatFactsWhose = FlatInChatWhose()
    private val inChatFieldValue = FlatInShellsText()
    private val inChatFileChangeLines = FlatInShellsText()
    private val inChatFileOpens = FlatInChatFileOpens()
    private val inChatFileOpensBy = FlatInChatFileKey()
    private val inChatFileSize = FlatPairOfU32AndU32()
    private val inChatFirstArgumentsText = FlatInShellsText()
    private val inChatFirstChangeChange = FlatInChatFileChange()
    private val inChatFirstCommandAbout = FlatInShellsText()
    private val inChatFirstCommandCommand = FlatInShellsText()
    private val inChatFirstFieldsList = FlatInChatField()
    private val inChatFirstReadLines = FlatPairOfU64AndMaybeWholeu64()
    private val inChatFlowFresh = FlatInChatFresh()
    private val inChatHitMarks = FlatPairOfU32AndU32()
    private val inChatLetterEnded = FlatInChatRemark()
    private val inChatLetterFrom = FlatInChatWho()
    private val inChatLetterOpens = FlatInChatArrivalOpens()
    private val inChatLetterPeer = FlatInChatPeerThread()
    private val inChatLetterStatus = FlatInChatRemark()
    private val inChatLetterTo = FlatInChatWho()
    private val inChatLetterWords = FlatInWordsWritten()
    private val inChatNoteSaid = FlatPairOfTextAndText()
    private val inChatNoticeCard = FlatInDisplayRowCard()
    private val inChatNoticeDelivery = FlatPairOfTextAndText()
    private val inChatNoticeForm = FlatInDisplayForm()
    private val inChatNoticeLetter = FlatInChatLetter()
    private val inChatOpensAt = FlatInChatPlace()
    private val inChatOwnFiles = FlatInChatFile()
    private val inChatOwnProgramCard = FlatInChatProgramCard()
    private val inChatOwnStanding = FlatInCausesMessageStanding()
    private val inChatPersonFiles = FlatInChatFile()
    private val inChatPictureOpens = FlatInChatFileOpens()
    private val inChatPictureSize = FlatPairOfU32AndU32()
    private val inChatPrintingText = FlatInShellsText()
    private val inChatProgramCardProgram = FlatInProgramsProgram()
    private val inChatQuestionAnswers = FlatPairOfMaybeTextPlainAndText()
    private val inChatRowSays = FlatInChatSays()
    private val inChatSaysAnswerAnswer = FlatInChatAnswer()
    private val inChatSaysArrivalsDelivery = FlatPairOfTextAndText()
    private val inChatSaysArrivalsRows = FlatInChatLetter()
    private val inChatSaysAsideAsideWords = FlatInWordsWritten()
    private val inChatSaysAsideFlow = FlatInChatFlow()
    private val inChatSaysBetweenFonsosLetter = FlatInChatLetter()
    private val inChatSaysCallCall = FlatInChatCall()
    private val inChatSaysChangesChanges = FlatInChatChanges()
    private val inChatSaysNoteNote = FlatInChatNote()
    private val inChatSaysNoticeNotice = FlatInChatNotice()
    private val inChatSaysOwnOwn = FlatInChatOwn()
    private val inChatSaysPersonPerson = FlatInChatPerson()
    private val inChatSaysPicturesPictures = FlatInChatPicture()
    private val inChatSaysQuestionQuestion = FlatInChatQuestion()
    private val inChatSaysStretchStretch = FlatInChatStretch()
    private val inChatSaysThinkingFlow = FlatInChatFlow()
    private val inChatSaysThinkingThinkingWords = FlatInWordsWritten()
    private val inChatSaysVoiceCallVoiceCall = FlatInChatVoiceCall()
    private val inChatSaysWordsWords = FlatInChatWords()
    private val inChatShowsClosedWhy = FlatInChatWhy()
    private val inChatShowsTroubleWhy = FlatInChatWhy()
    private val inChatStepEnd = FlatInShellsEnd()
    private val inChatStepFiles = FlatInChatFile()
    private val inChatStepFirst = FlatInChatFirst()
    private val inChatStepFonsos = FlatInChatNamedFonso()
    private val inChatStepOutput = FlatInChatPrinting()
    private val inChatStepPage = FlatInChatStepPage()
    private val inChatStepPageCardPageCard = FlatInDisplayPageCard()
    private val inChatStepPageGoesOpens = FlatInDisplayOpens()
    private val inChatStepPageVoiceCallConversation = FlatInChatConversation()
    private val inChatStepPictures = FlatInDocumentsPicture()
    private val inChatStepPlace = FlatPairOfU32AndU32()
    private val inChatStepRow = FlatInChatCall()
    private val inChatStretchFromTo = FlatPairOfI64AndI64()
    private val inChatWordsFlow = FlatInChatFlow()
    private val inChatWordsWords = FlatInWordsWritten()
    private val pairOfTextAndInApprovalwordsGlanceWordsSecond = FlatInApprovalwordsGlanceWords()

    fun inChatBatch(from: FlatInChatBatch): BatchOfChat = BatchOfChat(
        page = from.page(),
        revision = from.revision(),
        isNew = from.isNew(),
        changes = list(from.changesLength()) { inChatChange(from.changes(inChatBatchChanges, it)) },
        facts = inChatFacts(from.facts(inChatBatchFacts)),
        opens = from.opens(inChatBatchOpens)?.let { inChatOpens(it) },
        hasMore = from.hasMore(),
    )

    fun inChatChange(from: FlatInChatChange): ChangeOfChat = when (val variant = from.variant()) {
        FlatInChatChangeVariant.Put -> ChangeOfChat.Put(
            row = inChatRow(from.row(inChatChangePutRow)),
            after = from.after(),
            was = from.was(),
        )
        FlatInChatChangeVariant.Replace -> ChangeOfChat.Replace(row = inChatRow(from.row(inChatChangeReplaceRow)))
        FlatInChatChangeVariant.Remove -> ChangeOfChat.Remove(key = from.key())
        FlatInChatChangeVariant.Beside -> ChangeOfChat.Beside(row = inChatRow(from.row(inChatChangeBesideRow)))
        FlatInChatChangeVariant.Words -> ChangeOfChat.Words(
            key = from.key(),
            changes = list(from.changesLength()) { all.words.inWordsChange(from.changes(inChatChangeWordsChanges, it)) },
            flow = inChatFlow(from.flow(inChatChangeWordsFlow)),
        )
        FlatInChatChangeVariant.Typed -> ChangeOfChat.Typed(key = from.key(), from = from.from(), text = from.text())
        else -> throw BadBytes("ChangeOfChat $variant")
    }

    fun inChatRow(from: FlatInChatRow): RowOfChat = RowOfChat(
        key = from.key(),
        language = from.language(),
        at = if (from.hasAt()) from.at() else null,
        above = inChatAbove(from.above()),
        under = from.under(),
        isStopped = from.isStopped(),
        says = inChatSays(from.says(inChatRowSays)),
    )

    fun inChatAbove(number: Int): AboveOfChat = AboveOfChat.entries[number]

    fun inChatSays(from: FlatInChatSays): SaysOfChat = when (val variant = from.variant()) {
        FlatInChatSaysVariant.Person -> SaysOfChat.Person(person = inChatPerson(from.person(inChatSaysPersonPerson)))
        FlatInChatSaysVariant.Own -> SaysOfChat.Own(own = inChatOwn(from.own(inChatSaysOwnOwn)))
        FlatInChatSaysVariant.Words -> SaysOfChat.Words(words = inChatWords(from.words(inChatSaysWordsWords)))
        FlatInChatSaysVariant.Aside -> SaysOfChat.Aside(
            words = all.words.inWordsWritten(from.asideWords(inChatSaysAsideAsideWords)),
            flow = inChatFlow(from.flow(inChatSaysAsideFlow)),
        )
        FlatInChatSaysVariant.Stretch -> SaysOfChat.Stretch(stretch = inChatStretch(from.stretch(inChatSaysStretchStretch)))
        FlatInChatSaysVariant.Call -> SaysOfChat.Call(call = inChatCall(from.call(inChatSaysCallCall)))
        FlatInChatSaysVariant.Thinking -> SaysOfChat.Thinking(
            words = all.words.inWordsWritten(from.thinkingWords(inChatSaysThinkingThinkingWords)),
            dropped = from.dropped(),
            flow = inChatFlow(from.flow(inChatSaysThinkingFlow)),
        )
        FlatInChatSaysVariant.Note -> SaysOfChat.Note(note = inChatNote(from.note(inChatSaysNoteNote)))
        FlatInChatSaysVariant.Arrivals -> SaysOfChat.Arrivals(
            delivery = from.delivery(inChatSaysArrivalsDelivery)?.let { pairOfTextAndText(it) },
            rows = list(from.rowsLength()) { inChatLetter(from.rows(inChatSaysArrivalsRows, it)) },
        )
        FlatInChatSaysVariant.Notice -> SaysOfChat.Notice(notice = inChatNotice(from.notice(inChatSaysNoticeNotice)))
        FlatInChatSaysVariant.VoiceCall -> SaysOfChat.VoiceCall(
            voiceCall = inChatVoiceCall(from.voiceCall(inChatSaysVoiceCallVoiceCall)),
        )
        FlatInChatSaysVariant.BetweenFonsos -> SaysOfChat.BetweenFonsos(letter = inChatLetter(from.letter(inChatSaysBetweenFonsosLetter)))
        FlatInChatSaysVariant.Question -> SaysOfChat.Question(question = inChatQuestion(from.question(inChatSaysQuestionQuestion)))
        FlatInChatSaysVariant.Answer -> SaysOfChat.Answer(answer = inChatAnswer(from.answer(inChatSaysAnswerAnswer)))
        FlatInChatSaysVariant.Changes -> SaysOfChat.Changes(changes = inChatChanges(from.changes(inChatSaysChangesChanges)))
        FlatInChatSaysVariant.Pictures -> SaysOfChat.Pictures(
            pictures = list(from.picturesLength()) { inChatPicture(from.pictures(inChatSaysPicturesPictures, it)) },
        )
        FlatInChatSaysVariant.Now -> SaysOfChat.Now(doing = from.doing())
        else -> throw BadBytes("SaysOfChat $variant")
    }

    fun inChatPerson(from: FlatInChatPerson): PersonOfChat = PersonOfChat(
        text = from.text(),
        quote = from.quote(),
        about = from.about(),
        files = list(from.filesLength()) { inChatFile(from.files(inChatPersonFiles, it)) },
        stands = inChatStands(from.stands()),
        says = from.says(),
        why = from.why(),
        showsStands = from.showsStands(),
        id = from.id()?.let { MessageIdOfOutbox(it) },
        offers = list(from.offersLength()) { inChatOnRefused(from.offers(it)) },
        offersDelete = from.offersDelete(),
        isTakenBack = from.isTakenBack(),
        stays = if (from.hasStays()) inChatStays(from.stays()) else null,
        time = from.time(),
    )

    fun inChatFile(from: FlatInChatFile): FileOfChat = FileOfChat(
        name = from.name(),
        mime = from.mime(),
        bytes = if (from.hasBytes()) from.bytes() else null,
        size = from.size(inChatFileSize)?.let { pairOfU32AndU32(it) },
        sha256 = from.sha256(),
        own = from.own()?.let { FileIdOfOutbox(it) },
        sent = if (from.hasSent()) from.sent() else null,
        opens = from.opens(inChatFileOpens)?.let { inChatFileOpens(it) },
    )

    fun inChatFileOpens(from: FlatInChatFileOpens): FileOpensOfChat = FileOpensOfChat(
        by = inChatFileKey(from.by(inChatFileOpensBy)),
        name = from.name(),
        mime = from.mime(),
    )

    fun inChatFileKey(from: FlatInChatFileKey): FileKeyOfChat = when (val variant = from.variant()) {
        FlatInChatFileKeyVariant.Checksum -> FileKeyOfChat.Checksum(text = from.text())
        FlatInChatFileKeyVariant.Artifact -> FileKeyOfChat.Artifact(id = from.id(), message = from.message())
        else -> throw BadBytes("FileKeyOfChat $variant")
    }

    fun inChatStands(number: Int): StandsOfChat = StandsOfChat.entries[number]

    fun inChatOnRefused(number: Int): OnRefusedOfChat = OnRefusedOfChat.entries[number]

    fun inChatStays(number: Int): StaysOfChat = StaysOfChat.entries[number]

    fun inChatOwn(from: FlatInChatOwn): OwnOfChat = OwnOfChat(
        id = MessageIdOfOutbox(from.id()),
        text = from.text(),
        quote = from.quote(),
        files = list(from.filesLength()) { inChatFile(from.files(inChatOwnFiles, it)) },
        standing = all.causes.inCausesMessageStanding(from.standing(inChatOwnStanding)),
        helpOn = from.helpOn()?.let { ComputerKey(it) },
        programCard = from.programCard(inChatOwnProgramCard)?.let { inChatProgramCard(it) },
        takingBack = if (from.hasTakingBack()) all.outbox.inOutboxTakingBack(from.takingBack()) else null,
        showsState = from.showsState(),
        accountWait = from.accountWait(),
        showsWaitStrip = from.showsWaitStrip(),
        showsWaitSummary = from.showsWaitSummary(),
        takeBackFirst = from.takeBackFirst(),
        finishEdit = from.finishEdit(),
        editFirst = from.editFirst(),
        warnTwoCopies = from.warnTwoCopies(),
        offersModels = from.offersModels(),
        time = from.time(),
    )

    fun inChatProgramCard(from: FlatInChatProgramCard): ProgramCardOfChat = ProgramCardOfChat(
        computer = ComputerKey(from.computer()),
        program = from.program(inChatProgramCardProgram)?.let { all.programs.inProgramsProgram(it) },
        harness = from.harness(),
        isBroken = from.isBroken(),
        since = from.since(),
    )

    fun inChatWords(from: FlatInChatWords): WordsOfChat = WordsOfChat(
        words = all.words.inWordsWritten(from.words(inChatWordsWords)),
        bubble = from.bubble(),
        quote = from.quote(),
        about = from.about(),
        time = from.time(),
        flow = inChatFlow(from.flow(inChatWordsFlow)),
    )

    fun inChatFlow(from: FlatInChatFlow): FlowOfChat = FlowOfChat(
        grows = from.grows(),
        fresh = from.fresh(inChatFlowFresh)?.let { inChatFresh(it) },
    )

    fun inChatFresh(from: FlatInChatFresh): FreshOfChat = FreshOfChat(
        from = from.from(),
        since = from.since(),
    )

    fun inChatStretch(from: FlatInChatStretch): StretchOfChat = StretchOfChat(
        done = list(from.doneLength()) { from.done(it) },
        failed = from.failed(),
        took = from.took(),
        fromTo = from.fromTo(inChatStretchFromTo)?.let { pairOfI64AndI64(it) },
        tokens = if (from.hasTokens()) from.tokens() else null,
        open = from.open(),
    )

    fun inChatCall(from: FlatInChatCall): CallOfChat = CallOfChat(
        sign = inChatSign(from.sign()),
        title = from.title(),
        detail = from.detail(),
        code = from.code(),
        cutMiddle = from.cutMiddle(),
        state = inChatCallState(from.state(inChatCallState)),
        failed = from.failed(),
        unanswered = from.unanswered(),
        dropped = from.dropped(),
        body = from.body(inChatCallBody)?.let { all.words.inWordsWritten(it) },
        took = from.took(),
        began = from.began(),
        form = all.display.inDisplayForm(from.form(inChatCallForm)),
        card = from.card(inChatCallCard)?.let { all.display.inDisplayRowCard(it) },
        call = from.call(),
    )

    fun inChatSign(number: Int): SignOfChat = SignOfChat.entries[number]

    fun inChatCallState(from: FlatInChatCallState): CallStateOfChat = when (val variant = from.variant()) {
        FlatInChatCallStateVariant.Over -> CallStateOfChat.Over
        FlatInChatCallStateVariant.Runs -> CallStateOfChat.Runs
        FlatInChatCallStateVariant.RunsBehind -> CallStateOfChat.RunsBehind
        FlatInChatCallStateVariant.Changed -> CallStateOfChat.Changed(added = from.added(), removed = from.removed())
        FlatInChatCallStateVariant.Ended -> CallStateOfChat.Ended(remark = inChatRemark(from.remark(inChatCallStateEndedRemark)))
        else -> throw BadBytes("CallStateOfChat $variant")
    }

    fun inChatRemark(from: FlatInChatRemark): RemarkOfChat = RemarkOfChat(
        text = from.text(),
        tone = inChatTone(from.tone()),
    )

    fun inChatTone(number: Int): ToneOfChat = ToneOfChat.entries[number]

    fun inChatNote(from: FlatInChatNote): NoteOfChat = NoteOfChat(
        from = from.from(),
        text = from.text(),
        tone = inChatTone(from.tone()),
        more = from.more(),
        said = from.said(inChatNoteSaid)?.let { pairOfTextAndText(it) },
        time = from.time(),
    )

    fun inChatLetter(from: FlatInChatLetter): LetterOfChat = LetterOfChat(
        key = from.key(),
        from = inChatWho(from.from(inChatLetterFrom)),
        to = from.to(inChatLetterTo)?.let { inChatWho(it) },
        subject = from.subject(),
        lead = from.lead(),
        words = all.words.inWordsWritten(from.words(inChatLetterWords)),
        time = from.time(),
        urgent = from.urgent(),
        ended = from.ended(inChatLetterEnded)?.let { inChatRemark(it) },
        status = from.status(inChatLetterStatus)?.let { inChatRemark(it) },
        opens = inChatArrivalOpens(from.opens(inChatLetterOpens)),
        peer = from.peer(inChatLetterPeer)?.let { inChatPeerThread(it) },
    )

    fun inChatWho(from: FlatInChatWho): WhoOfChat = when (val variant = from.variant()) {
        FlatInChatWhoVariant.Fonso -> WhoOfChat.Fonso(name = from.name(), id = from.id())
        FlatInChatWhoVariant.Worker -> WhoOfChat.Worker(kind = from.kind())
        FlatInChatWhoVariant.Other -> WhoOfChat.Other(what = from.what(), name = from.otherName())
        FlatInChatWhoVariant.Mail -> WhoOfChat.Mail
        else -> throw BadBytes("WhoOfChat $variant")
    }

    fun inChatArrivalOpens(from: FlatInChatArrivalOpens): ArrivalOpensOfChat = when (val variant = from.variant()) {
        FlatInChatArrivalOpensVariant.Conversation -> ArrivalOpensOfChat.Conversation(from = from.from(), to = from.to(), message = from.message())
        FlatInChatArrivalOpensVariant.Sent -> ArrivalOpensOfChat.Sent(to = from.sentTo(), message = from.sentMessage())
        FlatInChatArrivalOpensVariant.Room -> ArrivalOpensOfChat.Room(room = from.room(), seq = from.seq())
        FlatInChatArrivalOpensVariant.Work -> ArrivalOpensOfChat.Work(item = from.item(), task = from.task())
        FlatInChatArrivalOpensVariant.Sidekick -> ArrivalOpensOfChat.Sidekick(id = from.id())
        FlatInChatArrivalOpensVariant.Command -> ArrivalOpensOfChat.Command(task = from.commandTask())
        FlatInChatArrivalOpensVariant.Ask -> ArrivalOpensOfChat.Ask(id = from.id())
        FlatInChatArrivalOpensVariant.Approval -> ArrivalOpensOfChat.Approval(id = from.id())
        FlatInChatArrivalOpensVariant.Words -> ArrivalOpensOfChat.Words
        else -> throw BadBytes("ArrivalOpensOfChat $variant")
    }

    fun inChatPeerThread(from: FlatInChatPeerThread): PeerThreadOfChat = PeerThreadOfChat(
        other = from.other(),
        message = from.message(),
    )

    fun inChatNotice(from: FlatInChatNotice): NoticeOfChat = NoticeOfChat(
        delivery = from.delivery(inChatNoticeDelivery)?.let { pairOfTextAndText(it) },
        letter = inChatLetter(from.letter(inChatNoticeLetter)),
        form = all.display.inDisplayForm(from.form(inChatNoticeForm)),
        card = from.card(inChatNoticeCard)?.let { all.display.inDisplayRowCard(it) },
        call = from.call(),
    )

    fun inChatVoiceCall(from: FlatInChatVoiceCall): VoiceCallOfChat = VoiceCallOfChat(
        title = from.title(),
        under = from.under(),
        call = from.call(),
    )

    fun inChatQuestion(from: FlatInChatQuestion): QuestionOfChat = QuestionOfChat(
        id = from.id(),
        heading = from.heading(),
        question = from.question(),
        isEarlier = from.isEarlier(),
        count = from.count(),
        answers = list(from.answersLength()) { pairOfMaybeTextPlainAndText(from.answers(inChatQuestionAnswers, it)) },
        waits = if (from.hasWaits()) from.waits() else null,
        stands = from.stands(),
    )

    fun inChatAnswer(from: FlatInChatAnswer): AnswerOfChat = AnswerOfChat(
        question = from.question(),
        words = from.words(inChatAnswerWords)?.let { all.words.inWordsWritten(it) },
        earlier = from.earlier(),
    )

    fun inChatChanges(from: FlatInChatChanges): ChangesOfChat = ChangesOfChat(
        repo = from.repo(),
        change = from.change(),
        added = from.added(),
        removed = from.removed(),
        files = list(from.filesLength()) { inChatChangedFile(from.files(inChatChangesFiles, it)) },
        more = from.more(),
        artifact = from.artifact(),
    )

    fun inChatChangedFile(from: FlatInChatChangedFile): ChangedFileOfChat = ChangedFileOfChat(
        what = from.what(),
        path = from.path(),
        added = from.added(),
        removed = from.removed(),
    )

    fun inChatPicture(from: FlatInChatPicture): PictureOfChat = PictureOfChat(
        kind = from.kind(),
        name = from.name(),
        mime = from.mime(),
        bytes = if (from.hasBytes()) from.bytes() else null,
        size = from.size(inChatPictureSize)?.let { pairOfU32AndU32(it) },
        length = if (from.hasLength()) from.length() else null,
        url = from.url(),
        artifact = from.artifact(),
        opens = from.opens(inChatPictureOpens)?.let { inChatFileOpens(it) },
        note = from.note(),
    )

    fun inChatFacts(from: FlatInChatFacts): FactsOfChat = FactsOfChat(
        whose = inChatWhose(from.whose(inChatFactsWhose)),
        level = inChatLevel(from.level()),
        shows = inChatShows(from.shows(inChatFactsShows)),
        trouble = from.trouble(inChatFactsTrouble)?.let { all.causes.inCausesTrouble(it) },
        notAnswering = from.notAnswering(),
        takingIn = from.takingIn(),
        hostUnknown = from.hostUnknown(),
        above = inChatEdge(from.above()),
        below = inChatEdge(from.below()),
        works = from.works(),
        thinks = from.thinks(),
        stillAsleep = from.stillAsleep(),
        stops = from.stops(inChatFactsStops)?.let { inChatStops(it) },
        isCurrent = from.isCurrent(),
        looking = inChatLooking(from.looking()),
        fonsos = list(from.fonsosLength()) { inChatNamedFonso(from.fonsos(inChatFactsFonsos, it)) },
        approvals = list(from.approvalsLength()) { pairOfTextAndInApprovalwordsGlanceWords(from.approvals(inChatFactsApprovals, it)) },
        admission = from.admission(inChatFactsAdmission)?.let { inChatAdmission(it) },
    )

    fun inChatWhose(from: FlatInChatWhose): WhoseOfChat = when (val variant = from.variant()) {
        FlatInChatWhoseVariant.Fonso -> WhoseOfChat.Fonso
        FlatInChatWhoseVariant.Work -> WhoseOfChat.Work(title = from.title())
        else -> throw BadBytes("WhoseOfChat $variant")
    }

    fun inChatLevel(number: Int): LevelOfChat = LevelOfChat.entries[number]

    fun inChatShows(from: FlatInChatShows): ShowsOfChat = when (val variant = from.variant()) {
        FlatInChatShowsVariant.Nothing -> ShowsOfChat.Nothing
        FlatInChatShowsVariant.Chat -> ShowsOfChat.Chat
        FlatInChatShowsVariant.NoMessages -> ShowsOfChat.NoMessages
        FlatInChatShowsVariant.Trouble -> ShowsOfChat.Trouble(why = inChatWhy(from.why(inChatShowsTroubleWhy)))
        FlatInChatShowsVariant.Closed -> ShowsOfChat.Closed(why = inChatWhy(from.why(inChatShowsClosedWhy)))
        else -> throw BadBytes("ShowsOfChat $variant")
    }

    fun inChatWhy(from: FlatInChatWhy): WhyOfChat = when (val variant = from.variant()) {
        FlatInChatWhyVariant.NotPaired -> WhyOfChat.NotPaired
        FlatInChatWhyVariant.Private -> WhyOfChat.Private
        FlatInChatWhyVariant.Archived -> WhyOfChat.Archived
        FlatInChatWhyVariant.LivesElsewhere -> WhyOfChat.LivesElsewhere
        FlatInChatWhyVariant.TooOld -> WhyOfChat.TooOld
        FlatInChatWhyVariant.Unlocking -> WhyOfChat.Unlocking
        FlatInChatWhyVariant.Restoring -> WhyOfChat.Restoring(text = from.text())
        FlatInChatWhyVariant.NotBackedUp -> WhyOfChat.NotBackedUp
        FlatInChatWhyVariant.NoLongerKept -> WhyOfChat.NoLongerKept
        FlatInChatWhyVariant.NotAllowed -> WhyOfChat.NotAllowed
        FlatInChatWhyVariant.ProgramIsOff -> WhyOfChat.ProgramIsOff(name = from.name())
        FlatInChatWhyVariant.Busy -> WhyOfChat.Busy
        FlatInChatWhyVariant.NotRunning -> WhyOfChat.NotRunning
        FlatInChatWhyVariant.Unreachable -> WhyOfChat.Unreachable
        FlatInChatWhyVariant.RefusesPhone -> WhyOfChat.RefusesPhone
        FlatInChatWhyVariant.Failed -> WhyOfChat.Failed
        else -> throw BadBytes("WhyOfChat $variant")
    }

    fun inChatEdge(number: Int): EdgeOfChat = EdgeOfChat.entries[number]

    fun inChatStops(from: FlatInChatStops): StopsOfChat = StopsOfChat(
        harness = from.harness(),
        session = from.session(),
        run = from.run(),
    )

    fun inChatLooking(number: Int): LookingOfChat = LookingOfChat.entries[number]

    fun inChatNamedFonso(from: FlatInChatNamedFonso): NamedFonsoOfChat = NamedFonsoOfChat(
        id = from.id(),
        name = from.name(),
    )

    fun inChatAdmission(from: FlatInChatAdmission): AdmissionOfChat = when (val variant = from.variant()) {
        FlatInChatAdmissionVariant.Explained -> AdmissionOfChat.Explained(
            says = all.sentences.inSentencesSentence(from.says(inChatAdmissionExplainedSays)),
            help = all.sentences.inSentencesSentence(from.help(inChatAdmissionExplainedHelp)),
            opens = from.opens(inChatAdmissionExplainedOpens)?.let { inChatAdmissionPage(it) },
        )
        FlatInChatAdmissionVariant.Status -> AdmissionOfChat.Status(temporary = from.temporary())
        else -> throw BadBytes("AdmissionOfChat $variant")
    }

    fun inChatAdmissionPage(from: FlatInChatAdmissionPage): AdmissionPageOfChat = when (val variant = from.variant()) {
        FlatInChatAdmissionPageVariant.Folders -> AdmissionPageOfChat.Folders(computer = from.computer())
        FlatInChatAdmissionPageVariant.Computers -> AdmissionPageOfChat.Computers
        else -> throw BadBytes("AdmissionPageOfChat $variant")
    }

    fun inChatOpens(from: FlatInChatOpens): OpensOfChat = OpensOfChat(
        at = inChatPlace(from.at(inChatOpensAt)),
        hasNewsBelow = from.hasNewsBelow(),
    )

    fun inChatPlace(from: FlatInChatPlace): PlaceOfChat = when (val variant = from.variant()) {
        FlatInChatPlaceVariant.End -> PlaceOfChat.End
        FlatInChatPlaceVariant.Row -> PlaceOfChat.Row(key = from.key(), offset = from.offset())
        else -> throw BadBytes("PlaceOfChat $variant")
    }

    fun inChatStep(from: FlatInChatStep): StepOfChat = StepOfChat(
        call = from.call(),
        place = from.place(inChatStepPlace)?.let { pairOfU32AndU32(it) },
        hasBefore = from.hasBefore(),
        hasNext = from.hasNext(),
        tool = from.tool(),
        row = inChatCall(from.row(inChatStepRow)),
        whole = inChatWhole(from.whole()),
        first = inChatFirst(from.first(inChatStepFirst)),
        isShortened = from.isShortened(),
        output = from.output(inChatStepOutput)?.let { inChatPrinting(it) },
        size = if (from.hasSize()) from.size() else null,
        end = from.end(inChatStepEnd)?.let { all.shells.inShellsEnd(it) },
        pictures = list(from.picturesLength()) { all.documents.inDocumentsPicture(from.pictures(inChatStepPictures, it)) },
        files = list(from.filesLength()) { inChatFile(from.files(inChatStepFiles, it)) },
        page = inChatStepPage(from.page(inChatStepPage)),
        detail = inChatDetailState(from.detail()),
        fonsos = list(from.fonsosLength()) { inChatNamedFonso(from.fonsos(inChatStepFonsos, it)) },
    )

    fun inChatWhole(number: Int): WholeOfChat = WholeOfChat.entries[number]

    fun inChatFirst(from: FlatInChatFirst): FirstOfChat = when (val variant = from.variant()) {
        FlatInChatFirstVariant.Nothing -> FirstOfChat.Nothing
        FlatInChatFirstVariant.Command -> FirstOfChat.Command(
            command = all.shells.inShellsText(from.command(inChatFirstCommandCommand)),
            folder = from.folder(),
            about = from.about(inChatFirstCommandAbout)?.let { all.shells.inShellsText(it) },
        )
        FlatInChatFirstVariant.Change -> FirstOfChat.Change(change = inChatFileChange(from.change(inChatFirstChangeChange)))
        FlatInChatFirstVariant.Read -> FirstOfChat.Read(
            path = from.path(),
            lines = from.lines(inChatFirstReadLines)?.let { pairOfU64AndMaybeWholeu64(it) },
        )
        FlatInChatFirstVariant.Fields -> FirstOfChat.Fields(
            list = list(from.listLength()) { inChatField(from.list(inChatFirstFieldsList, it)) },
        )
        FlatInChatFirstVariant.Arguments -> FirstOfChat.Arguments(text = all.shells.inShellsText(from.text(inChatFirstArgumentsText)))
        else -> throw BadBytes("FirstOfChat $variant")
    }

    fun inChatFileChange(from: FlatInChatFileChange): FileChangeOfChat = FileChangeOfChat(
        path = from.path(),
        files = from.files(),
        changes = from.changes(),
        added = from.added(),
        removed = from.removed(),
        lines = all.shells.inShellsText(from.lines(inChatFileChangeLines)),
    )

    fun inChatField(from: FlatInChatField): FieldOfChat = FieldOfChat(
        name = from.name(),
        value = all.shells.inShellsText(from.value(inChatFieldValue)),
    )

    fun inChatPrinting(from: FlatInChatPrinting): PrintingOfChat = PrintingOfChat(
        text = all.shells.inShellsText(from.text(inChatPrintingText)),
        from = inChatOrigin(from.from()),
        earlier = from.earlier(),
        hasFailed = from.hasFailed(),
        shift = from.shift(),
    )

    fun inChatOrigin(number: Int): OriginOfChat = OriginOfChat.entries[number]

    fun inChatStepPage(from: FlatInChatStepPage): StepPageOfChat = when (val variant = from.variant()) {
        FlatInChatStepPageVariant.Plain -> StepPageOfChat.Plain
        FlatInChatStepPageVariant.Goes -> StepPageOfChat.Goes(
            opens = all.display.inDisplayOpens(from.opens(inChatStepPageGoesOpens)),
        )
        FlatInChatStepPageVariant.Comes -> StepPageOfChat.Comes
        FlatInChatStepPageVariant.Card -> StepPageOfChat.Card(
            pageCard = all.display.inDisplayPageCard(from.pageCard(inChatStepPageCardPageCard)),
        )
        FlatInChatStepPageVariant.VoiceCall -> StepPageOfChat.VoiceCall(
            conversation = inChatConversation(from.conversation(inChatStepPageVoiceCallConversation)),
        )
        else -> throw BadBytes("StepPageOfChat $variant")
    }

    fun inChatConversation(from: FlatInChatConversation): ConversationOfChat = ConversationOfChat(
        title = from.title(),
        heading = from.heading(),
        missing = from.missing(),
        lines = list(from.linesLength()) { inChatSpokenLine(from.lines(inChatConversationLines, it)) },
        passedOnTitle = from.passedOnTitle(),
        passedOn = list(from.passedOnLength()) { inChatPassedOn(from.passedOn(inChatConversationPassedOn, it)) },
    )

    fun inChatSpokenLine(from: FlatInChatSpokenLine): SpokenLineOfChat = SpokenLineOfChat(
        isPerson = from.isPerson(),
        text = from.text(),
    )

    fun inChatPassedOn(from: FlatInChatPassedOn): PassedOnOfChat = PassedOnOfChat(
        message = from.message(),
        text = from.text(),
    )

    fun inChatDetailState(number: Int): DetailStateOfChat = DetailStateOfChat.entries[number]

    fun inChatFinding(number: Int): FindingOfChat = FindingOfChat.entries[number]

    fun inChatHit(from: FlatInChatHit): HitOfChat = HitOfChat(
        message = from.message(),
        from = inChatSpeaker(from.from()),
        at = if (from.hasAt()) from.at() else null,
        words = from.words(),
        marks = list(from.marksLength()) { pairOfU32AndU32(from.marks(inChatHitMarks, it)) },
        isCut = from.isCut(),
    )

    fun inChatSpeaker(number: Int): SpeakerOfChat = SpeakerOfChat.entries[number]

    private fun pairOfI64AndI64(from: FlatPairOfI64AndI64) = Pair(from.first(), from.second())

    private fun pairOfMaybeTextPlainAndText(from: FlatPairOfMaybeTextPlainAndText) = Pair(from.first(), from.second())

    private fun pairOfTextAndInApprovalwordsGlanceWords(from: FlatPairOfTextAndInApprovalwordsGlanceWords) = Pair(from.first(), all.approvalwords.inApprovalwordsGlanceWords(from.second(pairOfTextAndInApprovalwordsGlanceWordsSecond)))

    private fun pairOfTextAndText(from: FlatPairOfTextAndText) = Pair(from.first(), from.second())

    private fun pairOfU32AndU32(from: FlatPairOfU32AndU32) = Pair(from.first(), from.second())

    private fun pairOfU64AndMaybeWholeu64(from: FlatPairOfU64AndMaybeWholeu64) = Pair(from.first(), if (from.hasSecond()) from.second() else null)
}
