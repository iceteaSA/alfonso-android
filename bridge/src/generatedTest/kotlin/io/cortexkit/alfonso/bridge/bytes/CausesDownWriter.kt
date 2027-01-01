// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.causes.Command as CommandOfCauses
import io.cortexkit.alfonso.bridge.causes.Leads as LeadsOfCauses
import io.cortexkit.alfonso.bridge.causes.Link as LinkOfCauses
import io.cortexkit.alfonso.bridge.causes.MessageStanding as MessageStandingOfCauses
import io.cortexkit.alfonso.bridge.causes.NoticeText as NoticeTextOfCauses
import io.cortexkit.alfonso.bridge.causes.Paragraph as ParagraphOfCauses
import io.cortexkit.alfonso.bridge.causes.Quoted as QuotedOfCauses
import io.cortexkit.alfonso.bridge.causes.Trouble as TroubleOfCauses
import io.cortexkit.alfonso.bridge.flat.InCausesCommand as FlatInCausesCommand
import io.cortexkit.alfonso.bridge.flat.InCausesLeads as FlatInCausesLeads
import io.cortexkit.alfonso.bridge.flat.InCausesLeadsVariant as FlatInCausesLeadsVariant
import io.cortexkit.alfonso.bridge.flat.InCausesLink as FlatInCausesLink
import io.cortexkit.alfonso.bridge.flat.InCausesMessageStanding as FlatInCausesMessageStanding
import io.cortexkit.alfonso.bridge.flat.InCausesNoticeText as FlatInCausesNoticeText
import io.cortexkit.alfonso.bridge.flat.InCausesParagraph as FlatInCausesParagraph
import io.cortexkit.alfonso.bridge.flat.InCausesQuoted as FlatInCausesQuoted
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble
import io.cortexkit.alfonso.bridge.flat.PairOfInOutboxCommandAndInSentencesSentence as FlatPairOfInOutboxCommandAndInSentencesSentence
import io.cortexkit.alfonso.bridge.outbox.Command as CommandOfOutbox
import io.cortexkit.alfonso.bridge.sentences.Sentence as SentenceOfSentences

