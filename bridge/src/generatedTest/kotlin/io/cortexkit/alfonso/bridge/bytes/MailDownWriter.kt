// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InMailAssignedRow as FlatInMailAssignedRow
import io.cortexkit.alfonso.bridge.flat.InMailButton as FlatInMailButton
import io.cortexkit.alfonso.bridge.flat.InMailContent as FlatInMailContent
import io.cortexkit.alfonso.bridge.flat.InMailContentVariant as FlatInMailContentVariant
import io.cortexkit.alfonso.bridge.flat.InMailList as FlatInMailList
import io.cortexkit.alfonso.bridge.flat.InMailMailContent as FlatInMailMailContent
import io.cortexkit.alfonso.bridge.flat.InMailPick as FlatInMailPick
import io.cortexkit.alfonso.bridge.flat.InMailPickRow as FlatInMailPickRow
import io.cortexkit.alfonso.bridge.flat.InMailRule as FlatInMailRule
import io.cortexkit.alfonso.bridge.flat.InMailSideEffect as FlatInMailSideEffect
import io.cortexkit.alfonso.bridge.flat.InMailSideEffectVariant as FlatInMailSideEffectVariant
import io.cortexkit.alfonso.bridge.flat.InMailUnassign as FlatInMailUnassign
import io.cortexkit.alfonso.bridge.flat.PairOfU64AndInMailSideEffect as FlatPairOfU64AndInMailSideEffect
import io.cortexkit.alfonso.bridge.mail.AssignedRow as AssignedRowOfMail
import io.cortexkit.alfonso.bridge.mail.Button as ButtonOfMail
import io.cortexkit.alfonso.bridge.mail.Content as ContentOfMail
import io.cortexkit.alfonso.bridge.mail.List as ListOfMail
import io.cortexkit.alfonso.bridge.mail.MailContent as MailContentOfMail
import io.cortexkit.alfonso.bridge.mail.Pick as PickOfMail
import io.cortexkit.alfonso.bridge.mail.PickRow as PickRowOfMail
import io.cortexkit.alfonso.bridge.mail.Rule as RuleOfMail
import io.cortexkit.alfonso.bridge.mail.SideEffect as SideEffectOfMail
import io.cortexkit.alfonso.bridge.mail.Unassign as UnassignOfMail

