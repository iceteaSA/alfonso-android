// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.flat.InNoticesDoes as FlatInNoticesDoes
import io.cortexkit.alfonso.bridge.flat.InNoticesDoesVariant as FlatInNoticesDoesVariant
import io.cortexkit.alfonso.bridge.flat.InNoticesMuteKey as FlatInNoticesMuteKey
import io.cortexkit.alfonso.bridge.flat.InNoticesNoticeKey as FlatInNoticesNoticeKey
import io.cortexkit.alfonso.bridge.flat.InNoticesReadUpTo as FlatInNoticesReadUpTo
import io.cortexkit.alfonso.bridge.notices.Does as DoesOfNotices
import io.cortexkit.alfonso.bridge.notices.MuteKey as MuteKeyOfNotices
import io.cortexkit.alfonso.bridge.notices.NoticeKey as NoticeKeyOfNotices
import io.cortexkit.alfonso.bridge.notices.ReadUpTo as ReadUpToOfNotices

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class NoticesUpReader(private val all: UpReader) {
    private val inNoticesDoesDismissNotice = FlatInNoticesNoticeKey()
    private val inNoticesDoesMuteNotice = FlatInNoticesNoticeKey()
    private val inNoticesDoesOpenNotice = FlatInNoticesNoticeKey()
    private val inNoticesDoesReadAllUpTo = FlatInNoticesReadUpTo()
    private val inNoticesDoesUnmuteMute = FlatInNoticesMuteKey()

    fun inNoticesNoticeKey(from: FlatInNoticesNoticeKey): NoticeKeyOfNotices = NoticeKeyOfNotices(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inNoticesReadUpTo(from: FlatInNoticesReadUpTo): ReadUpToOfNotices = ReadUpToOfNotices(
        computer = ComputerKey(from.computer()),
        through = from.through(),
    )

    fun inNoticesMuteKey(from: FlatInNoticesMuteKey): MuteKeyOfNotices = MuteKeyOfNotices(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inNoticesDoes(from: FlatInNoticesDoes): DoesOfNotices = when (val variant = from.variant()) {
        FlatInNoticesDoesVariant.Open -> DoesOfNotices.Open(notice = inNoticesNoticeKey(from.notice(inNoticesDoesOpenNotice)))
        FlatInNoticesDoesVariant.Back -> DoesOfNotices.Back
        FlatInNoticesDoesVariant.ReadAll -> DoesOfNotices.ReadAll(
            upTo = list(from.upToLength()) { inNoticesReadUpTo(from.upTo(inNoticesDoesReadAllUpTo, it)) },
        )
        FlatInNoticesDoesVariant.Dismiss -> DoesOfNotices.Dismiss(notice = inNoticesNoticeKey(from.notice(inNoticesDoesDismissNotice)))
        FlatInNoticesDoesVariant.Mute -> DoesOfNotices.Mute(
            notice = inNoticesNoticeKey(from.notice(inNoticesDoesMuteNotice)),
            scope = all.changes.inChangesMuteScope(from.scope()),
            time = all.changes.inChangesMuteTime(from.time()),
        )
        FlatInNoticesDoesVariant.Unmute -> DoesOfNotices.Unmute(mute = inNoticesMuteKey(from.mute(inNoticesDoesUnmuteMute)))
        FlatInNoticesDoesVariant.More -> DoesOfNotices.More
        else -> throw BadBytes("DoesOfNotices $variant")
    }
}
