// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.programs.Card as CardOfPrograms
import io.cortexkit.alfonso.bridge.programs.Explanation as ExplanationOfPrograms
import io.cortexkit.alfonso.bridge.programs.FailedWhy as FailedWhyOfPrograms
import io.cortexkit.alfonso.bridge.programs.InstallKind as InstallKindOfPrograms
import io.cortexkit.alfonso.bridge.programs.Line as LineOfPrograms
import io.cortexkit.alfonso.bridge.programs.ModelsWhy as ModelsWhyOfPrograms
import io.cortexkit.alfonso.bridge.programs.Needs as NeedsOfPrograms
import io.cortexkit.alfonso.bridge.programs.NoInstall as NoInstallOfPrograms
import io.cortexkit.alfonso.bridge.programs.Page as PageOfPrograms
import io.cortexkit.alfonso.bridge.programs.Program as ProgramOfPrograms
import io.cortexkit.alfonso.bridge.programs.Refusal as RefusalOfPrograms
import io.cortexkit.alfonso.bridge.programs.Says as SaysOfPrograms
import io.cortexkit.alfonso.bridge.programs.Sheet as SheetOfPrograms
import io.cortexkit.alfonso.bridge.programs.Shown as ShownOfPrograms

/** Each function puts one value into the buffer and returns its place there. */
internal class ProgramsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inProgramsProgram(from: ProgramOfPrograms): Int = when (from) {
        ProgramOfPrograms.ClaudeCode -> {
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.ClaudeCode)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
        ProgramOfPrograms.Antigravity -> {
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.Antigravity)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
        ProgramOfPrograms.OpenCode -> {
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.OpenCode)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
        ProgramOfPrograms.Pi -> {
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.Pi)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
        ProgramOfPrograms.ModelRunner -> {
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.ModelRunner)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
        is ProgramOfPrograms.Other -> {
            val word = text(from.word)
            FlatInProgramsProgram.startInProgramsProgram(to)
            FlatInProgramsProgram.addVariant(to, FlatInProgramsProgramVariant.Other)
            FlatInProgramsProgram.addWord(to, word)
            FlatInProgramsProgram.endInProgramsProgram(to)
        }
    }

    fun inProgramsCard(from: CardOfPrograms): Int {
        val line = inProgramsLine(from.line)
        FlatInProgramsCard.startInProgramsCard(to)
        FlatInProgramsCard.addLine(to, line)
        FlatInProgramsCard.addCouldNotBeRead(to, from.couldNotBeRead)
        FlatInProgramsCard.addSendAgain(to, from.sendAgain)
        return FlatInProgramsCard.endInProgramsCard(to)
    }

    fun inProgramsLine(from: LineOfPrograms): Int {
        val computer = text(from.computer.text)
        val program = inProgramsProgram(from.program)
        val says = inProgramsSays(from.says)
        val kind = inProgramsInstallKind(from.kind)
        val noInstall = from.noInstall?.let { inProgramsNoInstall(it) } ?: 0
        val explanation = from.explanation?.let { inProgramsExplanation(it) } ?: 0
        FlatInProgramsLine.startInProgramsLine(to)
        FlatInProgramsLine.addComputer(to, computer)
        FlatInProgramsLine.addProgram(to, program)
        FlatInProgramsLine.addSays(to, says)
        FlatInProgramsLine.addKind(to, kind)
        from.button?.let { present { FlatInProgramsLine.addButton(to, it.ordinal) } }
        FlatInProgramsLine.addNoInstall(to, noInstall)
        FlatInProgramsLine.addExplanation(to, explanation)
        return FlatInProgramsLine.endInProgramsLine(to)
    }

    fun inProgramsSays(from: SaysOfPrograms): Int = when (from) {
        is SaysOfPrograms.SwitchedOff -> {
            val progress = from.progress?.let { inProgramsBar(it) } ?: 0
            FlatInProgramsSays.startInProgramsSays(to)
            FlatInProgramsSays.addVariant(to, FlatInProgramsSaysVariant.SwitchedOff)
            FlatInProgramsSays.addProgress(to, progress)
            FlatInProgramsSays.endInProgramsSays(to)
        }
        SaysOfPrograms.Missing -> {
            FlatInProgramsSays.startInProgramsSays(to)
            FlatInProgramsSays.addVariant(to, FlatInProgramsSaysVariant.Missing)
            FlatInProgramsSays.endInProgramsSays(to)
        }
        SaysOfPrograms.Found -> {
            FlatInProgramsSays.startInProgramsSays(to)
            FlatInProgramsSays.addVariant(to, FlatInProgramsSaysVariant.Found)
            FlatInProgramsSays.endInProgramsSays(to)
        }
        is SaysOfPrograms.Broken -> {
            val version = from.version?.let { text(it) } ?: 0
            val reason = from.reason?.let { text(it.text) } ?: 0
            FlatInProgramsSays.startInProgramsSays(to)
            FlatInProgramsSays.addVariant(to, FlatInProgramsSaysVariant.Broken)
            FlatInProgramsSays.addVersion(to, version)
            FlatInProgramsSays.addReason(to, reason)
            FlatInProgramsSays.endInProgramsSays(to)
        }
        SaysOfPrograms.Asked -> {
            FlatInProgramsSays.startInProgramsSays(to)
            FlatInProgramsSays.addVariant(to, FlatInProgramsSaysVariant.Asked)
            FlatInProgramsSays.endInProgramsSays(to)
        }
        is SaysOfPrograms.Installing -> {
            val bar = inProgramsBar(from.bar)
            FlatInProgramsSays.startInProgramsSays(to)
            FlatInProgramsSays.addVariant(to, FlatInProgramsSaysVariant.Installing)
            FlatInProgramsSays.addBar(to, bar)
            FlatInProgramsSays.endInProgramsSays(to)
        }
        is SaysOfPrograms.Failed -> {
            val failedWhy = inProgramsFailedWhy(from.failedWhy)
            FlatInProgramsSays.startInProgramsSays(to)
            FlatInProgramsSays.addVariant(to, FlatInProgramsSaysVariant.Failed)
            FlatInProgramsSays.addFailedWhy(to, failedWhy)
            FlatInProgramsSays.endInProgramsSays(to)
        }
        SaysOfPrograms.Ready -> {
            FlatInProgramsSays.startInProgramsSays(to)
            FlatInProgramsSays.addVariant(to, FlatInProgramsSaysVariant.Ready)
            FlatInProgramsSays.endInProgramsSays(to)
        }
    }

    fun inProgramsBar(from: BarOfPrograms): Int = when (from) {
        BarOfPrograms.Starting -> {
            FlatInProgramsBar.startInProgramsBar(to)
            FlatInProgramsBar.addVariant(to, FlatInProgramsBarVariant.Starting)
            FlatInProgramsBar.endInProgramsBar(to)
        }
        is BarOfPrograms.Loading -> {
            FlatInProgramsBar.startInProgramsBar(to)
            FlatInProgramsBar.addVariant(to, FlatInProgramsBarVariant.Loading)
            FlatInProgramsBar.addReceived(to, from.received)
            from.total?.let { present { FlatInProgramsBar.addTotal(to, it) } }
            FlatInProgramsBar.endInProgramsBar(to)
        }
        BarOfPrograms.Checking -> {
            FlatInProgramsBar.startInProgramsBar(to)
            FlatInProgramsBar.addVariant(to, FlatInProgramsBarVariant.Checking)
            FlatInProgramsBar.endInProgramsBar(to)
        }
    }

    fun inProgramsFailedWhy(from: FailedWhyOfPrograms): Int = when (from) {
        FailedWhyOfPrograms.Download -> {
            FlatInProgramsFailedWhy.startInProgramsFailedWhy(to)
            FlatInProgramsFailedWhy.addVariant(to, FlatInProgramsFailedWhyVariant.Download)
            FlatInProgramsFailedWhy.endInProgramsFailedWhy(to)
        }
        is FailedWhyOfPrograms.Connection -> {
            FlatInProgramsFailedWhy.startInProgramsFailedWhy(to)
            FlatInProgramsFailedWhy.addVariant(to, FlatInProgramsFailedWhyVariant.Connection)
            FlatInProgramsFailedWhy.addDownloadConnection(to, from.downloadConnection.ordinal)
            FlatInProgramsFailedWhy.endInProgramsFailedWhy(to)
        }
        FailedWhyOfPrograms.TookTooLong -> {
            FlatInProgramsFailedWhy.startInProgramsFailedWhy(to)
            FlatInProgramsFailedWhy.addVariant(to, FlatInProgramsFailedWhyVariant.TookTooLong)
            FlatInProgramsFailedWhy.endInProgramsFailedWhy(to)
        }
        is FailedWhyOfPrograms.Message -> {
            val theirWords = text(from.theirWords.text)
            FlatInProgramsFailedWhy.startInProgramsFailedWhy(to)
            FlatInProgramsFailedWhy.addVariant(to, FlatInProgramsFailedWhyVariant.Message)
            FlatInProgramsFailedWhy.addTheirWords(to, theirWords)
            FlatInProgramsFailedWhy.endInProgramsFailedWhy(to)
        }
        FailedWhyOfPrograms.WrongFile -> {
            FlatInProgramsFailedWhy.startInProgramsFailedWhy(to)
            FlatInProgramsFailedWhy.addVariant(to, FlatInProgramsFailedWhyVariant.WrongFile)
            FlatInProgramsFailedWhy.endInProgramsFailedWhy(to)
        }
        FailedWhyOfPrograms.DiskFull -> {
            FlatInProgramsFailedWhy.startInProgramsFailedWhy(to)
            FlatInProgramsFailedWhy.addVariant(to, FlatInProgramsFailedWhyVariant.DiskFull)
            FlatInProgramsFailedWhy.endInProgramsFailedWhy(to)
        }
        FailedWhyOfPrograms.UnsafePath -> {
            FlatInProgramsFailedWhy.startInProgramsFailedWhy(to)
            FlatInProgramsFailedWhy.addVariant(to, FlatInProgramsFailedWhyVariant.UnsafePath)
            FlatInProgramsFailedWhy.endInProgramsFailedWhy(to)
        }
        FailedWhyOfPrograms.Internal -> {
            FlatInProgramsFailedWhy.startInProgramsFailedWhy(to)
            FlatInProgramsFailedWhy.addVariant(to, FlatInProgramsFailedWhyVariant.Internal)
            FlatInProgramsFailedWhy.endInProgramsFailedWhy(to)
        }
        FailedWhyOfPrograms.Other -> {
            FlatInProgramsFailedWhy.startInProgramsFailedWhy(to)
            FlatInProgramsFailedWhy.addVariant(to, FlatInProgramsFailedWhyVariant.Other)
            FlatInProgramsFailedWhy.endInProgramsFailedWhy(to)
        }
    }

    fun inProgramsInstallKind(from: InstallKindOfPrograms): Int = when (from) {
        InstallKindOfPrograms.Install -> {
            FlatInProgramsInstallKind.startInProgramsInstallKind(to)
            FlatInProgramsInstallKind.addVariant(to, FlatInProgramsInstallKindVariant.Install)
            FlatInProgramsInstallKind.endInProgramsInstallKind(to)
        }
        is InstallKindOfPrograms.SetUp -> {
            val version = from.version?.let { text(it) } ?: 0
            FlatInProgramsInstallKind.startInProgramsInstallKind(to)
            FlatInProgramsInstallKind.addVariant(to, FlatInProgramsInstallKindVariant.SetUp)
            FlatInProgramsInstallKind.addVersion(to, version)
            FlatInProgramsInstallKind.endInProgramsInstallKind(to)
        }
        is InstallKindOfPrograms.Beside -> {
            val broken = inProgramsBroken(from.broken)
            FlatInProgramsInstallKind.startInProgramsInstallKind(to)
            FlatInProgramsInstallKind.addVariant(to, FlatInProgramsInstallKindVariant.Beside)
            FlatInProgramsInstallKind.addBroken(to, broken)
            FlatInProgramsInstallKind.endInProgramsInstallKind(to)
        }
        is InstallKindOfPrograms.BesideOpenCode1 -> {
            val broken = inProgramsBroken(from.broken)
            FlatInProgramsInstallKind.startInProgramsInstallKind(to)
            FlatInProgramsInstallKind.addVariant(to, FlatInProgramsInstallKindVariant.BesideOpenCode1)
            FlatInProgramsInstallKind.addBroken(to, broken)
            FlatInProgramsInstallKind.endInProgramsInstallKind(to)
        }
    }

    fun inProgramsBroken(from: BrokenOfPrograms): Int {
        val version = from.version?.let { text(it) } ?: 0
        val reason = from.reason?.let { text(it.text) } ?: 0
        FlatInProgramsBroken.startInProgramsBroken(to)
        FlatInProgramsBroken.addVersion(to, version)
        FlatInProgramsBroken.addReason(to, reason)
        return FlatInProgramsBroken.endInProgramsBroken(to)
    }

    fun inProgramsNoInstall(from: NoInstallOfPrograms): Int = when (from) {
        NoInstallOfPrograms.There -> {
            FlatInProgramsNoInstall.startInProgramsNoInstall(to)
            FlatInProgramsNoInstall.addVariant(to, FlatInProgramsNoInstallVariant.There)
            FlatInProgramsNoInstall.endInProgramsNoInstall(to)
        }
        NoInstallOfPrograms.NoList -> {
            FlatInProgramsNoInstall.startInProgramsNoInstall(to)
            FlatInProgramsNoInstall.addVariant(to, FlatInProgramsNoInstallVariant.NoList)
            FlatInProgramsNoInstall.endInProgramsNoInstall(to)
        }
        NoInstallOfPrograms.NoVersion -> {
            FlatInProgramsNoInstall.startInProgramsNoInstall(to)
            FlatInProgramsNoInstall.addVariant(to, FlatInProgramsNoInstallVariant.NoVersion)
            FlatInProgramsNoInstall.endInProgramsNoInstall(to)
        }
        NoInstallOfPrograms.NoPi -> {
            FlatInProgramsNoInstall.startInProgramsNoInstall(to)
            FlatInProgramsNoInstall.addVariant(to, FlatInProgramsNoInstallVariant.NoPi)
            FlatInProgramsNoInstall.endInProgramsNoInstall(to)
        }
        is NoInstallOfPrograms.Broken -> {
            val broken = inProgramsBroken(from.broken)
            FlatInProgramsNoInstall.startInProgramsNoInstall(to)
            FlatInProgramsNoInstall.addVariant(to, FlatInProgramsNoInstallVariant.Broken)
            FlatInProgramsNoInstall.addBroken(to, broken)
            FlatInProgramsNoInstall.endInProgramsNoInstall(to)
        }
        is NoInstallOfPrograms.Unavailable -> {
            val theirWords = text(from.theirWords.text)
            FlatInProgramsNoInstall.startInProgramsNoInstall(to)
            FlatInProgramsNoInstall.addVariant(to, FlatInProgramsNoInstallVariant.Unavailable)
            FlatInProgramsNoInstall.addTheirWords(to, theirWords)
            FlatInProgramsNoInstall.endInProgramsNoInstall(to)
        }
        is NoInstallOfPrograms.NamedInSettings -> {
            val reason = from.reason?.let { text(it.text) } ?: 0
            FlatInProgramsNoInstall.startInProgramsNoInstall(to)
            FlatInProgramsNoInstall.addVariant(to, FlatInProgramsNoInstallVariant.NamedInSettings)
            FlatInProgramsNoInstall.addReason(to, reason)
            FlatInProgramsNoInstall.endInProgramsNoInstall(to)
        }
    }

    fun inProgramsExplanation(from: ExplanationOfPrograms): Int {
        val trouble = all.causes.inCausesTrouble(from.trouble)
        FlatInProgramsExplanation.startInProgramsExplanation(to)
        FlatInProgramsExplanation.addPlace(to, from.place.ordinal)
        FlatInProgramsExplanation.addTrouble(to, trouble)
        return FlatInProgramsExplanation.endInProgramsExplanation(to)
    }

    fun inProgramsNeeds(from: NeedsOfPrograms): Int {
        val lines = places(from.lines) { inProgramsLine(it) }
        FlatInProgramsNeeds.startInProgramsNeeds(to)
        FlatInProgramsNeeds.addLines(to, lines)
        FlatInProgramsNeeds.addIsKnown(to, from.isKnown)
        return FlatInProgramsNeeds.endInProgramsNeeds(to)
    }

    fun inProgramsSheet(from: SheetOfPrograms): Int {
        val computer = text(from.computer.text)
        val program = inProgramsProgram(from.program)
        val kind = inProgramsInstallKind(from.kind)
        val page = inProgramsPage(from.page)
        val buttons = ordinals(from.buttons) { it.ordinal }
        val explanation = from.explanation?.let { inProgramsExplanation(it) } ?: 0
        FlatInProgramsSheet.startInProgramsSheet(to)
        FlatInProgramsSheet.addId(to, from.id.number)
        FlatInProgramsSheet.addComputer(to, computer)
        FlatInProgramsSheet.addProgram(to, program)
        FlatInProgramsSheet.addKind(to, kind)
        FlatInProgramsSheet.addPage(to, page)
        FlatInProgramsSheet.addButtons(to, buttons)
        FlatInProgramsSheet.addIsConnected(to, from.isConnected)
        FlatInProgramsSheet.addExplanation(to, explanation)
        return FlatInProgramsSheet.endInProgramsSheet(to)
    }

    fun inProgramsPage(from: PageOfPrograms): Int = when (from) {
        is PageOfPrograms.SwitchedOff -> {
            val progress = from.progress?.let { inProgramsBar(it) } ?: 0
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.SwitchedOff)
            FlatInProgramsPage.addProgress(to, progress)
            FlatInProgramsPage.endInProgramsPage(to)
        }
        PageOfPrograms.Looking -> {
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.Looking)
            FlatInProgramsPage.endInProgramsPage(to)
        }
        PageOfPrograms.NotReached -> {
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.NotReached)
            FlatInProgramsPage.endInProgramsPage(to)
        }
        is PageOfPrograms.Asks -> {
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.Asks)
            from.size?.let { present { FlatInProgramsPage.addSize(to, it) } }
            FlatInProgramsPage.endInProgramsPage(to)
        }
        PageOfPrograms.Asked -> {
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.Asked)
            FlatInProgramsPage.endInProgramsPage(to)
        }
        is PageOfPrograms.Runs -> {
            val bar = inProgramsBar(from.bar)
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.Runs)
            FlatInProgramsPage.addBar(to, bar)
            FlatInProgramsPage.endInProgramsPage(to)
        }
        PageOfPrograms.Ready -> {
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.Ready)
            FlatInProgramsPage.endInProgramsPage(to)
        }
        is PageOfPrograms.Failed -> {
            val why = inProgramsFailedWhy(from.why)
            val reason = from.reason?.let { text(it.text) } ?: 0
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.Failed)
            FlatInProgramsPage.addWhy(to, why)
            FlatInProgramsPage.addReason(to, reason)
            FlatInProgramsPage.endInProgramsPage(to)
        }
        is PageOfPrograms.Refused -> {
            val refusal = inProgramsRefusal(from.refusal)
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.Refused)
            FlatInProgramsPage.addRefusal(to, refusal)
            FlatInProgramsPage.endInProgramsPage(to)
        }
        PageOfPrograms.NotSent -> {
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.NotSent)
            FlatInProgramsPage.endInProgramsPage(to)
        }
        PageOfPrograms.NotConfirmed -> {
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.NotConfirmed)
            FlatInProgramsPage.endInProgramsPage(to)
        }
        is PageOfPrograms.NoInstall -> {
            val noInstall = inProgramsNoInstall(from.noInstall)
            FlatInProgramsPage.startInProgramsPage(to)
            FlatInProgramsPage.addVariant(to, FlatInProgramsPageVariant.NoInstall)
            FlatInProgramsPage.addNoInstall(to, noInstall)
            FlatInProgramsPage.endInProgramsPage(to)
        }
    }

    fun inProgramsRefusal(from: RefusalOfPrograms): Int = when (from) {
        RefusalOfPrograms.NoList -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.NoList)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.NotListed -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.NotListed)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.Busy -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.Busy)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.AlreadyAsking -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.AlreadyAsking)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.TooManyQuestions -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.TooManyQuestions)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.NobodyAnswered -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.NobodyAnswered)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        is RefusalOfPrograms.Message -> {
            val theirWords = text(from.theirWords.text)
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.Message)
            FlatInProgramsRefusal.addTheirWords(to, theirWords)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.UpdateRequired -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.UpdateRequired)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.UnsupportedPlatform -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.UnsupportedPlatform)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        is RefusalOfPrograms.NamedInSettings -> {
            val reason = from.reason?.let { text(it.text) } ?: 0
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.NamedInSettings)
            FlatInProgramsRefusal.addReason(to, reason)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.ListDamaged -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.ListDamaged)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.StateDamaged -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.StateDamaged)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.UnsafePath -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.UnsafePath)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.NotManaged -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.NotManaged)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.NotInstalled -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.NotInstalled)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.Invalid -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.Invalid)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.NotVerified -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.NotVerified)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
        RefusalOfPrograms.Other -> {
            FlatInProgramsRefusal.startInProgramsRefusal(to)
            FlatInProgramsRefusal.addVariant(to, FlatInProgramsRefusalVariant.Other)
            FlatInProgramsRefusal.endInProgramsRefusal(to)
        }
    }

    fun inProgramsModelsWhy(from: ModelsWhyOfPrograms): Int = when (from) {
        is ModelsWhyOfPrograms.Program -> {
            val line = inProgramsLine(from.line)
            FlatInProgramsModelsWhy.startInProgramsModelsWhy(to)
            FlatInProgramsModelsWhy.addVariant(to, FlatInProgramsModelsWhyVariant.Program)
            FlatInProgramsModelsWhy.addLine(to, line)
            FlatInProgramsModelsWhy.endInProgramsModelsWhy(to)
        }
        ModelsWhyOfPrograms.Pending -> {
            FlatInProgramsModelsWhy.startInProgramsModelsWhy(to)
            FlatInProgramsModelsWhy.addVariant(to, FlatInProgramsModelsWhyVariant.Pending)
            FlatInProgramsModelsWhy.endInProgramsModelsWhy(to)
        }
        ModelsWhyOfPrograms.NoLoginFits -> {
            FlatInProgramsModelsWhy.startInProgramsModelsWhy(to)
            FlatInProgramsModelsWhy.addVariant(to, FlatInProgramsModelsWhyVariant.NoLoginFits)
            FlatInProgramsModelsWhy.endInProgramsModelsWhy(to)
        }
        ModelsWhyOfPrograms.SwitchedOff -> {
            FlatInProgramsModelsWhy.startInProgramsModelsWhy(to)
            FlatInProgramsModelsWhy.addVariant(to, FlatInProgramsModelsWhyVariant.SwitchedOff)
            FlatInProgramsModelsWhy.endInProgramsModelsWhy(to)
        }
        ModelsWhyOfPrograms.KeysWithheld -> {
            FlatInProgramsModelsWhy.startInProgramsModelsWhy(to)
            FlatInProgramsModelsWhy.addVariant(to, FlatInProgramsModelsWhyVariant.KeysWithheld)
            FlatInProgramsModelsWhy.endInProgramsModelsWhy(to)
        }
    }

    fun inProgramsShown(from: ShownOfPrograms): Int = when (from) {
        is ShownOfPrograms.Card -> {
            val card = text(from.card.text)
            FlatInProgramsShown.startInProgramsShown(to)
            FlatInProgramsShown.addVariant(to, FlatInProgramsShownVariant.Card)
            FlatInProgramsShown.addCard(to, card)
            FlatInProgramsShown.endInProgramsShown(to)
        }
        is ShownOfPrograms.SignIn -> {
            val computer = text(from.computer.text)
            val signIn = text(from.signIn)
            FlatInProgramsShown.startInProgramsShown(to)
            FlatInProgramsShown.addVariant(to, FlatInProgramsShownVariant.SignIn)
            FlatInProgramsShown.addComputer(to, computer)
            FlatInProgramsShown.addSignIn(to, signIn)
            FlatInProgramsShown.endInProgramsShown(to)
        }
    }
}
