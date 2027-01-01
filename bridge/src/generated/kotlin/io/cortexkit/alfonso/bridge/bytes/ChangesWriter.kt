// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.changes.AgreeToPost as AgreeToPostOfChanges
import io.cortexkit.alfonso.bridge.changes.AllRead as AllReadOfChanges
import io.cortexkit.alfonso.bridge.changes.AnswerQuestion as AnswerQuestionOfChanges
import io.cortexkit.alfonso.bridge.changes.Answers as AnswersOfChanges
import io.cortexkit.alfonso.bridge.changes.Approve as ApproveOfChanges
import io.cortexkit.alfonso.bridge.changes.Choice as ChoiceOfChanges
import io.cortexkit.alfonso.bridge.changes.Clarify as ClarifyOfChanges
import io.cortexkit.alfonso.bridge.changes.ClearDnd as ClearDndOfChanges
import io.cortexkit.alfonso.bridge.changes.CreateRoom as CreateRoomOfChanges
import io.cortexkit.alfonso.bridge.changes.Dismiss as DismissOfChanges
import io.cortexkit.alfonso.bridge.changes.EndRoom as EndRoomOfChanges
import io.cortexkit.alfonso.bridge.changes.FormAnswer as FormAnswerOfChanges
import io.cortexkit.alfonso.bridge.changes.HowRead as HowReadOfChanges
import io.cortexkit.alfonso.bridge.changes.Invite as InviteOfChanges
import io.cortexkit.alfonso.bridge.changes.Keep as KeepOfChanges
import io.cortexkit.alfonso.bridge.changes.KeepForLater as KeepForLaterOfChanges
import io.cortexkit.alfonso.bridge.changes.Leave as LeaveOfChanges
import io.cortexkit.alfonso.bridge.changes.Member as MemberOfChanges
import io.cortexkit.alfonso.bridge.changes.NotGranted as NotGrantedOfChanges
import io.cortexkit.alfonso.bridge.changes.Owed as OwedOfChanges
import io.cortexkit.alfonso.bridge.changes.Photo as PhotoOfChanges
import io.cortexkit.alfonso.bridge.changes.Remove as RemoveOfChanges
import io.cortexkit.alfonso.bridge.changes.Revoke as RevokeOfChanges
import io.cortexkit.alfonso.bridge.changes.RunCommand as RunCommandOfChanges
import io.cortexkit.alfonso.bridge.changes.SetDnd as SetDndOfChanges
import io.cortexkit.alfonso.bridge.changes.Stop as StopOfChanges
import io.cortexkit.alfonso.bridge.changes.Tap as TapOfChanges
import io.cortexkit.alfonso.bridge.changes.Unmute as UnmuteOfChanges
import io.cortexkit.alfonso.bridge.changes.Whom as WhomOfChanges
import io.cortexkit.alfonso.bridge.flat.InChangesAgreeToPost as FlatInChangesAgreeToPost
import io.cortexkit.alfonso.bridge.flat.InChangesAllRead as FlatInChangesAllRead
import io.cortexkit.alfonso.bridge.flat.InChangesAnswerQuestion as FlatInChangesAnswerQuestion
import io.cortexkit.alfonso.bridge.flat.InChangesAnswers as FlatInChangesAnswers
import io.cortexkit.alfonso.bridge.flat.InChangesAnswersVariant as FlatInChangesAnswersVariant
import io.cortexkit.alfonso.bridge.flat.InChangesApprove as FlatInChangesApprove
import io.cortexkit.alfonso.bridge.flat.InChangesChoice as FlatInChangesChoice
import io.cortexkit.alfonso.bridge.flat.InChangesChoiceVariant as FlatInChangesChoiceVariant
import io.cortexkit.alfonso.bridge.flat.InChangesClarify as FlatInChangesClarify
import io.cortexkit.alfonso.bridge.flat.InChangesClearDnd as FlatInChangesClearDnd
import io.cortexkit.alfonso.bridge.flat.InChangesCreateRoom as FlatInChangesCreateRoom
import io.cortexkit.alfonso.bridge.flat.InChangesDismiss as FlatInChangesDismiss
import io.cortexkit.alfonso.bridge.flat.InChangesEndRoom as FlatInChangesEndRoom
import io.cortexkit.alfonso.bridge.flat.InChangesFormAnswer as FlatInChangesFormAnswer
import io.cortexkit.alfonso.bridge.flat.InChangesFormAnswerVariant as FlatInChangesFormAnswerVariant
import io.cortexkit.alfonso.bridge.flat.InChangesHowRead as FlatInChangesHowRead
import io.cortexkit.alfonso.bridge.flat.InChangesHowReadVariant as FlatInChangesHowReadVariant
import io.cortexkit.alfonso.bridge.flat.InChangesInvite as FlatInChangesInvite
import io.cortexkit.alfonso.bridge.flat.InChangesKeep as FlatInChangesKeep
import io.cortexkit.alfonso.bridge.flat.InChangesKeepForLater as FlatInChangesKeepForLater
import io.cortexkit.alfonso.bridge.flat.InChangesKeepVariant as FlatInChangesKeepVariant
import io.cortexkit.alfonso.bridge.flat.InChangesLeave as FlatInChangesLeave
import io.cortexkit.alfonso.bridge.flat.InChangesMember as FlatInChangesMember
import io.cortexkit.alfonso.bridge.flat.InChangesMemberVariant as FlatInChangesMemberVariant
import io.cortexkit.alfonso.bridge.flat.InChangesNotGranted as FlatInChangesNotGranted
import io.cortexkit.alfonso.bridge.flat.InChangesOwed as FlatInChangesOwed
import io.cortexkit.alfonso.bridge.flat.InChangesOwedVariant as FlatInChangesOwedVariant
import io.cortexkit.alfonso.bridge.flat.InChangesPhoto as FlatInChangesPhoto
import io.cortexkit.alfonso.bridge.flat.InChangesRemove as FlatInChangesRemove
import io.cortexkit.alfonso.bridge.flat.InChangesRevoke as FlatInChangesRevoke
import io.cortexkit.alfonso.bridge.flat.InChangesRunCommand as FlatInChangesRunCommand
import io.cortexkit.alfonso.bridge.flat.InChangesSetDnd as FlatInChangesSetDnd
import io.cortexkit.alfonso.bridge.flat.InChangesStop as FlatInChangesStop
import io.cortexkit.alfonso.bridge.flat.InChangesTap as FlatInChangesTap
import io.cortexkit.alfonso.bridge.flat.InChangesTapVariant as FlatInChangesTapVariant
import io.cortexkit.alfonso.bridge.flat.InChangesUnmute as FlatInChangesUnmute
import io.cortexkit.alfonso.bridge.flat.InChangesWhom as FlatInChangesWhom
import io.cortexkit.alfonso.bridge.flat.InChangesWhomVariant as FlatInChangesWhomVariant
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndInChangesFormAnswer as FlatPairOfTextAndInChangesFormAnswer
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText

