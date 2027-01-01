// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.changes.AllRead as AllReadOfChanges
import io.cortexkit.alfonso.bridge.changes.Done as DoneOfChanges
import io.cortexkit.alfonso.bridge.changes.HowRead as HowReadOfChanges
import io.cortexkit.alfonso.bridge.changes.NotGranted as NotGrantedOfChanges
import io.cortexkit.alfonso.bridge.changes.Owed as OwedOfChanges
import io.cortexkit.alfonso.bridge.flat.InChangesAllRead as FlatInChangesAllRead
import io.cortexkit.alfonso.bridge.flat.InChangesDone as FlatInChangesDone
import io.cortexkit.alfonso.bridge.flat.InChangesDoneVariant as FlatInChangesDoneVariant
import io.cortexkit.alfonso.bridge.flat.InChangesHowRead as FlatInChangesHowRead
import io.cortexkit.alfonso.bridge.flat.InChangesHowReadVariant as FlatInChangesHowReadVariant
import io.cortexkit.alfonso.bridge.flat.InChangesNotGranted as FlatInChangesNotGranted
import io.cortexkit.alfonso.bridge.flat.InChangesOwed as FlatInChangesOwed
import io.cortexkit.alfonso.bridge.flat.InChangesOwedVariant as FlatInChangesOwedVariant
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText

/** Each function puts one value into the buffer and returns its place there. */
internal class ChangesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inChangesDone(from: DoneOfChanges): Int = when (from) {
        DoneOfChanges.Plain -> {
            FlatInChangesDone.startInChangesDone(to)
            FlatInChangesDone.addVariant(to, FlatInChangesDoneVariant.Plain)
            FlatInChangesDone.endInChangesDone(to)
        }
        is DoneOfChanges.Stopped -> {
            FlatInChangesDone.startInChangesDone(to)
            FlatInChangesDone.addVariant(to, FlatInChangesDoneVariant.Stopped)
            FlatInChangesDone.addWasRunning(to, from.wasRunning)
            FlatInChangesDone.endInChangesDone(to)
        }
        is DoneOfChanges.Room -> {
            val room = text(from.room)
            FlatInChangesDone.startInChangesDone(to)
            FlatInChangesDone.addVariant(to, FlatInChangesDoneVariant.Room)
            FlatInChangesDone.addRoom(to, room)
            FlatInChangesDone.addFinished(to, from.finished)
            FlatInChangesDone.endInChangesDone(to)
        }
        DoneOfChanges.Kept -> {
            FlatInChangesDone.startInChangesDone(to)
            FlatInChangesDone.addVariant(to, FlatInChangesDoneVariant.Kept)
            FlatInChangesDone.endInChangesDone(to)
        }
        is DoneOfChanges.Moves -> {
            val switchIt = text(from.switch)
            FlatInChangesDone.startInChangesDone(to)
            FlatInChangesDone.addVariant(to, FlatInChangesDoneVariant.Moves)
            FlatInChangesDone.addSwitchIt(to, switchIt)
            FlatInChangesDone.endInChangesDone(to)
        }
        is DoneOfChanges.Ran -> {
            val answer = text(from.answer.text)
            FlatInChangesDone.startInChangesDone(to)
            FlatInChangesDone.addVariant(to, FlatInChangesDoneVariant.Ran)
            FlatInChangesDone.addHow(to, from.how.ordinal)
            FlatInChangesDone.addAnswer(to, answer)
            FlatInChangesDone.endInChangesDone(to)
        }
    }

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

    private fun pairOfTextAndText(from: Pair<String, String>): Int {
        val first = text(from.first)
        val second = text(from.second)
        FlatPairOfTextAndText.startPairOfTextAndText(to)
        FlatPairOfTextAndText.addFirst(to, first)
        FlatPairOfTextAndText.addSecond(to, second)
        return FlatPairOfTextAndText.endPairOfTextAndText(to)
    }
}
