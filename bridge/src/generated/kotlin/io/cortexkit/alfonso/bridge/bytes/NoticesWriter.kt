// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InNoticesDoes as FlatInNoticesDoes
import io.cortexkit.alfonso.bridge.flat.InNoticesDoesVariant as FlatInNoticesDoesVariant
import io.cortexkit.alfonso.bridge.flat.InNoticesMuteKey as FlatInNoticesMuteKey
import io.cortexkit.alfonso.bridge.flat.InNoticesNoticeKey as FlatInNoticesNoticeKey
import io.cortexkit.alfonso.bridge.flat.InNoticesReadUpTo as FlatInNoticesReadUpTo
import io.cortexkit.alfonso.bridge.notices.Does as DoesOfNotices
import io.cortexkit.alfonso.bridge.notices.MuteKey as MuteKeyOfNotices
import io.cortexkit.alfonso.bridge.notices.NoticeKey as NoticeKeyOfNotices
import io.cortexkit.alfonso.bridge.notices.ReadUpTo as ReadUpToOfNotices

/** Each function puts one value into the buffer and returns its place there. */
internal class NoticesWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inNoticesNoticeKey(from: NoticeKeyOfNotices): Int {
        val computer = text(from.computer.text)
        FlatInNoticesNoticeKey.startInNoticesNoticeKey(to)
        FlatInNoticesNoticeKey.addComputer(to, computer)
        FlatInNoticesNoticeKey.addId(to, from.id)
        return FlatInNoticesNoticeKey.endInNoticesNoticeKey(to)
    }

    fun inNoticesReadUpTo(from: ReadUpToOfNotices): Int {
        val computer = text(from.computer.text)
        FlatInNoticesReadUpTo.startInNoticesReadUpTo(to)
        FlatInNoticesReadUpTo.addComputer(to, computer)
        FlatInNoticesReadUpTo.addThrough(to, from.through)
        return FlatInNoticesReadUpTo.endInNoticesReadUpTo(to)
    }

    fun inNoticesMuteKey(from: MuteKeyOfNotices): Int {
        val computer = text(from.computer.text)
        FlatInNoticesMuteKey.startInNoticesMuteKey(to)
        FlatInNoticesMuteKey.addComputer(to, computer)
        FlatInNoticesMuteKey.addId(to, from.id)
        return FlatInNoticesMuteKey.endInNoticesMuteKey(to)
    }

    fun inNoticesDoes(from: DoesOfNotices): Int = when (from) {
        is DoesOfNotices.Open -> {
            val notice = inNoticesNoticeKey(from.notice)
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.Open)
            FlatInNoticesDoes.addNotice(to, notice)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        DoesOfNotices.Back -> {
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.Back)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        is DoesOfNotices.ReadAll -> {
            val upTo = places(from.upTo) { inNoticesReadUpTo(it) }
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.ReadAll)
            FlatInNoticesDoes.addUpTo(to, upTo)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        is DoesOfNotices.Dismiss -> {
            val notice = inNoticesNoticeKey(from.notice)
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.Dismiss)
            FlatInNoticesDoes.addNotice(to, notice)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        is DoesOfNotices.Mute -> {
            val notice = inNoticesNoticeKey(from.notice)
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.Mute)
            FlatInNoticesDoes.addNotice(to, notice)
            FlatInNoticesDoes.addScope(to, from.scope.ordinal)
            FlatInNoticesDoes.addTime(to, from.time.ordinal)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        is DoesOfNotices.Unmute -> {
            val mute = inNoticesMuteKey(from.mute)
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.Unmute)
            FlatInNoticesDoes.addMute(to, mute)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
        DoesOfNotices.More -> {
            FlatInNoticesDoes.startInNoticesDoes(to)
            FlatInNoticesDoes.addVariant(to, FlatInNoticesDoesVariant.More)
            FlatInNoticesDoes.endInNoticesDoes(to)
        }
    }
}