/** Each function puts one value into the buffer and returns its place there. */
internal class MailDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inMailMailContent(from: MailContentOfMail): Int {
        val row = all.mailrules.inMailrulesRow(from.row)
        val rowWords = all.mailrules.inMailrulesRowWords(from.rowWords)
        val page = from.page?.let { inMailContent(it) } ?: 0
        val words = from.words?.let { all.mailrules.inMailrulesPageWords(it) } ?: 0
        val effect = from.effect?.let { pairOfU64AndInMailSideEffect(it) } ?: 0
        FlatInMailMailContent.startInMailMailContent(to)
        FlatInMailMailContent.addRow(to, row)
        FlatInMailMailContent.addRowWords(to, rowWords)
        FlatInMailMailContent.addPage(to, page)
        FlatInMailMailContent.addWords(to, words)
        FlatInMailMailContent.addEffect(to, effect)
        return FlatInMailMailContent.endInMailMailContent(to)
    }

    fun inMailContent(from: ContentOfMail): Int = when (from) {
        is ContentOfMail.List -> {
            val list = inMailList(from.list)
            FlatInMailContent.startInMailContent(to)
            FlatInMailContent.addVariant(to, FlatInMailContentVariant.List)
            FlatInMailContent.addList(to, list)
            FlatInMailContent.endInMailContent(to)
        }
        is ContentOfMail.Pick -> {
            val pick = inMailPick(from.pick)
            FlatInMailContent.startInMailContent(to)
            FlatInMailContent.addVariant(to, FlatInMailContentVariant.Pick)
            FlatInMailContent.addPick(to, pick)
            FlatInMailContent.endInMailContent(to)
        }
        is ContentOfMail.Rule -> {
            val rule = inMailRule(from.rule)
            FlatInMailContent.startInMailContent(to)
            FlatInMailContent.addVariant(to, FlatInMailContentVariant.Rule)
            FlatInMailContent.addRule(to, rule)
            FlatInMailContent.endInMailContent(to)
        }
        is ContentOfMail.Unassign -> {
            val unassign = inMailUnassign(from.unassign)
            FlatInMailContent.startInMailContent(to)
            FlatInMailContent.addVariant(to, FlatInMailContentVariant.Unassign)
            FlatInMailContent.addUnassign(to, unassign)
            FlatInMailContent.endInMailContent(to)
        }
    }

    fun inMailList(from: ListOfMail): Int {
        val fonso = all.mailrules.inMailrulesFonso(from.fonso)
        val reading = all.mailrules.inMailrulesReading(from.reading)
        val limit = all.mailrules.inMailrulesLimit(from.limit)
        val rows = from.rows?.let { places(it, evenIfEmpty = true) { inMailAssignedRow(it) } } ?: 0
        val note = from.note?.let { all.mailrules.inMailrulesNote(it) } ?: 0
        val checkAgain = from.checkAgain?.let { inMailButton(it) } ?: 0
        val tryAgain = from.tryAgain?.let { inMailButton(it) } ?: 0
        val assign = inMailButton(from.assign)
        FlatInMailList.startInMailList(to)
        FlatInMailList.addFonso(to, fonso)
        FlatInMailList.addReading(to, reading)
        FlatInMailList.addLimit(to, limit)
        FlatInMailList.addRows(to, rows)
        FlatInMailList.addNote(to, note)
        from.full?.let { present { FlatInMailList.addFull(to, it) } }
        FlatInMailList.addCheckAgain(to, checkAgain)
        FlatInMailList.addTryAgain(to, tryAgain)
        FlatInMailList.addAssign(to, assign)
        return FlatInMailList.endInMailList(to)
    }

    fun inMailAssignedRow(from: AssignedRowOfMail): Int {
        val assignment = all.mailrules.inMailrulesAssignment(from.assignment)
        val open = inMailButton(from.open)
        val actions = places(from.actions) { inMailButton(it) }
        FlatInMailAssignedRow.startInMailAssignedRow(to)
        FlatInMailAssignedRow.addAssignment(to, assignment)
        FlatInMailAssignedRow.addOpen(to, open)
        FlatInMailAssignedRow.addActions(to, actions)
        return FlatInMailAssignedRow.endInMailAssignedRow(to)
    }

    fun inMailButton(from: ButtonOfMail): Int {
        FlatInMailButton.startInMailButton(to)
        FlatInMailButton.addKey(to, from.key)
        FlatInMailButton.addPress(to, from.press.ordinal)
        FlatInMailButton.addWorks(to, from.works)
        FlatInMailButton.addWaits(to, from.waits)
        FlatInMailButton.addChecks(to, from.checks)
        return FlatInMailButton.endInMailButton(to)
    }

    fun inMailPick(from: PickOfMail): Int {
        val fonso = all.mailrules.inMailrulesFonso(from.fonso)
        val query = text(from.query.text)
        val rows = places(from.rows) { inMailPickRow(it) }
        val notAnswering = places(from.notAnswering) { all.mailrules.inMailrulesComputer(it) }
        val mailClosed = places(from.mailClosed) { all.mailrules.inMailrulesComputer(it) }
        val notAllowed = places(from.notAllowed) { all.mailrules.inMailrulesComputer(it) }
        val incomplete = places(from.incomplete) { all.mailrules.inMailrulesComputer(it) }
        val twice = places(from.twice) { all.mailrules.inMailrulesTwice(it) }
        val connect = inMailButton(from.connect)
        val addThere = from.addThere?.let { all.mailrules.inMailrulesComputer(it) } ?: 0
        FlatInMailPick.startInMailPick(to)
        FlatInMailPick.addFonso(to, fonso)
        FlatInMailPick.addQuery(to, query)
        FlatInMailPick.addRows(to, rows)
        FlatInMailPick.addHasAny(to, from.hasAny)
        FlatInMailPick.addIsReading(to, from.isReading)
        FlatInMailPick.addIsHomeUnknown(to, from.isHomeUnknown)
        FlatInMailPick.addNotAnswering(to, notAnswering)
        FlatInMailPick.addMailClosed(to, mailClosed)
        FlatInMailPick.addNotAllowed(to, notAllowed)
        FlatInMailPick.addIncomplete(to, incomplete)
        FlatInMailPick.addTwice(to, twice)
        FlatInMailPick.addConnect(to, connect)
        FlatInMailPick.addAddThere(to, addThere)
        return FlatInMailPick.endInMailPick(to)
    }

    fun inMailPickRow(from: PickRowOfMail): Int {
        val mailbox = all.mailrules.inMailrulesMailbox(from.mailbox)
        val account = from.account?.let { text(it.text) } ?: 0
        val owner = from.owner?.let { all.mailrules.inMailrulesFonso(it) } ?: 0
        val whyNot = from.whyNot?.let { all.mailrules.inMailrulesWhyNot(it) } ?: 0
        FlatInMailPickRow.startInMailPickRow(to)
        FlatInMailPickRow.addKey(to, from.key)
        FlatInMailPickRow.addMailbox(to, mailbox)
        FlatInMailPickRow.addAccount(to, account)
        FlatInMailPickRow.addOwner(to, owner)
        FlatInMailPickRow.addWhyNot(to, whyNot)
        return FlatInMailPickRow.endInMailPickRow(to)
    }

    fun inMailRule(from: RuleOfMail): Int {
        val fonso = all.mailrules.inMailrulesFonso(from.fonso)
        val mailbox = all.mailrules.inMailrulesMailbox(from.mailbox)
        val key = from.key?.let { all.mailrules.inMailrulesRevision(it) } ?: 0
        val notCounted = from.notCounted?.let { all.mailrules.inMailrulesNotCounted(it) } ?: 0
        val movesFrom = from.movesFrom?.let { all.mailrules.inMailrulesFonso(it) } ?: 0
        val limit = from.limit?.let { all.mailrules.inMailrulesAccessLimit(it) } ?: 0
        val assignment = from.assignment?.let { all.mailrules.inMailrulesAssignment(it) } ?: 0
        val confirmation = all.mailrules.inMailrulesLimit(from.confirmation)
        val actions = places(from.actions) { inMailButton(it) }
        val itsFrom = from.from?.let { all.mailrules.inMailrulesFromField(it) } ?: 0
        val subject = from.subject?.let { all.mailrules.inMailrulesSubjectField(it) } ?: 0
        val missing = ordinals(from.missing) { it.ordinal }
        val rule = all.mailrules.inMailrulesRule(from.rule)
        val onlyWhileOpen = from.onlyWhileOpen?.let { all.mailrules.inMailrulesComputer(it) } ?: 0
        val alsoOn = places(from.alsoOn) { all.mailrules.inMailrulesComputer(it) }
        val note = from.note?.let { all.mailrules.inMailrulesNote(it) } ?: 0
        val checkAgain = from.checkAgain?.let { inMailButton(it) } ?: 0
        val whatCounts = inMailButton(from.whatCounts)
        val main = from.main?.let { inMailButton(it) } ?: 0
        val unassign = from.unassign?.let { inMailButton(it) } ?: 0
        FlatInMailRule.startInMailRule(to)
        FlatInMailRule.addFonso(to, fonso)
        FlatInMailRule.addMailbox(to, mailbox)
        FlatInMailRule.addKey(to, key)
        FlatInMailRule.addIsNew(to, from.isNew)
        FlatInMailRule.addNotCounted(to, notCounted)
        FlatInMailRule.addMovesFrom(to, movesFrom)
        FlatInMailRule.addLimit(to, limit)
        from.boxes?.let { present { FlatInMailRule.addBoxes(to, it) } }
        FlatInMailRule.addAssignment(to, assignment)
        FlatInMailRule.addConfirmation(to, confirmation)
        FlatInMailRule.addActions(to, actions)
        FlatInMailRule.addEdits(to, from.edits)
        FlatInMailRule.addFrom(to, itsFrom)
        FlatInMailRule.addSubject(to, subject)
        FlatInMailRule.addMissing(to, missing)
        FlatInMailRule.addRule(to, rule)
        FlatInMailRule.addOnlyWhileOpen(to, onlyWhileOpen)
        FlatInMailRule.addAlsoOn(to, alsoOn)
        FlatInMailRule.addIsWider(to, from.isWider)
        FlatInMailRule.addNote(to, note)
        FlatInMailRule.addCheckAgain(to, checkAgain)
        FlatInMailRule.addWhatCounts(to, whatCounts)
        FlatInMailRule.addMain(to, main)
        FlatInMailRule.addUnassign(to, unassign)
        return FlatInMailRule.endInMailRule(to)
    }

    fun inMailUnassign(from: UnassignOfMail): Int {
        val fonso = all.mailrules.inMailrulesFonso(from.fonso)
        val mailbox = all.mailrules.inMailrulesMailbox(from.mailbox)
        val hearsLater = from.hearsLater?.let { all.mailrules.inMailrulesComputer(it) } ?: 0
        val notCounted = from.notCounted?.let { all.mailrules.inMailrulesNotCounted(it) } ?: 0
        val note = from.note?.let { all.mailrules.inMailrulesNote(it) } ?: 0
        val checkAgain = from.checkAgain?.let { inMailButton(it) } ?: 0
        val unassign = from.unassign?.let { inMailButton(it) } ?: 0
        val cancel = inMailButton(from.cancel)
        FlatInMailUnassign.startInMailUnassign(to)
        FlatInMailUnassign.addFonso(to, fonso)
        FlatInMailUnassign.addMailbox(to, mailbox)
        FlatInMailUnassign.addHearsLater(to, hearsLater)
        FlatInMailUnassign.addNotCounted(to, notCounted)
        FlatInMailUnassign.addNote(to, note)
        FlatInMailUnassign.addCheckAgain(to, checkAgain)
        FlatInMailUnassign.addUnassign(to, unassign)
        FlatInMailUnassign.addCancel(to, cancel)
        return FlatInMailUnassign.endInMailUnassign(to)
    }

    fun inMailSideEffect(from: SideEffectOfMail): Int = when (from) {
        is SideEffectOfMail.Help -> {
            val paragraphs = places(from.paragraphs) { all.sentences.inSentencesSentence(it) }
            FlatInMailSideEffect.startInMailSideEffect(to)
            FlatInMailSideEffect.addVariant(to, FlatInMailSideEffectVariant.Help)
            FlatInMailSideEffect.addParagraphs(to, paragraphs)
            FlatInMailSideEffect.endInMailSideEffect(to)
        }
        is SideEffectOfMail.Gmail -> {
            val address = text(from.address.text)
            val url = text(from.url.text)
            FlatInMailSideEffect.startInMailSideEffect(to)
            FlatInMailSideEffect.addVariant(to, FlatInMailSideEffectVariant.Gmail)
            FlatInMailSideEffect.addAddress(to, address)
            FlatInMailSideEffect.addUrl(to, url)
            FlatInMailSideEffect.endInMailSideEffect(to)
        }
        is SideEffectOfMail.SignIns -> {
            val computer = text(from.computer.text)
            val credential = from.credential?.let { text(it.text) } ?: 0
            FlatInMailSideEffect.startInMailSideEffect(to)
            FlatInMailSideEffect.addVariant(to, FlatInMailSideEffectVariant.SignIns)
            FlatInMailSideEffect.addComputer(to, computer)
            FlatInMailSideEffect.addCredential(to, credential)
            FlatInMailSideEffect.endInMailSideEffect(to)
        }
    }

    private fun pairOfU64AndInMailSideEffect(from: Pair<Long, SideEffectOfMail>): Int {
        val second = inMailSideEffect(from.second)
        FlatPairOfU64AndInMailSideEffect.startPairOfU64AndInMailSideEffect(to)
        FlatPairOfU64AndInMailSideEffect.addFirst(to, from.first)
        FlatPairOfU64AndInMailSideEffect.addSecond(to, second)
        return FlatPairOfU64AndInMailSideEffect.endPairOfU64AndInMailSideEffect(to)
    }
}
