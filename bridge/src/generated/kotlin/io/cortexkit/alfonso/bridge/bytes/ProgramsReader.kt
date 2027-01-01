// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble
import io.cortexkit.alfonso.bridge.flat.InProgramsBar as FlatInProgramsBar
import io.cortexkit.alfonso.bridge.flat.InProgramsBarVariant as FlatInProgramsBarVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsBroken as FlatInProgramsBroken
import io.cortexkit.alfonso.bridge.flat.InProgramsCard as FlatInProgramsCard
import io.cortexkit.alfonso.bridge.flat.InProgramsExplanation as FlatInProgramsExplanation
import io.cortexkit.alfonso.bridge.flat.InProgramsFailedWhy as FlatInProgramsFailedWhy
import io.cortexkit.alfonso.bridge.flat.InProgramsFailedWhyVariant as FlatInProgramsFailedWhyVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsInstallKind as FlatInProgramsInstallKind
import io.cortexkit.alfonso.bridge.flat.InProgramsInstallKindVariant as FlatInProgramsInstallKindVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsLine as FlatInProgramsLine
import io.cortexkit.alfonso.bridge.flat.InProgramsModelsWhy as FlatInProgramsModelsWhy
import io.cortexkit.alfonso.bridge.flat.InProgramsModelsWhyVariant as FlatInProgramsModelsWhyVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsNeeds as FlatInProgramsNeeds
import io.cortexkit.alfonso.bridge.flat.InProgramsNoInstall as FlatInProgramsNoInstall
import io.cortexkit.alfonso.bridge.flat.InProgramsNoInstallVariant as FlatInProgramsNoInstallVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsPage as FlatInProgramsPage
import io.cortexkit.alfonso.bridge.flat.InProgramsPageVariant as FlatInProgramsPageVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsProgram as FlatInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.InProgramsProgramVariant as FlatInProgramsProgramVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsRefusal as FlatInProgramsRefusal
import io.cortexkit.alfonso.bridge.flat.InProgramsRefusalVariant as FlatInProgramsRefusalVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsSays as FlatInProgramsSays
import io.cortexkit.alfonso.bridge.flat.InProgramsSaysVariant as FlatInProgramsSaysVariant
import io.cortexkit.alfonso.bridge.flat.InProgramsSheet as FlatInProgramsSheet
import io.cortexkit.alfonso.bridge.flat.InProgramsShown as FlatInProgramsShown
import io.cortexkit.alfonso.bridge.flat.InProgramsShownVariant as FlatInProgramsShownVariant
import io.cortexkit.alfonso.bridge.programs.Bar as BarOfPrograms
import io.cortexkit.alfonso.bridge.programs.Broken as BrokenOfPrograms
import io.cortexkit.alfonso.bridge.programs.Button as ButtonOfPrograms
import io.cortexkit.alfonso.bridge.programs.Card as CardOfPrograms
import io.cortexkit.alfonso.bridge.programs.CardId as CardIdOfPrograms
import io.cortexkit.alfonso.bridge.programs.DownloadConnection as DownloadConnectionOfPrograms
import io.cortexkit.alfonso.bridge.programs.Explanation as ExplanationOfPrograms
import io.cortexkit.alfonso.bridge.programs.ExplanationPlace as ExplanationPlaceOfPrograms
import io.cortexkit.alfonso.bridge.programs.FailedWhy as FailedWhyOfPrograms
import io.cortexkit.alfonso.bridge.programs.InstallKind as InstallKindOfPrograms
import io.cortexkit.alfonso.bridge.programs.Line as LineOfPrograms
import io.cortexkit.alfonso.bridge.programs.ModelsWhy as ModelsWhyOfPrograms
import io.cortexkit.alfonso.bridge.programs.Needs as NeedsOfPrograms
import io.cortexkit.alfonso.bridge.programs.NoInstall as NoInstallOfPrograms
import io.cortexkit.alfonso.bridge.programs.OpenWith as OpenWithOfPrograms
import io.cortexkit.alfonso.bridge.programs.Page as PageOfPrograms
import io.cortexkit.alfonso.bridge.programs.PageId as PageIdOfPrograms
import io.cortexkit.alfonso.bridge.programs.Program as ProgramOfPrograms
import io.cortexkit.alfonso.bridge.programs.Refusal as RefusalOfPrograms
import io.cortexkit.alfonso.bridge.programs.Says as SaysOfPrograms
import io.cortexkit.alfonso.bridge.programs.Sheet as SheetOfPrograms
import io.cortexkit.alfonso.bridge.programs.Shown as ShownOfPrograms
import io.cortexkit.alfonso.bridge.programs.TheirWords as TheirWordsOfPrograms

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ProgramsReader(private val all: DownReader) {
    private val inProgramsCardLine = FlatInProgramsLine()
    private val inProgramsExplanationTrouble = FlatInCausesTrouble()
    private val inProgramsInstallKindBesideBroken = FlatInProgramsBroken()
    private val inProgramsInstallKindBesideOpenCode1Broken = FlatInProgramsBroken()
    private val inProgramsLineExplanation = FlatInProgramsExplanation()
    private val inProgramsLineKind = FlatInProgramsInstallKind()
    private val inProgramsLineNoInstall = FlatInProgramsNoInstall()
    private val inProgramsLineProgram = FlatInProgramsProgram()
    private val inProgramsLineSays = FlatInProgramsSays()
    private val inProgramsModelsWhyProgramLine = FlatInProgramsLine()
    private val inProgramsNeedsLines = FlatInProgramsLine()
    private val inProgramsNoInstallBrokenBroken = FlatInProgramsBroken()
    private val inProgramsPageFailedWhy = FlatInProgramsFailedWhy()
    private val inProgramsPageNoInstallNoInstall = FlatInProgramsNoInstall()
    private val inProgramsPageRefusedRefusal = FlatInProgramsRefusal()
    private val inProgramsPageRunsBar = FlatInProgramsBar()
    private val inProgramsPageSwitchedOffProgress = FlatInProgramsBar()
    private val inProgramsSaysFailedFailedWhy = FlatInProgramsFailedWhy()
    private val inProgramsSaysInstallingBar = FlatInProgramsBar()
    private val inProgramsSaysSwitchedOffProgress = FlatInProgramsBar()
    private val inProgramsSheetExplanation = FlatInProgramsExplanation()
    private val inProgramsSheetKind = FlatInProgramsInstallKind()
    private val inProgramsSheetPage = FlatInProgramsPage()
    private val inProgramsSheetProgram = FlatInProgramsProgram()

    fun inProgramsProgram(from: FlatInProgramsProgram): ProgramOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsProgramVariant.ClaudeCode -> ProgramOfPrograms.ClaudeCode
        FlatInProgramsProgramVariant.Antigravity -> ProgramOfPrograms.Antigravity
        FlatInProgramsProgramVariant.OpenCode -> ProgramOfPrograms.OpenCode
        FlatInProgramsProgramVariant.Pi -> ProgramOfPrograms.Pi
        FlatInProgramsProgramVariant.ModelRunner -> ProgramOfPrograms.ModelRunner
        FlatInProgramsProgramVariant.Other -> ProgramOfPrograms.Other(word = from.word())
        else -> throw BadBytes("ProgramOfPrograms $variant")
    }

    fun inProgramsCard(from: FlatInProgramsCard): CardOfPrograms = CardOfPrograms(
        line = inProgramsLine(from.line(inProgramsCardLine)),
        couldNotBeRead = from.couldNotBeRead(),
        sendAgain = from.sendAgain(),
    )

    fun inProgramsLine(from: FlatInProgramsLine): LineOfPrograms = LineOfPrograms(
        computer = ComputerKey(from.computer()),
        program = inProgramsProgram(from.program(inProgramsLineProgram)),
        says = inProgramsSays(from.says(inProgramsLineSays)),
        kind = inProgramsInstallKind(from.kind(inProgramsLineKind)),
        button = if (from.hasButton()) inProgramsOpenWith(from.button()) else null,
        noInstall = from.noInstall(inProgramsLineNoInstall)?.let { inProgramsNoInstall(it) },
        explanation = from.explanation(inProgramsLineExplanation)?.let { inProgramsExplanation(it) },
    )

    fun inProgramsSays(from: FlatInProgramsSays): SaysOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsSaysVariant.SwitchedOff -> SaysOfPrograms.SwitchedOff(
            progress = from.progress(inProgramsSaysSwitchedOffProgress)?.let { inProgramsBar(it) },
        )
        FlatInProgramsSaysVariant.Missing -> SaysOfPrograms.Missing
        FlatInProgramsSaysVariant.Found -> SaysOfPrograms.Found
        FlatInProgramsSaysVariant.Broken -> SaysOfPrograms.Broken(
            version = from.version(),
            reason = from.reason()?.let { TheirWordsOfPrograms(it) },
        )
        FlatInProgramsSaysVariant.Asked -> SaysOfPrograms.Asked
        FlatInProgramsSaysVariant.Installing -> SaysOfPrograms.Installing(bar = inProgramsBar(from.bar(inProgramsSaysInstallingBar)))
        FlatInProgramsSaysVariant.Failed -> SaysOfPrograms.Failed(
            failedWhy = inProgramsFailedWhy(from.failedWhy(inProgramsSaysFailedFailedWhy)),
        )
        FlatInProgramsSaysVariant.Ready -> SaysOfPrograms.Ready
        else -> throw BadBytes("SaysOfPrograms $variant")
    }

    fun inProgramsBar(from: FlatInProgramsBar): BarOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsBarVariant.Starting -> BarOfPrograms.Starting
        FlatInProgramsBarVariant.Loading -> BarOfPrograms.Loading(
            received = from.received(),
            total = if (from.hasTotal()) from.total() else null,
        )
        FlatInProgramsBarVariant.Checking -> BarOfPrograms.Checking
        else -> throw BadBytes("BarOfPrograms $variant")
    }

    fun inProgramsFailedWhy(from: FlatInProgramsFailedWhy): FailedWhyOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsFailedWhyVariant.Download -> FailedWhyOfPrograms.Download
        FlatInProgramsFailedWhyVariant.Connection -> FailedWhyOfPrograms.Connection(
            downloadConnection = inProgramsDownloadConnection(from.downloadConnection()),
        )
        FlatInProgramsFailedWhyVariant.TookTooLong -> FailedWhyOfPrograms.TookTooLong
        FlatInProgramsFailedWhyVariant.Message -> FailedWhyOfPrograms.Message(theirWords = TheirWordsOfPrograms(from.theirWords()))
        FlatInProgramsFailedWhyVariant.WrongFile -> FailedWhyOfPrograms.WrongFile
        FlatInProgramsFailedWhyVariant.DiskFull -> FailedWhyOfPrograms.DiskFull
        FlatInProgramsFailedWhyVariant.UnsafePath -> FailedWhyOfPrograms.UnsafePath
        FlatInProgramsFailedWhyVariant.Internal -> FailedWhyOfPrograms.Internal
        FlatInProgramsFailedWhyVariant.Other -> FailedWhyOfPrograms.Other
        else -> throw BadBytes("FailedWhyOfPrograms $variant")
    }

    fun inProgramsDownloadConnection(number: Int): DownloadConnectionOfPrograms = DownloadConnectionOfPrograms.entries[number]

    fun inProgramsInstallKind(from: FlatInProgramsInstallKind): InstallKindOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsInstallKindVariant.Install -> InstallKindOfPrograms.Install
        FlatInProgramsInstallKindVariant.SetUp -> InstallKindOfPrograms.SetUp(version = from.version())
        FlatInProgramsInstallKindVariant.Beside -> InstallKindOfPrograms.Beside(
            broken = inProgramsBroken(from.broken(inProgramsInstallKindBesideBroken)),
        )
        FlatInProgramsInstallKindVariant.BesideOpenCode1 -> InstallKindOfPrograms.BesideOpenCode1(
            broken = inProgramsBroken(from.broken(inProgramsInstallKindBesideOpenCode1Broken)),
        )
        else -> throw BadBytes("InstallKindOfPrograms $variant")
    }

    fun inProgramsBroken(from: FlatInProgramsBroken): BrokenOfPrograms = BrokenOfPrograms(
        version = from.version(),
        reason = from.reason()?.let { TheirWordsOfPrograms(it) },
    )

    fun inProgramsOpenWith(number: Int): OpenWithOfPrograms = OpenWithOfPrograms.entries[number]

    fun inProgramsNoInstall(from: FlatInProgramsNoInstall): NoInstallOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsNoInstallVariant.There -> NoInstallOfPrograms.There
        FlatInProgramsNoInstallVariant.NoList -> NoInstallOfPrograms.NoList
        FlatInProgramsNoInstallVariant.NoVersion -> NoInstallOfPrograms.NoVersion
        FlatInProgramsNoInstallVariant.NoPi -> NoInstallOfPrograms.NoPi
        FlatInProgramsNoInstallVariant.Broken -> NoInstallOfPrograms.Broken(
            broken = inProgramsBroken(from.broken(inProgramsNoInstallBrokenBroken)),
        )
        FlatInProgramsNoInstallVariant.Unavailable -> NoInstallOfPrograms.Unavailable(theirWords = TheirWordsOfPrograms(from.theirWords()))
        FlatInProgramsNoInstallVariant.NamedInSettings -> NoInstallOfPrograms.NamedInSettings(reason = from.reason()?.let { TheirWordsOfPrograms(it) })
        else -> throw BadBytes("NoInstallOfPrograms $variant")
    }

    fun inProgramsExplanation(from: FlatInProgramsExplanation): ExplanationOfPrograms = ExplanationOfPrograms(
        place = inProgramsExplanationPlace(from.place()),
        trouble = all.causes.inCausesTrouble(from.trouble(inProgramsExplanationTrouble)),
    )

    fun inProgramsExplanationPlace(number: Int): ExplanationPlaceOfPrograms = ExplanationPlaceOfPrograms.entries[number]

    fun inProgramsNeeds(from: FlatInProgramsNeeds): NeedsOfPrograms = NeedsOfPrograms(
        lines = list(from.linesLength()) { inProgramsLine(from.lines(inProgramsNeedsLines, it)) },
        isKnown = from.isKnown(),
    )

    fun inProgramsSheet(from: FlatInProgramsSheet): SheetOfPrograms = SheetOfPrograms(
        id = PageIdOfPrograms(from.id()),
        computer = ComputerKey(from.computer()),
        program = inProgramsProgram(from.program(inProgramsSheetProgram)),
        kind = inProgramsInstallKind(from.kind(inProgramsSheetKind)),
        page = inProgramsPage(from.page(inProgramsSheetPage)),
        buttons = list(from.buttonsLength()) { inProgramsButton(from.buttons(it)) },
        isConnected = from.isConnected(),
        explanation = from.explanation(inProgramsSheetExplanation)?.let { inProgramsExplanation(it) },
    )

    fun inProgramsPage(from: FlatInProgramsPage): PageOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsPageVariant.SwitchedOff -> PageOfPrograms.SwitchedOff(
            progress = from.progress(inProgramsPageSwitchedOffProgress)?.let { inProgramsBar(it) },
        )
        FlatInProgramsPageVariant.Looking -> PageOfPrograms.Looking
        FlatInProgramsPageVariant.NotReached -> PageOfPrograms.NotReached
        FlatInProgramsPageVariant.Asks -> PageOfPrograms.Asks(size = if (from.hasSize()) from.size() else null)
        FlatInProgramsPageVariant.Asked -> PageOfPrograms.Asked
        FlatInProgramsPageVariant.Runs -> PageOfPrograms.Runs(bar = inProgramsBar(from.bar(inProgramsPageRunsBar)))
        FlatInProgramsPageVariant.Ready -> PageOfPrograms.Ready
        FlatInProgramsPageVariant.Failed -> PageOfPrograms.Failed(
            why = inProgramsFailedWhy(from.why(inProgramsPageFailedWhy)),
            reason = from.reason()?.let { TheirWordsOfPrograms(it) },
        )
        FlatInProgramsPageVariant.Refused -> PageOfPrograms.Refused(
            refusal = inProgramsRefusal(from.refusal(inProgramsPageRefusedRefusal)),
        )
        FlatInProgramsPageVariant.NotSent -> PageOfPrograms.NotSent
        FlatInProgramsPageVariant.NotConfirmed -> PageOfPrograms.NotConfirmed
        FlatInProgramsPageVariant.NoInstall -> PageOfPrograms.NoInstall(
            noInstall = inProgramsNoInstall(from.noInstall(inProgramsPageNoInstallNoInstall)),
        )
        else -> throw BadBytes("PageOfPrograms $variant")
    }

    fun inProgramsRefusal(from: FlatInProgramsRefusal): RefusalOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsRefusalVariant.NoList -> RefusalOfPrograms.NoList
        FlatInProgramsRefusalVariant.NotListed -> RefusalOfPrograms.NotListed
        FlatInProgramsRefusalVariant.Busy -> RefusalOfPrograms.Busy
        FlatInProgramsRefusalVariant.AlreadyAsking -> RefusalOfPrograms.AlreadyAsking
        FlatInProgramsRefusalVariant.TooManyQuestions -> RefusalOfPrograms.TooManyQuestions
        FlatInProgramsRefusalVariant.NobodyAnswered -> RefusalOfPrograms.NobodyAnswered
        FlatInProgramsRefusalVariant.Message -> RefusalOfPrograms.Message(theirWords = TheirWordsOfPrograms(from.theirWords()))
        FlatInProgramsRefusalVariant.UpdateRequired -> RefusalOfPrograms.UpdateRequired
        FlatInProgramsRefusalVariant.UnsupportedPlatform -> RefusalOfPrograms.UnsupportedPlatform
        FlatInProgramsRefusalVariant.NamedInSettings -> RefusalOfPrograms.NamedInSettings(reason = from.reason()?.let { TheirWordsOfPrograms(it) })
        FlatInProgramsRefusalVariant.ListDamaged -> RefusalOfPrograms.ListDamaged
        FlatInProgramsRefusalVariant.StateDamaged -> RefusalOfPrograms.StateDamaged
        FlatInProgramsRefusalVariant.UnsafePath -> RefusalOfPrograms.UnsafePath
        FlatInProgramsRefusalVariant.NotManaged -> RefusalOfPrograms.NotManaged
        FlatInProgramsRefusalVariant.NotInstalled -> RefusalOfPrograms.NotInstalled
        FlatInProgramsRefusalVariant.Invalid -> RefusalOfPrograms.Invalid
        FlatInProgramsRefusalVariant.NotVerified -> RefusalOfPrograms.NotVerified
        FlatInProgramsRefusalVariant.Other -> RefusalOfPrograms.Other
        else -> throw BadBytes("RefusalOfPrograms $variant")
    }

    fun inProgramsButton(number: Int): ButtonOfPrograms = ButtonOfPrograms.entries[number]

    fun inProgramsModelsWhy(from: FlatInProgramsModelsWhy): ModelsWhyOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsModelsWhyVariant.Program -> ModelsWhyOfPrograms.Program(line = inProgramsLine(from.line(inProgramsModelsWhyProgramLine)))
        FlatInProgramsModelsWhyVariant.Pending -> ModelsWhyOfPrograms.Pending
        FlatInProgramsModelsWhyVariant.NoLoginFits -> ModelsWhyOfPrograms.NoLoginFits
        FlatInProgramsModelsWhyVariant.SwitchedOff -> ModelsWhyOfPrograms.SwitchedOff
        FlatInProgramsModelsWhyVariant.KeysWithheld -> ModelsWhyOfPrograms.KeysWithheld
        else -> throw BadBytes("ModelsWhyOfPrograms $variant")
    }

    fun inProgramsShown(from: FlatInProgramsShown): ShownOfPrograms = when (val variant = from.variant()) {
        FlatInProgramsShownVariant.Card -> ShownOfPrograms.Card(card = CardIdOfPrograms(from.card()))
        FlatInProgramsShownVariant.SignIn -> ShownOfPrograms.SignIn(computer = ComputerKey(from.computer()), signIn = from.signIn())
        else -> throw BadBytes("ShownOfPrograms $variant")
    }
}