/** Each function puts one value into the buffer and returns its place there. */
internal class CausesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inCausesTrouble(from: TroubleOfCauses): Int {
        val says = all.sentences.inSentencesSentence(from.says)
        val shortIt = from.short?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val help = from.help?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val doubt = from.doubt?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val reason = from.reason?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val command = from.command?.let { inCausesCommand(it) } ?: 0
        val link = from.link?.let { inCausesLink(it) } ?: 0
        val quotes = places(from.quotes) { inCausesQuoted(it) }
        val step = from.step?.let { inCausesLeads(it) } ?: 0
        val code = from.code?.let { text(it) } ?: 0
        val details = from.details?.let { text(it) } ?: 0
        val computer = from.computer?.let { text(it) } ?: 0
        FlatInCausesTrouble.startInCausesTrouble(to)
        FlatInCausesTrouble.addSays(to, says)
        FlatInCausesTrouble.addShortIt(to, shortIt)
        FlatInCausesTrouble.addHelp(to, help)
        FlatInCausesTrouble.addDoubt(to, doubt)
        FlatInCausesTrouble.addReason(to, reason)
        FlatInCausesTrouble.addCommand(to, command)
        FlatInCausesTrouble.addLink(to, link)
        FlatInCausesTrouble.addQuotes(to, quotes)
        FlatInCausesTrouble.addStep(to, step)
        FlatInCausesTrouble.addCanTryAgain(to, from.canTryAgain)
        FlatInCausesTrouble.addCode(to, code)
        FlatInCausesTrouble.addDetails(to, details)
        FlatInCausesTrouble.addComputer(to, computer)
        return FlatInCausesTrouble.endInCausesTrouble(to)
    }

    fun inCausesCommand(from: CommandOfCauses): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val text = text(from.text)
        FlatInCausesCommand.startInCausesCommand(to)
        FlatInCausesCommand.addTitle(to, title)
        FlatInCausesCommand.addText(to, text)
        return FlatInCausesCommand.endInCausesCommand(to)
    }

    fun inCausesLink(from: LinkOfCauses): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val address = text(from.address)
        FlatInCausesLink.startInCausesLink(to)
        FlatInCausesLink.addTitle(to, title)
        FlatInCausesLink.addAddress(to, address)
        return FlatInCausesLink.endInCausesLink(to)
    }

    fun inCausesQuoted(from: QuotedOfCauses): Int {
        val text = text(from.text)
        val itsFrom = from.from?.let { text(it) } ?: 0
        FlatInCausesQuoted.startInCausesQuoted(to)
        FlatInCausesQuoted.addText(to, text)
        FlatInCausesQuoted.addFrom(to, itsFrom)
        return FlatInCausesQuoted.endInCausesQuoted(to)
    }

    fun inCausesLeads(from: LeadsOfCauses): Int = when (from) {
        is LeadsOfCauses.SignIns -> {
            val provider = from.provider?.let { text(it) } ?: 0
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.SignIns)
            FlatInCausesLeads.addProvider(to, provider)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        LeadsOfCauses.UnlockVault -> {
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.UnlockVault)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        LeadsOfCauses.Permissions -> {
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.Permissions)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        LeadsOfCauses.Automations -> {
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.Automations)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        is LeadsOfCauses.Provider -> {
            val company = text(from.company)
            val page = text(from.page)
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.Provider)
            FlatInCausesLeads.addCompany(to, company)
            FlatInCausesLeads.addPage(to, page)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        is LeadsOfCauses.InstallProgram -> {
            val program = text(from.program)
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.InstallProgram)
            FlatInCausesLeads.addProgram(to, program)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        is LeadsOfCauses.ChooseModel -> {
            val fonso = text(from.fonso)
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.ChooseModel)
            FlatInCausesLeads.addFonso(to, fonso)
            FlatInCausesLeads.endInCausesLeads(to)
        }
        LeadsOfCauses.Computers -> {
            FlatInCausesLeads.startInCausesLeads(to)
            FlatInCausesLeads.addVariant(to, FlatInCausesLeadsVariant.Computers)
            FlatInCausesLeads.endInCausesLeads(to)
        }
    }

    fun inCausesParagraph(from: ParagraphOfCauses): Int {
        val lines = places(from.lines) { all.sentences.inSentencesSentence(it) }
        FlatInCausesParagraph.startInCausesParagraph(to)
        FlatInCausesParagraph.addLines(to, lines)
        return FlatInCausesParagraph.endInCausesParagraph(to)
    }

    fun inCausesMessageStanding(from: MessageStandingOfCauses): Int {
        val says = from.says?.let { all.outboxwords.inOutboxwordsSays(it) } ?: 0
        val buttons = places(from.buttons) { pairOfInOutboxCommandAndInSentencesSentence(it) }
        val code = from.code?.let { text(it) } ?: 0
        FlatInCausesMessageStanding.startInCausesMessageStanding(to)
        FlatInCausesMessageStanding.addStands(to, from.stands.ordinal)
        FlatInCausesMessageStanding.addSays(to, says)
        FlatInCausesMessageStanding.addButtons(to, buttons)
        FlatInCausesMessageStanding.addCode(to, code)
        return FlatInCausesMessageStanding.endInCausesMessageStanding(to)
    }

    fun inCausesNoticeText(from: NoticeTextOfCauses): Int {
        val title = from.title?.let { places(it, evenIfEmpty = true) { inCausesParagraph(it) } } ?: 0
        val body = from.body?.let { places(it, evenIfEmpty = true) { inCausesParagraph(it) } } ?: 0
        val resolution = from.resolution?.let { places(it, evenIfEmpty = true) { inCausesParagraph(it) } } ?: 0
        FlatInCausesNoticeText.startInCausesNoticeText(to)
        FlatInCausesNoticeText.addTitle(to, title)
        FlatInCausesNoticeText.addBody(to, body)
        FlatInCausesNoticeText.addResolution(to, resolution)
        return FlatInCausesNoticeText.endInCausesNoticeText(to)
    }

    private fun pairOfInOutboxCommandAndInSentencesSentence(from: Pair<CommandOfOutbox, SentenceOfSentences>): Int {
        val second = all.sentences.inSentencesSentence(from.second)
        FlatPairOfInOutboxCommandAndInSentencesSentence.startPairOfInOutboxCommandAndInSentencesSentence(to)
        FlatPairOfInOutboxCommandAndInSentencesSentence.addFirst(to, from.first.ordinal)
        FlatPairOfInOutboxCommandAndInSentencesSentence.addSecond(to, second)
        return FlatPairOfInOutboxCommandAndInSentencesSentence.endPairOfInOutboxCommandAndInSentencesSentence(to)
    }
}
