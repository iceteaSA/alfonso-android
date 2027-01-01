// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InNoticesAttachment as FlatInNoticesAttachment
import io.cortexkit.alfonso.bridge.flat.InNoticesCanMute as FlatInNoticesCanMute
import io.cortexkit.alfonso.bridge.flat.InNoticesFull as FlatInNoticesFull
import io.cortexkit.alfonso.bridge.flat.InNoticesLeadsTo as FlatInNoticesLeadsTo
import io.cortexkit.alfonso.bridge.flat.InNoticesLeadsToVariant as FlatInNoticesLeadsToVariant
import io.cortexkit.alfonso.bridge.flat.InNoticesMuteKey as FlatInNoticesMuteKey
import io.cortexkit.alfonso.bridge.flat.InNoticesMuted as FlatInNoticesMuted
import io.cortexkit.alfonso.bridge.flat.InNoticesNoticeKey as FlatInNoticesNoticeKey
import io.cortexkit.alfonso.bridge.flat.InNoticesNoticeKind as FlatInNoticesNoticeKind
import io.cortexkit.alfonso.bridge.flat.InNoticesOpened as FlatInNoticesOpened
import io.cortexkit.alfonso.bridge.flat.InNoticesOpenedVariant as FlatInNoticesOpenedVariant
import io.cortexkit.alfonso.bridge.flat.InNoticesPage as FlatInNoticesPage
import io.cortexkit.alfonso.bridge.flat.InNoticesReadUpTo as FlatInNoticesReadUpTo
import io.cortexkit.alfonso.bridge.flat.InNoticesResolved as FlatInNoticesResolved
import io.cortexkit.alfonso.bridge.flat.InNoticesRow as FlatInNoticesRow
import io.cortexkit.alfonso.bridge.flat.InNoticesTold as FlatInNoticesTold
import io.cortexkit.alfonso.bridge.flat.InNoticesToldVariant as FlatInNoticesToldVariant
import io.cortexkit.alfonso.bridge.flat.InNoticesWho as FlatInNoticesWho
import io.cortexkit.alfonso.bridge.flat.InNoticesWhoVariant as FlatInNoticesWhoVariant
import io.cortexkit.alfonso.bridge.notices.Attachment as AttachmentOfNotices
import io.cortexkit.alfonso.bridge.notices.CanMute as CanMuteOfNotices
import io.cortexkit.alfonso.bridge.notices.Full as FullOfNotices
import io.cortexkit.alfonso.bridge.notices.LeadsTo as LeadsToOfNotices
import io.cortexkit.alfonso.bridge.notices.MuteKey as MuteKeyOfNotices
import io.cortexkit.alfonso.bridge.notices.Muted as MutedOfNotices
import io.cortexkit.alfonso.bridge.notices.NoticeKey as NoticeKeyOfNotices
import io.cortexkit.alfonso.bridge.notices.NoticeKind as NoticeKindOfNotices
import io.cortexkit.alfonso.bridge.notices.Opened as OpenedOfNotices
import io.cortexkit.alfonso.bridge.notices.Page as PageOfNotices
import io.cortexkit.alfonso.bridge.notices.ReadUpTo as ReadUpToOfNotices
import io.cortexkit.alfonso.bridge.notices.Resolved as ResolvedOfNotices
import io.cortexkit.alfonso.bridge.notices.Row as RowOfNotices
import io.cortexkit.alfonso.bridge.notices.Told as ToldOfNotices
import io.cortexkit.alfonso.bridge.notices.Who as WhoOfNotices

