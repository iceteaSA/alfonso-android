// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.approvalwords.GlanceWords as GlanceWordsOfApprovalwords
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
import io.cortexkit.alfonso.bridge.chat.Facts as FactsOfChat
import io.cortexkit.alfonso.bridge.chat.Field as FieldOfChat
import io.cortexkit.alfonso.bridge.chat.File as FileOfChat
import io.cortexkit.alfonso.bridge.chat.FileChange as FileChangeOfChat
import io.cortexkit.alfonso.bridge.chat.FileKey as FileKeyOfChat
import io.cortexkit.alfonso.bridge.chat.FileOpens as FileOpensOfChat
import io.cortexkit.alfonso.bridge.chat.First as FirstOfChat
import io.cortexkit.alfonso.bridge.chat.Flow as FlowOfChat
import io.cortexkit.alfonso.bridge.chat.Fresh as FreshOfChat
import io.cortexkit.alfonso.bridge.chat.Hit as HitOfChat
import io.cortexkit.alfonso.bridge.chat.Letter as LetterOfChat
import io.cortexkit.alfonso.bridge.chat.NamedFonso as NamedFonsoOfChat
import io.cortexkit.alfonso.bridge.chat.Note as NoteOfChat
import io.cortexkit.alfonso.bridge.chat.Notice as NoticeOfChat
import io.cortexkit.alfonso.bridge.chat.Opens as OpensOfChat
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
import io.cortexkit.alfonso.bridge.chat.SpokenLine as SpokenLineOfChat
import io.cortexkit.alfonso.bridge.chat.Step as StepOfChat
import io.cortexkit.alfonso.bridge.chat.StepPage as StepPageOfChat
import io.cortexkit.alfonso.bridge.chat.Stops as StopsOfChat
import io.cortexkit.alfonso.bridge.chat.Stretch as StretchOfChat
import io.cortexkit.alfonso.bridge.chat.VoiceCall as VoiceCallOfChat
import io.cortexkit.alfonso.bridge.chat.Who as WhoOfChat
import io.cortexkit.alfonso.bridge.chat.Whose as WhoseOfChat
import io.cortexkit.alfonso.bridge.chat.Why as WhyOfChat
import io.cortexkit.alfonso.bridge.chat.Words as WordsOfChat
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
import io.cortexkit.alfonso.bridge.flat.PairOfI64AndI64 as FlatPairOfI64AndI64
import io.cortexkit.alfonso.bridge.flat.PairOfMaybeTextPlainAndText as FlatPairOfMaybeTextPlainAndText
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndInApprovalwordsGlanceWords as FlatPairOfTextAndInApprovalwordsGlanceWords
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText
import io.cortexkit.alfonso.bridge.flat.PairOfU32AndU32 as FlatPairOfU32AndU32
import io.cortexkit.alfonso.bridge.flat.PairOfU64AndMaybeWholeu64 as FlatPairOfU64AndMaybeWholeu64

