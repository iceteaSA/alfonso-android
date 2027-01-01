// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.flat.ComputerName as FlatComputerName
import io.cortexkit.alfonso.bridge.flat.InCausesNoticeText as FlatInCausesNoticeText
import io.cortexkit.alfonso.bridge.flat.InCausesParagraph as FlatInCausesParagraph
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

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class NoticesReader(private val all: DownReader) {
    private val inNoticesAttachmentLeads = FlatInNoticesLeadsTo()
    private val inNoticesCanMuteKind = FlatInNoticesNoticeKind()
    private val inNoticesFullMute = FlatInNoticesCanMute()
    private val inNoticesFullRow = FlatInNoticesRow()
    private val inNoticesMutedKey = FlatInNoticesMuteKey()
    private val inNoticesMutedKind = FlatInNoticesNoticeKind()
    private val inNoticesMutedWho = FlatInNoticesWho()
    private val inNoticesOpenedCantBeReadComputer = FlatComputerName()
    private val inNoticesOpenedHereFull = FlatInNoticesFull()
    private val inNoticesPageFirstUnread = FlatInNoticesRow()
    private val inNoticesPageMuted = FlatInNoticesMuted()
    private val inNoticesPageOpen = FlatInNoticesOpened()
    private val inNoticesPageReadAll = FlatInNoticesReadUpTo()
    private val inNoticesPageRows = FlatInNoticesRow()
    private val inNoticesPageTold = FlatInNoticesTold()
    private val inNoticesPageUnreadFrom = FlatComputerName()
    private val inNoticesResolvedRead = FlatInCausesParagraph()
    private val inNoticesRowAttachments = FlatInNoticesAttachment()
    private val inNoticesRowKey = FlatInNoticesNoticeKey()
    private val inNoticesRowRead = FlatInCausesNoticeText()
    private val inNoticesRowResolved = FlatInNoticesResolved()
    private val inNoticesRowWho = FlatInNoticesWho()
    private val inNoticesToldNotSentComputer = FlatComputerName()

    fun inNoticesPage(from: FlatInNoticesPage, last: PageOfNotices? = null): PageOfNotices = PageOfNotices(
        rows = if (from.rowsSame()) before(last).rows else list(from.rowsLength()) { inNoticesRow(from.rows(inNoticesPageRows, it)) },
        firstUnread = if (from.firstUnreadSame()) before(last).firstUnread else list(from.firstUnreadLength()) { inNoticesRow(from.firstUnread(inNoticesPageFirstUnread, it)) },
        readAll = if (from.readAllSame()) before(last).readAll else list(from.readAllLength()) { inNoticesReadUpTo(from.readAll(inNoticesPageReadAll, it)) },
        more = from.more(),
        loading = from.loading(),
        muted = if (from.mutedSame()) before(last).muted else list(from.mutedLength()) { inNoticesMuted(from.muted(inNoticesPageMuted, it)) },
        unreadFrom = if (from.unreadFromSame()) before(last).unreadFrom else list(from.unreadFromLength()) { all.views.computerName(from.unreadFrom(inNoticesPageUnreadFrom, it)) },
        empty = from.empty(),
        open = from.open(inNoticesPageOpen)?.let { inNoticesOpened(it, last?.open) },
        told = from.told(inNoticesPageTold)?.let { inNoticesTold(it) },
    )

    fun inNoticesRow(from: FlatInNoticesRow, last: RowOfNotices? = null): RowOfNotices = RowOfNotices(
        key = inNoticesNoticeKey(from.key(inNoticesRowKey)),
        who = inNoticesWho(from.who(inNoticesRowWho)),
        title = from.title(),
        text = from.text(),
        read = if (from.readSame()) before(last).read else from.read(inNoticesRowRead)?.let { all.causes.inCausesNoticeText(it) },
        filedInEnglish = from.filedInEnglish(),
        isSaid = from.isSaid(),
        isUrgent = from.isUrgent(),
        isUnread = from.isUnread(),
        resolved = from.resolved(inNoticesRowResolved)?.let { inNoticesResolved(it) },
        attachments = if (from.attachmentsSame()) before(last).attachments else list(from.attachmentsLength()) { inNoticesAttachment(from.attachments(inNoticesRowAttachments, it)) },
        updatedAt = from.updatedAt(),
    )

    fun inNoticesNoticeKey(from: FlatInNoticesNoticeKey): NoticeKeyOfNotices = NoticeKeyOfNotices(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inNoticesWho(from: FlatInNoticesWho): WhoOfNotices = when (val variant = from.variant()) {
        FlatInNoticesWhoVariant.Fonso -> WhoOfNotices.Fonso(id = FonsoId(from.id()), name = from.name())
        FlatInNoticesWhoVariant.Automation -> WhoOfNotices.Automation(name = from.name(), about = from.about()?.let { FonsoId(it) })
        FlatInNoticesWhoVariant.App -> WhoOfNotices.App
        FlatInNoticesWhoVariant.Other -> WhoOfNotices.Other(name = from.name())
        else -> throw BadBytes("WhoOfNotices $variant")
    }

    fun inNoticesResolved(from: FlatInNoticesResolved): ResolvedOfNotices = ResolvedOfNotices(
        words = from.words(),
        read = if (from.readVector() == null) null else list(from.readLength()) { all.causes.inCausesParagraph(from.read(inNoticesResolvedRead, it)) },
    )

    fun inNoticesAttachment(from: FlatInNoticesAttachment): AttachmentOfNotices = AttachmentOfNotices(
        title = from.title(),
        leads = inNoticesLeadsTo(from.leads(inNoticesAttachmentLeads)),
        mime = from.mime(),
    )

    fun inNoticesLeadsTo(from: FlatInNoticesLeadsTo): LeadsToOfNotices = when (val variant = from.variant()) {
        FlatInNoticesLeadsToVariant.Web -> LeadsToOfNotices.Web(address = from.address())
        FlatInNoticesLeadsToVariant.Artifact -> LeadsToOfNotices.Artifact(computer = ComputerKey(from.computer()), id = from.id())
        FlatInNoticesLeadsToVariant.File -> LeadsToOfNotices.File(
            computer = ComputerKey(from.computer()),
            fonso = from.fonso()?.let { FonsoId(it) },
            path = from.path(),
        )
        FlatInNoticesLeadsToVariant.Nowhere -> LeadsToOfNotices.Nowhere
        else -> throw BadBytes("LeadsToOfNotices $variant")
    }

    fun inNoticesReadUpTo(from: FlatInNoticesReadUpTo): ReadUpToOfNotices = ReadUpToOfNotices(
        computer = ComputerKey(from.computer()),
        through = from.through(),
    )

    fun inNoticesMuted(from: FlatInNoticesMuted): MutedOfNotices = MutedOfNotices(
        key = inNoticesMuteKey(from.key(inNoticesMutedKey)),
        who = inNoticesWho(from.who(inNoticesMutedWho)),
        kind = from.kind(inNoticesMutedKind)?.let { inNoticesNoticeKind(it) },
        until = if (from.hasUntil()) from.until() else null,
        isEnding = from.isEnding(),
    )

    fun inNoticesMuteKey(from: FlatInNoticesMuteKey): MuteKeyOfNotices = MuteKeyOfNotices(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inNoticesNoticeKind(from: FlatInNoticesNoticeKind): NoticeKindOfNotices = NoticeKindOfNotices(
        label = from.label(),
    )

    fun inNoticesOpened(from: FlatInNoticesOpened, last: OpenedOfNotices? = null): OpenedOfNotices = when (val variant = from.variant()) {
        FlatInNoticesOpenedVariant.Looking -> OpenedOfNotices.Looking
        FlatInNoticesOpenedVariant.CantBeRead -> OpenedOfNotices.CantBeRead(
            computer = all.views.computerName(from.computer(inNoticesOpenedCantBeReadComputer)),
        )
        FlatInNoticesOpenedVariant.Here -> OpenedOfNotices.Here(
            full = if (from.fullSame()) before((last as? OpenedOfNotices.Here)).full else inNoticesFull(from.full(inNoticesOpenedHereFull), (last as? OpenedOfNotices.Here)?.full),
        )
        else -> throw BadBytes("OpenedOfNotices $variant")
    }

    fun inNoticesFull(from: FlatInNoticesFull, last: FullOfNotices? = null): FullOfNotices = FullOfNotices(
        row = if (from.rowSame()) before(last).row else inNoticesRow(from.row(inNoticesFullRow), last?.row),
        body = from.body(),
        createdAt = if (from.hasCreatedAt()) from.createdAt() else null,
        mute = from.mute(inNoticesFullMute)?.let { inNoticesCanMute(it) },
    )

    fun inNoticesCanMute(from: FlatInNoticesCanMute): CanMuteOfNotices = CanMuteOfNotices(
        kind = from.kind(inNoticesCanMuteKind)?.let { inNoticesNoticeKind(it) },
        sender = from.sender(),
    )

    fun inNoticesTold(from: FlatInNoticesTold): ToldOfNotices = when (val variant = from.variant()) {
        FlatInNoticesToldVariant.NotThere -> ToldOfNotices.NotThere
        FlatInNoticesToldVariant.NotMuted -> ToldOfNotices.NotMuted
        FlatInNoticesToldVariant.NotChanged -> ToldOfNotices.NotChanged
        FlatInNoticesToldVariant.NotSent -> ToldOfNotices.NotSent(
            computer = all.views.computerName(from.computer(inNoticesToldNotSentComputer)),
        )
        else -> throw BadBytes("ToldOfNotices $variant")
    }
}
