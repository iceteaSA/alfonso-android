// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InKeyeditBlocked as FlatInKeyeditBlocked
import io.cortexkit.alfonso.bridge.flat.InKeyeditBlockedVariant as FlatInKeyeditBlockedVariant
import io.cortexkit.alfonso.bridge.flat.InKeyeditButton as FlatInKeyeditButton
import io.cortexkit.alfonso.bridge.flat.InKeyeditCoverage as FlatInKeyeditCoverage
import io.cortexkit.alfonso.bridge.flat.InKeyeditField as FlatInKeyeditField
import io.cortexkit.alfonso.bridge.flat.InKeyeditFieldTrouble as FlatInKeyeditFieldTrouble
import io.cortexkit.alfonso.bridge.flat.InKeyeditFieldTroubleVariant as FlatInKeyeditFieldTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InKeyeditLabels as FlatInKeyeditLabels
import io.cortexkit.alfonso.bridge.flat.InKeyeditPage as FlatInKeyeditPage
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.keyedit.AddressTrouble as AddressTroubleOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Blocked as BlockedOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Button as ButtonOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Coverage as CoverageOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Field as FieldOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.FieldTrouble as FieldTroubleOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Kind as KindOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Labels as LabelsOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.NoChanges as NoChangesOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Page as PageOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Said as SaidOfKeyedit

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class KeyeditReader(private val all: DownReader) {
    private val inKeyeditButtonBlocked = FlatInKeyeditBlocked()
    private val inKeyeditButtonLines = FlatInSentencesSentence()
    private val inKeyeditButtonWhy = FlatInSentencesSentence()
    private val inKeyeditFieldTrouble = FlatInKeyeditFieldTrouble()
    private val inKeyeditLabelsAdd = FlatInSentencesSentence()
    private val inKeyeditLabelsCancel = FlatInSentencesSentence()
    private val inKeyeditLabelsCurrentWebsites = FlatInSentencesSentence()
    private val inKeyeditLabelsEdit = FlatInSentencesSentence()
    private val inKeyeditLabelsKey = FlatInSentencesSentence()
    private val inKeyeditLabelsNeverShown = FlatInSentencesSentence()
    private val inKeyeditLabelsRemove = FlatInSentencesSentence()
    private val inKeyeditLabelsReplace = FlatInSentencesSentence()
    private val inKeyeditLabelsReplaceKey = FlatInSentencesSentence()
    private val inKeyeditLabelsSaveWebsites = FlatInSentencesSentence()
    private val inKeyeditLabelsSaved = FlatInSentencesSentence()
    private val inKeyeditLabelsWebsites = FlatInSentencesSentence()
    private val inKeyeditPageAwaits = FlatInSentencesSentence()
    private val inKeyeditPageBehind = FlatInSentencesSentence()
    private val inKeyeditPageCoverage = FlatInKeyeditCoverage()
    private val inKeyeditPageKeyProblem = FlatInSentencesSentence()
    private val inKeyeditPageLabels = FlatInKeyeditLabels()
    private val inKeyeditPageMissing = FlatInSentencesSentence()
    private val inKeyeditPageNewValue = FlatInSentencesSentence()
    private val inKeyeditPageReplaceKey = FlatInKeyeditButton()
    private val inKeyeditPageReplaceTitle = FlatInSentencesSentence()
    private val inKeyeditPageReplacementGoes = FlatInSentencesSentence()
    private val inKeyeditPageReplacementKeeps = FlatInSentencesSentence()
    private val inKeyeditPageSaveWebsites = FlatInKeyeditButton()
    private val inKeyeditPageTitle = FlatInSentencesSentence()
    private val inKeyeditPageWebsiteHints = FlatInSentencesSentence()
    private val inKeyeditPageWebsites = FlatInKeyeditField()

    fun inKeyeditPage(from: FlatInKeyeditPage): PageOfKeyedit = PageOfKeyedit(
        kind = if (from.hasKind()) inKeyeditKind(from.kind()) else null,
        title = all.sentences.inSentencesSentence(from.title(inKeyeditPageTitle)),
        labels = inKeyeditLabels(from.labels(inKeyeditPageLabels)),
        offerEdit = from.offerEdit(),
        offerReplace = from.offerReplace(),
        websites = list(from.websitesLength()) { inKeyeditField(from.websites(inKeyeditPageWebsites, it)) },
        canAdd = from.canAdd(),
        canRemove = from.canRemove(),
        canType = from.canType(),
        currentWebsites = if (from.currentWebsitesVector() == null) null else list(from.currentWebsitesLength()) { from.currentWebsites(it) },
        websiteHints = list(from.websiteHintsLength()) { all.sentences.inSentencesSentence(from.websiteHints(inKeyeditPageWebsiteHints, it)) },
        saveWebsites = inKeyeditButton(from.saveWebsites(inKeyeditPageSaveWebsites)),
        replaceOpen = from.replaceOpen(),
        newValue = all.sentences.inSentencesSentence(from.newValue(inKeyeditPageNewValue)),
        replaceTitle = all.sentences.inSentencesSentence(from.replaceTitle(inKeyeditPageReplaceTitle)),
        replacementGoes = all.sentences.inSentencesSentence(from.replacementGoes(inKeyeditPageReplacementGoes)),
        replacementKeeps = from.replacementKeeps(inKeyeditPageReplacementKeeps)?.let { all.sentences.inSentencesSentence(it) },
        keyProblem = from.keyProblem(inKeyeditPageKeyProblem)?.let { all.sentences.inSentencesSentence(it) },
        replaceKey = inKeyeditButton(from.replaceKey(inKeyeditPageReplaceKey)),
        awaits = from.awaits(inKeyeditPageAwaits)?.let { all.sentences.inSentencesSentence(it) },
        behind = from.behind(inKeyeditPageBehind)?.let { all.sentences.inSentencesSentence(it) },
        coverage = list(from.coverageLength()) { inKeyeditCoverage(from.coverage(inKeyeditPageCoverage, it)) },
        missing = from.missing(inKeyeditPageMissing)?.let { all.sentences.inSentencesSentence(it) },
        closed = from.closed(),
    )

    fun inKeyeditKind(number: Int): KindOfKeyedit = KindOfKeyedit.entries[number]

    fun inKeyeditLabels(from: FlatInKeyeditLabels): LabelsOfKeyedit = LabelsOfKeyedit(
        edit = all.sentences.inSentencesSentence(from.edit(inKeyeditLabelsEdit)),
        websites = all.sentences.inSentencesSentence(from.websites(inKeyeditLabelsWebsites)),
        key = all.sentences.inSentencesSentence(from.key(inKeyeditLabelsKey)),
        add = all.sentences.inSentencesSentence(from.add(inKeyeditLabelsAdd)),
        remove = all.sentences.inSentencesSentence(from.remove(inKeyeditLabelsRemove)),
        cancel = all.sentences.inSentencesSentence(from.cancel(inKeyeditLabelsCancel)),
        saveWebsites = all.sentences.inSentencesSentence(from.saveWebsites(inKeyeditLabelsSaveWebsites)),
        replace = all.sentences.inSentencesSentence(from.replace(inKeyeditLabelsReplace)),
        replaceKey = all.sentences.inSentencesSentence(from.replaceKey(inKeyeditLabelsReplaceKey)),
        saved = all.sentences.inSentencesSentence(from.saved(inKeyeditLabelsSaved)),
        neverShown = all.sentences.inSentencesSentence(from.neverShown(inKeyeditLabelsNeverShown)),
        currentWebsites = all.sentences.inSentencesSentence(from.currentWebsites(inKeyeditLabelsCurrentWebsites)),
    )

    fun inKeyeditField(from: FlatInKeyeditField): FieldOfKeyedit = FieldOfKeyedit(
        text = from.text(),
        trouble = from.trouble(inKeyeditFieldTrouble)?.let { inKeyeditFieldTrouble(it) },
    )

    fun inKeyeditFieldTrouble(from: FlatInKeyeditFieldTrouble): FieldTroubleOfKeyedit = when (val variant = from.variant()) {
        FlatInKeyeditFieldTroubleVariant.Empty -> FieldTroubleOfKeyedit.Empty
        FlatInKeyeditFieldTroubleVariant.Address -> FieldTroubleOfKeyedit.Address(addressTrouble = inKeyeditAddressTrouble(from.addressTrouble()))
        else -> throw BadBytes("FieldTroubleOfKeyedit $variant")
    }

    fun inKeyeditAddressTrouble(number: Int): AddressTroubleOfKeyedit = AddressTroubleOfKeyedit.entries[number]

    fun inKeyeditButton(from: FlatInKeyeditButton): ButtonOfKeyedit = ButtonOfKeyedit(
        blocked = from.blocked(inKeyeditButtonBlocked)?.let { inKeyeditBlocked(it) },
        underWay = from.underWay(),
        lastTry = inKeyeditSaid(from.lastTry()),
        why = from.why(inKeyeditButtonWhy)?.let { all.sentences.inSentencesSentence(it) },
        lines = list(from.linesLength()) { all.sentences.inSentencesSentence(from.lines(inKeyeditButtonLines, it)) },
    )

    fun inKeyeditBlocked(from: FlatInKeyeditBlocked): BlockedOfKeyedit = when (val variant = from.variant()) {
        FlatInKeyeditBlockedVariant.NothingChanged -> BlockedOfKeyedit.NothingChanged
        FlatInKeyeditBlockedVariant.SomethingWrong -> BlockedOfKeyedit.SomethingWrong
        FlatInKeyeditBlockedVariant.TheOtherIsUnderWay -> BlockedOfKeyedit.TheOtherIsUnderWay
        FlatInKeyeditBlockedVariant.UnderWay -> BlockedOfKeyedit.UnderWay
        FlatInKeyeditBlockedVariant.NoConnection -> BlockedOfKeyedit.NoConnection
        FlatInKeyeditBlockedVariant.NoChangesHere -> BlockedOfKeyedit.NoChangesHere(noChanges = inKeyeditNoChanges(from.noChanges()))
        FlatInKeyeditBlockedVariant.WaitsForAnotherComputer -> BlockedOfKeyedit.WaitsForAnotherComputer
        FlatInKeyeditBlockedVariant.DifferentVersions -> BlockedOfKeyedit.DifferentVersions
        FlatInKeyeditBlockedVariant.NotEditable -> BlockedOfKeyedit.NotEditable
        FlatInKeyeditBlockedVariant.Gone -> BlockedOfKeyedit.Gone
        FlatInKeyeditBlockedVariant.Reading -> BlockedOfKeyedit.Reading
        FlatInKeyeditBlockedVariant.NotOpen -> BlockedOfKeyedit.NotOpen
        FlatInKeyeditBlockedVariant.Ended -> BlockedOfKeyedit.Ended
        else -> throw BadBytes("BlockedOfKeyedit $variant")
    }

    fun inKeyeditNoChanges(number: Int): NoChangesOfKeyedit = NoChangesOfKeyedit.entries[number]

    fun inKeyeditSaid(number: Int): SaidOfKeyedit = SaidOfKeyedit.entries[number]

    fun inKeyeditCoverage(from: FlatInKeyeditCoverage): CoverageOfKeyedit = CoverageOfKeyedit(
        permission = from.permission(),
        websites = list(from.websitesLength()) { from.websites(it) },
    )
}