/** Each function puts one value into the buffer and returns its place there. */
internal class ChatDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inChatBatch(from: BatchOfChat): Int {
        val page = text(from.page)
        val changes = places(from.changes) { inChatChange(it) }
        val facts = inChatFacts(from.facts)
        val opens = from.opens?.let { inChatOpens(it) } ?: 0
        FlatInChatBatch.startInChatBatch(to)
        FlatInChatBatch.addPage(to, page)
        FlatInChatBatch.addRevision(to, from.revision)
        FlatInChatBatch.addIsNew(to, from.isNew)
        FlatInChatBatch.addChanges(to, changes)
        FlatInChatBatch.addFacts(to, facts)
        FlatInChatBatch.addOpens(to, opens)
        FlatInChatBatch.addHasMore(to, from.hasMore)
        return FlatInChatBatch.endInChatBatch(to)
    }

    fun inChatChange(from: ChangeOfChat): Int = when (from) {
        is ChangeOfChat.Put -> {
            val row = inChatRow(from.row)
            val after = from.after?.let { text(it) } ?: 0
            val was = from.was?.let { text(it) } ?: 0
            FlatInChatChange.startInChatChange(to)
            FlatInChatChange.addVariant(to, FlatInChatChangeVariant.Put)
            FlatInChatChange.addRow(to, row)
            FlatInChatChange.addAfter(to, after)
            FlatInChatChange.addWas(to, was)
            FlatInChatChange.endInChatChange(to)
        }
        is ChangeOfChat.Replace -> {
            val row = inChatRow(from.row)
            FlatInChatChange.startInChatChange(to)
            FlatInChatChange.addVariant(to, FlatInChatChangeVariant.Replace)
            FlatInChatChange.addRow(to, row)
            FlatInChatChange.endInChatChange(to)
        }
        is ChangeOfChat.Remove -> {
            val key = text(from.key)
            FlatInChatChange.startInChatChange(to)
            FlatInChatChange.addVariant(to, FlatInChatChangeVariant.Remove)
            FlatInChatChange.addKey(to, key)
            FlatInChatChange.endInChatChange(to)
        }
        is ChangeOfChat.Beside -> {
            val row = inChatRow(from.row)
            FlatInChatChange.startInChatChange(to)
            FlatInChatChange.addVariant(to, FlatInChatChangeVariant.Beside)
            FlatInChatChange.addRow(to, row)
            FlatInChatChange.endInChatChange(to)
        }
        is ChangeOfChat.Words -> {
            val key = text(from.key)
            val changes = places(from.changes) { all.words.inWordsChange(it) }
            val flow = inChatFlow(from.flow)
            FlatInChatChange.startInChatChange(to)
            FlatInChatChange.addVariant(to, FlatInChatChangeVariant.Words)
            FlatInChatChange.addKey(to, key)
            FlatInChatChange.addChanges(to, changes)
            FlatInChatChange.addFlow(to, flow)
            FlatInChatChange.endInChatChange(to)
        }
        is ChangeOfChat.Typed -> {
            val key = text(from.key)
            val text = text(from.text)
            FlatInChatChange.startInChatChange(to)
            FlatInChatChange.addVariant(to, FlatInChatChangeVariant.Typed)
            FlatInChatChange.addKey(to, key)
            FlatInChatChange.addFrom(to, from.from)
            FlatInChatChange.addText(to, text)
            FlatInChatChange.endInChatChange(to)
        }
    }

    fun inChatRow(from: RowOfChat): Int {
        val key = text(from.key)
        val language = text(from.language)
        val under = from.under?.let { text(it) } ?: 0
        val says = inChatSays(from.says)
        FlatInChatRow.startInChatRow(to)
        FlatInChatRow.addKey(to, key)
        FlatInChatRow.addLanguage(to, language)
        from.at?.let { present { FlatInChatRow.addAt(to, it) } }
        FlatInChatRow.addAbove(to, from.above.ordinal)
        FlatInChatRow.addUnder(to, under)
        FlatInChatRow.addIsStopped(to, from.isStopped)
        FlatInChatRow.addSays(to, says)
        return FlatInChatRow.endInChatRow(to)
    }

    fun inChatSays(from: SaysOfChat): Int = when (from) {
        is SaysOfChat.Person -> {
            val person = inChatPerson(from.person)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Person)
            FlatInChatSays.addPerson(to, person)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Own -> {
            val own = inChatOwn(from.own)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Own)
            FlatInChatSays.addOwn(to, own)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Words -> {
            val words = inChatWords(from.words)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Words)
            FlatInChatSays.addWords(to, words)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Aside -> {
            val asideWords = all.words.inWordsWritten(from.words)
            val flow = inChatFlow(from.flow)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Aside)
            FlatInChatSays.addAsideWords(to, asideWords)
            FlatInChatSays.addFlow(to, flow)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Stretch -> {
            val stretch = inChatStretch(from.stretch)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Stretch)
            FlatInChatSays.addStretch(to, stretch)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Call -> {
            val call = inChatCall(from.call)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Call)
            FlatInChatSays.addCall(to, call)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Thinking -> {
            val thinkingWords = all.words.inWordsWritten(from.words)
            val flow = inChatFlow(from.flow)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Thinking)
            FlatInChatSays.addThinkingWords(to, thinkingWords)
            FlatInChatSays.addDropped(to, from.dropped)
            FlatInChatSays.addFlow(to, flow)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Note -> {
            val note = inChatNote(from.note)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Note)
            FlatInChatSays.addNote(to, note)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Arrivals -> {
            val delivery = from.delivery?.let { pairOfTextAndText(it) } ?: 0
            val rows = places(from.rows) { inChatLetter(it) }
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Arrivals)
            FlatInChatSays.addDelivery(to, delivery)
            FlatInChatSays.addRows(to, rows)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Notice -> {
            val notice = inChatNotice(from.notice)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Notice)
            FlatInChatSays.addNotice(to, notice)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.VoiceCall -> {
            val voiceCall = inChatVoiceCall(from.voiceCall)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.VoiceCall)
            FlatInChatSays.addVoiceCall(to, voiceCall)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.BetweenFonsos -> {
            val letter = inChatLetter(from.letter)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.BetweenFonsos)
            FlatInChatSays.addLetter(to, letter)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Question -> {
            val question = inChatQuestion(from.question)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Question)
            FlatInChatSays.addQuestion(to, question)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Answer -> {
            val answer = inChatAnswer(from.answer)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Answer)
            FlatInChatSays.addAnswer(to, answer)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Changes -> {
            val changes = inChatChanges(from.changes)
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Changes)
            FlatInChatSays.addChanges(to, changes)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Pictures -> {
            val pictures = places(from.pictures) { inChatPicture(it) }
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Pictures)
            FlatInChatSays.addPictures(to, pictures)
            FlatInChatSays.endInChatSays(to)
        }
        is SaysOfChat.Now -> {
            val doing = from.doing?.let { text(it) } ?: 0
            FlatInChatSays.startInChatSays(to)
            FlatInChatSays.addVariant(to, FlatInChatSaysVariant.Now)
            FlatInChatSays.addDoing(to, doing)
            FlatInChatSays.endInChatSays(to)
        }
    }

    fun inChatPerson(from: PersonOfChat): Int {
        val text = text(from.text)
        val quote = from.quote?.let { text(it) } ?: 0
        val about = from.about?.let { text(it) } ?: 0
        val files = places(from.files) { inChatFile(it) }
        val says = from.says?.let { text(it) } ?: 0
        val why = from.why?.let { text(it) } ?: 0
        val id = from.id?.let { text(it.text) } ?: 0
        val offers = ordinals(from.offers) { it.ordinal }
        val time = text(from.time)
        FlatInChatPerson.startInChatPerson(to)
        FlatInChatPerson.addText(to, text)
        FlatInChatPerson.addQuote(to, quote)
        FlatInChatPerson.addAbout(to, about)
        FlatInChatPerson.addFiles(to, files)
        FlatInChatPerson.addStands(to, from.stands.ordinal)
        FlatInChatPerson.addSays(to, says)
        FlatInChatPerson.addWhy(to, why)
        FlatInChatPerson.addShowsStands(to, from.showsStands)
        FlatInChatPerson.addId(to, id)
        FlatInChatPerson.addOffers(to, offers)
        FlatInChatPerson.addOffersDelete(to, from.offersDelete)
        FlatInChatPerson.addIsTakenBack(to, from.isTakenBack)
        from.stays?.let { present { FlatInChatPerson.addStays(to, it.ordinal) } }
        FlatInChatPerson.addTime(to, time)
        return FlatInChatPerson.endInChatPerson(to)
    }

    fun inChatFile(from: FileOfChat): Int {
        val name = text(from.name)
        val mime = from.mime?.let { text(it) } ?: 0
        val size = from.size?.let { pairOfU32AndU32(it) } ?: 0
        val sha256 = from.sha256?.let { text(it) } ?: 0
        val own = from.own?.let { text(it.text) } ?: 0
        val opens = from.opens?.let { inChatFileOpens(it) } ?: 0
        FlatInChatFile.startInChatFile(to)
        FlatInChatFile.addName(to, name)
        FlatInChatFile.addMime(to, mime)
        from.bytes?.let { present { FlatInChatFile.addBytes(to, it) } }
        FlatInChatFile.addSize(to, size)
        FlatInChatFile.addSha256(to, sha256)
        FlatInChatFile.addOwn(to, own)
        from.sent?.let { present { FlatInChatFile.addSent(to, it) } }
        FlatInChatFile.addOpens(to, opens)
        return FlatInChatFile.endInChatFile(to)
    }

    fun inChatFileOpens(from: FileOpensOfChat): Int {
        val by = inChatFileKey(from.by)
        val name = from.name?.let { text(it) } ?: 0
        val mime = from.mime?.let { text(it) } ?: 0
        FlatInChatFileOpens.startInChatFileOpens(to)
        FlatInChatFileOpens.addBy(to, by)
        FlatInChatFileOpens.addName(to, name)
        FlatInChatFileOpens.addMime(to, mime)
        return FlatInChatFileOpens.endInChatFileOpens(to)
    }

    fun inChatFileKey(from: FileKeyOfChat): Int = when (from) {
        is FileKeyOfChat.Checksum -> {
            val text = text(from.text)
            FlatInChatFileKey.startInChatFileKey(to)
            FlatInChatFileKey.addVariant(to, FlatInChatFileKeyVariant.Checksum)
            FlatInChatFileKey.addText(to, text)
            FlatInChatFileKey.endInChatFileKey(to)
        }
        is FileKeyOfChat.Artifact -> {
            val id = text(from.id)
            val message = from.message?.let { text(it) } ?: 0
            FlatInChatFileKey.startInChatFileKey(to)
            FlatInChatFileKey.addVariant(to, FlatInChatFileKeyVariant.Artifact)
            FlatInChatFileKey.addId(to, id)
            FlatInChatFileKey.addMessage(to, message)
            FlatInChatFileKey.endInChatFileKey(to)
        }
    }

    fun inChatOwn(from: OwnOfChat): Int {
        val id = text(from.id.text)
        val text = text(from.text)
        val quote = from.quote?.let { text(it) } ?: 0
        val files = places(from.files) { inChatFile(it) }
        val standing = all.causes.inCausesMessageStanding(from.standing)
        val helpOn = from.helpOn?.let { text(it.text) } ?: 0
        val programCard = from.programCard?.let { inChatProgramCard(it) } ?: 0
        val accountWait = from.accountWait?.let { text(it) } ?: 0
        val time = text(from.time)
        FlatInChatOwn.startInChatOwn(to)
        FlatInChatOwn.addId(to, id)
        FlatInChatOwn.addText(to, text)
        FlatInChatOwn.addQuote(to, quote)
        FlatInChatOwn.addFiles(to, files)
        FlatInChatOwn.addStanding(to, standing)
        FlatInChatOwn.addHelpOn(to, helpOn)
        FlatInChatOwn.addProgramCard(to, programCard)
        from.takingBack?.let { present { FlatInChatOwn.addTakingBack(to, it.ordinal) } }
        FlatInChatOwn.addShowsState(to, from.showsState)
        FlatInChatOwn.addAccountWait(to, accountWait)
        FlatInChatOwn.addShowsWaitStrip(to, from.showsWaitStrip)
        FlatInChatOwn.addShowsWaitSummary(to, from.showsWaitSummary)
        FlatInChatOwn.addTakeBackFirst(to, from.takeBackFirst)
        FlatInChatOwn.addFinishEdit(to, from.finishEdit)
        FlatInChatOwn.addEditFirst(to, from.editFirst)
        FlatInChatOwn.addWarnTwoCopies(to, from.warnTwoCopies)
        FlatInChatOwn.addOffersModels(to, from.offersModels)
        FlatInChatOwn.addTime(to, time)
        return FlatInChatOwn.endInChatOwn(to)
    }

    fun inChatProgramCard(from: ProgramCardOfChat): Int {
        val computer = text(from.computer.text)
        val program = from.program?.let { all.programs.inProgramsProgram(it) } ?: 0
        val harness = text(from.harness)
        FlatInChatProgramCard.startInChatProgramCard(to)
        FlatInChatProgramCard.addComputer(to, computer)
        FlatInChatProgramCard.addProgram(to, program)
        FlatInChatProgramCard.addHarness(to, harness)
        FlatInChatProgramCard.addIsBroken(to, from.isBroken)
        FlatInChatProgramCard.addSince(to, from.since)
        return FlatInChatProgramCard.endInChatProgramCard(to)
    }

    fun inChatWords(from: WordsOfChat): Int {
        val words = all.words.inWordsWritten(from.words)
        val quote = from.quote?.let { text(it) } ?: 0
        val about = from.about?.let { text(it) } ?: 0
        val time = text(from.time)
        val flow = inChatFlow(from.flow)
        FlatInChatWords.startInChatWords(to)
        FlatInChatWords.addWords(to, words)
        FlatInChatWords.addBubble(to, from.bubble)
        FlatInChatWords.addQuote(to, quote)
        FlatInChatWords.addAbout(to, about)
        FlatInChatWords.addTime(to, time)
        FlatInChatWords.addFlow(to, flow)
        return FlatInChatWords.endInChatWords(to)
    }

    fun inChatFlow(from: FlowOfChat): Int {
        val fresh = from.fresh?.let { inChatFresh(it) } ?: 0
        FlatInChatFlow.startInChatFlow(to)
        FlatInChatFlow.addGrows(to, from.grows)
        FlatInChatFlow.addFresh(to, fresh)
        return FlatInChatFlow.endInChatFlow(to)
    }

    fun inChatFresh(from: FreshOfChat): Int {
        FlatInChatFresh.startInChatFresh(to)
        FlatInChatFresh.addFrom(to, from.from)
        FlatInChatFresh.addSince(to, from.since)
        return FlatInChatFresh.endInChatFresh(to)
    }

    fun inChatStretch(from: StretchOfChat): Int {
        val done = places(from.done) { text(it) }
        val took = text(from.took)
        val fromTo = from.fromTo?.let { pairOfI64AndI64(it) } ?: 0
        FlatInChatStretch.startInChatStretch(to)
        FlatInChatStretch.addDone(to, done)
        FlatInChatStretch.addFailed(to, from.failed)
        FlatInChatStretch.addTook(to, took)
        FlatInChatStretch.addFromTo(to, fromTo)
        from.tokens?.let { present { FlatInChatStretch.addTokens(to, it) } }
        FlatInChatStretch.addOpen(to, from.open)
        return FlatInChatStretch.endInChatStretch(to)
    }

    fun inChatCall(from: CallOfChat): Int {
        val title = text(from.title)
        val detail = text(from.detail)
        val state = inChatCallState(from.state)
        val body = from.body?.let { all.words.inWordsWritten(it) } ?: 0
        val took = text(from.took)
        val form = all.display.inDisplayForm(from.form)
        val card = from.card?.let { all.display.inDisplayRowCard(it) } ?: 0
        val call = from.call?.let { text(it) } ?: 0
        FlatInChatCall.startInChatCall(to)
        FlatInChatCall.addSign(to, from.sign.ordinal)
        FlatInChatCall.addTitle(to, title)
        FlatInChatCall.addDetail(to, detail)
        FlatInChatCall.addCode(to, from.code)
        FlatInChatCall.addCutMiddle(to, from.cutMiddle)
        FlatInChatCall.addState(to, state)
        FlatInChatCall.addFailed(to, from.failed)
        FlatInChatCall.addUnanswered(to, from.unanswered)
        FlatInChatCall.addDropped(to, from.dropped)
        FlatInChatCall.addBody(to, body)
        FlatInChatCall.addTook(to, took)
        FlatInChatCall.addBegan(to, from.began)
        FlatInChatCall.addForm(to, form)
        FlatInChatCall.addCard(to, card)
        FlatInChatCall.addCall(to, call)
        return FlatInChatCall.endInChatCall(to)
    }

    fun inChatCallState(from: CallStateOfChat): Int = when (from) {
        CallStateOfChat.Over -> {
            FlatInChatCallState.startInChatCallState(to)
            FlatInChatCallState.addVariant(to, FlatInChatCallStateVariant.Over)
            FlatInChatCallState.endInChatCallState(to)
        }
        CallStateOfChat.Runs -> {
            FlatInChatCallState.startInChatCallState(to)
            FlatInChatCallState.addVariant(to, FlatInChatCallStateVariant.Runs)
            FlatInChatCallState.endInChatCallState(to)
        }
        CallStateOfChat.RunsBehind -> {
            FlatInChatCallState.startInChatCallState(to)
            FlatInChatCallState.addVariant(to, FlatInChatCallStateVariant.RunsBehind)
            FlatInChatCallState.endInChatCallState(to)
        }
        is CallStateOfChat.Changed -> {
            FlatInChatCallState.startInChatCallState(to)
            FlatInChatCallState.addVariant(to, FlatInChatCallStateVariant.Changed)
            FlatInChatCallState.addAdded(to, from.added)
            FlatInChatCallState.addRemoved(to, from.removed)
            FlatInChatCallState.endInChatCallState(to)
        }
        is CallStateOfChat.Ended -> {
            val remark = inChatRemark(from.remark)
            FlatInChatCallState.startInChatCallState(to)
            FlatInChatCallState.addVariant(to, FlatInChatCallStateVariant.Ended)
            FlatInChatCallState.addRemark(to, remark)
            FlatInChatCallState.endInChatCallState(to)
        }
    }

    fun inChatRemark(from: RemarkOfChat): Int {
        val text = text(from.text)
        FlatInChatRemark.startInChatRemark(to)
        FlatInChatRemark.addText(to, text)
        FlatInChatRemark.addTone(to, from.tone.ordinal)
        return FlatInChatRemark.endInChatRemark(to)
    }

    fun inChatNote(from: NoteOfChat): Int {
        val itsFrom = from.from?.let { text(it) } ?: 0
        val text = text(from.text)
        val more = from.more?.let { text(it) } ?: 0
        val said = from.said?.let { pairOfTextAndText(it) } ?: 0
        val time = text(from.time)
        FlatInChatNote.startInChatNote(to)
        FlatInChatNote.addFrom(to, itsFrom)
        FlatInChatNote.addText(to, text)
        FlatInChatNote.addTone(to, from.tone.ordinal)
        FlatInChatNote.addMore(to, more)
        FlatInChatNote.addSaid(to, said)
        FlatInChatNote.addTime(to, time)
        return FlatInChatNote.endInChatNote(to)
    }

    fun inChatLetter(from: LetterOfChat): Int {
        val key = text(from.key)
        val itsFrom = inChatWho(from.from)
        val itsTo = from.to?.let { inChatWho(it) } ?: 0
        val subject = from.subject?.let { text(it) } ?: 0
        val lead = from.lead?.let { text(it) } ?: 0
        val words = all.words.inWordsWritten(from.words)
        val time = text(from.time)
        val ended = from.ended?.let { inChatRemark(it) } ?: 0
        val status = from.status?.let { inChatRemark(it) } ?: 0
        val opens = inChatArrivalOpens(from.opens)
        val peer = from.peer?.let { inChatPeerThread(it) } ?: 0
        FlatInChatLetter.startInChatLetter(to)
        FlatInChatLetter.addKey(to, key)
        FlatInChatLetter.addFrom(to, itsFrom)
        FlatInChatLetter.addTo(to, itsTo)
        FlatInChatLetter.addSubject(to, subject)
        FlatInChatLetter.addLead(to, lead)
        FlatInChatLetter.addWords(to, words)
        FlatInChatLetter.addTime(to, time)
        FlatInChatLetter.addUrgent(to, from.urgent)
        FlatInChatLetter.addEnded(to, ended)
        FlatInChatLetter.addStatus(to, status)
        FlatInChatLetter.addOpens(to, opens)
        FlatInChatLetter.addPeer(to, peer)
        return FlatInChatLetter.endInChatLetter(to)
    }

    fun inChatWho(from: WhoOfChat): Int = when (from) {
        is WhoOfChat.Fonso -> {
            val name = text(from.name)
            val id = from.id?.let { text(it) } ?: 0
            FlatInChatWho.startInChatWho(to)
            FlatInChatWho.addVariant(to, FlatInChatWhoVariant.Fonso)
            FlatInChatWho.addName(to, name)
            FlatInChatWho.addId(to, id)
            FlatInChatWho.endInChatWho(to)
        }
        is WhoOfChat.Worker -> {
            val kind = text(from.kind)
            FlatInChatWho.startInChatWho(to)
            FlatInChatWho.addVariant(to, FlatInChatWhoVariant.Worker)
            FlatInChatWho.addKind(to, kind)
            FlatInChatWho.endInChatWho(to)
        }
        is WhoOfChat.Other -> {
            val what = text(from.what)
            val otherName = from.name?.let { text(it) } ?: 0
            FlatInChatWho.startInChatWho(to)
            FlatInChatWho.addVariant(to, FlatInChatWhoVariant.Other)
            FlatInChatWho.addWhat(to, what)
            FlatInChatWho.addOtherName(to, otherName)
            FlatInChatWho.endInChatWho(to)
        }
        WhoOfChat.Mail -> {
            FlatInChatWho.startInChatWho(to)
            FlatInChatWho.addVariant(to, FlatInChatWhoVariant.Mail)
            FlatInChatWho.endInChatWho(to)
        }
    }

    fun inChatArrivalOpens(from: ArrivalOpensOfChat): Int = when (from) {
        is ArrivalOpensOfChat.Conversation -> {
            val itsFrom = text(from.from)
            val itsTo = text(from.to)
            val message = text(from.message)
            FlatInChatArrivalOpens.startInChatArrivalOpens(to)
            FlatInChatArrivalOpens.addVariant(to, FlatInChatArrivalOpensVariant.Conversation)
            FlatInChatArrivalOpens.addFrom(to, itsFrom)
            FlatInChatArrivalOpens.addTo(to, itsTo)
            FlatInChatArrivalOpens.addMessage(to, message)
            FlatInChatArrivalOpens.endInChatArrivalOpens(to)
        }
        is ArrivalOpensOfChat.Sent -> {
            val sentTo = from.to?.let { text(it) } ?: 0
            val sentMessage = from.message?.let { text(it) } ?: 0
            FlatInChatArrivalOpens.startInChatArrivalOpens(to)
            FlatInChatArrivalOpens.addVariant(to, FlatInChatArrivalOpensVariant.Sent)
            FlatInChatArrivalOpens.addSentTo(to, sentTo)
            FlatInChatArrivalOpens.addSentMessage(to, sentMessage)
            FlatInChatArrivalOpens.endInChatArrivalOpens(to)
        }
        is ArrivalOpensOfChat.Room -> {
            val room = text(from.room)
            FlatInChatArrivalOpens.startInChatArrivalOpens(to)
            FlatInChatArrivalOpens.addVariant(to, FlatInChatArrivalOpensVariant.Room)
            FlatInChatArrivalOpens.addRoom(to, room)
            FlatInChatArrivalOpens.addSeq(to, from.seq)
            FlatInChatArrivalOpens.endInChatArrivalOpens(to)
        }
        is ArrivalOpensOfChat.Work -> {
            val item = from.item?.let { text(it) } ?: 0
            val task = from.task?.let { text(it) } ?: 0
            FlatInChatArrivalOpens.startInChatArrivalOpens(to)
            FlatInChatArrivalOpens.addVariant(to, FlatInChatArrivalOpensVariant.Work)
            FlatInChatArrivalOpens.addItem(to, item)
            FlatInChatArrivalOpens.addTask(to, task)
            FlatInChatArrivalOpens.endInChatArrivalOpens(to)
        }
        is ArrivalOpensOfChat.Sidekick -> {
            val id = text(from.id)
            FlatInChatArrivalOpens.startInChatArrivalOpens(to)
            FlatInChatArrivalOpens.addVariant(to, FlatInChatArrivalOpensVariant.Sidekick)
            FlatInChatArrivalOpens.addId(to, id)
            FlatInChatArrivalOpens.endInChatArrivalOpens(to)
        }
        is ArrivalOpensOfChat.Command -> {
            val commandTask = text(from.task)
            FlatInChatArrivalOpens.startInChatArrivalOpens(to)
            FlatInChatArrivalOpens.addVariant(to, FlatInChatArrivalOpensVariant.Command)
            FlatInChatArrivalOpens.addCommandTask(to, commandTask)
            FlatInChatArrivalOpens.endInChatArrivalOpens(to)
        }
        is ArrivalOpensOfChat.Ask -> {
            val id = text(from.id)
            FlatInChatArrivalOpens.startInChatArrivalOpens(to)
            FlatInChatArrivalOpens.addVariant(to, FlatInChatArrivalOpensVariant.Ask)
            FlatInChatArrivalOpens.addId(to, id)
            FlatInChatArrivalOpens.endInChatArrivalOpens(to)
        }
        is ArrivalOpensOfChat.Approval -> {
            val id = text(from.id)
            FlatInChatArrivalOpens.startInChatArrivalOpens(to)
            FlatInChatArrivalOpens.addVariant(to, FlatInChatArrivalOpensVariant.Approval)
            FlatInChatArrivalOpens.addId(to, id)
            FlatInChatArrivalOpens.endInChatArrivalOpens(to)
        }
        ArrivalOpensOfChat.Words -> {
            FlatInChatArrivalOpens.startInChatArrivalOpens(to)
            FlatInChatArrivalOpens.addVariant(to, FlatInChatArrivalOpensVariant.Words)
            FlatInChatArrivalOpens.endInChatArrivalOpens(to)
        }
    }

    fun inChatPeerThread(from: PeerThreadOfChat): Int {
        val other = text(from.other)
        val message = from.message?.let { text(it) } ?: 0
        FlatInChatPeerThread.startInChatPeerThread(to)
        FlatInChatPeerThread.addOther(to, other)
        FlatInChatPeerThread.addMessage(to, message)
        return FlatInChatPeerThread.endInChatPeerThread(to)
    }

    fun inChatNotice(from: NoticeOfChat): Int {
        val delivery = from.delivery?.let { pairOfTextAndText(it) } ?: 0
        val letter = inChatLetter(from.letter)
        val form = all.display.inDisplayForm(from.form)
        val card = from.card?.let { all.display.inDisplayRowCard(it) } ?: 0
        val call = text(from.call)
        FlatInChatNotice.startInChatNotice(to)
        FlatInChatNotice.addDelivery(to, delivery)
        FlatInChatNotice.addLetter(to, letter)
        FlatInChatNotice.addForm(to, form)
        FlatInChatNotice.addCard(to, card)
        FlatInChatNotice.addCall(to, call)
        return FlatInChatNotice.endInChatNotice(to)
    }

    fun inChatVoiceCall(from: VoiceCallOfChat): Int {
        val title = text(from.title)
        val under = text(from.under)
        val call = from.call?.let { text(it) } ?: 0
        FlatInChatVoiceCall.startInChatVoiceCall(to)
        FlatInChatVoiceCall.addTitle(to, title)
        FlatInChatVoiceCall.addUnder(to, under)
        FlatInChatVoiceCall.addCall(to, call)
        return FlatInChatVoiceCall.endInChatVoiceCall(to)
    }

    fun inChatQuestion(from: QuestionOfChat): Int {
        val id = from.id?.let { text(it) } ?: 0
        val heading = text(from.heading)
        val question = text(from.question)
        val count = from.count?.let { text(it) } ?: 0
        val answers = places(from.answers) { pairOfMaybeTextPlainAndText(it) }
        val stands = text(from.stands)
        FlatInChatQuestion.startInChatQuestion(to)
        FlatInChatQuestion.addId(to, id)
        FlatInChatQuestion.addHeading(to, heading)
        FlatInChatQuestion.addQuestion(to, question)
        FlatInChatQuestion.addIsEarlier(to, from.isEarlier)
        FlatInChatQuestion.addCount(to, count)
        FlatInChatQuestion.addAnswers(to, answers)
        from.waits?.let { present { FlatInChatQuestion.addWaits(to, it) } }
        FlatInChatQuestion.addStands(to, stands)
        return FlatInChatQuestion.endInChatQuestion(to)
    }

    fun inChatAnswer(from: AnswerOfChat): Int {
        val question = from.question?.let { text(it) } ?: 0
        val words = from.words?.let { all.words.inWordsWritten(it) } ?: 0
        val earlier = from.earlier?.let { text(it) } ?: 0
        FlatInChatAnswer.startInChatAnswer(to)
        FlatInChatAnswer.addQuestion(to, question)
        FlatInChatAnswer.addWords(to, words)
        FlatInChatAnswer.addEarlier(to, earlier)
        return FlatInChatAnswer.endInChatAnswer(to)
    }

    fun inChatChanges(from: ChangesOfChat): Int {
        val repo = text(from.repo)
        val change = text(from.change)
        val files = places(from.files) { inChatChangedFile(it) }
        val more = from.more?.let { text(it) } ?: 0
        val artifact = from.artifact?.let { text(it) } ?: 0
        FlatInChatChanges.startInChatChanges(to)
        FlatInChatChanges.addRepo(to, repo)
        FlatInChatChanges.addChange(to, change)
        FlatInChatChanges.addAdded(to, from.added)
        FlatInChatChanges.addRemoved(to, from.removed)
        FlatInChatChanges.addFiles(to, files)
        FlatInChatChanges.addMore(to, more)
        FlatInChatChanges.addArtifact(to, artifact)
        return FlatInChatChanges.endInChatChanges(to)
    }

    fun inChatChangedFile(from: ChangedFileOfChat): Int {
        val what = text(from.what)
        val path = text(from.path)
        FlatInChatChangedFile.startInChatChangedFile(to)
        FlatInChatChangedFile.addWhat(to, what)
        FlatInChatChangedFile.addPath(to, path)
        FlatInChatChangedFile.addAdded(to, from.added)
        FlatInChatChangedFile.addRemoved(to, from.removed)
        return FlatInChatChangedFile.endInChatChangedFile(to)
    }

    fun inChatPicture(from: PictureOfChat): Int {
        val kind = text(from.kind)
        val name = from.name?.let { text(it) } ?: 0
        val mime = from.mime?.let { text(it) } ?: 0
        val size = from.size?.let { pairOfU32AndU32(it) } ?: 0
        val url = from.url?.let { text(it) } ?: 0
        val artifact = from.artifact?.let { text(it) } ?: 0
        val opens = from.opens?.let { inChatFileOpens(it) } ?: 0
        val note = from.note?.let { text(it) } ?: 0
        FlatInChatPicture.startInChatPicture(to)
        FlatInChatPicture.addKind(to, kind)
        FlatInChatPicture.addName(to, name)
        FlatInChatPicture.addMime(to, mime)
        from.bytes?.let { present { FlatInChatPicture.addBytes(to, it) } }
        FlatInChatPicture.addSize(to, size)
        from.length?.let { present { FlatInChatPicture.addLength(to, it) } }
        FlatInChatPicture.addUrl(to, url)
        FlatInChatPicture.addArtifact(to, artifact)
        FlatInChatPicture.addOpens(to, opens)
        FlatInChatPicture.addNote(to, note)
        return FlatInChatPicture.endInChatPicture(to)
    }

    fun inChatFacts(from: FactsOfChat): Int {
        val whose = inChatWhose(from.whose)
        val shows = inChatShows(from.shows)
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        val stops = from.stops?.let { inChatStops(it) } ?: 0
        val fonsos = places(from.fonsos) { inChatNamedFonso(it) }
        val approvals = places(from.approvals) { pairOfTextAndInApprovalwordsGlanceWords(it) }
        val admission = from.admission?.let { inChatAdmission(it) } ?: 0
        FlatInChatFacts.startInChatFacts(to)
        FlatInChatFacts.addWhose(to, whose)
        FlatInChatFacts.addLevel(to, from.level.ordinal)
        FlatInChatFacts.addShows(to, shows)
        FlatInChatFacts.addTrouble(to, trouble)
        FlatInChatFacts.addNotAnswering(to, from.notAnswering)
        FlatInChatFacts.addTakingIn(to, from.takingIn)
        FlatInChatFacts.addHostUnknown(to, from.hostUnknown)
        FlatInChatFacts.addAbove(to, from.above.ordinal)
        FlatInChatFacts.addBelow(to, from.below.ordinal)
        FlatInChatFacts.addWorks(to, from.works)
        FlatInChatFacts.addThinks(to, from.thinks)
        FlatInChatFacts.addStillAsleep(to, from.stillAsleep)
        FlatInChatFacts.addStops(to, stops)
        FlatInChatFacts.addIsCurrent(to, from.isCurrent)
        FlatInChatFacts.addLooking(to, from.looking.ordinal)
        FlatInChatFacts.addFonsos(to, fonsos)
        FlatInChatFacts.addApprovals(to, approvals)
        FlatInChatFacts.addAdmission(to, admission)
        return FlatInChatFacts.endInChatFacts(to)
    }

    fun inChatWhose(from: WhoseOfChat): Int = when (from) {
        WhoseOfChat.Fonso -> {
            FlatInChatWhose.startInChatWhose(to)
            FlatInChatWhose.addVariant(to, FlatInChatWhoseVariant.Fonso)
            FlatInChatWhose.endInChatWhose(to)
        }
        is WhoseOfChat.Work -> {
            val title = text(from.title)
            FlatInChatWhose.startInChatWhose(to)
            FlatInChatWhose.addVariant(to, FlatInChatWhoseVariant.Work)
            FlatInChatWhose.addTitle(to, title)
            FlatInChatWhose.endInChatWhose(to)
        }
    }

    fun inChatShows(from: ShowsOfChat): Int = when (from) {
        ShowsOfChat.Nothing -> {
            FlatInChatShows.startInChatShows(to)
            FlatInChatShows.addVariant(to, FlatInChatShowsVariant.Nothing)
            FlatInChatShows.endInChatShows(to)
        }
        ShowsOfChat.Chat -> {
            FlatInChatShows.startInChatShows(to)
            FlatInChatShows.addVariant(to, FlatInChatShowsVariant.Chat)
            FlatInChatShows.endInChatShows(to)
        }
        ShowsOfChat.NoMessages -> {
            FlatInChatShows.startInChatShows(to)
            FlatInChatShows.addVariant(to, FlatInChatShowsVariant.NoMessages)
            FlatInChatShows.endInChatShows(to)
        }
        is ShowsOfChat.Trouble -> {
            val why = inChatWhy(from.why)
            FlatInChatShows.startInChatShows(to)
            FlatInChatShows.addVariant(to, FlatInChatShowsVariant.Trouble)
            FlatInChatShows.addWhy(to, why)
            FlatInChatShows.endInChatShows(to)
        }
        is ShowsOfChat.Closed -> {
            val why = inChatWhy(from.why)
            FlatInChatShows.startInChatShows(to)
            FlatInChatShows.addVariant(to, FlatInChatShowsVariant.Closed)
            FlatInChatShows.addWhy(to, why)
            FlatInChatShows.endInChatShows(to)
        }
    }

    fun inChatWhy(from: WhyOfChat): Int = when (from) {
        WhyOfChat.NotPaired -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.NotPaired)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.Private -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.Private)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.Archived -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.Archived)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.LivesElsewhere -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.LivesElsewhere)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.TooOld -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.TooOld)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.Unlocking -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.Unlocking)
            FlatInChatWhy.endInChatWhy(to)
        }
        is WhyOfChat.Restoring -> {
            val text = text(from.text)
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.Restoring)
            FlatInChatWhy.addText(to, text)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.NotBackedUp -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.NotBackedUp)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.NoLongerKept -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.NoLongerKept)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.NotAllowed -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.NotAllowed)
            FlatInChatWhy.endInChatWhy(to)
        }
        is WhyOfChat.ProgramIsOff -> {
            val name = text(from.name)
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.ProgramIsOff)
            FlatInChatWhy.addName(to, name)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.Busy -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.Busy)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.NotRunning -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.NotRunning)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.Unreachable -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.Unreachable)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.RefusesPhone -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.RefusesPhone)
            FlatInChatWhy.endInChatWhy(to)
        }
        WhyOfChat.Failed -> {
            FlatInChatWhy.startInChatWhy(to)
            FlatInChatWhy.addVariant(to, FlatInChatWhyVariant.Failed)
            FlatInChatWhy.endInChatWhy(to)
        }
    }

    fun inChatStops(from: StopsOfChat): Int {
        val harness = text(from.harness)
        val session = text(from.session)
        val run = text(from.run)
        FlatInChatStops.startInChatStops(to)
        FlatInChatStops.addHarness(to, harness)
        FlatInChatStops.addSession(to, session)
        FlatInChatStops.addRun(to, run)
        return FlatInChatStops.endInChatStops(to)
    }

    fun inChatNamedFonso(from: NamedFonsoOfChat): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        FlatInChatNamedFonso.startInChatNamedFonso(to)
        FlatInChatNamedFonso.addId(to, id)
        FlatInChatNamedFonso.addName(to, name)
        return FlatInChatNamedFonso.endInChatNamedFonso(to)
    }

    fun inChatAdmission(from: AdmissionOfChat): Int = when (from) {
        is AdmissionOfChat.Explained -> {
            val says = all.sentences.inSentencesSentence(from.says)
            val help = all.sentences.inSentencesSentence(from.help)
            val opens = from.opens?.let { inChatAdmissionPage(it) } ?: 0
            FlatInChatAdmission.startInChatAdmission(to)
            FlatInChatAdmission.addVariant(to, FlatInChatAdmissionVariant.Explained)
            FlatInChatAdmission.addSays(to, says)
            FlatInChatAdmission.addHelp(to, help)
            FlatInChatAdmission.addOpens(to, opens)
            FlatInChatAdmission.endInChatAdmission(to)
        }
        is AdmissionOfChat.Status -> {
            FlatInChatAdmission.startInChatAdmission(to)
            FlatInChatAdmission.addVariant(to, FlatInChatAdmissionVariant.Status)
            FlatInChatAdmission.addTemporary(to, from.temporary)
            FlatInChatAdmission.endInChatAdmission(to)
        }
    }

    fun inChatAdmissionPage(from: AdmissionPageOfChat): Int = when (from) {
        is AdmissionPageOfChat.Folders -> {
            val computer = text(from.computer)
            FlatInChatAdmissionPage.startInChatAdmissionPage(to)
            FlatInChatAdmissionPage.addVariant(to, FlatInChatAdmissionPageVariant.Folders)
            FlatInChatAdmissionPage.addComputer(to, computer)
            FlatInChatAdmissionPage.endInChatAdmissionPage(to)
        }
        AdmissionPageOfChat.Computers -> {
            FlatInChatAdmissionPage.startInChatAdmissionPage(to)
            FlatInChatAdmissionPage.addVariant(to, FlatInChatAdmissionPageVariant.Computers)
            FlatInChatAdmissionPage.endInChatAdmissionPage(to)
        }
    }

    fun inChatOpens(from: OpensOfChat): Int {
        val at = inChatPlace(from.at)
        FlatInChatOpens.startInChatOpens(to)
        FlatInChatOpens.addAt(to, at)
        FlatInChatOpens.addHasNewsBelow(to, from.hasNewsBelow)
        return FlatInChatOpens.endInChatOpens(to)
    }

    fun inChatPlace(from: PlaceOfChat): Int = when (from) {
        PlaceOfChat.End -> {
            FlatInChatPlace.startInChatPlace(to)
            FlatInChatPlace.addVariant(to, FlatInChatPlaceVariant.End)
            FlatInChatPlace.endInChatPlace(to)
        }
        is PlaceOfChat.Row -> {
            val key = text(from.key)
            FlatInChatPlace.startInChatPlace(to)
            FlatInChatPlace.addVariant(to, FlatInChatPlaceVariant.Row)
            FlatInChatPlace.addKey(to, key)
            FlatInChatPlace.addOffset(to, from.offset)
            FlatInChatPlace.endInChatPlace(to)
        }
    }

    fun inChatStep(from: StepOfChat): Int {
        val call = text(from.call)
        val place = from.place?.let { pairOfU32AndU32(it) } ?: 0
        val tool = text(from.tool)
        val row = inChatCall(from.row)
        val first = inChatFirst(from.first)
        val output = from.output?.let { inChatPrinting(it) } ?: 0
        val end = from.end?.let { all.shells.inShellsEnd(it) } ?: 0
        val pictures = places(from.pictures) { all.documents.inDocumentsPicture(it) }
        val files = places(from.files) { inChatFile(it) }
        val page = inChatStepPage(from.page)
        val fonsos = places(from.fonsos) { inChatNamedFonso(it) }
        FlatInChatStep.startInChatStep(to)
        FlatInChatStep.addCall(to, call)
        FlatInChatStep.addPlace(to, place)
        FlatInChatStep.addHasBefore(to, from.hasBefore)
        FlatInChatStep.addHasNext(to, from.hasNext)
        FlatInChatStep.addTool(to, tool)
        FlatInChatStep.addRow(to, row)
        FlatInChatStep.addWhole(to, from.whole.ordinal)
        FlatInChatStep.addFirst(to, first)
        FlatInChatStep.addIsShortened(to, from.isShortened)
        FlatInChatStep.addOutput(to, output)
        from.size?.let { present { FlatInChatStep.addSize(to, it) } }
        FlatInChatStep.addEnd(to, end)
        FlatInChatStep.addPictures(to, pictures)
        FlatInChatStep.addFiles(to, files)
        FlatInChatStep.addPage(to, page)
        FlatInChatStep.addDetail(to, from.detail.ordinal)
        FlatInChatStep.addFonsos(to, fonsos)
        return FlatInChatStep.endInChatStep(to)
    }

    fun inChatFirst(from: FirstOfChat): Int = when (from) {
        FirstOfChat.Nothing -> {
            FlatInChatFirst.startInChatFirst(to)
            FlatInChatFirst.addVariant(to, FlatInChatFirstVariant.Nothing)
            FlatInChatFirst.endInChatFirst(to)
        }
        is FirstOfChat.Command -> {
            val command = all.shells.inShellsText(from.command)
            val folder = from.folder?.let { text(it) } ?: 0
            val about = from.about?.let { all.shells.inShellsText(it) } ?: 0
            FlatInChatFirst.startInChatFirst(to)
            FlatInChatFirst.addVariant(to, FlatInChatFirstVariant.Command)
            FlatInChatFirst.addCommand(to, command)
            FlatInChatFirst.addFolder(to, folder)
            FlatInChatFirst.addAbout(to, about)
            FlatInChatFirst.endInChatFirst(to)
        }
        is FirstOfChat.Change -> {
            val change = inChatFileChange(from.change)
            FlatInChatFirst.startInChatFirst(to)
            FlatInChatFirst.addVariant(to, FlatInChatFirstVariant.Change)
            FlatInChatFirst.addChange(to, change)
            FlatInChatFirst.endInChatFirst(to)
        }
        is FirstOfChat.Read -> {
            val path = text(from.path)
            val lines = from.lines?.let { pairOfU64AndMaybeWholeu64(it) } ?: 0
            FlatInChatFirst.startInChatFirst(to)
            FlatInChatFirst.addVariant(to, FlatInChatFirstVariant.Read)
            FlatInChatFirst.addPath(to, path)
            FlatInChatFirst.addLines(to, lines)
            FlatInChatFirst.endInChatFirst(to)
        }
        is FirstOfChat.Fields -> {
            val list = places(from.list) { inChatField(it) }
            FlatInChatFirst.startInChatFirst(to)
            FlatInChatFirst.addVariant(to, FlatInChatFirstVariant.Fields)
            FlatInChatFirst.addList(to, list)
            FlatInChatFirst.endInChatFirst(to)
        }
        is FirstOfChat.Arguments -> {
            val text = all.shells.inShellsText(from.text)
            FlatInChatFirst.startInChatFirst(to)
            FlatInChatFirst.addVariant(to, FlatInChatFirstVariant.Arguments)
            FlatInChatFirst.addText(to, text)
            FlatInChatFirst.endInChatFirst(to)
        }
    }

    fun inChatFileChange(from: FileChangeOfChat): Int {
        val path = from.path?.let { text(it) } ?: 0
        val lines = all.shells.inShellsText(from.lines)
        FlatInChatFileChange.startInChatFileChange(to)
        FlatInChatFileChange.addPath(to, path)
        FlatInChatFileChange.addFiles(to, from.files)
        FlatInChatFileChange.addChanges(to, from.changes)
        FlatInChatFileChange.addAdded(to, from.added)
        FlatInChatFileChange.addRemoved(to, from.removed)
        FlatInChatFileChange.addLines(to, lines)
        return FlatInChatFileChange.endInChatFileChange(to)
    }

    fun inChatField(from: FieldOfChat): Int {
        val name = text(from.name)
        val value = all.shells.inShellsText(from.value)
        FlatInChatField.startInChatField(to)
        FlatInChatField.addName(to, name)
        FlatInChatField.addValue(to, value)
        return FlatInChatField.endInChatField(to)
    }

    fun inChatPrinting(from: PrintingOfChat): Int {
        val text = all.shells.inShellsText(from.text)
        FlatInChatPrinting.startInChatPrinting(to)
        FlatInChatPrinting.addText(to, text)
        FlatInChatPrinting.addFrom(to, from.from.ordinal)
        FlatInChatPrinting.addEarlier(to, from.earlier)
        FlatInChatPrinting.addHasFailed(to, from.hasFailed)
        FlatInChatPrinting.addShift(to, from.shift)
        return FlatInChatPrinting.endInChatPrinting(to)
    }

    fun inChatStepPage(from: StepPageOfChat): Int = when (from) {
        StepPageOfChat.Plain -> {
            FlatInChatStepPage.startInChatStepPage(to)
            FlatInChatStepPage.addVariant(to, FlatInChatStepPageVariant.Plain)
            FlatInChatStepPage.endInChatStepPage(to)
        }
        is StepPageOfChat.Goes -> {
            val opens = all.display.inDisplayOpens(from.opens)
            FlatInChatStepPage.startInChatStepPage(to)
            FlatInChatStepPage.addVariant(to, FlatInChatStepPageVariant.Goes)
            FlatInChatStepPage.addOpens(to, opens)
            FlatInChatStepPage.endInChatStepPage(to)
        }
        StepPageOfChat.Comes -> {
            FlatInChatStepPage.startInChatStepPage(to)
            FlatInChatStepPage.addVariant(to, FlatInChatStepPageVariant.Comes)
            FlatInChatStepPage.endInChatStepPage(to)
        }
        is StepPageOfChat.Card -> {
            val pageCard = all.display.inDisplayPageCard(from.pageCard)
            FlatInChatStepPage.startInChatStepPage(to)
            FlatInChatStepPage.addVariant(to, FlatInChatStepPageVariant.Card)
            FlatInChatStepPage.addPageCard(to, pageCard)
            FlatInChatStepPage.endInChatStepPage(to)
        }
        is StepPageOfChat.VoiceCall -> {
            val conversation = inChatConversation(from.conversation)
            FlatInChatStepPage.startInChatStepPage(to)
            FlatInChatStepPage.addVariant(to, FlatInChatStepPageVariant.VoiceCall)
            FlatInChatStepPage.addConversation(to, conversation)
            FlatInChatStepPage.endInChatStepPage(to)
        }
    }

    fun inChatConversation(from: ConversationOfChat): Int {
        val title = text(from.title)
        val heading = text(from.heading)
        val missing = from.missing?.let { text(it) } ?: 0
        val lines = places(from.lines) { inChatSpokenLine(it) }
        val passedOnTitle = from.passedOnTitle?.let { text(it) } ?: 0
        val passedOn = places(from.passedOn) { inChatPassedOn(it) }
        FlatInChatConversation.startInChatConversation(to)
        FlatInChatConversation.addTitle(to, title)
        FlatInChatConversation.addHeading(to, heading)
        FlatInChatConversation.addMissing(to, missing)
        FlatInChatConversation.addLines(to, lines)
        FlatInChatConversation.addPassedOnTitle(to, passedOnTitle)
        FlatInChatConversation.addPassedOn(to, passedOn)
        return FlatInChatConversation.endInChatConversation(to)
    }

    fun inChatSpokenLine(from: SpokenLineOfChat): Int {
        val text = text(from.text)
        FlatInChatSpokenLine.startInChatSpokenLine(to)
        FlatInChatSpokenLine.addIsPerson(to, from.isPerson)
        FlatInChatSpokenLine.addText(to, text)
        return FlatInChatSpokenLine.endInChatSpokenLine(to)
    }

    fun inChatPassedOn(from: PassedOnOfChat): Int {
        val message = text(from.message)
        val text = text(from.text)
        FlatInChatPassedOn.startInChatPassedOn(to)
        FlatInChatPassedOn.addMessage(to, message)
        FlatInChatPassedOn.addText(to, text)
        return FlatInChatPassedOn.endInChatPassedOn(to)
    }

    fun inChatHit(from: HitOfChat): Int {
        val message = text(from.message)
        val words = text(from.words)
        val marks = places(from.marks) { pairOfU32AndU32(it) }
        FlatInChatHit.startInChatHit(to)
        FlatInChatHit.addMessage(to, message)
        FlatInChatHit.addFrom(to, from.from.ordinal)
        from.at?.let { present { FlatInChatHit.addAt(to, it) } }
        FlatInChatHit.addWords(to, words)
        FlatInChatHit.addMarks(to, marks)
        FlatInChatHit.addIsCut(to, from.isCut)
        return FlatInChatHit.endInChatHit(to)
    }

    private fun pairOfI64AndI64(from: Pair<Long, Long>): Int {
        FlatPairOfI64AndI64.startPairOfI64AndI64(to)
        FlatPairOfI64AndI64.addFirst(to, from.first)
        FlatPairOfI64AndI64.addSecond(to, from.second)
        return FlatPairOfI64AndI64.endPairOfI64AndI64(to)
    }

    private fun pairOfMaybeTextPlainAndText(from: Pair<String?, String>): Int {
        val first = from.first?.let { text(it) } ?: 0
        val second = text(from.second)
        FlatPairOfMaybeTextPlainAndText.startPairOfMaybeTextPlainAndText(to)
        FlatPairOfMaybeTextPlainAndText.addFirst(to, first)
        FlatPairOfMaybeTextPlainAndText.addSecond(to, second)
        return FlatPairOfMaybeTextPlainAndText.endPairOfMaybeTextPlainAndText(to)
    }

    private fun pairOfTextAndInApprovalwordsGlanceWords(from: Pair<String, GlanceWordsOfApprovalwords>): Int {
        val first = text(from.first)
        val second = all.approvalwords.inApprovalwordsGlanceWords(from.second)
        FlatPairOfTextAndInApprovalwordsGlanceWords.startPairOfTextAndInApprovalwordsGlanceWords(to)
        FlatPairOfTextAndInApprovalwordsGlanceWords.addFirst(to, first)
        FlatPairOfTextAndInApprovalwordsGlanceWords.addSecond(to, second)
        return FlatPairOfTextAndInApprovalwordsGlanceWords.endPairOfTextAndInApprovalwordsGlanceWords(to)
    }

    private fun pairOfTextAndText(from: Pair<String, String>): Int {
        val first = text(from.first)
        val second = text(from.second)
        FlatPairOfTextAndText.startPairOfTextAndText(to)
        FlatPairOfTextAndText.addFirst(to, first)
        FlatPairOfTextAndText.addSecond(to, second)
        return FlatPairOfTextAndText.endPairOfTextAndText(to)
    }

    private fun pairOfU32AndU32(from: Pair<Long, Long>): Int {
        FlatPairOfU32AndU32.startPairOfU32AndU32(to)
        FlatPairOfU32AndU32.addFirst(to, from.first)
        FlatPairOfU32AndU32.addSecond(to, from.second)
        return FlatPairOfU32AndU32.endPairOfU32AndU32(to)
    }

    private fun pairOfU64AndMaybeWholeu64(from: Pair<Long, Long?>): Int {
        FlatPairOfU64AndMaybeWholeu64.startPairOfU64AndMaybeWholeu64(to)
        FlatPairOfU64AndMaybeWholeu64.addFirst(to, from.first)
        from.second?.let { present { FlatPairOfU64AndMaybeWholeu64.addSecond(to, it) } }
        return FlatPairOfU64AndMaybeWholeu64.endPairOfU64AndMaybeWholeu64(to)
    }
}