/** Each function puts one value into the buffer and returns its place there. */
internal class NoticesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inNoticesPage(from: PageOfNotices): Int {
        val rows = places(from.rows) { inNoticesRow(it) }
        val firstUnread = places(from.firstUnread) { inNoticesRow(it) }
        val readAll = places(from.readAll) { inNoticesReadUpTo(it) }
        val muted = places(from.muted) { inNoticesMuted(it) }
        val unreadFrom = places(from.unreadFrom) { all.views.computerName(it) }
        val open = from.open?.let { inNoticesOpened(it) } ?: 0
        val told = from.told?.let { inNoticesTold(it) } ?: 0
        FlatInNoticesPage.startInNoticesPage(to)
        FlatInNoticesPage.addRows(to, rows)
        FlatInNoticesPage.addFirstUnread(to, firstUnread)
        FlatInNoticesPage.addReadAll(to, readAll)
        FlatInNoticesPage.addMore(to, from.more)
        FlatInNoticesPage.addLoading(to, from.loading)
        FlatInNoticesPage.addMuted(to, muted)
        FlatInNoticesPage.addUnreadFrom(to, unreadFrom)
        FlatInNoticesPage.addEmpty(to, from.empty)
        FlatInNoticesPage.addOpen(to, open)
        FlatInNoticesPage.addTold(to, told)
        return FlatInNoticesPage.endInNoticesPage(to)
    }

    fun inNoticesRow(from: RowOfNotices): Int {
        val key = inNoticesNoticeKey(from.key)
        val who = inNoticesWho(from.who)
        val title = from.title?.let { text(it) } ?: 0
        val text = from.text?.let { text(it) } ?: 0
        val read = from.read?.let { all.causes.inCausesNoticeText(it) } ?: 0
        val resolved = from.resolved?.let { inNoticesResolved(it) } ?: 0
        val attachments = places(from.attachments) { inNoticesAttachment(it) }
        FlatInNoticesRow.startInNoticesRow(to)
        FlatInNoticesRow.addKey(to, key)
        FlatInNoticesRow.addWho(to, who)
        FlatInNoticesRow.addTitle(to, title)
        FlatInNoticesRow.addText(to, text)
        FlatInNoticesRow.addRead(to, read)
        FlatInNoticesRow.addFiledInEnglish(to, from.filedInEnglish)
        FlatInNoticesRow.addIsSaid(to, from.isSaid)
        FlatInNoticesRow.addIsUrgent(to, from.isUrgent)
        FlatInNoticesRow.addIsUnread(to, from.isUnread)
        FlatInNoticesRow.addResolved(to, resolved)
        FlatInNoticesRow.addAttachments(to, attachments)
        FlatInNoticesRow.addUpdatedAt(to, from.updatedAt)
        return FlatInNoticesRow.endInNoticesRow(to)
    }

    fun inNoticesNoticeKey(from: NoticeKeyOfNotices): Int {
        val computer = text(from.computer.text)
        FlatInNoticesNoticeKey.startInNoticesNoticeKey(to)
        FlatInNoticesNoticeKey.addComputer(to, computer)
        FlatInNoticesNoticeKey.addId(to, from.id)
        return FlatInNoticesNoticeKey.endInNoticesNoticeKey(to)
    }

    fun inNoticesWho(from: WhoOfNotices): Int = when (from) {
        is WhoOfNotices.Fonso -> {
            val id = text(from.id.text)
            val name = text(from.name)
            FlatInNoticesWho.startInNoticesWho(to)
            FlatInNoticesWho.addVariant(to, FlatInNoticesWhoVariant.Fonso)
            FlatInNoticesWho.addId(to, id)
            FlatInNoticesWho.addName(to, name)
            FlatInNoticesWho.endInNoticesWho(to)
        }
        is WhoOfNotices.Automation -> {
            val name = text(from.name)
            val about = from.about?.let { text(it.text) } ?: 0
            FlatInNoticesWho.startInNoticesWho(to)
            FlatInNoticesWho.addVariant(to, FlatInNoticesWhoVariant.Automation)
            FlatInNoticesWho.addName(to, name)
            FlatInNoticesWho.addAbout(to, about)
            FlatInNoticesWho.endInNoticesWho(to)
        }
        WhoOfNotices.App -> {
            FlatInNoticesWho.startInNoticesWho(to)
            FlatInNoticesWho.addVariant(to, FlatInNoticesWhoVariant.App)
            FlatInNoticesWho.endInNoticesWho(to)
        }
        is WhoOfNotices.Other -> {
            val name = text(from.name)
            FlatInNoticesWho.startInNoticesWho(to)
            FlatInNoticesWho.addVariant(to, FlatInNoticesWhoVariant.Other)
            FlatInNoticesWho.addName(to, name)
            FlatInNoticesWho.endInNoticesWho(to)
        }
    }

    fun inNoticesResolved(from: ResolvedOfNotices): Int {
        val words = from.words?.let { text(it) } ?: 0
        val read = from.read?.let { places(it, evenIfEmpty = true) { all.causes.inCausesParagraph(it) } } ?: 0
        FlatInNoticesResolved.startInNoticesResolved(to)
        FlatInNoticesResolved.addWords(to, words)
        FlatInNoticesResolved.addRead(to, read)
        return FlatInNoticesResolved.endInNoticesResolved(to)
    }

    fun inNoticesAttachment(from: AttachmentOfNotices): Int {
        val title = from.title?.let { text(it) } ?: 0
        val leads = inNoticesLeadsTo(from.leads)
        val mime = from.mime?.let { text(it) } ?: 0
        FlatInNoticesAttachment.startInNoticesAttachment(to)
        FlatInNoticesAttachment.addTitle(to, title)
        FlatInNoticesAttachment.addLeads(to, leads)
        FlatInNoticesAttachment.addMime(to, mime)
        return FlatInNoticesAttachment.endInNoticesAttachment(to)
    }

    fun inNoticesLeadsTo(from: LeadsToOfNotices): Int = when (from) {
        is LeadsToOfNotices.Web -> {
            val address = text(from.address)
            FlatInNoticesLeadsTo.startInNoticesLeadsTo(to)
            FlatInNoticesLeadsTo.addVariant(to, FlatInNoticesLeadsToVariant.Web)
            FlatInNoticesLeadsTo.addAddress(to, address)
            FlatInNoticesLeadsTo.endInNoticesLeadsTo(to)
        }
        is LeadsToOfNotices.Artifact -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            FlatInNoticesLeadsTo.startInNoticesLeadsTo(to)
            FlatInNoticesLeadsTo.addVariant(to, FlatInNoticesLeadsToVariant.Artifact)
            FlatInNoticesLeadsTo.addComputer(to, computer)
            FlatInNoticesLeadsTo.addId(to, id)
            FlatInNoticesLeadsTo.endInNoticesLeadsTo(to)
        }
        is LeadsToOfNotices.File -> {
            val computer = text(from.computer.text)
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            val path = text(from.path)
            FlatInNoticesLeadsTo.startInNoticesLeadsTo(to)
            FlatInNoticesLeadsTo.addVariant(to, FlatInNoticesLeadsToVariant.File)
            FlatInNoticesLeadsTo.addComputer(to, computer)
            FlatInNoticesLeadsTo.addFonso(to, fonso)
            FlatInNoticesLeadsTo.addPath(to, path)
            FlatInNoticesLeadsTo.endInNoticesLeadsTo(to)
        }
        LeadsToOfNotices.Nowhere -> {
            FlatInNoticesLeadsTo.startInNoticesLeadsTo(to)
            FlatInNoticesLeadsTo.addVariant(to, FlatInNoticesLeadsToVariant.Nowhere)
            FlatInNoticesLeadsTo.endInNoticesLeadsTo(to)
        }
    }

    fun inNoticesReadUpTo(from: ReadUpToOfNotices): Int {
        val computer = text(from.computer.text)
        FlatInNoticesReadUpTo.startInNoticesReadUpTo(to)
        FlatInNoticesReadUpTo.addComputer(to, computer)
        FlatInNoticesReadUpTo.addThrough(to, from.through)
        return FlatInNoticesReadUpTo.endInNoticesReadUpTo(to)
    }

    fun inNoticesMuted(from: MutedOfNotices): Int {
        val key = inNoticesMuteKey(from.key)
        val who = inNoticesWho(from.who)
        val kind = from.kind?.let { inNoticesNoticeKind(it) } ?: 0
        FlatInNoticesMuted.startInNoticesMuted(to)
        FlatInNoticesMuted.addKey(to, key)
        FlatInNoticesMuted.addWho(to, who)
        FlatInNoticesMuted.addKind(to, kind)
        from.until?.let { present { FlatInNoticesMuted.addUntil(to, it) } }
        FlatInNoticesMuted.addIsEnding(to, from.isEnding)
        return FlatInNoticesMuted.endInNoticesMuted(to)
    }

    fun inNoticesMuteKey(from: MuteKeyOfNotices): Int {
        val computer = text(from.computer.text)
        FlatInNoticesMuteKey.startInNoticesMuteKey(to)
        FlatInNoticesMuteKey.addComputer(to, computer)
        FlatInNoticesMuteKey.addId(to, from.id)
        return FlatInNoticesMuteKey.endInNoticesMuteKey(to)
    }

    fun inNoticesNoticeKind(from: NoticeKindOfNotices): Int {
        val label = from.label?.let { text(it) } ?: 0
        FlatInNoticesNoticeKind.startInNoticesNoticeKind(to)
        FlatInNoticesNoticeKind.addLabel(to, label)
        return FlatInNoticesNoticeKind.endInNoticesNoticeKind(to)
    }

    fun inNoticesOpened(from: OpenedOfNotices): Int = when (from) {
        OpenedOfNotices.Looking -> {
            FlatInNoticesOpened.startInNoticesOpened(to)
            FlatInNoticesOpened.addVariant(to, FlatInNoticesOpenedVariant.Looking)
            FlatInNoticesOpened.endInNoticesOpened(to)
        }
        is OpenedOfNotices.CantBeRead -> {
            val computer = all.views.computerName(from.computer)
            FlatInNoticesOpened.startInNoticesOpened(to)
            FlatInNoticesOpened.addVariant(to, FlatInNoticesOpenedVariant.CantBeRead)
            FlatInNoticesOpened.addComputer(to, computer)
            FlatInNoticesOpened.endInNoticesOpened(to)
        }
        is OpenedOfNotices.Here -> {
            val full = inNoticesFull(from.full)
            FlatInNoticesOpened.startInNoticesOpened(to)
            FlatInNoticesOpened.addVariant(to, FlatInNoticesOpenedVariant.Here)
            FlatInNoticesOpened.addFull(to, full)
            FlatInNoticesOpened.endInNoticesOpened(to)
        }
    }

    fun inNoticesFull(from: FullOfNotices): Int {
        val row = inNoticesRow(from.row)
        val body = from.body?.let { text(it) } ?: 0
        val mute = from.mute?.let { inNoticesCanMute(it) } ?: 0
        FlatInNoticesFull.startInNoticesFull(to)
        FlatInNoticesFull.addRow(to, row)
        FlatInNoticesFull.addBody(to, body)
        from.createdAt?.let { present { FlatInNoticesFull.addCreatedAt(to, it) } }
        FlatInNoticesFull.addMute(to, mute)
        return FlatInNoticesFull.endInNoticesFull(to)
    }

    fun inNoticesCanMute(from: CanMuteOfNotices): Int {
        val kind = from.kind?.let { inNoticesNoticeKind(it) } ?: 0
        FlatInNoticesCanMute.startInNoticesCanMute(to)
        FlatInNoticesCanMute.addKind(to, kind)
        FlatInNoticesCanMute.addSender(to, from.sender)
        return FlatInNoticesCanMute.endInNoticesCanMute(to)
    }

    fun inNoticesTold(from: ToldOfNotices): Int = when (from) {
        ToldOfNotices.NotThere -> {
            FlatInNoticesTold.startInNoticesTold(to)
            FlatInNoticesTold.addVariant(to, FlatInNoticesToldVariant.NotThere)
            FlatInNoticesTold.endInNoticesTold(to)
        }
        ToldOfNotices.NotMuted -> {
            FlatInNoticesTold.startInNoticesTold(to)
            FlatInNoticesTold.addVariant(to, FlatInNoticesToldVariant.NotMuted)
            FlatInNoticesTold.endInNoticesTold(to)
        }
        ToldOfNotices.NotChanged -> {
            FlatInNoticesTold.startInNoticesTold(to)
            FlatInNoticesTold.addVariant(to, FlatInNoticesToldVariant.NotChanged)
            FlatInNoticesTold.endInNoticesTold(to)
        }
        is ToldOfNotices.NotSent -> {
            val computer = all.views.computerName(from.computer)
            FlatInNoticesTold.startInNoticesTold(to)
            FlatInNoticesTold.addVariant(to, FlatInNoticesToldVariant.NotSent)
            FlatInNoticesTold.addComputer(to, computer)
            FlatInNoticesTold.endInNoticesTold(to)
        }
    }
}
