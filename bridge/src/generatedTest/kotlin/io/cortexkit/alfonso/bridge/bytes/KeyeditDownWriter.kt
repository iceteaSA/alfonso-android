// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InKeyeditBlocked as FlatInKeyeditBlocked
import io.cortexkit.alfonso.bridge.flat.InKeyeditBlockedVariant as FlatInKeyeditBlockedVariant
import io.cortexkit.alfonso.bridge.flat.InKeyeditButton as FlatInKeyeditButton
import io.cortexkit.alfonso.bridge.flat.InKeyeditCoverage as FlatInKeyeditCoverage
import io.cortexkit.alfonso.bridge.flat.InKeyeditField as FlatInKeyeditField
import io.cortexkit.alfonso.bridge.flat.InKeyeditFieldTrouble as FlatInKeyeditFieldTrouble
import io.cortexkit.alfonso.bridge.flat.InKeyeditFieldTroubleVariant as FlatInKeyeditFieldTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InKeyeditLabels as FlatInKeyeditLabels
import io.cortexkit.alfonso.bridge.flat.InKeyeditPage as FlatInKeyeditPage
import io.cortexkit.alfonso.bridge.keyedit.Blocked as BlockedOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Button as ButtonOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Coverage as CoverageOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Field as FieldOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.FieldTrouble as FieldTroubleOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Labels as LabelsOfKeyedit
import io.cortexkit.alfonso.bridge.keyedit.Page as PageOfKeyedit