/** Each function puts one value into the buffer and returns its place there. */
internal class ChangesWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inChangesOwed(from: OwedOfChanges): Int = when (from) {
        is OwedOfChanges.NoticeRead -> {
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.NoticeRead)
            FlatInChangesOwed.addNotice(to, from.notice)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.NoticesRead -> {
            val allRead = inChangesAllRead(from.allRead)
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.NoticesRead)
            FlatInChangesOwed.addAllRead(to, allRead)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.NoticeDismissed -> {
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.NoticeDismissed)
            FlatInChangesOwed.addNotice(to, from.notice)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.NoticeMuted -> {
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.NoticeMuted)
            FlatInChangesOwed.addNotice(to, from.notice)
            FlatInChangesOwed.addScope(to, from.scope.ordinal)
            FlatInChangesOwed.addTime(to, from.time.ordinal)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.RoomRead -> {
            val room = text(from.room)
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.RoomRead)
            FlatInChangesOwed.addRoom(to, room)
            FlatInChangesOwed.addThrough(to, from.through)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.PostSettled -> {
            val room = text(from.room)
            val post = text(from.post)
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.PostSettled)
            FlatInChangesOwed.addRoom(to, room)
            FlatInChangesOwed.addPost(to, post)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.CardAllowed -> {
            val card = text(from.card)
            val answer = text(from.answer.text)
            val leftOut = places(from.leftOut) { inChangesNotGranted(it) }
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.CardAllowed)
            FlatInChangesOwed.addCard(to, card)
            FlatInChangesOwed.addRound(to, from.round)
            FlatInChangesOwed.addCommand(to, from.command)
            FlatInChangesOwed.addAnswer(to, answer)
            FlatInChangesOwed.addUntil(to, from.until)
            FlatInChangesOwed.addLeftOut(to, leftOut)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.SenderKeys -> {
            val ids = places(from.ids) { text(it) }
            val sealKey = from.sealKey?.let { text(it) } ?: 0
            val secretIds = places(from.secretIds) { pairOfTextAndText(it) }
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.SenderKeys)
            FlatInChangesOwed.addIds(to, ids)
            FlatInChangesOwed.addSealKey(to, sealKey)
            FlatInChangesOwed.addSecretIds(to, secretIds)
            FlatInChangesOwed.endInChangesOwed(to)
        }
        is OwedOfChanges.Here -> {
            val person = all.wire.personIs(from.person)
            FlatInChangesOwed.startInChangesOwed(to)
            FlatInChangesOwed.addVariant(to, FlatInChangesOwedVariant.Here)
            FlatInChangesOwed.addPerson(to, person)
            FlatInChangesOwed.endInChangesOwed(to)
        }
    }

    fun inChangesAllRead(from: AllReadOfChanges): Int {
        val unread = numbers(from.unread)
        val how = inChangesHowRead(from.how)
        FlatInChangesAllRead.startInChangesAllRead(to)
        FlatInChangesAllRead.addThrough(to, from.through)
        FlatInChangesAllRead.addUnread(to, unread)
        FlatInChangesAllRead.addHow(to, how)
        return FlatInChangesAllRead.endInChangesAllRead(to)
    }

    fun inChangesHowRead(from: HowReadOfChanges): Int = when (from) {
        HowReadOfChanges.AtOnce -> {
            FlatInChangesHowRead.startInChangesHowRead(to)
            FlatInChangesHowRead.addVariant(to, FlatInChangesHowReadVariant.AtOnce)
            FlatInChangesHowRead.endInChangesHowRead(to)
        }
        is HowReadOfChanges.Unanswered -> {
            FlatInChangesHowRead.startInChangesHowRead(to)
            FlatInChangesHowRead.addVariant(to, FlatInChangesHowReadVariant.Unanswered)
            FlatInChangesHowRead.addNumber(to, from.number)
            FlatInChangesHowRead.endInChangesHowRead(to)
        }
        HowReadOfChanges.NeedsNumbers -> {
            FlatInChangesHowRead.startInChangesHowRead(to)
            FlatInChangesHowRead.addVariant(to, FlatInChangesHowReadVariant.NeedsNumbers)
            FlatInChangesHowRead.endInChangesHowRead(to)
        }
        HowReadOfChanges.OneByOne -> {
            FlatInChangesHowRead.startInChangesHowRead(to)
            FlatInChangesHowRead.addVariant(to, FlatInChangesHowReadVariant.OneByOne)
            FlatInChangesHowRead.endInChangesHowRead(to)
        }
        HowReadOfChanges.Listed -> {
            FlatInChangesHowRead.startInChangesHowRead(to)
            FlatInChangesHowRead.addVariant(to, FlatInChangesHowReadVariant.Listed)
            FlatInChangesHowRead.endInChangesHowRead(to)
        }
    }

    fun inChangesNotGranted(from: NotGrantedOfChanges): Int {
        val request = text(from.request)
        val code = all.wire.vaultCode(from.code)
        FlatInChangesNotGranted.startInChangesNotGranted(to)
        FlatInChangesNotGranted.addRequest(to, request)
        FlatInChangesNotGranted.addCode(to, code)
        return FlatInChangesNotGranted.endInChangesNotGranted(to)
    }

    fun inChangesTap(from: TapOfChanges): Int = when (from) {
        is TapOfChanges.Answer -> {
            val answerQuestion = inChangesAnswerQuestion(from.answerQuestion)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Answer)
            FlatInChangesTap.addAnswerQuestion(to, answerQuestion)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Clarify -> {
            val clarify = inChangesClarify(from.clarify)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Clarify)
            FlatInChangesTap.addClarify(to, clarify)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.KeepForLater -> {
            val keepForLater = inChangesKeepForLater(from.keepForLater)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.KeepForLater)
            FlatInChangesTap.addKeepForLater(to, keepForLater)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Dismiss -> {
            val dismiss = inChangesDismiss(from.dismiss)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Dismiss)
            FlatInChangesTap.addDismiss(to, dismiss)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Approve -> {
            val approve = inChangesApprove(from.approve)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Approve)
            FlatInChangesTap.addApprove(to, approve)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Stop -> {
            val stop = inChangesStop(from.stop)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Stop)
            FlatInChangesTap.addStop(to, stop)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.SetDnd -> {
            val setDnd = inChangesSetDnd(from.setDnd)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.SetDnd)
            FlatInChangesTap.addSetDnd(to, setDnd)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.ClearDnd -> {
            val clearDnd = inChangesClearDnd(from.clearDnd)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.ClearDnd)
            FlatInChangesTap.addClearDnd(to, clearDnd)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.CreateRoom -> {
            val createRoom = inChangesCreateRoom(from.createRoom)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.CreateRoom)
            FlatInChangesTap.addCreateRoom(to, createRoom)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Invite -> {
            val invite = inChangesInvite(from.invite)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Invite)
            FlatInChangesTap.addInvite(to, invite)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Remove -> {
            val remove = inChangesRemove(from.remove)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Remove)
            FlatInChangesTap.addRemove(to, remove)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Leave -> {
            val leave = inChangesLeave(from.leave)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Leave)
            FlatInChangesTap.addLeave(to, leave)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.EndRoom -> {
            val endRoom = inChangesEndRoom(from.endRoom)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.EndRoom)
            FlatInChangesTap.addEndRoom(to, endRoom)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.AgreeToPost -> {
            val agreeToPost = inChangesAgreeToPost(from.agreeToPost)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.AgreeToPost)
            FlatInChangesTap.addAgreeToPost(to, agreeToPost)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.RunCommand -> {
            val runCommand = inChangesRunCommand(from.runCommand)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.RunCommand)
            FlatInChangesTap.addRunCommand(to, runCommand)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Unmute -> {
            val unmute = inChangesUnmute(from.unmute)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Unmute)
            FlatInChangesTap.addUnmute(to, unmute)
            FlatInChangesTap.endInChangesTap(to)
        }
        is TapOfChanges.Revoke -> {
            val revoke = inChangesRevoke(from.revoke)
            FlatInChangesTap.startInChangesTap(to)
            FlatInChangesTap.addVariant(to, FlatInChangesTapVariant.Revoke)
            FlatInChangesTap.addRevoke(to, revoke)
            FlatInChangesTap.endInChangesTap(to)
        }
    }

    fun inChangesAnswerQuestion(from: AnswerQuestionOfChanges): Int {
        val question = text(from.question)
        val answer = inChangesAnswers(from.answer)
        val photos = places(from.photos) { inChangesPhoto(it) }
        val notes = from.notes?.let { text(it.text) } ?: 0
        FlatInChangesAnswerQuestion.startInChangesAnswerQuestion(to)
        FlatInChangesAnswerQuestion.addQuestion(to, question)
        FlatInChangesAnswerQuestion.addRevision(to, from.revision)
        FlatInChangesAnswerQuestion.addAnswer(to, answer)
        FlatInChangesAnswerQuestion.addPhotos(to, photos)
        FlatInChangesAnswerQuestion.addNotes(to, notes)
        return FlatInChangesAnswerQuestion.endInChangesAnswerQuestion(to)
    }

    fun inChangesAnswers(from: AnswersOfChanges): Int = when (from) {
        is AnswersOfChanges.One -> {
            val words = text(from.words.text)
            FlatInChangesAnswers.startInChangesAnswers(to)
            FlatInChangesAnswers.addVariant(to, FlatInChangesAnswersVariant.One)
            FlatInChangesAnswers.addWords(to, words)
            FlatInChangesAnswers.endInChangesAnswers(to)
        }
        is AnswersOfChanges.Proposal -> {
            val reply = from.reply?.let { text(it.text) } ?: 0
            FlatInChangesAnswers.startInChangesAnswers(to)
            FlatInChangesAnswers.addVariant(to, FlatInChangesAnswersVariant.Proposal)
            FlatInChangesAnswers.addYes(to, from.yes)
            FlatInChangesAnswers.addReply(to, reply)
            FlatInChangesAnswers.endInChangesAnswers(to)
        }
        is AnswersOfChanges.Form -> {
            val answers = places(from.answers) { pairOfTextAndInChangesFormAnswer(it) }
            FlatInChangesAnswers.startInChangesAnswers(to)
            FlatInChangesAnswers.addVariant(to, FlatInChangesAnswersVariant.Form)
            FlatInChangesAnswers.addRound(to, from.round)
            FlatInChangesAnswers.addAnswers(to, answers)
            FlatInChangesAnswers.endInChangesAnswers(to)
        }
    }

    fun inChangesFormAnswer(from: FormAnswerOfChanges): Int = when (from) {
        is FormAnswerOfChanges.One -> {
            val choice = inChangesChoice(from.choice)
            FlatInChangesFormAnswer.startInChangesFormAnswer(to)
            FlatInChangesFormAnswer.addVariant(to, FlatInChangesFormAnswerVariant.One)
            FlatInChangesFormAnswer.addChoice(to, choice)
            FlatInChangesFormAnswer.endInChangesFormAnswer(to)
        }
        is FormAnswerOfChanges.Several -> {
            val choices = places(from.choices) { inChangesChoice(it) }
            FlatInChangesFormAnswer.startInChangesFormAnswer(to)
            FlatInChangesFormAnswer.addVariant(to, FlatInChangesFormAnswerVariant.Several)
            FlatInChangesFormAnswer.addChoices(to, choices)
            FlatInChangesFormAnswer.endInChangesFormAnswer(to)
        }
        is FormAnswerOfChanges.Text -> {
            val words = text(from.words.text)
            FlatInChangesFormAnswer.startInChangesFormAnswer(to)
            FlatInChangesFormAnswer.addVariant(to, FlatInChangesFormAnswerVariant.Text)
            FlatInChangesFormAnswer.addWords(to, words)
            FlatInChangesFormAnswer.endInChangesFormAnswer(to)
        }
        is FormAnswerOfChanges.Number -> {
            FlatInChangesFormAnswer.startInChangesFormAnswer(to)
            FlatInChangesFormAnswer.addVariant(to, FlatInChangesFormAnswerVariant.Number)
            FlatInChangesFormAnswer.addNumber(to, from.number)
            FlatInChangesFormAnswer.endInChangesFormAnswer(to)
        }
    }

    fun inChangesChoice(from: ChoiceOfChanges): Int = when (from) {
        is ChoiceOfChanges.Option -> {
            val text = text(from.text)
            FlatInChangesChoice.startInChangesChoice(to)
            FlatInChangesChoice.addVariant(to, FlatInChangesChoiceVariant.Option)
            FlatInChangesChoice.addText(to, text)
            FlatInChangesChoice.endInChangesChoice(to)
        }
        is ChoiceOfChanges.Own -> {
            val words = text(from.words.text)
            FlatInChangesChoice.startInChangesChoice(to)
            FlatInChangesChoice.addVariant(to, FlatInChangesChoiceVariant.Own)
            FlatInChangesChoice.addWords(to, words)
            FlatInChangesChoice.endInChangesChoice(to)
        }
    }

    fun inChangesPhoto(from: PhotoOfChanges): Int {
        val file = text(from.file)
        val name = text(from.name)
        FlatInChangesPhoto.startInChangesPhoto(to)
        FlatInChangesPhoto.addFile(to, file)
        FlatInChangesPhoto.addName(to, name)
        return FlatInChangesPhoto.endInChangesPhoto(to)
    }

    fun inChangesClarify(from: ClarifyOfChanges): Int {
        val question = text(from.question)
        val text = text(from.text.text)
        val photos = places(from.photos) { inChangesPhoto(it) }
        FlatInChangesClarify.startInChangesClarify(to)
        FlatInChangesClarify.addQuestion(to, question)
        FlatInChangesClarify.addText(to, text)
        FlatInChangesClarify.addPhotos(to, photos)
        return FlatInChangesClarify.endInChangesClarify(to)
    }

    fun inChangesKeepForLater(from: KeepForLaterOfChanges): Int {
        val question = text(from.question)
        val keep = inChangesKeep(from.keep)
        FlatInChangesKeepForLater.startInChangesKeepForLater(to)
        FlatInChangesKeepForLater.addQuestion(to, question)
        FlatInChangesKeepForLater.addKeep(to, keep)
        return FlatInChangesKeepForLater.endInChangesKeepForLater(to)
    }

    fun inChangesKeep(from: KeepOfChanges): Int = when (from) {
        is KeepOfChanges.Yes -> {
            val words = from.words?.let { text(it.text) } ?: 0
            FlatInChangesKeep.startInChangesKeep(to)
            FlatInChangesKeep.addVariant(to, FlatInChangesKeepVariant.Yes)
            FlatInChangesKeep.addWords(to, words)
            FlatInChangesKeep.endInChangesKeep(to)
        }
        KeepOfChanges.No -> {
            FlatInChangesKeep.startInChangesKeep(to)
            FlatInChangesKeep.addVariant(to, FlatInChangesKeepVariant.No)
            FlatInChangesKeep.endInChangesKeep(to)
        }
    }

    fun inChangesDismiss(from: DismissOfChanges): Int {
        val question = text(from.question)
        val words = from.words?.let { text(it.text) } ?: 0
        FlatInChangesDismiss.startInChangesDismiss(to)
        FlatInChangesDismiss.addQuestion(to, question)
        FlatInChangesDismiss.addRevision(to, from.revision)
        FlatInChangesDismiss.addWords(to, words)
        return FlatInChangesDismiss.endInChangesDismiss(to)
    }

    fun inChangesApprove(from: ApproveOfChanges): Int {
        val params = text(from.params.text)
        FlatInChangesApprove.startInChangesApprove(to)
        FlatInChangesApprove.addParams(to, params)
        return FlatInChangesApprove.endInChangesApprove(to)
    }

    fun inChangesStop(from: StopOfChanges): Int {
        val harness = text(from.harness)
        val session = text(from.session)
        val run = text(from.run)
        FlatInChangesStop.startInChangesStop(to)
        FlatInChangesStop.addHarness(to, harness)
        FlatInChangesStop.addSession(to, session)
        FlatInChangesStop.addRun(to, run)
        return FlatInChangesStop.endInChangesStop(to)
    }

    fun inChangesSetDnd(from: SetDndOfChanges): Int {
        val whom = inChangesWhom(from.whom)
        FlatInChangesSetDnd.startInChangesSetDnd(to)
        FlatInChangesSetDnd.addWhom(to, whom)
        from.until?.let { present { FlatInChangesSetDnd.addUntil(to, it) } }
        return FlatInChangesSetDnd.endInChangesSetDnd(to)
    }

    fun inChangesWhom(from: WhomOfChanges): Int = when (from) {
        WhomOfChanges.All -> {
            FlatInChangesWhom.startInChangesWhom(to)
            FlatInChangesWhom.addVariant(to, FlatInChangesWhomVariant.All)
            FlatInChangesWhom.endInChangesWhom(to)
        }
        is WhomOfChanges.Fonso -> {
            val fonso = text(from.fonso)
            FlatInChangesWhom.startInChangesWhom(to)
            FlatInChangesWhom.addVariant(to, FlatInChangesWhomVariant.Fonso)
            FlatInChangesWhom.addFonso(to, fonso)
            FlatInChangesWhom.endInChangesWhom(to)
        }
        is WhomOfChanges.Asleep -> {
            val text = text(from.text)
            FlatInChangesWhom.startInChangesWhom(to)
            FlatInChangesWhom.addVariant(to, FlatInChangesWhomVariant.Asleep)
            FlatInChangesWhom.addText(to, text)
            FlatInChangesWhom.endInChangesWhom(to)
        }
    }

    fun inChangesClearDnd(from: ClearDndOfChanges): Int {
        val whom = inChangesWhom(from.whom)
        FlatInChangesClearDnd.startInChangesClearDnd(to)
        FlatInChangesClearDnd.addWhom(to, whom)
        return FlatInChangesClearDnd.endInChangesClearDnd(to)
    }

    fun inChangesCreateRoom(from: CreateRoomOfChanges): Int {
        val title = text(from.title.text)
        val members = places(from.members) { inChangesMember(it) }
        FlatInChangesCreateRoom.startInChangesCreateRoom(to)
        FlatInChangesCreateRoom.addTitle(to, title)
        FlatInChangesCreateRoom.addMembers(to, members)
        FlatInChangesCreateRoom.addOpen(to, from.open)
        return FlatInChangesCreateRoom.endInChangesCreateRoom(to)
    }

    fun inChangesMember(from: MemberOfChanges): Int = when (from) {
        is MemberOfChanges.Id -> {
            val text = text(from.text)
            FlatInChangesMember.startInChangesMember(to)
            FlatInChangesMember.addVariant(to, FlatInChangesMemberVariant.Id)
            FlatInChangesMember.addText(to, text)
            FlatInChangesMember.endInChangesMember(to)
        }
        is MemberOfChanges.Name -> {
            val text = text(from.text)
            FlatInChangesMember.startInChangesMember(to)
            FlatInChangesMember.addVariant(to, FlatInChangesMemberVariant.Name)
            FlatInChangesMember.addText(to, text)
            FlatInChangesMember.endInChangesMember(to)
        }
    }

    fun inChangesInvite(from: InviteOfChanges): Int {
        val room = text(from.room)
        val member = inChangesMember(from.member)
        FlatInChangesInvite.startInChangesInvite(to)
        FlatInChangesInvite.addRoom(to, room)
        FlatInChangesInvite.addMember(to, member)
        return FlatInChangesInvite.endInChangesInvite(to)
    }

    fun inChangesRemove(from: RemoveOfChanges): Int {
        val room = text(from.room)
        val member = inChangesMember(from.member)
        FlatInChangesRemove.startInChangesRemove(to)
        FlatInChangesRemove.addRoom(to, room)
        FlatInChangesRemove.addMember(to, member)
        return FlatInChangesRemove.endInChangesRemove(to)
    }

    fun inChangesLeave(from: LeaveOfChanges): Int {
        val room = text(from.room)
        FlatInChangesLeave.startInChangesLeave(to)
        FlatInChangesLeave.addRoom(to, room)
        return FlatInChangesLeave.endInChangesLeave(to)
    }

    fun inChangesEndRoom(from: EndRoomOfChanges): Int {
        val room = text(from.room)
        FlatInChangesEndRoom.startInChangesEndRoom(to)
        FlatInChangesEndRoom.addRoom(to, room)
        return FlatInChangesEndRoom.endInChangesEndRoom(to)
    }

    fun inChangesAgreeToPost(from: AgreeToPostOfChanges): Int {
        val room = text(from.room)
        FlatInChangesAgreeToPost.startInChangesAgreeToPost(to)
        FlatInChangesAgreeToPost.addRoom(to, room)
        FlatInChangesAgreeToPost.addPost(to, from.post)
        return FlatInChangesAgreeToPost.endInChangesAgreeToPost(to)
    }

    fun inChangesRunCommand(from: RunCommandOfChanges): Int {
        val module = text(from.module)
        val command = text(from.command)
        val subject = text(from.subject.text)
        val args = text(from.args.text)
        val preview = text(from.preview)
        FlatInChangesRunCommand.startInChangesRunCommand(to)
        FlatInChangesRunCommand.addModule(to, module)
        FlatInChangesRunCommand.addCommand(to, command)
        FlatInChangesRunCommand.addSubject(to, subject)
        FlatInChangesRunCommand.addArgs(to, args)
        FlatInChangesRunCommand.addPreview(to, preview)
        return FlatInChangesRunCommand.endInChangesRunCommand(to)
    }

    fun inChangesUnmute(from: UnmuteOfChanges): Int {
        FlatInChangesUnmute.startInChangesUnmute(to)
        FlatInChangesUnmute.addMute(to, from.mute)
        return FlatInChangesUnmute.endInChangesUnmute(to)
    }

    fun inChangesRevoke(from: RevokeOfChanges): Int {
        val params = text(from.params.text)
        FlatInChangesRevoke.startInChangesRevoke(to)
        FlatInChangesRevoke.addParams(to, params)
        return FlatInChangesRevoke.endInChangesRevoke(to)
    }

    private fun pairOfTextAndInChangesFormAnswer(from: Pair<String, FormAnswerOfChanges>): Int {
        val first = text(from.first)
        val second = inChangesFormAnswer(from.second)
        FlatPairOfTextAndInChangesFormAnswer.startPairOfTextAndInChangesFormAnswer(to)
        FlatPairOfTextAndInChangesFormAnswer.addFirst(to, first)
        FlatPairOfTextAndInChangesFormAnswer.addSecond(to, second)
        return FlatPairOfTextAndInChangesFormAnswer.endPairOfTextAndInChangesFormAnswer(to)
    }

    private fun pairOfTextAndText(from: Pair<String, String>): Int {
        val first = text(from.first)
        val second = text(from.second)
        FlatPairOfTextAndText.startPairOfTextAndText(to)
        FlatPairOfTextAndText.addFirst(to, first)
        FlatPairOfTextAndText.addSecond(to, second)
        return FlatPairOfTextAndText.endPairOfTextAndText(to)
    }
}
