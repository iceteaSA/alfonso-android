// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.causes.Command as CommandOfCauses
import io.cortexkit.alfonso.bridge.causes.Leads as LeadsOfCauses
import io.cortexkit.alfonso.bridge.causes.Link as LinkOfCauses
import io.cortexkit.alfonso.bridge.causes.MessageLook as MessageLookOfCauses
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
import io.cortexkit.alfonso.bridge.flat.InOutboxwordsSays as FlatInOutboxwordsSays
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.PairOfInOutboxCommandAndInSentencesSentence as FlatPairOfInOutboxCommandAndInSentencesSentence

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CausesReader(private val all: DownReader) {
    private val inCausesCommandTitle = FlatInSentencesSentence()
    private val inCausesLinkTitle = FlatInSentencesSentence()
    private val inCausesMessageStandingButtons = FlatPairOfInOutboxCommandAndInSentencesSentence()
    private val inCausesMessageStandingSays = FlatInOutboxwordsSays()
    private val inCausesNoticeTextBody = FlatInCausesParagraph()
    private val inCausesNoticeTextResolution = FlatInCausesParagraph()
    private val inCausesNoticeTextTitle = FlatInCausesParagraph()
    private val inCausesParagraphLines = FlatInSentencesSentence()
    private val inCausesTroubleCommand = FlatInCausesCommand()
    private val inCausesTroubleDoubt = FlatInSentencesSentence()
    private val inCausesTroubleHelp = FlatInSentencesSentence()
    private val inCausesTroubleLink = FlatInCausesLink()
    private val inCausesTroubleQuotes = FlatInCausesQuoted()
    private val inCausesTroubleReason = FlatInSentencesSentence()
    private val inCausesTroubleSays = FlatInSentencesSentence()
    private val inCausesTroubleShortIt = FlatInSentencesSentence()
    private val inCausesTroubleStep = FlatInCausesLeads()
    private val pairOfInOutboxCommandAndInSentencesSentenceSecond = FlatInSentencesSentence()

    fun inCausesTrouble(from: FlatInCausesTrouble): TroubleOfCauses = TroubleOfCauses(
        says = all.sentences.inSentencesSentence(from.says(inCausesTroubleSays)),
        short = from.shortIt(inCausesTroubleShortIt)?.let { all.sentences.inSentencesSentence(it) },
        help = from.help(inCausesTroubleHelp)?.let { all.sentences.inSentencesSentence(it) },
        doubt = from.doubt(inCausesTroubleDoubt)?.let { all.sentences.inSentencesSentence(it) },
        reason = from.reason(inCausesTroubleReason)?.let { all.sentences.inSentencesSentence(it) },
        command = from.command(inCausesTroubleCommand)?.let { inCausesCommand(it) },
        link = from.link(inCausesTroubleLink)?.let { inCausesLink(it) },
        quotes = list(from.quotesLength()) { inCausesQuoted(from.quotes(inCausesTroubleQuotes, it)) },
        step = from.step(inCausesTroubleStep)?.let { inCausesLeads(it) },
        canTryAgain = from.canTryAgain(),
        code = from.code(),
        details = from.details(),
        computer = from.computer(),
    )

    fun inCausesCommand(from: FlatInCausesCommand): CommandOfCauses = CommandOfCauses(
        title = all.sentences.inSentencesSentence(from.title(inCausesCommandTitle)),
        text = from.text(),
    )

    fun inCausesLink(from: FlatInCausesLink): LinkOfCauses = LinkOfCauses(
        title = all.sentences.inSentencesSentence(from.title(inCausesLinkTitle)),
        address = from.address(),
    )

    fun inCausesQuoted(from: FlatInCausesQuoted): QuotedOfCauses = QuotedOfCauses(
        text = from.text(),
        from = from.from(),
    )

    fun inCausesLeads(from: FlatInCausesLeads): LeadsOfCauses = when (val variant = from.variant()) {
        FlatInCausesLeadsVariant.SignIns -> LeadsOfCauses.SignIns(provider = from.provider())
        FlatInCausesLeadsVariant.UnlockVault -> LeadsOfCauses.UnlockVault
        FlatInCausesLeadsVariant.Permissions -> LeadsOfCauses.Permissions
        FlatInCausesLeadsVariant.Automations -> LeadsOfCauses.Automations
        FlatInCausesLeadsVariant.Provider -> LeadsOfCauses.Provider(company = from.company(), page = from.page())
        FlatInCausesLeadsVariant.InstallProgram -> LeadsOfCauses.InstallProgram(program = from.program())
        FlatInCausesLeadsVariant.ChooseModel -> LeadsOfCauses.ChooseModel(fonso = from.fonso())
        FlatInCausesLeadsVariant.Computers -> LeadsOfCauses.Computers
        else -> throw BadBytes("LeadsOfCauses $variant")
    }

    fun inCausesParagraph(from: FlatInCausesParagraph): ParagraphOfCauses = ParagraphOfCauses(
        lines = list(from.linesLength()) { all.sentences.inSentencesSentence(from.lines(inCausesParagraphLines, it)) },
    )

    fun inCausesMessageStanding(from: FlatInCausesMessageStanding): MessageStandingOfCauses = MessageStandingOfCauses(
        stands = inCausesMessageLook(from.stands()),
        says = from.says(inCausesMessageStandingSays)?.let { all.outboxwords.inOutboxwordsSays(it) },
        buttons = list(from.buttonsLength()) { pairOfInOutboxCommandAndInSentencesSentence(from.buttons(inCausesMessageStandingButtons, it)) },
        code = from.code(),
    )

    fun inCausesMessageLook(number: Int): MessageLookOfCauses = MessageLookOfCauses.entries[number]

    fun inCausesNoticeText(from: FlatInCausesNoticeText): NoticeTextOfCauses = NoticeTextOfCauses(
        title = if (from.titleVector() == null) null else list(from.titleLength()) { inCausesParagraph(from.title(inCausesNoticeTextTitle, it)) },
        body = if (from.bodyVector() == null) null else list(from.bodyLength()) { inCausesParagraph(from.body(inCausesNoticeTextBody, it)) },
        resolution = if (from.resolutionVector() == null) null else list(from.resolutionLength()) { inCausesParagraph(from.resolution(inCausesNoticeTextResolution, it)) },
    )

    private fun pairOfInOutboxCommandAndInSentencesSentence(from: FlatPairOfInOutboxCommandAndInSentencesSentence) = Pair(all.outbox.inOutboxCommand(from.first()), all.sentences.inSentencesSentence(from.second(pairOfInOutboxCommandAndInSentencesSentenceSecond)))
}