/** Each function puts one value into the buffer and returns its place there. */
internal class KeyeditDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inKeyeditPage(from: PageOfKeyedit): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val labels = inKeyeditLabels(from.labels)
        val websites = places(from.websites) { inKeyeditField(it) }
        val currentWebsites = from.currentWebsites?.let { places(it, evenIfEmpty = true) { text(it) } } ?: 0
        val websiteHints = places(from.websiteHints) { all.sentences.inSentencesSentence(it) }
        val saveWebsites = inKeyeditButton(from.saveWebsites)
        val newValue = all.sentences.inSentencesSentence(from.newValue)
        val replaceTitle = all.sentences.inSentencesSentence(from.replaceTitle)
        val replacementGoes = all.sentences.inSentencesSentence(from.replacementGoes)
        val replacementKeeps = from.replacementKeeps?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val keyProblem = from.keyProblem?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val replaceKey = inKeyeditButton(from.replaceKey)
        val awaits = from.awaits?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val behind = from.behind?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val coverage = places(from.coverage) { inKeyeditCoverage(it) }
        val missing = from.missing?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInKeyeditPage.startInKeyeditPage(to)
        from.kind?.let { present { FlatInKeyeditPage.addKind(to, it.ordinal) } }
        FlatInKeyeditPage.addTitle(to, title)
        FlatInKeyeditPage.addLabels(to, labels)
        FlatInKeyeditPage.addOfferEdit(to, from.offerEdit)
        FlatInKeyeditPage.addOfferReplace(to, from.offerReplace)
        FlatInKeyeditPage.addWebsites(to, websites)
        FlatInKeyeditPage.addCanAdd(to, from.canAdd)
        FlatInKeyeditPage.addCanRemove(to, from.canRemove)
        FlatInKeyeditPage.addCanType(to, from.canType)
        FlatInKeyeditPage.addCurrentWebsites(to, currentWebsites)
        FlatInKeyeditPage.addWebsiteHints(to, websiteHints)
        FlatInKeyeditPage.addSaveWebsites(to, saveWebsites)
        FlatInKeyeditPage.addReplaceOpen(to, from.replaceOpen)
        FlatInKeyeditPage.addNewValue(to, newValue)
        FlatInKeyeditPage.addReplaceTitle(to, replaceTitle)
        FlatInKeyeditPage.addReplacementGoes(to, replacementGoes)
        FlatInKeyeditPage.addReplacementKeeps(to, replacementKeeps)
        FlatInKeyeditPage.addKeyProblem(to, keyProblem)
        FlatInKeyeditPage.addReplaceKey(to, replaceKey)
        FlatInKeyeditPage.addAwaits(to, awaits)
        FlatInKeyeditPage.addBehind(to, behind)
        FlatInKeyeditPage.addCoverage(to, coverage)
        FlatInKeyeditPage.addMissing(to, missing)
        FlatInKeyeditPage.addClosed(to, from.closed)
        return FlatInKeyeditPage.endInKeyeditPage(to)
    }

    fun inKeyeditLabels(from: LabelsOfKeyedit): Int {
        val edit = all.sentences.inSentencesSentence(from.edit)
        val websites = all.sentences.inSentencesSentence(from.websites)
        val key = all.sentences.inSentencesSentence(from.key)
        val add = all.sentences.inSentencesSentence(from.add)
        val remove = all.sentences.inSentencesSentence(from.remove)
        val cancel = all.sentences.inSentencesSentence(from.cancel)
        val saveWebsites = all.sentences.inSentencesSentence(from.saveWebsites)
        val replace = all.sentences.inSentencesSentence(from.replace)
        val replaceKey = all.sentences.inSentencesSentence(from.replaceKey)
        val saved = all.sentences.inSentencesSentence(from.saved)
        val neverShown = all.sentences.inSentencesSentence(from.neverShown)
        val currentWebsites = all.sentences.inSentencesSentence(from.currentWebsites)
        FlatInKeyeditLabels.startInKeyeditLabels(to)
        FlatInKeyeditLabels.addEdit(to, edit)
        FlatInKeyeditLabels.addWebsites(to, websites)
        FlatInKeyeditLabels.addKey(to, key)
        FlatInKeyeditLabels.addAdd(to, add)
        FlatInKeyeditLabels.addRemove(to, remove)
        FlatInKeyeditLabels.addCancel(to, cancel)
        FlatInKeyeditLabels.addSaveWebsites(to, saveWebsites)
        FlatInKeyeditLabels.addReplace(to, replace)
        FlatInKeyeditLabels.addReplaceKey(to, replaceKey)
        FlatInKeyeditLabels.addSaved(to, saved)
        FlatInKeyeditLabels.addNeverShown(to, neverShown)
        FlatInKeyeditLabels.addCurrentWebsites(to, currentWebsites)
        return FlatInKeyeditLabels.endInKeyeditLabels(to)
    }

    fun inKeyeditField(from: FieldOfKeyedit): Int {
        val text = text(from.text)
        val trouble = from.trouble?.let { inKeyeditFieldTrouble(it) } ?: 0
        FlatInKeyeditField.startInKeyeditField(to)
        FlatInKeyeditField.addText(to, text)
        FlatInKeyeditField.addTrouble(to, trouble)
        return FlatInKeyeditField.endInKeyeditField(to)
    }

    fun inKeyeditFieldTrouble(from: FieldTroubleOfKeyedit): Int = when (from) {
        FieldTroubleOfKeyedit.Empty -> {
            FlatInKeyeditFieldTrouble.startInKeyeditFieldTrouble(to)
            FlatInKeyeditFieldTrouble.addVariant(to, FlatInKeyeditFieldTroubleVariant.Empty)
            FlatInKeyeditFieldTrouble.endInKeyeditFieldTrouble(to)
        }
        is FieldTroubleOfKeyedit.Address -> {
            FlatInKeyeditFieldTrouble.startInKeyeditFieldTrouble(to)
            FlatInKeyeditFieldTrouble.addVariant(to, FlatInKeyeditFieldTroubleVariant.Address)
            FlatInKeyeditFieldTrouble.addAddressTrouble(to, from.addressTrouble.ordinal)
            FlatInKeyeditFieldTrouble.endInKeyeditFieldTrouble(to)
        }
    }

    fun inKeyeditButton(from: ButtonOfKeyedit): Int {
        val blocked = from.blocked?.let { inKeyeditBlocked(it) } ?: 0
        val why = from.why?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val lines = places(from.lines) { all.sentences.inSentencesSentence(it) }
        FlatInKeyeditButton.startInKeyeditButton(to)
        FlatInKeyeditButton.addBlocked(to, blocked)
        FlatInKeyeditButton.addUnderWay(to, from.underWay)
        FlatInKeyeditButton.addLastTry(to, from.lastTry.ordinal)
        FlatInKeyeditButton.addWhy(to, why)
        FlatInKeyeditButton.addLines(to, lines)
        return FlatInKeyeditButton.endInKeyeditButton(to)
    }

    fun inKeyeditBlocked(from: BlockedOfKeyedit): Int = when (from) {
        BlockedOfKeyedit.NothingChanged -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.NothingChanged)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.SomethingWrong -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.SomethingWrong)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.TheOtherIsUnderWay -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.TheOtherIsUnderWay)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.UnderWay -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.UnderWay)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.NoConnection -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.NoConnection)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        is BlockedOfKeyedit.NoChangesHere -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.NoChangesHere)
            FlatInKeyeditBlocked.addNoChanges(to, from.noChanges.ordinal)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.WaitsForAnotherComputer -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.WaitsForAnotherComputer)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.DifferentVersions -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.DifferentVersions)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.NotEditable -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.NotEditable)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.Gone -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.Gone)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.Reading -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.Reading)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.NotOpen -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.NotOpen)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
        BlockedOfKeyedit.Ended -> {
            FlatInKeyeditBlocked.startInKeyeditBlocked(to)
            FlatInKeyeditBlocked.addVariant(to, FlatInKeyeditBlockedVariant.Ended)
            FlatInKeyeditBlocked.endInKeyeditBlocked(to)
        }
    }

    fun inKeyeditCoverage(from: CoverageOfKeyedit): Int {
        val permission = text(from.permission)
        val websites = places(from.websites) { text(it) }
        FlatInKeyeditCoverage.startInKeyeditCoverage(to)
        FlatInKeyeditCoverage.addPermission(to, permission)
        FlatInKeyeditCoverage.addWebsites(to, websites)
        return FlatInKeyeditCoverage.endInKeyeditCoverage(to)
    }
}
