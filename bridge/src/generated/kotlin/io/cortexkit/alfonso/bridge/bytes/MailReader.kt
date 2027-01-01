// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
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
import io.cortexkit.alfonso.bridge.flat.InMailrulesAccessLimit as FlatInMailrulesAccessLimit
import io.cortexkit.alfonso.bridge.flat.InMailrulesAssignment as FlatInMailrulesAssignment
import io.cortexkit.alfonso.bridge.flat.InMailrulesComputer as FlatInMailrulesComputer
import io.cortexkit.alfonso.bridge.flat.InMailrulesFonso as FlatInMailrulesFonso
import io.cortexkit.alfonso.bridge.flat.InMailrulesFromField as FlatInMailrulesFromField
import io.cortexkit.alfonso.bridge.flat.InMailrulesLimit as FlatInMailrulesLimit
import io.cortexkit.alfonso.bridge.flat.InMailrulesMailbox as FlatInMailrulesMailbox
import io.cortexkit.alfonso.bridge.flat.InMailrulesNotCounted as FlatInMailrulesNotCounted
import io.cortexkit.alfonso.bridge.flat.InMailrulesNote as FlatInMailrulesNote
import io.cortexkit.alfonso.bridge.flat.InMailrulesPageWords as FlatInMailrulesPageWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesReading as FlatInMailrulesReading
import io.cortexkit.alfonso.bridge.flat.InMailrulesRevision as FlatInMailrulesRevision
import io.cortexkit.alfonso.bridge.flat.InMailrulesRow as FlatInMailrulesRow
import io.cortexkit.alfonso.bridge.flat.InMailrulesRowWords as FlatInMailrulesRowWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesRule as FlatInMailrulesRule
import io.cortexkit.alfonso.bridge.flat.InMailrulesSubjectField as FlatInMailrulesSubjectField
import io.cortexkit.alfonso.bridge.flat.InMailrulesTwice as FlatInMailrulesTwice
import io.cortexkit.alfonso.bridge.flat.InMailrulesWhyNot as FlatInMailrulesWhyNot
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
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
import io.cortexkit.alfonso.bridge.mailrules.Private as PrivateOfMailrules

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class MailReader(private val all: DownReader) {
    private val inMailAssignedRowActions = FlatInMailButton()
    private val inMailAssignedRowAssignment = FlatInMailrulesAssignment()
    private val inMailAssignedRowOpen = FlatInMailButton()
    private val inMailContentListList = FlatInMailList()
    private val inMailContentPickPick = FlatInMailPick()
    private val inMailContentRuleRule = FlatInMailRule()
    private val inMailContentUnassignUnassign = FlatInMailUnassign()
    private val inMailListAssign = FlatInMailButton()
    private val inMailListCheckAgain = FlatInMailButton()
    private val inMailListFonso = FlatInMailrulesFonso()
    private val inMailListLimit = FlatInMailrulesLimit()
    private val inMailListNote = FlatInMailrulesNote()
    private val inMailListReading = FlatInMailrulesReading()
    private val inMailListRows = FlatInMailAssignedRow()
    private val inMailListTryAgain = FlatInMailButton()
    private val inMailMailContentEffect = FlatPairOfU64AndInMailSideEffect()
    private val inMailMailContentPage = FlatInMailContent()
    private val inMailMailContentRow = FlatInMailrulesRow()
    private val inMailMailContentRowWords = FlatInMailrulesRowWords()
    private val inMailMailContentWords = FlatInMailrulesPageWords()
    private val inMailPickAddThere = FlatInMailrulesComputer()
    private val inMailPickConnect = FlatInMailButton()
    private val inMailPickFonso = FlatInMailrulesFonso()
    private val inMailPickIncomplete = FlatInMailrulesComputer()
    private val inMailPickMailClosed = FlatInMailrulesComputer()
    private val inMailPickNotAllowed = FlatInMailrulesComputer()
    private val inMailPickNotAnswering = FlatInMailrulesComputer()
    private val inMailPickRowMailbox = FlatInMailrulesMailbox()
    private val inMailPickRowOwner = FlatInMailrulesFonso()
    private val inMailPickRowWhyNot = FlatInMailrulesWhyNot()
    private val inMailPickRows = FlatInMailPickRow()
    private val inMailPickTwice = FlatInMailrulesTwice()
    private val inMailRuleActions = FlatInMailButton()
    private val inMailRuleAlsoOn = FlatInMailrulesComputer()
    private val inMailRuleAssignment = FlatInMailrulesAssignment()
    private val inMailRuleCheckAgain = FlatInMailButton()
    private val inMailRuleConfirmation = FlatInMailrulesLimit()
    private val inMailRuleFonso = FlatInMailrulesFonso()
    private val inMailRuleFrom = FlatInMailrulesFromField()
    private val inMailRuleKey = FlatInMailrulesRevision()
    private val inMailRuleLimit = FlatInMailrulesAccessLimit()
    private val inMailRuleMailbox = FlatInMailrulesMailbox()
    private val inMailRuleMain = FlatInMailButton()
    private val inMailRuleMovesFrom = FlatInMailrulesFonso()
    private val inMailRuleNotCounted = FlatInMailrulesNotCounted()
    private val inMailRuleNote = FlatInMailrulesNote()
    private val inMailRuleOnlyWhileOpen = FlatInMailrulesComputer()
    private val inMailRuleRule = FlatInMailrulesRule()
    private val inMailRuleSubject = FlatInMailrulesSubjectField()
    private val inMailRuleUnassign = FlatInMailButton()
    private val inMailRuleWhatCounts = FlatInMailButton()
    private val inMailSideEffectHelpParagraphs = FlatInSentencesSentence()
    private val inMailUnassignCancel = FlatInMailButton()
    private val inMailUnassignCheckAgain = FlatInMailButton()
    private val inMailUnassignFonso = FlatInMailrulesFonso()
    private val inMailUnassignHearsLater = FlatInMailrulesComputer()
    private val inMailUnassignMailbox = FlatInMailrulesMailbox()
    private val inMailUnassignNotCounted = FlatInMailrulesNotCounted()
    private val inMailUnassignNote = FlatInMailrulesNote()
    private val inMailUnassignUnassign = FlatInMailButton()
    private val pairOfU64AndInMailSideEffectSecond = FlatInMailSideEffect()

    fun inMailMailContent(from: FlatInMailMailContent, last: MailContentOfMail? = null): MailContentOfMail = MailContentOfMail(
        row = all.mailrules.inMailrulesRow(from.row(inMailMailContentRow)),
        rowWords = all.mailrules.inMailrulesRowWords(from.rowWords(inMailMailContentRowWords)),
        page = if (from.pageSame()) before(last).page else from.page(inMailMailContentPage)?.let { inMailContent(it) },
        words = if (from.wordsSame()) before(last).words else from.words(inMailMailContentWords)?.let { all.mailrules.inMailrulesPageWords(it) },
        effect = from.effect(inMailMailContentEffect)?.let { pairOfU64AndInMailSideEffect(it) },
    )

    fun inMailContent(from: FlatInMailContent): ContentOfMail = when (val variant = from.variant()) {
        FlatInMailContentVariant.List -> ContentOfMail.List(list = inMailList(from.list(inMailContentListList)))
        FlatInMailContentVariant.Pick -> ContentOfMail.Pick(pick = inMailPick(from.pick(inMailContentPickPick)))
        FlatInMailContentVariant.Rule -> ContentOfMail.Rule(rule = inMailRule(from.rule(inMailContentRuleRule)))
        FlatInMailContentVariant.Unassign -> ContentOfMail.Unassign(
            unassign = inMailUnassign(from.unassign(inMailContentUnassignUnassign)),
        )
        else -> throw BadBytes("ContentOfMail $variant")
    }

    fun inMailList(from: FlatInMailList): ListOfMail = ListOfMail(
        fonso = all.mailrules.inMailrulesFonso(from.fonso(inMailListFonso)),
        reading = all.mailrules.inMailrulesReading(from.reading(inMailListReading)),
        limit = all.mailrules.inMailrulesLimit(from.limit(inMailListLimit)),
        rows = if (from.rowsVector() == null) null else list(from.rowsLength()) { inMailAssignedRow(from.rows(inMailListRows, it)) },
        note = from.note(inMailListNote)?.let { all.mailrules.inMailrulesNote(it) },
        full = if (from.hasFull()) from.full() else null,
        checkAgain = from.checkAgain(inMailListCheckAgain)?.let { inMailButton(it) },
        tryAgain = from.tryAgain(inMailListTryAgain)?.let { inMailButton(it) },
        assign = inMailButton(from.assign(inMailListAssign)),
    )

    fun inMailAssignedRow(from: FlatInMailAssignedRow): AssignedRowOfMail = AssignedRowOfMail(
        assignment = all.mailrules.inMailrulesAssignment(from.assignment(inMailAssignedRowAssignment)),
        open = inMailButton(from.open(inMailAssignedRowOpen)),
        actions = list(from.actionsLength()) { inMailButton(from.actions(inMailAssignedRowActions, it)) },
    )

    fun inMailButton(from: FlatInMailButton): ButtonOfMail = ButtonOfMail(
        key = from.key(),
        press = all.mailrules.inMailrulesPress(from.press()),
        works = from.works(),
        waits = from.waits(),
        checks = from.checks(),
    )

    fun inMailPick(from: FlatInMailPick): PickOfMail = PickOfMail(
        fonso = all.mailrules.inMailrulesFonso(from.fonso(inMailPickFonso)),
        query = PrivateOfMailrules(from.query()),
        rows = list(from.rowsLength()) { inMailPickRow(from.rows(inMailPickRows, it)) },
        hasAny = from.hasAny(),
        isReading = from.isReading(),
        isHomeUnknown = from.isHomeUnknown(),
        notAnswering = list(from.notAnsweringLength()) { all.mailrules.inMailrulesComputer(from.notAnswering(inMailPickNotAnswering, it)) },
        mailClosed = list(from.mailClosedLength()) { all.mailrules.inMailrulesComputer(from.mailClosed(inMailPickMailClosed, it)) },
        notAllowed = list(from.notAllowedLength()) { all.mailrules.inMailrulesComputer(from.notAllowed(inMailPickNotAllowed, it)) },
        incomplete = list(from.incompleteLength()) { all.mailrules.inMailrulesComputer(from.incomplete(inMailPickIncomplete, it)) },
        twice = list(from.twiceLength()) { all.mailrules.inMailrulesTwice(from.twice(inMailPickTwice, it)) },
        connect = inMailButton(from.connect(inMailPickConnect)),
        addThere = from.addThere(inMailPickAddThere)?.let { all.mailrules.inMailrulesComputer(it) },
    )

    fun inMailPickRow(from: FlatInMailPickRow): PickRowOfMail = PickRowOfMail(
        key = from.key(),
        mailbox = all.mailrules.inMailrulesMailbox(from.mailbox(inMailPickRowMailbox)),
        account = from.account()?.let { PrivateOfMailrules(it) },
        owner = from.owner(inMailPickRowOwner)?.let { all.mailrules.inMailrulesFonso(it) },
        whyNot = from.whyNot(inMailPickRowWhyNot)?.let { all.mailrules.inMailrulesWhyNot(it) },
    )

    fun inMailRule(from: FlatInMailRule): RuleOfMail = RuleOfMail(
        fonso = all.mailrules.inMailrulesFonso(from.fonso(inMailRuleFonso)),
        mailbox = all.mailrules.inMailrulesMailbox(from.mailbox(inMailRuleMailbox)),
        key = from.key(inMailRuleKey)?.let { all.mailrules.inMailrulesRevision(it) },
        isNew = from.isNew(),
        notCounted = from.notCounted(inMailRuleNotCounted)?.let { all.mailrules.inMailrulesNotCounted(it) },
        movesFrom = from.movesFrom(inMailRuleMovesFrom)?.let { all.mailrules.inMailrulesFonso(it) },
        limit = from.limit(inMailRuleLimit)?.let { all.mailrules.inMailrulesAccessLimit(it) },
        boxes = if (from.hasBoxes()) from.boxes() else null,
        assignment = from.assignment(inMailRuleAssignment)?.let { all.mailrules.inMailrulesAssignment(it) },
        confirmation = all.mailrules.inMailrulesLimit(from.confirmation(inMailRuleConfirmation)),
        actions = list(from.actionsLength()) { inMailButton(from.actions(inMailRuleActions, it)) },
        edits = from.edits(),
        from = from.from(inMailRuleFrom)?.let { all.mailrules.inMailrulesFromField(it) },
        subject = from.subject(inMailRuleSubject)?.let { all.mailrules.inMailrulesSubjectField(it) },
        missing = list(from.missingLength()) { all.mailrules.inMailrulesField(from.missing(it)) },
        rule = all.mailrules.inMailrulesRule(from.rule(inMailRuleRule)),
        onlyWhileOpen = from.onlyWhileOpen(inMailRuleOnlyWhileOpen)?.let { all.mailrules.inMailrulesComputer(it) },
        alsoOn = list(from.alsoOnLength()) { all.mailrules.inMailrulesComputer(from.alsoOn(inMailRuleAlsoOn, it)) },
        isWider = from.isWider(),
        note = from.note(inMailRuleNote)?.let { all.mailrules.inMailrulesNote(it) },
        checkAgain = from.checkAgain(inMailRuleCheckAgain)?.let { inMailButton(it) },
        whatCounts = inMailButton(from.whatCounts(inMailRuleWhatCounts)),
        main = from.main(inMailRuleMain)?.let { inMailButton(it) },
        unassign = from.unassign(inMailRuleUnassign)?.let { inMailButton(it) },
    )

    fun inMailUnassign(from: FlatInMailUnassign): UnassignOfMail = UnassignOfMail(
        fonso = all.mailrules.inMailrulesFonso(from.fonso(inMailUnassignFonso)),
        mailbox = all.mailrules.inMailrulesMailbox(from.mailbox(inMailUnassignMailbox)),
        hearsLater = from.hearsLater(inMailUnassignHearsLater)?.let { all.mailrules.inMailrulesComputer(it) },
        notCounted = from.notCounted(inMailUnassignNotCounted)?.let { all.mailrules.inMailrulesNotCounted(it) },
        note = from.note(inMailUnassignNote)?.let { all.mailrules.inMailrulesNote(it) },
        checkAgain = from.checkAgain(inMailUnassignCheckAgain)?.let { inMailButton(it) },
        unassign = from.unassign(inMailUnassignUnassign)?.let { inMailButton(it) },
        cancel = inMailButton(from.cancel(inMailUnassignCancel)),
    )

    fun inMailSideEffect(from: FlatInMailSideEffect): SideEffectOfMail = when (val variant = from.variant()) {
        FlatInMailSideEffectVariant.Help -> SideEffectOfMail.Help(
            paragraphs = list(from.paragraphsLength()) { all.sentences.inSentencesSentence(from.paragraphs(inMailSideEffectHelpParagraphs, it)) },
        )
        FlatInMailSideEffectVariant.Gmail -> SideEffectOfMail.Gmail(
            address = PrivateOfMailrules(from.address()),
            url = PrivateOfMailrules(from.url()),
        )
        FlatInMailSideEffectVariant.SignIns -> SideEffectOfMail.SignIns(
            computer = ComputerKey(from.computer()),
            credential = from.credential()?.let { PrivateOfMailrules(it) },
        )
        else -> throw BadBytes("SideEffectOfMail $variant")
    }

    private fun pairOfU64AndInMailSideEffect(from: FlatPairOfU64AndInMailSideEffect) = Pair(from.first(), inMailSideEffect(from.second(pairOfU64AndInMailSideEffectSecond)))
}
