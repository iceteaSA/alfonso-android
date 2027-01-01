// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Json
import io.cortexkit.alfonso.bridge.changes.AgreeToPost as AgreeToPostOfChanges
import io.cortexkit.alfonso.bridge.changes.AllRead as AllReadOfChanges
import io.cortexkit.alfonso.bridge.changes.AnswerQuestion as AnswerQuestionOfChanges
import io.cortexkit.alfonso.bridge.changes.Answers as AnswersOfChanges
import io.cortexkit.alfonso.bridge.changes.Approve as ApproveOfChanges
import io.cortexkit.alfonso.bridge.changes.CardAnswer as CardAnswerOfChanges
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
import io.cortexkit.alfonso.bridge.changes.MuteScope as MuteScopeOfChanges
import io.cortexkit.alfonso.bridge.changes.MuteTime as MuteTimeOfChanges
import io.cortexkit.alfonso.bridge.changes.NotGranted as NotGrantedOfChanges
import io.cortexkit.alfonso.bridge.changes.Notes as NotesOfChanges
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
import io.cortexkit.alfonso.bridge.changes.Words as WordsOfChanges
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
import io.cortexkit.alfonso.bridge.flat.PersonIs as FlatPersonIs
import io.cortexkit.alfonso.bridge.flat.VaultCode as FlatVaultCode

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ChangesUpReader(private val all: UpReader) {
    private val inChangesAllReadHow = FlatInChangesHowRead()
    private val inChangesAnswerQuestionAnswer = FlatInChangesAnswers()
    private val inChangesAnswerQuestionPhotos = FlatInChangesPhoto()
    private val inChangesAnswersFormAnswers = FlatPairOfTextAndInChangesFormAnswer()
    private val inChangesClarifyPhotos = FlatInChangesPhoto()
    private val inChangesClearDndWhom = FlatInChangesWhom()
    private val inChangesCreateRoomMembers = FlatInChangesMember()
    private val inChangesFormAnswerOneChoice = FlatInChangesChoice()
    private val inChangesFormAnswerSeveralChoices = FlatInChangesChoice()
    private val inChangesInviteMember = FlatInChangesMember()
    private val inChangesKeepForLaterKeep = FlatInChangesKeep()
    private val inChangesNotGrantedCode = FlatVaultCode()
    private val inChangesOwedCardAllowedLeftOut = FlatInChangesNotGranted()
    private val inChangesOwedHerePerson = FlatPersonIs()
    private val inChangesOwedNoticesReadAllRead = FlatInChangesAllRead()
    private val inChangesOwedSenderKeysSecretIds = FlatPairOfTextAndText()
    private val inChangesRemoveMember = FlatInChangesMember()
    private val inChangesSetDndWhom = FlatInChangesWhom()
    private val inChangesTapAgreeToPostAgreeToPost = FlatInChangesAgreeToPost()
    private val inChangesTapAnswerAnswerQuestion = FlatInChangesAnswerQuestion()
    private val inChangesTapApproveApprove = FlatInChangesApprove()
    private val inChangesTapClarifyClarify = FlatInChangesClarify()
    private val inChangesTapClearDndClearDnd = FlatInChangesClearDnd()
    private val inChangesTapCreateRoomCreateRoom = FlatInChangesCreateRoom()
    private val inChangesTapDismissDismiss = FlatInChangesDismiss()
    private val inChangesTapEndRoomEndRoom = FlatInChangesEndRoom()
    private val inChangesTapInviteInvite = FlatInChangesInvite()
    private val inChangesTapKeepForLaterKeepForLater = FlatInChangesKeepForLater()
    private val inChangesTapLeaveLeave = FlatInChangesLeave()
    private val inChangesTapRemoveRemove = FlatInChangesRemove()
    private val inChangesTapRevokeRevoke = FlatInChangesRevoke()
    private val inChangesTapRunCommandRunCommand = FlatInChangesRunCommand()
    private val inChangesTapSetDndSetDnd = FlatInChangesSetDnd()
    private val inChangesTapStopStop = FlatInChangesStop()
    private val inChangesTapUnmuteUnmute = FlatInChangesUnmute()
    private val pairOfTextAndInChangesFormAnswerSecond = FlatInChangesFormAnswer()

    fun inChangesOwed(from: FlatInChangesOwed): OwedOfChanges = when (val variant = from.variant()) {
        FlatInChangesOwedVariant.NoticeRead -> OwedOfChanges.NoticeRead(notice = from.notice())
        FlatInChangesOwedVariant.NoticesRead -> OwedOfChanges.NoticesRead(
            allRead = inChangesAllRead(from.allRead(inChangesOwedNoticesReadAllRead)),
        )
        FlatInChangesOwedVariant.NoticeDismissed -> OwedOfChanges.NoticeDismissed(notice = from.notice())
        FlatInChangesOwedVariant.NoticeMuted -> OwedOfChanges.NoticeMuted(
            notice = from.notice(),
            scope = inChangesMuteScope(from.scope()),
            time = inChangesMuteTime(from.time()),
        )
        FlatInChangesOwedVariant.RoomRead -> OwedOfChanges.RoomRead(room = from.room(), through = from.through())
        FlatInChangesOwedVariant.PostSettled -> OwedOfChanges.PostSettled(room = from.room(), post = from.post())
        FlatInChangesOwedVariant.CardAllowed -> OwedOfChanges.CardAllowed(
            card = from.card(),
            round = from.round(),
            command = from.command(),
            answer = CardAnswerOfChanges(from.answer()),
            until = from.until(),
            leftOut = list(from.leftOutLength()) { inChangesNotGranted(from.leftOut(inChangesOwedCardAllowedLeftOut, it)) },
        )
        FlatInChangesOwedVariant.SenderKeys -> OwedOfChanges.SenderKeys(
            ids = list(from.idsLength()) { from.ids(it) },
            sealKey = from.sealKey(),
            secretIds = list(from.secretIdsLength()) { pairOfTextAndText(from.secretIds(inChangesOwedSenderKeysSecretIds, it)) },
        )
        FlatInChangesOwedVariant.Here -> OwedOfChanges.Here(person = all.wire.personIs(from.person(inChangesOwedHerePerson)))
        else -> throw BadBytes("OwedOfChanges $variant")
    }

    fun inChangesAllRead(from: FlatInChangesAllRead): AllReadOfChanges = AllReadOfChanges(
        through = from.through(),
        unread = list(from.unreadLength()) { from.unread(it) },
        how = inChangesHowRead(from.how(inChangesAllReadHow)),
    )

    fun inChangesHowRead(from: FlatInChangesHowRead): HowReadOfChanges = when (val variant = from.variant()) {
        FlatInChangesHowReadVariant.AtOnce -> HowReadOfChanges.AtOnce
        FlatInChangesHowReadVariant.Unanswered -> HowReadOfChanges.Unanswered(number = from.number())
        FlatInChangesHowReadVariant.NeedsNumbers -> HowReadOfChanges.NeedsNumbers
        FlatInChangesHowReadVariant.OneByOne -> HowReadOfChanges.OneByOne
        FlatInChangesHowReadVariant.Listed -> HowReadOfChanges.Listed
        else -> throw BadBytes("HowReadOfChanges $variant")
    }

    fun inChangesMuteScope(number: Int): MuteScopeOfChanges = MuteScopeOfChanges.entries[number]

    fun inChangesMuteTime(number: Int): MuteTimeOfChanges = MuteTimeOfChanges.entries[number]

    fun inChangesNotGranted(from: FlatInChangesNotGranted): NotGrantedOfChanges = NotGrantedOfChanges(
        request = from.request(),
        code = all.wire.vaultCode(from.code(inChangesNotGrantedCode)),
    )

    fun inChangesTap(from: FlatInChangesTap): TapOfChanges = when (val variant = from.variant()) {
        FlatInChangesTapVariant.Answer -> TapOfChanges.Answer(
            answerQuestion = inChangesAnswerQuestion(from.answerQuestion(inChangesTapAnswerAnswerQuestion)),
        )
        FlatInChangesTapVariant.Clarify -> TapOfChanges.Clarify(clarify = inChangesClarify(from.clarify(inChangesTapClarifyClarify)))
        FlatInChangesTapVariant.KeepForLater -> TapOfChanges.KeepForLater(
            keepForLater = inChangesKeepForLater(from.keepForLater(inChangesTapKeepForLaterKeepForLater)),
        )
        FlatInChangesTapVariant.Dismiss -> TapOfChanges.Dismiss(dismiss = inChangesDismiss(from.dismiss(inChangesTapDismissDismiss)))
        FlatInChangesTapVariant.Approve -> TapOfChanges.Approve(approve = inChangesApprove(from.approve(inChangesTapApproveApprove)))
        FlatInChangesTapVariant.Stop -> TapOfChanges.Stop(stop = inChangesStop(from.stop(inChangesTapStopStop)))
        FlatInChangesTapVariant.SetDnd -> TapOfChanges.SetDnd(setDnd = inChangesSetDnd(from.setDnd(inChangesTapSetDndSetDnd)))
        FlatInChangesTapVariant.ClearDnd -> TapOfChanges.ClearDnd(
            clearDnd = inChangesClearDnd(from.clearDnd(inChangesTapClearDndClearDnd)),
        )
        FlatInChangesTapVariant.CreateRoom -> TapOfChanges.CreateRoom(
            createRoom = inChangesCreateRoom(from.createRoom(inChangesTapCreateRoomCreateRoom)),
        )
        FlatInChangesTapVariant.Invite -> TapOfChanges.Invite(invite = inChangesInvite(from.invite(inChangesTapInviteInvite)))
        FlatInChangesTapVariant.Remove -> TapOfChanges.Remove(remove = inChangesRemove(from.remove(inChangesTapRemoveRemove)))
        FlatInChangesTapVariant.Leave -> TapOfChanges.Leave(leave = inChangesLeave(from.leave(inChangesTapLeaveLeave)))
        FlatInChangesTapVariant.EndRoom -> TapOfChanges.EndRoom(endRoom = inChangesEndRoom(from.endRoom(inChangesTapEndRoomEndRoom)))
        FlatInChangesTapVariant.AgreeToPost -> TapOfChanges.AgreeToPost(
            agreeToPost = inChangesAgreeToPost(from.agreeToPost(inChangesTapAgreeToPostAgreeToPost)),
        )
        FlatInChangesTapVariant.RunCommand -> TapOfChanges.RunCommand(
            runCommand = inChangesRunCommand(from.runCommand(inChangesTapRunCommandRunCommand)),
        )
        FlatInChangesTapVariant.Unmute -> TapOfChanges.Unmute(unmute = inChangesUnmute(from.unmute(inChangesTapUnmuteUnmute)))
        FlatInChangesTapVariant.Revoke -> TapOfChanges.Revoke(revoke = inChangesRevoke(from.revoke(inChangesTapRevokeRevoke)))
        else -> throw BadBytes("TapOfChanges $variant")
    }

    fun inChangesAnswerQuestion(from: FlatInChangesAnswerQuestion): AnswerQuestionOfChanges = AnswerQuestionOfChanges(
        question = from.question(),
        revision = from.revision(),
        answer = inChangesAnswers(from.answer(inChangesAnswerQuestionAnswer)),
        photos = list(from.photosLength()) { inChangesPhoto(from.photos(inChangesAnswerQuestionPhotos, it)) },
        notes = from.notes()?.let { NotesOfChanges(it) },
    )

    fun inChangesAnswers(from: FlatInChangesAnswers): AnswersOfChanges = when (val variant = from.variant()) {
        FlatInChangesAnswersVariant.One -> AnswersOfChanges.One(words = WordsOfChanges(from.words()))
        FlatInChangesAnswersVariant.Proposal -> AnswersOfChanges.Proposal(yes = from.yes(), reply = from.reply()?.let { WordsOfChanges(it) })
        FlatInChangesAnswersVariant.Form -> AnswersOfChanges.Form(
            round = from.round(),
            answers = list(from.answersLength()) { pairOfTextAndInChangesFormAnswer(from.answers(inChangesAnswersFormAnswers, it)) },
        )
        else -> throw BadBytes("AnswersOfChanges $variant")
    }

    fun inChangesFormAnswer(from: FlatInChangesFormAnswer): FormAnswerOfChanges = when (val variant = from.variant()) {
        FlatInChangesFormAnswerVariant.One -> FormAnswerOfChanges.One(choice = inChangesChoice(from.choice(inChangesFormAnswerOneChoice)))
        FlatInChangesFormAnswerVariant.Several -> FormAnswerOfChanges.Several(
            choices = list(from.choicesLength()) { inChangesChoice(from.choices(inChangesFormAnswerSeveralChoices, it)) },
        )
        FlatInChangesFormAnswerVariant.Text -> FormAnswerOfChanges.Text(words = WordsOfChanges(from.words()))
        FlatInChangesFormAnswerVariant.Number -> FormAnswerOfChanges.Number(number = from.number())
        else -> throw BadBytes("FormAnswerOfChanges $variant")
    }

    fun inChangesChoice(from: FlatInChangesChoice): ChoiceOfChanges = when (val variant = from.variant()) {
        FlatInChangesChoiceVariant.Option -> ChoiceOfChanges.Option(text = from.text())
        FlatInChangesChoiceVariant.Own -> ChoiceOfChanges.Own(words = WordsOfChanges(from.words()))
        else -> throw BadBytes("ChoiceOfChanges $variant")
    }

    fun inChangesPhoto(from: FlatInChangesPhoto): PhotoOfChanges = PhotoOfChanges(
        file = from.file(),
        name = from.name(),
    )

    fun inChangesClarify(from: FlatInChangesClarify): ClarifyOfChanges = ClarifyOfChanges(
        question = from.question(),
        text = WordsOfChanges(from.text()),
        photos = list(from.photosLength()) { inChangesPhoto(from.photos(inChangesClarifyPhotos, it)) },
    )

    fun inChangesKeepForLater(from: FlatInChangesKeepForLater): KeepForLaterOfChanges = KeepForLaterOfChanges(
        question = from.question(),
        keep = inChangesKeep(from.keep(inChangesKeepForLaterKeep)),
    )

    fun inChangesKeep(from: FlatInChangesKeep): KeepOfChanges = when (val variant = from.variant()) {
        FlatInChangesKeepVariant.Yes -> KeepOfChanges.Yes(words = from.words()?.let { WordsOfChanges(it) })
        FlatInChangesKeepVariant.No -> KeepOfChanges.No
        else -> throw BadBytes("KeepOfChanges $variant")
    }

    fun inChangesDismiss(from: FlatInChangesDismiss): DismissOfChanges = DismissOfChanges(
        question = from.question(),
        revision = from.revision(),
        words = from.words()?.let { WordsOfChanges(it) },
    )

    fun inChangesApprove(from: FlatInChangesApprove): ApproveOfChanges = ApproveOfChanges(
        params = Json(from.params()),
    )

    fun inChangesStop(from: FlatInChangesStop): StopOfChanges = StopOfChanges(
        harness = from.harness(),
        session = from.session(),
        run = from.run(),
    )

    fun inChangesSetDnd(from: FlatInChangesSetDnd): SetDndOfChanges = SetDndOfChanges(
        whom = inChangesWhom(from.whom(inChangesSetDndWhom)),
        until = if (from.hasUntil()) from.until() else null,
    )

    fun inChangesWhom(from: FlatInChangesWhom): WhomOfChanges = when (val variant = from.variant()) {
        FlatInChangesWhomVariant.All -> WhomOfChanges.All
        FlatInChangesWhomVariant.Fonso -> WhomOfChanges.Fonso(fonso = from.fonso())
        FlatInChangesWhomVariant.Asleep -> WhomOfChanges.Asleep(text = from.text())
        else -> throw BadBytes("WhomOfChanges $variant")
    }

    fun inChangesClearDnd(from: FlatInChangesClearDnd): ClearDndOfChanges = ClearDndOfChanges(
        whom = inChangesWhom(from.whom(inChangesClearDndWhom)),
    )

    fun inChangesCreateRoom(from: FlatInChangesCreateRoom): CreateRoomOfChanges = CreateRoomOfChanges(
        title = WordsOfChanges(from.title()),
        members = list(from.membersLength()) { inChangesMember(from.members(inChangesCreateRoomMembers, it)) },
        open = from.open(),
    )

    fun inChangesMember(from: FlatInChangesMember): MemberOfChanges = when (val variant = from.variant()) {
        FlatInChangesMemberVariant.Id -> MemberOfChanges.Id(text = from.text())
        FlatInChangesMemberVariant.Name -> MemberOfChanges.Name(text = from.text())
        else -> throw BadBytes("MemberOfChanges $variant")
    }

    fun inChangesInvite(from: FlatInChangesInvite): InviteOfChanges = InviteOfChanges(
        room = from.room(),
        member = inChangesMember(from.member(inChangesInviteMember)),
    )

    fun inChangesRemove(from: FlatInChangesRemove): RemoveOfChanges = RemoveOfChanges(
        room = from.room(),
        member = inChangesMember(from.member(inChangesRemoveMember)),
    )

    fun inChangesLeave(from: FlatInChangesLeave): LeaveOfChanges = LeaveOfChanges(
        room = from.room(),
    )

    fun inChangesEndRoom(from: FlatInChangesEndRoom): EndRoomOfChanges = EndRoomOfChanges(
        room = from.room(),
    )

    fun inChangesAgreeToPost(from: FlatInChangesAgreeToPost): AgreeToPostOfChanges = AgreeToPostOfChanges(
        room = from.room(),
        post = from.post(),
    )

    fun inChangesRunCommand(from: FlatInChangesRunCommand): RunCommandOfChanges = RunCommandOfChanges(
        module = from.module(),
        command = from.command(),
        subject = Json(from.subject()),
        args = Json(from.args()),
        preview = from.preview(),
    )

    fun inChangesUnmute(from: FlatInChangesUnmute): UnmuteOfChanges = UnmuteOfChanges(
        mute = from.mute(),
    )

    fun inChangesRevoke(from: FlatInChangesRevoke): RevokeOfChanges = RevokeOfChanges(
        params = Json(from.params()),
    )

    private fun pairOfTextAndInChangesFormAnswer(from: FlatPairOfTextAndInChangesFormAnswer) = Pair(from.first(), inChangesFormAnswer(from.second(pairOfTextAndInChangesFormAnswerSecond)))

    private fun pairOfTextAndText(from: FlatPairOfTextAndText) = Pair(from.first(), from.second())
}
