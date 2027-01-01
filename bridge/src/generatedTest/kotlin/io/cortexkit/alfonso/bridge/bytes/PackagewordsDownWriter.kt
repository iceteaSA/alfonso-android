// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InPackagewordsAccessSays as FlatInPackagewordsAccessSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsButtonSays as FlatInPackagewordsButtonSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsButtonSaysVariant as FlatInPackagewordsButtonSaysVariant
import io.cortexkit.alfonso.bridge.flat.InPackagewordsBy as FlatInPackagewordsBy
import io.cortexkit.alfonso.bridge.flat.InPackagewordsCatalogPackageSays as FlatInPackagewordsCatalogPackageSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsCatalogSays as FlatInPackagewordsCatalogSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsChangeSays as FlatInPackagewordsChangeSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsChangedSays as FlatInPackagewordsChangedSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsChoiceSays as FlatInPackagewordsChoiceSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsChoicesSays as FlatInPackagewordsChoicesSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsComputerSays as FlatInPackagewordsComputerSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsFact as FlatInPackagewordsFact
import io.cortexkit.alfonso.bridge.flat.InPackagewordsFileSays as FlatInPackagewordsFileSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsFlowSays as FlatInPackagewordsFlowSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsInstallSays as FlatInPackagewordsInstallSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsKindSays as FlatInPackagewordsKindSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsLine as FlatInPackagewordsLine
import io.cortexkit.alfonso.bridge.flat.InPackagewordsLineVariant as FlatInPackagewordsLineVariant
import io.cortexkit.alfonso.bridge.flat.InPackagewordsListSays as FlatInPackagewordsListSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsNotCheckedSays as FlatInPackagewordsNotCheckedSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsNoteSays as FlatInPackagewordsNoteSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsNotesSays as FlatInPackagewordsNotesSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsOnlyHereSays as FlatInPackagewordsOnlyHereSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsOptionSays as FlatInPackagewordsOptionSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsOutsideSays as FlatInPackagewordsOutsideSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsPackSays as FlatInPackagewordsPackSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsPackageSays as FlatInPackagewordsPackageSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsPluginSays as FlatInPackagewordsPluginSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsProjectSays as FlatInPackagewordsProjectSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsReviewSays as FlatInPackagewordsReviewSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsRightSays as FlatInPackagewordsRightSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsRowSays as FlatInPackagewordsRowSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsScopeSays as FlatInPackagewordsScopeSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsScopesSays as FlatInPackagewordsScopesSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsSectionSays as FlatInPackagewordsSectionSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsServiceSays as FlatInPackagewordsServiceSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsSheetSays as FlatInPackagewordsSheetSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsSignInsSays as FlatInPackagewordsSignInsSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsSwitchSays as FlatInPackagewordsSwitchSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsTextSays as FlatInPackagewordsTextSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsTicksSays as FlatInPackagewordsTicksSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsToolsSays as FlatInPackagewordsToolsSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsUnderWaySays as FlatInPackagewordsUnderWaySays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsUsedBySays as FlatInPackagewordsUsedBySays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsUsersSays as FlatInPackagewordsUsersSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsVersionSays as FlatInPackagewordsVersionSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsYesSays as FlatInPackagewordsYesSays
import io.cortexkit.alfonso.bridge.flat.PairOfInPackagewordsLineAndInPackagewordsLine as FlatPairOfInPackagewordsLineAndInPackagewordsLine
import io.cortexkit.alfonso.bridge.flat.PairOfInPackagewordsLineAndListNamed14InOrder as FlatPairOfInPackagewordsLineAndListNamed14InOrder
import io.cortexkit.alfonso.bridge.flat.PairOfInPackagewordsLineAndListNamed1636InOrder as FlatPairOfInPackagewordsLineAndListNamed1636InOrder
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndInSentencesSentence as FlatPairOfInSentencesSentenceAndInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndListNamed1635InOrder as FlatPairOfInSentencesSentenceAndListNamed1635InOrder
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndListNamed1951InOrder as FlatPairOfInSentencesSentenceAndListNamed1951InOrder
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndMaybeNamed14 as FlatPairOfInSentencesSentenceAndMaybeNamed14
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndMaybeNamed1635 as FlatPairOfInSentencesSentenceAndMaybeNamed1635
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndInPackagewordsLine as FlatPairOfTextAndInPackagewordsLine
import io.cortexkit.alfonso.bridge.install.Prose as ProseOfInstall
import io.cortexkit.alfonso.bridge.packagewords.AccessSays as AccessSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ButtonSays as ButtonSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.By as ByOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.CatalogPackageSays as CatalogPackageSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.CatalogSays as CatalogSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ChangeSays as ChangeSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ChangedSays as ChangedSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ChoiceSays as ChoiceSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ChoicesSays as ChoicesSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ComputerSays as ComputerSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.Fact as FactOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.FileSays as FileSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.FlowSays as FlowSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.InstallSays as InstallSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.KindSays as KindSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.Line as LineOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ListSays as ListSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.NotCheckedSays as NotCheckedSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.NoteSays as NoteSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.NotesSays as NotesSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.OnlyHereSays as OnlyHereSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.OptionSays as OptionSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.OutsideSays as OutsideSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.PackSays as PackSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.PackageSays as PackageSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.PluginSays as PluginSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ProjectSays as ProjectSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ReviewSays as ReviewSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.RightSays as RightSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.RowSays as RowSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ScopeSays as ScopeSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ScopesSays as ScopesSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.SectionSays as SectionSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ServiceSays as ServiceSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.SheetSays as SheetSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.SignInsSays as SignInsSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.SwitchSays as SwitchSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.TextSays as TextSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.TicksSays as TicksSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.ToolsSays as ToolsSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.UnderWaySays as UnderWaySaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.UsedBySays as UsedBySaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.UsersSays as UsersSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.VersionSays as VersionSaysOfPackagewords
import io.cortexkit.alfonso.bridge.packagewords.YesSays as YesSaysOfPackagewords
import io.cortexkit.alfonso.bridge.sentences.Sentence as SentenceOfSentences

