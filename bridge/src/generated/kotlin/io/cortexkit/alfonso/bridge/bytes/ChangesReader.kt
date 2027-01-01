// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Json
import io.cortexkit.alfonso.bridge.changes.AllRead as AllReadOfChanges
import io.cortexkit.alfonso.bridge.changes.CardAnswer as CardAnswerOfChanges
import io.cortexkit.alfonso.bridge.changes.Done as DoneOfChanges
import io.cortexkit.alfonso.bridge.changes.HowRead as HowReadOfChanges
import io.cortexkit.alfonso.bridge.changes.Kind as KindOfChanges
import io.cortexkit.alfonso.bridge.changes.MuteScope as MuteScopeOfChanges
import io.cortexkit.alfonso.bridge.changes.MuteTime as MuteTimeOfChanges
import io.cortexkit.alfonso.bridge.changes.NotGranted as NotGrantedOfChanges
import io.cortexkit.alfonso.bridge.changes.Owed as OwedOfChanges
import io.cortexkit.alfonso.bridge.changes.RunState as RunStateOfChanges
import io.cortexkit.alfonso.bridge.flat.InChangesAllRead as FlatInChangesAllRead
import io.cortexkit.alfonso.bridge.flat.InChangesDone as FlatInChangesDone
import io.cortexkit.alfonso.bridge.flat.InChangesDoneVariant as FlatInChangesDoneVariant
import io.cortexkit.alfonso.bridge.flat.InChangesHowRead as FlatInChangesHowRead
import io.cortexkit.alfonso.bridge.flat.InChangesHowReadVariant as FlatInChangesHowReadVariant
import io.cortexkit.alfonso.bridge.flat.InChangesNotGranted as FlatInChangesNotGranted
import io.cortexkit.alfonso.bridge.flat.InChangesOwed as FlatInChangesOwed
import io.cortexkit.alfonso.bridge.flat.InChangesOwedVariant as FlatInChangesOwedVariant
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText
import io.cortexkit.alfonso.bridge.flat.PersonIs as FlatPersonIs
import io.cortexkit.alfonso.bridge.flat.VaultCode as FlatVaultCode

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ChangesReader(private val all: DownReader) {
    private val inChangesAllReadHow = FlatInChangesHowRead()
    private val inChangesNotGrantedCode = FlatVaultCode()
    private val inChangesOwedCardAllowedLeftOut = FlatInChangesNotGranted()
    private val inChangesOwedHerePerson = FlatPersonIs()
    private val inChangesOwedNoticesReadAllRead = FlatInChangesAllRead()
    private val inChangesOwedSenderKeysSecretIds = FlatPairOfTextAndText()

    fun inChangesDone(from: FlatInChangesDone): DoneOfChanges = when (val variant = from.variant()) {
        FlatInChangesDoneVariant.Plain -> DoneOfChanges.Plain
        FlatInChangesDoneVariant.Stopped -> DoneOfChanges.Stopped(wasRunning = from.wasRunning())
        FlatInChangesDoneVariant.Room -> DoneOfChanges.Room(room = from.room(), finished = from.finished())
        FlatInChangesDoneVariant.Kept -> DoneOfChanges.Kept
        FlatInChangesDoneVariant.Moves -> DoneOfChanges.Moves(switch = from.switchIt())
        FlatInChangesDoneVariant.Ran -> DoneOfChanges.Ran(how = inChangesRunState(from.how()), answer = Json(from.answer()))
        else -> throw BadBytes("DoneOfChanges $variant")
    }

    fun inChangesRunState(number: Int): RunStateOfChanges = RunStateOfChanges.entries[number]

    fun inChangesKind(number: Int): KindOfChanges = KindOfChanges.entries[number]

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

    private fun pairOfTextAndText(from: FlatPairOfTextAndText) = Pair(from.first(), from.second())
}