/** Each function puts one value into the buffer and returns its place there. */
internal class PackagewordsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inPackagewordsProjectSays(from: ProjectSaysOfPackagewords): Int {
        val title = inPackagewordsLine(from.title)
        val gone = from.gone?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val kind = inPackagewordsKindSays(from.kind)
        val pack = inPackagewordsPackSays(from.pack)
        val change = all.sentences.inSentencesSentence(from.change)
        val onlyThere = from.onlyThere?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val back = from.back?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val status = from.status?.let { pairOfInSentencesSentenceAndInSentencesSentence(it) } ?: 0
        val folders = pairOfInSentencesSentenceAndMaybeNamed14(from.folders)
        val fonsos = pairOfInSentencesSentenceAndMaybeNamed14(from.fonsos)
        FlatInPackagewordsProjectSays.startInPackagewordsProjectSays(to)
        FlatInPackagewordsProjectSays.addTitle(to, title)
        FlatInPackagewordsProjectSays.addGone(to, gone)
        FlatInPackagewordsProjectSays.addKind(to, kind)
        FlatInPackagewordsProjectSays.addPack(to, pack)
        FlatInPackagewordsProjectSays.addChange(to, change)
        FlatInPackagewordsProjectSays.addOnlyThere(to, onlyThere)
        FlatInPackagewordsProjectSays.addBack(to, back)
        FlatInPackagewordsProjectSays.addStatus(to, status)
        FlatInPackagewordsProjectSays.addFolders(to, folders)
        FlatInPackagewordsProjectSays.addFonsos(to, fonsos)
        return FlatInPackagewordsProjectSays.endInPackagewordsProjectSays(to)
    }

    fun inPackagewordsLine(from: LineOfPackagewords): Int = when (from) {
        is LineOfPackagewords.Ours -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInPackagewordsLine.startInPackagewordsLine(to)
            FlatInPackagewordsLine.addVariant(to, FlatInPackagewordsLineVariant.Ours)
            FlatInPackagewordsLine.addSentence(to, sentence)
            FlatInPackagewordsLine.endInPackagewordsLine(to)
        }
        is LineOfPackagewords.Own -> {
            val text = text(from.text)
            FlatInPackagewordsLine.startInPackagewordsLine(to)
            FlatInPackagewordsLine.addVariant(to, FlatInPackagewordsLineVariant.Own)
            FlatInPackagewordsLine.addText(to, text)
            FlatInPackagewordsLine.endInPackagewordsLine(to)
        }
        is LineOfPackagewords.Prose -> {
            val prose = all.install.inInstallProse(from.prose)
            FlatInPackagewordsLine.startInPackagewordsLine(to)
            FlatInPackagewordsLine.addVariant(to, FlatInPackagewordsLineVariant.Prose)
            FlatInPackagewordsLine.addProse(to, prose)
            FlatInPackagewordsLine.endInPackagewordsLine(to)
        }
    }

    fun inPackagewordsKindSays(from: KindSaysOfPackagewords): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        val value = inPackagewordsLine(from.value)
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsKindSays.startInPackagewordsKindSays(to)
        FlatInPackagewordsKindSays.addLabel(to, label)
        FlatInPackagewordsKindSays.addValue(to, value)
        FlatInPackagewordsKindSays.addNote(to, note)
        return FlatInPackagewordsKindSays.endInPackagewordsKindSays(to)
    }

    fun inPackagewordsPackSays(from: PackSaysOfPackagewords): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        val value = inPackagewordsLine(from.value)
        val by = from.by?.let { inPackagewordsBy(it) } ?: 0
        val notes = places(from.notes) { all.sentences.inSentencesSentence(it) }
        FlatInPackagewordsPackSays.startInPackagewordsPackSays(to)
        FlatInPackagewordsPackSays.addLabel(to, label)
        FlatInPackagewordsPackSays.addValue(to, value)
        FlatInPackagewordsPackSays.addBy(to, by)
        FlatInPackagewordsPackSays.addNotes(to, notes)
        return FlatInPackagewordsPackSays.endInPackagewordsPackSays(to)
    }

    fun inPackagewordsBy(from: ByOfPackagewords): Int {
        val name = inPackagewordsLine(from.name)
        val certified = from.certified?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsBy.startInPackagewordsBy(to)
        FlatInPackagewordsBy.addName(to, name)
        FlatInPackagewordsBy.addCertified(to, certified)
        return FlatInPackagewordsBy.endInPackagewordsBy(to)
    }

    fun inPackagewordsListSays(from: ListSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val note = all.sentences.inSentencesSentence(from.note)
        val choices = places(from.choices) { inPackagewordsChoiceSays(it) }
        val cancel = all.sentences.inSentencesSentence(from.cancel)
        FlatInPackagewordsListSays.startInPackagewordsListSays(to)
        FlatInPackagewordsListSays.addTitle(to, title)
        FlatInPackagewordsListSays.addNote(to, note)
        FlatInPackagewordsListSays.addChoices(to, choices)
        FlatInPackagewordsListSays.addCancel(to, cancel)
        return FlatInPackagewordsListSays.endInPackagewordsListSays(to)
    }

    fun inPackagewordsChoiceSays(from: ChoiceSaysOfPackagewords): Int {
        val title = inPackagewordsLine(from.title)
        val name = from.name?.let { inPackagewordsLine(it) } ?: 0
        val by = from.by?.let { inPackagewordsBy(it) } ?: 0
        val summary = from.summary?.let { inPackagewordsLine(it) } ?: 0
        val notes = places(from.notes) { all.sentences.inSentencesSentence(it) }
        FlatInPackagewordsChoiceSays.startInPackagewordsChoiceSays(to)
        FlatInPackagewordsChoiceSays.addTitle(to, title)
        FlatInPackagewordsChoiceSays.addName(to, name)
        FlatInPackagewordsChoiceSays.addBy(to, by)
        FlatInPackagewordsChoiceSays.addSummary(to, summary)
        FlatInPackagewordsChoiceSays.addNotes(to, notes)
        return FlatInPackagewordsChoiceSays.endInPackagewordsChoiceSays(to)
    }

    fun inPackagewordsSheetSays(from: SheetSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val pack = from.pack?.let { inPackagewordsPackSays(it) } ?: 0
        val name = from.name?.let { inPackagewordsLine(it) } ?: 0
        val meaning = places(from.meaning) { all.sentences.inSentencesSentence(it) }
        val state = from.state?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val yes = from.yes?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val check = from.check?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val close = all.sentences.inSentencesSentence(from.close)
        FlatInPackagewordsSheetSays.startInPackagewordsSheetSays(to)
        FlatInPackagewordsSheetSays.addTitle(to, title)
        FlatInPackagewordsSheetSays.addPack(to, pack)
        FlatInPackagewordsSheetSays.addName(to, name)
        FlatInPackagewordsSheetSays.addMeaning(to, meaning)
        FlatInPackagewordsSheetSays.addState(to, state)
        FlatInPackagewordsSheetSays.addIsBusy(to, from.isBusy)
        FlatInPackagewordsSheetSays.addYes(to, yes)
        FlatInPackagewordsSheetSays.addCheck(to, check)
        FlatInPackagewordsSheetSays.addClose(to, close)
        return FlatInPackagewordsSheetSays.endInPackagewordsSheetSays(to)
    }

    fun inPackagewordsCatalogSays(from: CatalogSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val search = all.sentences.inSentencesSentence(from.search)
        val inUse = all.sentences.inSentencesSentence(from.inUse)
        val find = all.sentences.inSentencesSentence(from.find)
        val switchIt = from.switch?.let { inPackagewordsSwitchSays(it) } ?: 0
        val empty = from.empty?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val publicIt = places(from.public) { all.sentences.inSentencesSentence(it) }
        val notes = places(from.notes) { inPackagewordsNoteSays(it) }
        val tryAgain = from.tryAgain?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsCatalogSays.startInPackagewordsCatalogSays(to)
        FlatInPackagewordsCatalogSays.addTitle(to, title)
        FlatInPackagewordsCatalogSays.addSearch(to, search)
        FlatInPackagewordsCatalogSays.addInUse(to, inUse)
        FlatInPackagewordsCatalogSays.addFind(to, find)
        FlatInPackagewordsCatalogSays.addSwitchIt(to, switchIt)
        FlatInPackagewordsCatalogSays.addEmpty(to, empty)
        FlatInPackagewordsCatalogSays.addPublicIt(to, publicIt)
        FlatInPackagewordsCatalogSays.addNotes(to, notes)
        FlatInPackagewordsCatalogSays.addTryAgain(to, tryAgain)
        return FlatInPackagewordsCatalogSays.endInPackagewordsCatalogSays(to)
    }

    fun inPackagewordsSwitchSays(from: SwitchSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val status = from.status?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val scope = all.sentences.inSentencesSentence(from.scope)
        val access = all.sentences.inSentencesSentence(from.access)
        FlatInPackagewordsSwitchSays.startInPackagewordsSwitchSays(to)
        FlatInPackagewordsSwitchSays.addTitle(to, title)
        FlatInPackagewordsSwitchSays.addStatus(to, status)
        FlatInPackagewordsSwitchSays.addScope(to, scope)
        FlatInPackagewordsSwitchSays.addAccess(to, access)
        return FlatInPackagewordsSwitchSays.endInPackagewordsSwitchSays(to)
    }

    fun inPackagewordsNoteSays(from: NoteSaysOfPackagewords): Int {
        val words = all.sentences.inSentencesSentence(from.words)
        FlatInPackagewordsNoteSays.startInPackagewordsNoteSays(to)
        FlatInPackagewordsNoteSays.addWords(to, words)
        FlatInPackagewordsNoteSays.addIsChecking(to, from.isChecking)
        return FlatInPackagewordsNoteSays.endInPackagewordsNoteSays(to)
    }

    fun inPackagewordsRowSays(from: RowSaysOfPackagewords): Int {
        val title = inPackagewordsLine(from.title)
        val by = from.by?.let { inPackagewordsBy(it) } ?: 0
        val summary = from.summary?.let { inPackagewordsLine(it) } ?: 0
        val detail = all.sentences.inSentencesSentence(from.detail)
        val update = from.update?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsRowSays.startInPackagewordsRowSays(to)
        FlatInPackagewordsRowSays.addTitle(to, title)
        FlatInPackagewordsRowSays.addBy(to, by)
        FlatInPackagewordsRowSays.addSummary(to, summary)
        FlatInPackagewordsRowSays.addDetail(to, detail)
        FlatInPackagewordsRowSays.addUpdate(to, update)
        return FlatInPackagewordsRowSays.endInPackagewordsRowSays(to)
    }

    fun inPackagewordsCatalogPackageSays(from: CatalogPackageSaysOfPackagewords): Int {
        val title = inPackagewordsLine(from.title)
        val name = inPackagewordsLine(from.name)
        val kind = all.sentences.inSentencesSentence(from.kind)
        val by = from.by?.let { inPackagewordsBy(it) } ?: 0
        val version = from.version?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val summary = from.summary?.let { inPackagewordsLine(it) } ?: 0
        val outside = from.outside?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val publicIt = places(from.public) { all.sentences.inSentencesSentence(it) }
        val facts = places(from.facts) { inPackagewordsFact(it) }
        val tools = from.tools?.let { inPackagewordsToolsSays(it) } ?: 0
        val button = inPackagewordsButtonSays(from.button)
        val onComputers = all.sentences.inSentencesSentence(from.onComputers)
        val computers = places(from.computers) { inPackagewordsComputerSays(it) }
        val users = from.users?.let { inPackagewordsUsersSays(it) } ?: 0
        val turnOn = from.turnOn?.let { pairOfInSentencesSentenceAndInSentencesSentence(it) } ?: 0
        val remove = from.remove?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsCatalogPackageSays.startInPackagewordsCatalogPackageSays(to)
        FlatInPackagewordsCatalogPackageSays.addTitle(to, title)
        FlatInPackagewordsCatalogPackageSays.addName(to, name)
        FlatInPackagewordsCatalogPackageSays.addKind(to, kind)
        FlatInPackagewordsCatalogPackageSays.addBy(to, by)
        FlatInPackagewordsCatalogPackageSays.addVersion(to, version)
        FlatInPackagewordsCatalogPackageSays.addSummary(to, summary)
        FlatInPackagewordsCatalogPackageSays.addOutside(to, outside)
        FlatInPackagewordsCatalogPackageSays.addPublicIt(to, publicIt)
        FlatInPackagewordsCatalogPackageSays.addFacts(to, facts)
        FlatInPackagewordsCatalogPackageSays.addTools(to, tools)
        FlatInPackagewordsCatalogPackageSays.addButton(to, button)
        FlatInPackagewordsCatalogPackageSays.addOnComputers(to, onComputers)
        FlatInPackagewordsCatalogPackageSays.addComputers(to, computers)
        FlatInPackagewordsCatalogPackageSays.addUsers(to, users)
        FlatInPackagewordsCatalogPackageSays.addTurnOn(to, turnOn)
        FlatInPackagewordsCatalogPackageSays.addRemove(to, remove)
        return FlatInPackagewordsCatalogPackageSays.endInPackagewordsCatalogPackageSays(to)
    }

    fun inPackagewordsFact(from: FactOfPackagewords): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        val values = places(from.values) { inPackagewordsLine(it) }
        FlatInPackagewordsFact.startInPackagewordsFact(to)
        FlatInPackagewordsFact.addLabel(to, label)
        FlatInPackagewordsFact.addValues(to, values)
        return FlatInPackagewordsFact.endInPackagewordsFact(to)
    }

    fun inPackagewordsToolsSays(from: ToolsSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val facts = places(from.facts) { inPackagewordsFact(it) }
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsToolsSays.startInPackagewordsToolsSays(to)
        FlatInPackagewordsToolsSays.addTitle(to, title)
        FlatInPackagewordsToolsSays.addFacts(to, facts)
        FlatInPackagewordsToolsSays.addNote(to, note)
        return FlatInPackagewordsToolsSays.endInPackagewordsToolsSays(to)
    }

    fun inPackagewordsButtonSays(from: ButtonSaysOfPackagewords): Int = when (from) {
        is ButtonSaysOfPackagewords.Review -> {
            val label = all.sentences.inSentencesSentence(from.label)
            FlatInPackagewordsButtonSays.startInPackagewordsButtonSays(to)
            FlatInPackagewordsButtonSays.addVariant(to, FlatInPackagewordsButtonSaysVariant.Review)
            FlatInPackagewordsButtonSays.addLabel(to, label)
            FlatInPackagewordsButtonSays.endInPackagewordsButtonSays(to)
        }
        is ButtonSaysOfPackagewords.Checking -> {
            val label = all.sentences.inSentencesSentence(from.label)
            FlatInPackagewordsButtonSays.startInPackagewordsButtonSays(to)
            FlatInPackagewordsButtonSays.addVariant(to, FlatInPackagewordsButtonSaysVariant.Checking)
            FlatInPackagewordsButtonSays.addLabel(to, label)
            FlatInPackagewordsButtonSays.endInPackagewordsButtonSays(to)
        }
        is ButtonSaysOfPackagewords.Not -> {
            val label = all.sentences.inSentencesSentence(from.label)
            FlatInPackagewordsButtonSays.startInPackagewordsButtonSays(to)
            FlatInPackagewordsButtonSays.addVariant(to, FlatInPackagewordsButtonSaysVariant.Not)
            FlatInPackagewordsButtonSays.addLabel(to, label)
            FlatInPackagewordsButtonSays.endInPackagewordsButtonSays(to)
        }
        ButtonSaysOfPackagewords.Nothing -> {
            FlatInPackagewordsButtonSays.startInPackagewordsButtonSays(to)
            FlatInPackagewordsButtonSays.addVariant(to, FlatInPackagewordsButtonSaysVariant.Nothing)
            FlatInPackagewordsButtonSays.endInPackagewordsButtonSays(to)
        }
    }

    fun inPackagewordsComputerSays(from: ComputerSaysOfPackagewords): Int {
        val name = all.sentences.inSentencesSentence(from.name)
        val state = all.sentences.inSentencesSentence(from.state)
        val seen = from.seen?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val trouble = from.trouble?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val review = from.review?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val chosen = from.chosen?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val versions = places(from.versions) { inPackagewordsVersionSays(it) }
        val check = places(from.check) { pairOfInSentencesSentenceAndMaybeNamed1635(it) }
        FlatInPackagewordsComputerSays.startInPackagewordsComputerSays(to)
        FlatInPackagewordsComputerSays.addName(to, name)
        FlatInPackagewordsComputerSays.addState(to, state)
        FlatInPackagewordsComputerSays.addSeen(to, seen)
        FlatInPackagewordsComputerSays.addTrouble(to, trouble)
        FlatInPackagewordsComputerSays.addReview(to, review)
        FlatInPackagewordsComputerSays.addChosen(to, chosen)
        FlatInPackagewordsComputerSays.addVersions(to, versions)
        FlatInPackagewordsComputerSays.addCheck(to, check)
        return FlatInPackagewordsComputerSays.endInPackagewordsComputerSays(to)
    }

    fun inPackagewordsVersionSays(from: VersionSaysOfPackagewords): Int {
        val version = inPackagewordsLine(from.version)
        val title = from.title?.let { inPackagewordsLine(it) } ?: 0
        val by = from.by?.let { inPackagewordsBy(it) } ?: 0
        val selection = all.sentences.inSentencesSentence(from.selection)
        val state = all.sentences.inSentencesSentence(from.state)
        val update = places(from.update) { all.sentences.inSentencesSentence(it) }
        val cameByItself = from.cameByItself?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val needed = from.needed?.let { pairOfInSentencesSentenceAndListNamed1635InOrder(it) } ?: 0
        val memory = places(from.memory) { inPackagewordsLine(it) }
        val github = places(from.github) { inPackagewordsFact(it) }
        val users = from.users?.let { inPackagewordsUsersSays(it) } ?: 0
        FlatInPackagewordsVersionSays.startInPackagewordsVersionSays(to)
        FlatInPackagewordsVersionSays.addVersion(to, version)
        FlatInPackagewordsVersionSays.addTitle(to, title)
        FlatInPackagewordsVersionSays.addBy(to, by)
        FlatInPackagewordsVersionSays.addSelection(to, selection)
        FlatInPackagewordsVersionSays.addState(to, state)
        FlatInPackagewordsVersionSays.addUpdate(to, update)
        FlatInPackagewordsVersionSays.addCameByItself(to, cameByItself)
        FlatInPackagewordsVersionSays.addNeeded(to, needed)
        FlatInPackagewordsVersionSays.addMemory(to, memory)
        FlatInPackagewordsVersionSays.addGithub(to, github)
        FlatInPackagewordsVersionSays.addUsers(to, users)
        return FlatInPackagewordsVersionSays.endInPackagewordsVersionSays(to)
    }

    fun inPackagewordsUsersSays(from: UsersSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val fonsos = places(from.fonsos) { inPackagewordsLine(it) }
        val projects = places(from.projects) { inPackagewordsLine(it) }
        val computers = places(from.computers) { all.sentences.inSentencesSentence(it) }
        val showAll = all.sentences.inSentencesSentence(from.showAll)
        FlatInPackagewordsUsersSays.startInPackagewordsUsersSays(to)
        FlatInPackagewordsUsersSays.addTitle(to, title)
        FlatInPackagewordsUsersSays.addFonsos(to, fonsos)
        FlatInPackagewordsUsersSays.addProjects(to, projects)
        FlatInPackagewordsUsersSays.addComputers(to, computers)
        FlatInPackagewordsUsersSays.addShowAll(to, showAll)
        return FlatInPackagewordsUsersSays.endInPackagewordsUsersSays(to)
    }

    fun inPackagewordsUnderWaySays(from: UnderWaySaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val state = all.sentences.inSentencesSentence(from.state)
        FlatInPackagewordsUnderWaySays.startInPackagewordsUnderWaySays(to)
        FlatInPackagewordsUnderWaySays.addTitle(to, title)
        FlatInPackagewordsUnderWaySays.addState(to, state)
        return FlatInPackagewordsUnderWaySays.endInPackagewordsUnderWaySays(to)
    }

    fun inPackagewordsInstallSays(from: InstallSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val packageIt = inPackagewordsLine(from.`package`)
        val name = inPackagewordsLine(from.name)
        val state = places(from.state) { all.sentences.inSentencesSentence(it) }
        val about = places(from.about) { inPackagewordsLine(it) }
        val computers = places(from.computers) { pairOfInSentencesSentenceAndInSentencesSentence(it) }
        val news = from.news?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val changed = from.changed?.let { inPackagewordsChangedSays(it) } ?: 0
        val access = places(from.access) { inPackagewordsAccessSays(it) }
        val onlyHere = places(from.onlyHere) { inPackagewordsOnlyHereSays(it) }
        val ticks = from.ticks?.let { inPackagewordsTicksSays(it) } ?: 0
        val yes = from.yes?.let { inPackagewordsYesSays(it) } ?: 0
        val end = from.end?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val checkAgain = from.checkAgain?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val close = all.sentences.inSentencesSentence(from.close)
        FlatInPackagewordsInstallSays.startInPackagewordsInstallSays(to)
        FlatInPackagewordsInstallSays.addTitle(to, title)
        FlatInPackagewordsInstallSays.addPackageIt(to, packageIt)
        FlatInPackagewordsInstallSays.addName(to, name)
        FlatInPackagewordsInstallSays.addState(to, state)
        FlatInPackagewordsInstallSays.addIsBusy(to, from.isBusy)
        FlatInPackagewordsInstallSays.addAbout(to, about)
        FlatInPackagewordsInstallSays.addComputers(to, computers)
        FlatInPackagewordsInstallSays.addNews(to, news)
        FlatInPackagewordsInstallSays.addChanged(to, changed)
        FlatInPackagewordsInstallSays.addAccess(to, access)
        FlatInPackagewordsInstallSays.addOnlyHere(to, onlyHere)
        FlatInPackagewordsInstallSays.addTicks(to, ticks)
        FlatInPackagewordsInstallSays.addYes(to, yes)
        FlatInPackagewordsInstallSays.addEnd(to, end)
        FlatInPackagewordsInstallSays.addCheckAgain(to, checkAgain)
        FlatInPackagewordsInstallSays.addClose(to, close)
        return FlatInPackagewordsInstallSays.endInPackagewordsInstallSays(to)
    }

    fun inPackagewordsChangedSays(from: ChangedSaysOfPackagewords): Int {
        val words = all.sentences.inSentencesSentence(from.words)
        val title = all.sentences.inSentencesSentence(from.title)
        val packages = places(from.packages) { pairOfInPackagewordsLineAndListNamed14InOrder(it) }
        FlatInPackagewordsChangedSays.startInPackagewordsChangedSays(to)
        FlatInPackagewordsChangedSays.addWords(to, words)
        FlatInPackagewordsChangedSays.addTitle(to, title)
        FlatInPackagewordsChangedSays.addPackages(to, packages)
        return FlatInPackagewordsChangedSays.endInPackagewordsChangedSays(to)
    }

    fun inPackagewordsAccessSays(from: AccessSaysOfPackagewords): Int {
        val packageIt = text(from.`package`)
        val title = all.sentences.inSentencesSentence(from.title)
        val rights = places(from.rights) { inPackagewordsRightSays(it) }
        val allow = all.sentences.inSentencesSentence(from.allow)
        FlatInPackagewordsAccessSays.startInPackagewordsAccessSays(to)
        FlatInPackagewordsAccessSays.addPackageIt(to, packageIt)
        FlatInPackagewordsAccessSays.addTitle(to, title)
        FlatInPackagewordsAccessSays.addRights(to, rights)
        FlatInPackagewordsAccessSays.addAllow(to, allow)
        return FlatInPackagewordsAccessSays.endInPackagewordsAccessSays(to)
    }

    fun inPackagewordsRightSays(from: RightSaysOfPackagewords): Int {
        val words = all.sentences.inSentencesSentence(from.words)
        val exact = places(from.exact) { text(it) }
        FlatInPackagewordsRightSays.startInPackagewordsRightSays(to)
        FlatInPackagewordsRightSays.addWords(to, words)
        FlatInPackagewordsRightSays.addExact(to, exact)
        return FlatInPackagewordsRightSays.endInPackagewordsRightSays(to)
    }

    fun inPackagewordsOnlyHereSays(from: OnlyHereSaysOfPackagewords): Int {
        val list = text(from.list)
        val choice = text(from.choice)
        val words = all.sentences.inSentencesSentence(from.words)
        FlatInPackagewordsOnlyHereSays.startInPackagewordsOnlyHereSays(to)
        FlatInPackagewordsOnlyHereSays.addList(to, list)
        FlatInPackagewordsOnlyHereSays.addChoice(to, choice)
        FlatInPackagewordsOnlyHereSays.addWords(to, words)
        return FlatInPackagewordsOnlyHereSays.endInPackagewordsOnlyHereSays(to)
    }

    fun inPackagewordsTicksSays(from: TicksSaysOfPackagewords): Int {
        val words = all.approvalwords.inApprovalwordsTicksWords(from.words)
        val count = from.count?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val tooMany = places(from.tooMany) { all.sentences.inSentencesSentence(it) }
        FlatInPackagewordsTicksSays.startInPackagewordsTicksSays(to)
        FlatInPackagewordsTicksSays.addWords(to, words)
        FlatInPackagewordsTicksSays.addCount(to, count)
        FlatInPackagewordsTicksSays.addTooMany(to, tooMany)
        return FlatInPackagewordsTicksSays.endInPackagewordsTicksSays(to)
    }

    fun inPackagewordsYesSays(from: YesSaysOfPackagewords): Int {
        val button = all.sentences.inSentencesSentence(from.button)
        val whyNot = from.whyNot?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val scroll = from.scroll?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val asksOnceMore = from.asksOnceMore?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsYesSays.startInPackagewordsYesSays(to)
        FlatInPackagewordsYesSays.addButton(to, button)
        FlatInPackagewordsYesSays.addIsVerifying(to, from.isVerifying)
        FlatInPackagewordsYesSays.addWhyNot(to, whyNot)
        FlatInPackagewordsYesSays.addScroll(to, scroll)
        FlatInPackagewordsYesSays.addAsksOnceMore(to, asksOnceMore)
        return FlatInPackagewordsYesSays.endInPackagewordsYesSays(to)
    }

    fun inPackagewordsReviewSays(from: ReviewSaysOfPackagewords): Int {
        val tabs = places(from.tabs) { all.sentences.inSentencesSentence(it) }
        val summary = from.summary?.let { inPackagewordsLine(it) } ?: 0
        val notes = places(from.notes) { all.sentences.inSentencesSentence(it) }
        val notChecked = from.notChecked?.let { inPackagewordsNotCheckedSays(it) } ?: 0
        val flaws = places(from.flaws) { all.sentences.inSentencesSentence(it) }
        val outside = from.outside?.let { inPackagewordsOutsideSays(it) } ?: 0
        val noMoreAccess = from.noMoreAccess?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val packages = places(from.packages) { inPackagewordsPackageSays(it) }
        val sections = places(from.sections) { inPackagewordsSectionSays(it) }
        val signIns = from.signIns?.let { inPackagewordsSignInsSays(it) } ?: 0
        val choices = places(from.choices) { inPackagewordsChoicesSays(it) }
        val noNotes = from.noNotes?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val usedBy = from.usedBy?.let { inPackagewordsUsedBySays(it) } ?: 0
        FlatInPackagewordsReviewSays.startInPackagewordsReviewSays(to)
        FlatInPackagewordsReviewSays.addTabs(to, tabs)
        FlatInPackagewordsReviewSays.addSummary(to, summary)
        FlatInPackagewordsReviewSays.addNotes(to, notes)
        FlatInPackagewordsReviewSays.addNotChecked(to, notChecked)
        FlatInPackagewordsReviewSays.addFlaws(to, flaws)
        FlatInPackagewordsReviewSays.addOutside(to, outside)
        FlatInPackagewordsReviewSays.addNoMoreAccess(to, noMoreAccess)
        FlatInPackagewordsReviewSays.addPackages(to, packages)
        FlatInPackagewordsReviewSays.addSections(to, sections)
        FlatInPackagewordsReviewSays.addSignIns(to, signIns)
        FlatInPackagewordsReviewSays.addChoices(to, choices)
        FlatInPackagewordsReviewSays.addNoNotes(to, noNotes)
        FlatInPackagewordsReviewSays.addUsedBy(to, usedBy)
        return FlatInPackagewordsReviewSays.endInPackagewordsReviewSays(to)
    }

    fun inPackagewordsNotCheckedSays(from: NotCheckedSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val lines = places(from.lines) { all.sentences.inSentencesSentence(it) }
        FlatInPackagewordsNotCheckedSays.startInPackagewordsNotCheckedSays(to)
        FlatInPackagewordsNotCheckedSays.addTitle(to, title)
        FlatInPackagewordsNotCheckedSays.addLines(to, lines)
        return FlatInPackagewordsNotCheckedSays.endInPackagewordsNotCheckedSays(to)
    }

    fun inPackagewordsOutsideSays(from: OutsideSaysOfPackagewords): Int {
        val words = all.sentences.inSentencesSentence(from.words)
        val packages = places(from.packages) { inPackagewordsLine(it) }
        FlatInPackagewordsOutsideSays.startInPackagewordsOutsideSays(to)
        FlatInPackagewordsOutsideSays.addWords(to, words)
        FlatInPackagewordsOutsideSays.addPackages(to, packages)
        return FlatInPackagewordsOutsideSays.endInPackagewordsOutsideSays(to)
    }

    fun inPackagewordsPackageSays(from: PackageSaysOfPackagewords): Int {
        val title = inPackagewordsLine(from.title)
        val name = inPackagewordsLine(from.name)
        val kind = all.sentences.inSentencesSentence(from.kind)
        val by = inPackagewordsBy(from.by)
        val version = all.sentences.inSentencesSentence(from.version)
        val status = all.sentences.inSentencesSentence(from.status)
        val approval = from.approval?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val parents = places(from.parents) { all.sentences.inSentencesSentence(it) }
        val summary = from.summary?.let { inPackagewordsLine(it) } ?: 0
        val skills = from.skills?.let { inPackagewordsFact(it) } ?: 0
        val checksum = from.checksum?.let { inPackagewordsFact(it) } ?: 0
        val flow = from.flow?.let { inPackagewordsFlowSays(it) } ?: 0
        val plugin = from.plugin?.let { inPackagewordsPluginSays(it) } ?: 0
        val notes = from.notes?.let { inPackagewordsNotesSays(it) } ?: 0
        val compare = from.compare?.let { pairOfInSentencesSentenceAndMaybeNamed14(it) } ?: 0
        FlatInPackagewordsPackageSays.startInPackagewordsPackageSays(to)
        FlatInPackagewordsPackageSays.addTitle(to, title)
        FlatInPackagewordsPackageSays.addName(to, name)
        FlatInPackagewordsPackageSays.addKind(to, kind)
        FlatInPackagewordsPackageSays.addBy(to, by)
        FlatInPackagewordsPackageSays.addVersion(to, version)
        FlatInPackagewordsPackageSays.addStatus(to, status)
        FlatInPackagewordsPackageSays.addApproval(to, approval)
        FlatInPackagewordsPackageSays.addParents(to, parents)
        FlatInPackagewordsPackageSays.addSummary(to, summary)
        FlatInPackagewordsPackageSays.addSkills(to, skills)
        FlatInPackagewordsPackageSays.addChecksum(to, checksum)
        FlatInPackagewordsPackageSays.addFlow(to, flow)
        FlatInPackagewordsPackageSays.addPlugin(to, plugin)
        FlatInPackagewordsPackageSays.addNotes(to, notes)
        FlatInPackagewordsPackageSays.addCompare(to, compare)
        return FlatInPackagewordsPackageSays.endInPackagewordsPackageSays(to)
    }

    fun inPackagewordsFlowSays(from: FlowSaysOfPackagewords): Int {
        val purpose = from.purpose?.let { inPackagewordsLine(it) } ?: 0
        val warnings = places(from.warnings) { inPackagewordsLine(it) }
        val canRead = inPackagewordsFact(from.canRead)
        val canChange = inPackagewordsFact(from.canChange)
        val more = places(from.more) { pairOfInPackagewordsLineAndInPackagewordsLine(it) }
        val changes = places(from.changes) { inPackagewordsChangeSays(it) }
        val access = places(from.access) { all.sentences.inSentencesSentence(it) }
        val news = from.news?.let { inPackagewordsFact(it) } ?: 0
        val details = all.sentences.inSentencesSentence(from.details)
        val account = places(from.account) { inPackagewordsFact(it) }
        val source = all.sentences.inSentencesSentence(from.source)
        FlatInPackagewordsFlowSays.startInPackagewordsFlowSays(to)
        FlatInPackagewordsFlowSays.addPurpose(to, purpose)
        FlatInPackagewordsFlowSays.addWarnings(to, warnings)
        FlatInPackagewordsFlowSays.addCanRead(to, canRead)
        FlatInPackagewordsFlowSays.addCanChange(to, canChange)
        FlatInPackagewordsFlowSays.addMore(to, more)
        FlatInPackagewordsFlowSays.addChanges(to, changes)
        FlatInPackagewordsFlowSays.addAccess(to, access)
        FlatInPackagewordsFlowSays.addNews(to, news)
        FlatInPackagewordsFlowSays.addDetails(to, details)
        FlatInPackagewordsFlowSays.addAccount(to, account)
        FlatInPackagewordsFlowSays.addSource(to, source)
        return FlatInPackagewordsFlowSays.endInPackagewordsFlowSays(to)
    }

    fun inPackagewordsChangeSays(from: ChangeSaysOfPackagewords): Int {
        val title = inPackagewordsLine(from.title)
        val name = from.name?.let { inPackagewordsLine(it) } ?: 0
        val mark = all.sentences.inSentencesSentence(from.mark)
        val before = from.before?.let { inPackagewordsFact(it) } ?: 0
        val after = from.after?.let { inPackagewordsFact(it) } ?: 0
        val also = places(from.also) { all.sentences.inSentencesSentence(it) }
        FlatInPackagewordsChangeSays.startInPackagewordsChangeSays(to)
        FlatInPackagewordsChangeSays.addTitle(to, title)
        FlatInPackagewordsChangeSays.addName(to, name)
        FlatInPackagewordsChangeSays.addMark(to, mark)
        FlatInPackagewordsChangeSays.addBefore(to, before)
        FlatInPackagewordsChangeSays.addAfter(to, after)
        FlatInPackagewordsChangeSays.addAlso(to, also)
        return FlatInPackagewordsChangeSays.endInPackagewordsChangeSays(to)
    }

    fun inPackagewordsPluginSays(from: PluginSaysOfPackagewords): Int {
        val warnings = places(from.warnings) { inPackagewordsLine(it) }
        val service = from.service?.let { inPackagewordsServiceSays(it) } ?: 0
        val noService = from.noService?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val signIns = from.signIns?.let { inPackagewordsFact(it) } ?: 0
        val scopes = from.scopes?.let { inPackagewordsScopesSays(it) } ?: 0
        val changes = from.changes?.let { pairOfInSentencesSentenceAndListNamed1951InOrder(it) } ?: 0
        val keepsAccess = from.keepsAccess?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsPluginSays.startInPackagewordsPluginSays(to)
        FlatInPackagewordsPluginSays.addWarnings(to, warnings)
        FlatInPackagewordsPluginSays.addService(to, service)
        FlatInPackagewordsPluginSays.addNoService(to, noService)
        FlatInPackagewordsPluginSays.addSignIns(to, signIns)
        FlatInPackagewordsPluginSays.addScopes(to, scopes)
        FlatInPackagewordsPluginSays.addChanges(to, changes)
        FlatInPackagewordsPluginSays.addKeepsAccess(to, keepsAccess)
        return FlatInPackagewordsPluginSays.endInPackagewordsPluginSays(to)
    }

    fun inPackagewordsServiceSays(from: ServiceSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val name = inPackagewordsLine(from.name)
        val address = inPackagewordsFact(from.address)
        val tools = places(from.tools) { inPackagewordsFact(it) }
        val toolsNote = from.toolsNote?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsServiceSays.startInPackagewordsServiceSays(to)
        FlatInPackagewordsServiceSays.addTitle(to, title)
        FlatInPackagewordsServiceSays.addName(to, name)
        FlatInPackagewordsServiceSays.addAddress(to, address)
        FlatInPackagewordsServiceSays.addTools(to, tools)
        FlatInPackagewordsServiceSays.addToolsNote(to, toolsNote)
        return FlatInPackagewordsServiceSays.endInPackagewordsServiceSays(to)
    }

    fun inPackagewordsScopesSays(from: ScopesSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val rows = places(from.rows) { inPackagewordsScopeSays(it) }
        val note = all.sentences.inSentencesSentence(from.note)
        FlatInPackagewordsScopesSays.startInPackagewordsScopesSays(to)
        FlatInPackagewordsScopesSays.addTitle(to, title)
        FlatInPackagewordsScopesSays.addRows(to, rows)
        FlatInPackagewordsScopesSays.addNote(to, note)
        return FlatInPackagewordsScopesSays.endInPackagewordsScopesSays(to)
    }

    fun inPackagewordsScopeSays(from: ScopeSaysOfPackagewords): Int {
        val title = inPackagewordsLine(from.title)
        val scope = inPackagewordsLine(from.scope)
        val mark = from.mark?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsScopeSays.startInPackagewordsScopeSays(to)
        FlatInPackagewordsScopeSays.addTitle(to, title)
        FlatInPackagewordsScopeSays.addScope(to, scope)
        FlatInPackagewordsScopeSays.addMark(to, mark)
        return FlatInPackagewordsScopeSays.endInPackagewordsScopeSays(to)
    }

    fun inPackagewordsNotesSays(from: NotesSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val by = all.sentences.inSentencesSentence(from.by)
        val versions = places(from.versions) { pairOfInPackagewordsLineAndListNamed1636InOrder(it) }
        val missing = from.missing?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsNotesSays.startInPackagewordsNotesSays(to)
        FlatInPackagewordsNotesSays.addTitle(to, title)
        FlatInPackagewordsNotesSays.addBy(to, by)
        FlatInPackagewordsNotesSays.addVersions(to, versions)
        FlatInPackagewordsNotesSays.addMissing(to, missing)
        return FlatInPackagewordsNotesSays.endInPackagewordsNotesSays(to)
    }

    fun inPackagewordsSectionSays(from: SectionSaysOfPackagewords): Int {
        val title = inPackagewordsLine(from.title)
        val packages = places(from.packages) { all.sentences.inSentencesSentence(it) }
        val text = all.install.inInstallProse(from.text)
        FlatInPackagewordsSectionSays.startInPackagewordsSectionSays(to)
        FlatInPackagewordsSectionSays.addTitle(to, title)
        FlatInPackagewordsSectionSays.addPackages(to, packages)
        FlatInPackagewordsSectionSays.addText(to, text)
        return FlatInPackagewordsSectionSays.endInPackagewordsSectionSays(to)
    }

    fun inPackagewordsSignInsSays(from: SignInsSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val rows = places(from.rows) { pairOfInPackagewordsLineAndListNamed14InOrder(it) }
        val note = all.sentences.inSentencesSentence(from.note)
        FlatInPackagewordsSignInsSays.startInPackagewordsSignInsSays(to)
        FlatInPackagewordsSignInsSays.addTitle(to, title)
        FlatInPackagewordsSignInsSays.addRows(to, rows)
        FlatInPackagewordsSignInsSays.addNote(to, note)
        return FlatInPackagewordsSignInsSays.endInPackagewordsSignInsSays(to)
    }

    fun inPackagewordsChoicesSays(from: ChoicesSaysOfPackagewords): Int {
        val key = text(from.key)
        val title = inPackagewordsLine(from.title)
        val packages = places(from.packages) { all.sentences.inSentencesSentence(it) }
        val note = from.note?.let { inPackagewordsLine(it) } ?: 0
        val options = places(from.options) { inPackagewordsOptionSays(it) }
        val limit = all.sentences.inSentencesSentence(from.limit)
        FlatInPackagewordsChoicesSays.startInPackagewordsChoicesSays(to)
        FlatInPackagewordsChoicesSays.addKey(to, key)
        FlatInPackagewordsChoicesSays.addTitle(to, title)
        FlatInPackagewordsChoicesSays.addPackages(to, packages)
        FlatInPackagewordsChoicesSays.addNote(to, note)
        FlatInPackagewordsChoicesSays.addOptions(to, options)
        FlatInPackagewordsChoicesSays.addLimit(to, limit)
        return FlatInPackagewordsChoicesSays.endInPackagewordsChoicesSays(to)
    }

    fun inPackagewordsOptionSays(from: OptionSaysOfPackagewords): Int {
        val id = text(from.id)
        val title = inPackagewordsLine(from.title)
        val mark = from.mark?.let { inPackagewordsLine(it) } ?: 0
        FlatInPackagewordsOptionSays.startInPackagewordsOptionSays(to)
        FlatInPackagewordsOptionSays.addId(to, id)
        FlatInPackagewordsOptionSays.addTitle(to, title)
        FlatInPackagewordsOptionSays.addMark(to, mark)
        return FlatInPackagewordsOptionSays.endInPackagewordsOptionSays(to)
    }

    fun inPackagewordsUsedBySays(from: UsedBySaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val fonsos = places(from.fonsos) { pairOfTextAndInPackagewordsLine(it) }
        val showAll = all.sentences.inSentencesSentence(from.showAll)
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsUsedBySays.startInPackagewordsUsedBySays(to)
        FlatInPackagewordsUsedBySays.addTitle(to, title)
        FlatInPackagewordsUsedBySays.addFonsos(to, fonsos)
        FlatInPackagewordsUsedBySays.addShowAll(to, showAll)
        FlatInPackagewordsUsedBySays.addNote(to, note)
        return FlatInPackagewordsUsedBySays.endInPackagewordsUsedBySays(to)
    }

    fun inPackagewordsTextSays(from: TextSaysOfPackagewords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val packageIt = inPackagewordsLine(from.`package`)
        val state = from.state?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val loaded = from.loaded?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val tryAgain = from.tryAgain?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val language = from.language?.let { inPackagewordsLine(it) } ?: 0
        val cut = from.cut?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val filesTitle = from.filesTitle?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val files = places(from.files) { inPackagewordsFileSays(it) }
        val usedBy = from.usedBy?.let { inPackagewordsUsedBySays(it) } ?: 0
        FlatInPackagewordsTextSays.startInPackagewordsTextSays(to)
        FlatInPackagewordsTextSays.addTitle(to, title)
        FlatInPackagewordsTextSays.addPackageIt(to, packageIt)
        FlatInPackagewordsTextSays.addState(to, state)
        FlatInPackagewordsTextSays.addLoaded(to, loaded)
        FlatInPackagewordsTextSays.addTryAgain(to, tryAgain)
        FlatInPackagewordsTextSays.addLanguage(to, language)
        FlatInPackagewordsTextSays.addCut(to, cut)
        FlatInPackagewordsTextSays.addFilesTitle(to, filesTitle)
        FlatInPackagewordsTextSays.addFiles(to, files)
        FlatInPackagewordsTextSays.addUsedBy(to, usedBy)
        return FlatInPackagewordsTextSays.endInPackagewordsTextSays(to)
    }

    fun inPackagewordsFileSays(from: FileSaysOfPackagewords): Int {
        val path = inPackagewordsLine(from.path)
        val mark = all.sentences.inSentencesSentence(from.mark)
        val before = from.before?.let { inPackagewordsFact(it) } ?: 0
        val after = from.after?.let { inPackagewordsFact(it) } ?: 0
        val lines = from.lines?.let { all.install.inInstallProse(it) } ?: 0
        val noLines = from.noLines?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInPackagewordsFileSays.startInPackagewordsFileSays(to)
        FlatInPackagewordsFileSays.addPath(to, path)
        FlatInPackagewordsFileSays.addMark(to, mark)
        FlatInPackagewordsFileSays.addBefore(to, before)
        FlatInPackagewordsFileSays.addAfter(to, after)
        FlatInPackagewordsFileSays.addLines(to, lines)
        FlatInPackagewordsFileSays.addNoLines(to, noLines)
        return FlatInPackagewordsFileSays.endInPackagewordsFileSays(to)
    }

    private fun pairOfInPackagewordsLineAndInPackagewordsLine(from: Pair<LineOfPackagewords, LineOfPackagewords>): Int {
        val first = inPackagewordsLine(from.first)
        val second = inPackagewordsLine(from.second)
        FlatPairOfInPackagewordsLineAndInPackagewordsLine.startPairOfInPackagewordsLineAndInPackagewordsLine(to)
        FlatPairOfInPackagewordsLineAndInPackagewordsLine.addFirst(to, first)
        FlatPairOfInPackagewordsLineAndInPackagewordsLine.addSecond(to, second)
        return FlatPairOfInPackagewordsLineAndInPackagewordsLine.endPairOfInPackagewordsLineAndInPackagewordsLine(to)
    }

    private fun pairOfInPackagewordsLineAndListNamed14InOrder(from: Pair<LineOfPackagewords, List<SentenceOfSentences>>): Int {
        val first = inPackagewordsLine(from.first)
        val second = places(from.second) { all.sentences.inSentencesSentence(it) }
        FlatPairOfInPackagewordsLineAndListNamed14InOrder.startPairOfInPackagewordsLineAndListNamed14InOrder(to)
        FlatPairOfInPackagewordsLineAndListNamed14InOrder.addFirst(to, first)
        FlatPairOfInPackagewordsLineAndListNamed14InOrder.addSecond(to, second)
        return FlatPairOfInPackagewordsLineAndListNamed14InOrder.endPairOfInPackagewordsLineAndListNamed14InOrder(to)
    }

    private fun pairOfInPackagewordsLineAndListNamed1636InOrder(from: Pair<LineOfPackagewords, List<ProseOfInstall>>): Int {
        val first = inPackagewordsLine(from.first)
        val second = places(from.second) { all.install.inInstallProse(it) }
        FlatPairOfInPackagewordsLineAndListNamed1636InOrder.startPairOfInPackagewordsLineAndListNamed1636InOrder(to)
        FlatPairOfInPackagewordsLineAndListNamed1636InOrder.addFirst(to, first)
        FlatPairOfInPackagewordsLineAndListNamed1636InOrder.addSecond(to, second)
        return FlatPairOfInPackagewordsLineAndListNamed1636InOrder.endPairOfInPackagewordsLineAndListNamed1636InOrder(to)
    }

    private fun pairOfInSentencesSentenceAndInSentencesSentence(from: Pair<SentenceOfSentences, SentenceOfSentences>): Int {
        val first = all.sentences.inSentencesSentence(from.first)
        val second = all.sentences.inSentencesSentence(from.second)
        FlatPairOfInSentencesSentenceAndInSentencesSentence.startPairOfInSentencesSentenceAndInSentencesSentence(to)
        FlatPairOfInSentencesSentenceAndInSentencesSentence.addFirst(to, first)
        FlatPairOfInSentencesSentenceAndInSentencesSentence.addSecond(to, second)
        return FlatPairOfInSentencesSentenceAndInSentencesSentence.endPairOfInSentencesSentenceAndInSentencesSentence(to)
    }

    private fun pairOfInSentencesSentenceAndListNamed1635InOrder(from: Pair<SentenceOfSentences, List<LineOfPackagewords>>): Int {
        val first = all.sentences.inSentencesSentence(from.first)
        val second = places(from.second) { inPackagewordsLine(it) }
        FlatPairOfInSentencesSentenceAndListNamed1635InOrder.startPairOfInSentencesSentenceAndListNamed1635InOrder(to)
        FlatPairOfInSentencesSentenceAndListNamed1635InOrder.addFirst(to, first)
        FlatPairOfInSentencesSentenceAndListNamed1635InOrder.addSecond(to, second)
        return FlatPairOfInSentencesSentenceAndListNamed1635InOrder.endPairOfInSentencesSentenceAndListNamed1635InOrder(to)
    }

    private fun pairOfInSentencesSentenceAndListNamed1951InOrder(from: Pair<SentenceOfSentences, List<ChangeSaysOfPackagewords>>): Int {
        val first = all.sentences.inSentencesSentence(from.first)
        val second = places(from.second) { inPackagewordsChangeSays(it) }
        FlatPairOfInSentencesSentenceAndListNamed1951InOrder.startPairOfInSentencesSentenceAndListNamed1951InOrder(to)
        FlatPairOfInSentencesSentenceAndListNamed1951InOrder.addFirst(to, first)
        FlatPairOfInSentencesSentenceAndListNamed1951InOrder.addSecond(to, second)
        return FlatPairOfInSentencesSentenceAndListNamed1951InOrder.endPairOfInSentencesSentenceAndListNamed1951InOrder(to)
    }

    private fun pairOfInSentencesSentenceAndMaybeNamed14(from: Pair<SentenceOfSentences, SentenceOfSentences?>): Int {
        val first = all.sentences.inSentencesSentence(from.first)
        val second = from.second?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatPairOfInSentencesSentenceAndMaybeNamed14.startPairOfInSentencesSentenceAndMaybeNamed14(to)
        FlatPairOfInSentencesSentenceAndMaybeNamed14.addFirst(to, first)
        FlatPairOfInSentencesSentenceAndMaybeNamed14.addSecond(to, second)
        return FlatPairOfInSentencesSentenceAndMaybeNamed14.endPairOfInSentencesSentenceAndMaybeNamed14(to)
    }

    private fun pairOfInSentencesSentenceAndMaybeNamed1635(from: Pair<SentenceOfSentences, LineOfPackagewords?>): Int {
        val first = all.sentences.inSentencesSentence(from.first)
        val second = from.second?.let { inPackagewordsLine(it) } ?: 0
        FlatPairOfInSentencesSentenceAndMaybeNamed1635.startPairOfInSentencesSentenceAndMaybeNamed1635(to)
        FlatPairOfInSentencesSentenceAndMaybeNamed1635.addFirst(to, first)
        FlatPairOfInSentencesSentenceAndMaybeNamed1635.addSecond(to, second)
        return FlatPairOfInSentencesSentenceAndMaybeNamed1635.endPairOfInSentencesSentenceAndMaybeNamed1635(to)
    }

    private fun pairOfTextAndInPackagewordsLine(from: Pair<String, LineOfPackagewords>): Int {
        val first = text(from.first)
        val second = inPackagewordsLine(from.second)
        FlatPairOfTextAndInPackagewordsLine.startPairOfTextAndInPackagewordsLine(to)
        FlatPairOfTextAndInPackagewordsLine.addFirst(to, first)
        FlatPairOfTextAndInPackagewordsLine.addSecond(to, second)
        return FlatPairOfTextAndInPackagewordsLine.endPairOfTextAndInPackagewordsLine(to)
    }
}
