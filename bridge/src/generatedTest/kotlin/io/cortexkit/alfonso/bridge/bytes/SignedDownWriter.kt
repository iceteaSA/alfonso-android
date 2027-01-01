// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InSignedAbility as FlatInSignedAbility
import io.cortexkit.alfonso.bridge.flat.InSignedApplies as FlatInSignedApplies
import io.cortexkit.alfonso.bridge.flat.InSignedAppliesVariant as FlatInSignedAppliesVariant
import io.cortexkit.alfonso.bridge.flat.InSignedAsker as FlatInSignedAsker
import io.cortexkit.alfonso.bridge.flat.InSignedAutomation as FlatInSignedAutomation
import io.cortexkit.alfonso.bridge.flat.InSignedChange as FlatInSignedChange
import io.cortexkit.alfonso.bridge.flat.InSignedChoice as FlatInSignedChoice
import io.cortexkit.alfonso.bridge.flat.InSignedComputer as FlatInSignedComputer
import io.cortexkit.alfonso.bridge.flat.InSignedDestination as FlatInSignedDestination
import io.cortexkit.alfonso.bridge.flat.InSignedDestinationVariant as FlatInSignedDestinationVariant
import io.cortexkit.alfonso.bridge.flat.InSignedEntry as FlatInSignedEntry
import io.cortexkit.alfonso.bridge.flat.InSignedFacts as FlatInSignedFacts
import io.cortexkit.alfonso.bridge.flat.InSignedFactsVariant as FlatInSignedFactsVariant
import io.cortexkit.alfonso.bridge.flat.InSignedFile as FlatInSignedFile
import io.cortexkit.alfonso.bridge.flat.InSignedFileState as FlatInSignedFileState
import io.cortexkit.alfonso.bridge.flat.InSignedFileStateVariant as FlatInSignedFileStateVariant
import io.cortexkit.alfonso.bridge.flat.InSignedHolder as FlatInSignedHolder
import io.cortexkit.alfonso.bridge.flat.InSignedHolderVariant as FlatInSignedHolderVariant
import io.cortexkit.alfonso.bridge.flat.InSignedInstall as FlatInSignedInstall
import io.cortexkit.alfonso.bridge.flat.InSignedInstallPermission as FlatInSignedInstallPermission
import io.cortexkit.alfonso.bridge.flat.InSignedInstallRequest as FlatInSignedInstallRequest
import io.cortexkit.alfonso.bridge.flat.InSignedInstallWants as FlatInSignedInstallWants
import io.cortexkit.alfonso.bridge.flat.InSignedInstallWantsVariant as FlatInSignedInstallWantsVariant
import io.cortexkit.alfonso.bridge.flat.InSignedLasts as FlatInSignedLasts
import io.cortexkit.alfonso.bridge.flat.InSignedLastsVariant as FlatInSignedLastsVariant
import io.cortexkit.alfonso.bridge.flat.InSignedLaunch as FlatInSignedLaunch
import io.cortexkit.alfonso.bridge.flat.InSignedLaunchVariant as FlatInSignedLaunchVariant
import io.cortexkit.alfonso.bridge.flat.InSignedModuleEffect as FlatInSignedModuleEffect
import io.cortexkit.alfonso.bridge.flat.InSignedModuleStart as FlatInSignedModuleStart
import io.cortexkit.alfonso.bridge.flat.InSignedNamed as FlatInSignedNamed
import io.cortexkit.alfonso.bridge.flat.InSignedOnlyNo as FlatInSignedOnlyNo
import io.cortexkit.alfonso.bridge.flat.InSignedOnlyNoVariant as FlatInSignedOnlyNoVariant
import io.cortexkit.alfonso.bridge.flat.InSignedPart as FlatInSignedPart
import io.cortexkit.alfonso.bridge.flat.InSignedPartVariant as FlatInSignedPartVariant
import io.cortexkit.alfonso.bridge.flat.InSignedPermission as FlatInSignedPermission
import io.cortexkit.alfonso.bridge.flat.InSignedPermissionLine as FlatInSignedPermissionLine
import io.cortexkit.alfonso.bridge.flat.InSignedPolicy as FlatInSignedPolicy
import io.cortexkit.alfonso.bridge.flat.InSignedPolicyVariant as FlatInSignedPolicyVariant
import io.cortexkit.alfonso.bridge.flat.InSignedProgramChange as FlatInSignedProgramChange
import io.cortexkit.alfonso.bridge.flat.InSignedProgramFile as FlatInSignedProgramFile
import io.cortexkit.alfonso.bridge.flat.InSignedProgramFileVariant as FlatInSignedProgramFileVariant
import io.cortexkit.alfonso.bridge.flat.InSignedReach as FlatInSignedReach
import io.cortexkit.alfonso.bridge.flat.InSignedReachVariant as FlatInSignedReachVariant
import io.cortexkit.alfonso.bridge.flat.InSignedRecord as FlatInSignedRecord
import io.cortexkit.alfonso.bridge.flat.InSignedRecoveryTransfer as FlatInSignedRecoveryTransfer
import io.cortexkit.alfonso.bridge.flat.InSignedReplacesUnreadable as FlatInSignedReplacesUnreadable
import io.cortexkit.alfonso.bridge.flat.InSignedRequest as FlatInSignedRequest
import io.cortexkit.alfonso.bridge.flat.InSignedResource as FlatInSignedResource
import io.cortexkit.alfonso.bridge.flat.InSignedRollbackProgram as FlatInSignedRollbackProgram
import io.cortexkit.alfonso.bridge.flat.InSignedRow as FlatInSignedRow
import io.cortexkit.alfonso.bridge.flat.InSignedRule as FlatInSignedRule
import io.cortexkit.alfonso.bridge.flat.InSignedRunsOn as FlatInSignedRunsOn
import io.cortexkit.alfonso.bridge.flat.InSignedRunsOnVariant as FlatInSignedRunsOnVariant
import io.cortexkit.alfonso.bridge.flat.InSignedSafetyLevelChange as FlatInSignedSafetyLevelChange
import io.cortexkit.alfonso.bridge.flat.InSignedSecretUse as FlatInSignedSecretUse
import io.cortexkit.alfonso.bridge.flat.InSignedSettings as FlatInSignedSettings
import io.cortexkit.alfonso.bridge.flat.InSignedSource as FlatInSignedSource
import io.cortexkit.alfonso.bridge.flat.InSignedSourceVariant as FlatInSignedSourceVariant
import io.cortexkit.alfonso.bridge.flat.InSignedSubject as FlatInSignedSubject
import io.cortexkit.alfonso.bridge.flat.InSignedSyncedVersion as FlatInSignedSyncedVersion
import io.cortexkit.alfonso.bridge.flat.InSignedTakesEffect as FlatInSignedTakesEffect
import io.cortexkit.alfonso.bridge.flat.InSignedTiming as FlatInSignedTiming
import io.cortexkit.alfonso.bridge.flat.InSignedTransferEnd as FlatInSignedTransferEnd
import io.cortexkit.alfonso.bridge.flat.InSignedTransferEndVariant as FlatInSignedTransferEndVariant
import io.cortexkit.alfonso.bridge.flat.InSignedTransferNames as FlatInSignedTransferNames
import io.cortexkit.alfonso.bridge.flat.InSignedUse as FlatInSignedUse
import io.cortexkit.alfonso.bridge.flat.InSignedValue as FlatInSignedValue
import io.cortexkit.alfonso.bridge.flat.InSignedValueVariant as FlatInSignedValueVariant
import io.cortexkit.alfonso.bridge.flat.InSignedVault as FlatInSignedVault
import io.cortexkit.alfonso.bridge.flat.InSignedVaultAccess as FlatInSignedVaultAccess
import io.cortexkit.alfonso.bridge.flat.InSignedVaultChange as FlatInSignedVaultChange
import io.cortexkit.alfonso.bridge.flat.InSignedVaultChangeVariant as FlatInSignedVaultChangeVariant
import io.cortexkit.alfonso.bridge.flat.InSignedVaultEntries as FlatInSignedVaultEntries
import io.cortexkit.alfonso.bridge.flat.InSignedVaultEntriesVariant as FlatInSignedVaultEntriesVariant
import io.cortexkit.alfonso.bridge.flat.InSignedVaultGrant as FlatInSignedVaultGrant
import io.cortexkit.alfonso.bridge.flat.InSignedVaultRequest as FlatInSignedVaultRequest
import io.cortexkit.alfonso.bridge.flat.InSignedWants as FlatInSignedWants
import io.cortexkit.alfonso.bridge.flat.InSignedWantsVariant as FlatInSignedWantsVariant
import io.cortexkit.alfonso.bridge.flat.InSignedWho as FlatInSignedWho
import io.cortexkit.alfonso.bridge.flat.InSignedWhoVariant as FlatInSignedWhoVariant
import io.cortexkit.alfonso.bridge.flat.PairOfI64AndI64 as FlatPairOfI64AndI64
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndInSignedValue as FlatPairOfTextAndInSignedValue
import io.cortexkit.alfonso.bridge.signed.Ability as AbilityOfSigned
import io.cortexkit.alfonso.bridge.signed.Applies as AppliesOfSigned
import io.cortexkit.alfonso.bridge.signed.Asker as AskerOfSigned
import io.cortexkit.alfonso.bridge.signed.Automation as AutomationOfSigned
import io.cortexkit.alfonso.bridge.signed.Change as ChangeOfSigned
import io.cortexkit.alfonso.bridge.signed.Choice as ChoiceOfSigned
import io.cortexkit.alfonso.bridge.signed.Computer as ComputerOfSigned
import io.cortexkit.alfonso.bridge.signed.Destination as DestinationOfSigned
import io.cortexkit.alfonso.bridge.signed.Entry as EntryOfSigned
import io.cortexkit.alfonso.bridge.signed.Facts as FactsOfSigned
import io.cortexkit.alfonso.bridge.signed.File as FileOfSigned
import io.cortexkit.alfonso.bridge.signed.FileState as FileStateOfSigned
import io.cortexkit.alfonso.bridge.signed.Holder as HolderOfSigned
import io.cortexkit.alfonso.bridge.signed.Install as InstallOfSigned
import io.cortexkit.alfonso.bridge.signed.InstallPermission as InstallPermissionOfSigned
import io.cortexkit.alfonso.bridge.signed.InstallRequest as InstallRequestOfSigned
import io.cortexkit.alfonso.bridge.signed.InstallWants as InstallWantsOfSigned
import io.cortexkit.alfonso.bridge.signed.Lasts as LastsOfSigned
import io.cortexkit.alfonso.bridge.signed.Launch as LaunchOfSigned
import io.cortexkit.alfonso.bridge.signed.ModuleEffect as ModuleEffectOfSigned
import io.cortexkit.alfonso.bridge.signed.ModuleStart as ModuleStartOfSigned
import io.cortexkit.alfonso.bridge.signed.Named as NamedOfSigned
import io.cortexkit.alfonso.bridge.signed.OnlyNo as OnlyNoOfSigned
import io.cortexkit.alfonso.bridge.signed.Part as PartOfSigned
import io.cortexkit.alfonso.bridge.signed.Permission as PermissionOfSigned
import io.cortexkit.alfonso.bridge.signed.PermissionLine as PermissionLineOfSigned
import io.cortexkit.alfonso.bridge.signed.Policy as PolicyOfSigned
import io.cortexkit.alfonso.bridge.signed.ProgramChange as ProgramChangeOfSigned
import io.cortexkit.alfonso.bridge.signed.ProgramFile as ProgramFileOfSigned
import io.cortexkit.alfonso.bridge.signed.Reach as ReachOfSigned
import io.cortexkit.alfonso.bridge.signed.Record as RecordOfSigned
import io.cortexkit.alfonso.bridge.signed.RecoveryTransfer as RecoveryTransferOfSigned
import io.cortexkit.alfonso.bridge.signed.ReplacesUnreadable as ReplacesUnreadableOfSigned
import io.cortexkit.alfonso.bridge.signed.Request as RequestOfSigned
import io.cortexkit.alfonso.bridge.signed.Resource as ResourceOfSigned
import io.cortexkit.alfonso.bridge.signed.RollbackProgram as RollbackProgramOfSigned
import io.cortexkit.alfonso.bridge.signed.Row as RowOfSigned
import io.cortexkit.alfonso.bridge.signed.Rule as RuleOfSigned
import io.cortexkit.alfonso.bridge.signed.RunsOn as RunsOnOfSigned
import io.cortexkit.alfonso.bridge.signed.SafetyLevelChange as SafetyLevelChangeOfSigned
import io.cortexkit.alfonso.bridge.signed.SecretUse as SecretUseOfSigned
import io.cortexkit.alfonso.bridge.signed.Settings as SettingsOfSigned
import io.cortexkit.alfonso.bridge.signed.Source as SourceOfSigned
import io.cortexkit.alfonso.bridge.signed.Subject as SubjectOfSigned
import io.cortexkit.alfonso.bridge.signed.SyncedVersion as SyncedVersionOfSigned
import io.cortexkit.alfonso.bridge.signed.TakesEffect as TakesEffectOfSigned
import io.cortexkit.alfonso.bridge.signed.Timing as TimingOfSigned
import io.cortexkit.alfonso.bridge.signed.TransferEnd as TransferEndOfSigned
import io.cortexkit.alfonso.bridge.signed.TransferNames as TransferNamesOfSigned
import io.cortexkit.alfonso.bridge.signed.Use as UseOfSigned
import io.cortexkit.alfonso.bridge.signed.Value as ValueOfSigned
import io.cortexkit.alfonso.bridge.signed.Vault as VaultOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultAccess as VaultAccessOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultChange as VaultChangeOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultEntries as VaultEntriesOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultGrant as VaultGrantOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultRequest as VaultRequestOfSigned
import io.cortexkit.alfonso.bridge.signed.Wants as WantsOfSigned
import io.cortexkit.alfonso.bridge.signed.Who as WhoOfSigned

/** Each function puts one value into the buffer and returns its place there. */
internal class SignedDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inSignedPart(from: PartOfSigned): Int = when (from) {
        PartOfSigned.Itself -> {
            FlatInSignedPart.startInSignedPart(to)
            FlatInSignedPart.addVariant(to, FlatInSignedPartVariant.Itself)
            FlatInSignedPart.endInSignedPart(to)
        }
        PartOfSigned.Worker -> {
            FlatInSignedPart.startInSignedPart(to)
            FlatInSignedPart.addVariant(to, FlatInSignedPartVariant.Worker)
            FlatInSignedPart.endInSignedPart(to)
        }
        is PartOfSigned.Other -> {
            val word = text(from.word)
            FlatInSignedPart.startInSignedPart(to)
            FlatInSignedPart.addVariant(to, FlatInSignedPartVariant.Other)
            FlatInSignedPart.addWord(to, word)
            FlatInSignedPart.endInSignedPart(to)
        }
    }

    fun inSignedNamed(from: NamedOfSigned): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        val namedBy = text(from.namedBy)
        FlatInSignedNamed.startInSignedNamed(to)
        FlatInSignedNamed.addId(to, id)
        FlatInSignedNamed.addName(to, name)
        FlatInSignedNamed.addNamedBy(to, namedBy)
        FlatInSignedNamed.addNeedsId(to, from.needsId)
        return FlatInSignedNamed.endInSignedNamed(to)
    }

    fun inSignedWho(from: WhoOfSigned): Int = when (from) {
        is WhoOfSigned.Plugin -> {
            val name = text(from.name)
            FlatInSignedWho.startInSignedWho(to)
            FlatInSignedWho.addVariant(to, FlatInSignedWhoVariant.Plugin)
            FlatInSignedWho.addName(to, name)
            FlatInSignedWho.endInSignedWho(to)
        }
        is WhoOfSigned.Module -> {
            val name = text(from.name)
            FlatInSignedWho.startInSignedWho(to)
            FlatInSignedWho.addVariant(to, FlatInSignedWhoVariant.Module)
            FlatInSignedWho.addName(to, name)
            FlatInSignedWho.endInSignedWho(to)
        }
    }

    fun inSignedTransferNames(from: TransferNamesOfSigned): Int {
        val sender = text(from.sender)
        val senderId = text(from.senderId)
        val receiver = text(from.receiver)
        val receiverId = text(from.receiverId)
        FlatInSignedTransferNames.startInSignedTransferNames(to)
        FlatInSignedTransferNames.addSender(to, sender)
        FlatInSignedTransferNames.addSenderId(to, senderId)
        FlatInSignedTransferNames.addReceiver(to, receiver)
        FlatInSignedTransferNames.addReceiverId(to, receiverId)
        return FlatInSignedTransferNames.endInSignedTransferNames(to)
    }

    fun inSignedPermissionLine(from: PermissionLineOfSigned): Int {
        val text = text(from.text)
        val leavesOut = places(from.leavesOut) { text(it) }
        FlatInSignedPermissionLine.startInSignedPermissionLine(to)
        FlatInSignedPermissionLine.addText(to, text)
        FlatInSignedPermissionLine.addLeavesOut(to, leavesOut)
        return FlatInSignedPermissionLine.endInSignedPermissionLine(to)
    }

    fun inSignedPermission(from: PermissionOfSigned): Int {
        val issuer = text(from.issuer)
        val rows = places(from.rows) { inSignedRow(it) }
        val computers = places(from.computers) { inSignedComputer(it) }
        val replaces = places(from.replaces) { text(it) }
        val records = places(from.records) { inSignedRecord(it) }
        val request = from.request?.let { inSignedVaultRequest(it) } ?: 0
        FlatInSignedPermission.startInSignedPermission(to)
        FlatInSignedPermission.addIssuer(to, issuer)
        FlatInSignedPermission.addDecision(to, from.decision.ordinal)
        FlatInSignedPermission.addRows(to, rows)
        FlatInSignedPermission.addComputers(to, computers)
        FlatInSignedPermission.addReplaces(to, replaces)
        FlatInSignedPermission.addRecords(to, records)
        FlatInSignedPermission.addRequest(to, request)
        return FlatInSignedPermission.endInSignedPermission(to)
    }

    fun inSignedRow(from: RowOfSigned): Int {
        val holder = inSignedHolder(from.holder)
        val subject = inSignedSubject(from.subject)
        val resource = from.resource?.let { inSignedResource(it) } ?: 0
        val abilities = places(from.abilities) { inSignedAbility(it) }
        val methods = places(from.methods) { text(it) }
        FlatInSignedRow.startInSignedRow(to)
        FlatInSignedRow.addHolder(to, holder)
        FlatInSignedRow.addSubject(to, subject)
        FlatInSignedRow.addResource(to, resource)
        FlatInSignedRow.addAbilities(to, abilities)
        FlatInSignedRow.addSignsIn(to, from.signsIn)
        FlatInSignedRow.addMethods(to, methods)
        return FlatInSignedRow.endInSignedRow(to)
    }

    fun inSignedHolder(from: HolderOfSigned): Int = when (from) {
        is HolderOfSigned.Fonso -> {
            val name = inSignedNamed(from.name)
            FlatInSignedHolder.startInSignedHolder(to)
            FlatInSignedHolder.addVariant(to, FlatInSignedHolderVariant.Fonso)
            FlatInSignedHolder.addName(to, name)
            from.workers?.let { present { FlatInSignedHolder.addWorkers(to, it) } }
            FlatInSignedHolder.endInSignedHolder(to)
        }
        is HolderOfSigned.Project -> {
            val named = inSignedNamed(from.named)
            FlatInSignedHolder.startInSignedHolder(to)
            FlatInSignedHolder.addVariant(to, FlatInSignedHolderVariant.Project)
            FlatInSignedHolder.addNamed(to, named)
            FlatInSignedHolder.endInSignedHolder(to)
        }
        is HolderOfSigned.Package -> {
            val named = inSignedNamed(from.named)
            FlatInSignedHolder.startInSignedHolder(to)
            FlatInSignedHolder.addVariant(to, FlatInSignedHolderVariant.Package)
            FlatInSignedHolder.addNamed(to, named)
            FlatInSignedHolder.endInSignedHolder(to)
        }
        HolderOfSigned.Computer -> {
            FlatInSignedHolder.startInSignedHolder(to)
            FlatInSignedHolder.addVariant(to, FlatInSignedHolderVariant.Computer)
            FlatInSignedHolder.endInSignedHolder(to)
        }
        is HolderOfSigned.Automation -> {
            val automation = inSignedAutomation(from.automation)
            FlatInSignedHolder.startInSignedHolder(to)
            FlatInSignedHolder.addVariant(to, FlatInSignedHolderVariant.Automation)
            FlatInSignedHolder.addAutomation(to, automation)
            FlatInSignedHolder.endInSignedHolder(to)
        }
    }

    fun inSignedAutomation(from: AutomationOfSigned): Int {
        val flowId = text(from.flowId)
        val installId = text(from.installId)
        val codeHash = text(from.codeHash)
        val computer = from.computer?.let { inSignedComputer(it) } ?: 0
        FlatInSignedAutomation.startInSignedAutomation(to)
        FlatInSignedAutomation.addFlowId(to, flowId)
        FlatInSignedAutomation.addInstallId(to, installId)
        FlatInSignedAutomation.addVersion(to, from.version)
        FlatInSignedAutomation.addCodeHash(to, codeHash)
        FlatInSignedAutomation.addComputer(to, computer)
        return FlatInSignedAutomation.endInSignedAutomation(to)
    }

    fun inSignedComputer(from: ComputerOfSigned): Int {
        val machineId = text(from.machineId)
        val shortId = text(from.shortId)
        val name = from.name?.let { text(it) } ?: 0
        val namedBy = text(from.namedBy)
        FlatInSignedComputer.startInSignedComputer(to)
        FlatInSignedComputer.addMachineId(to, machineId)
        FlatInSignedComputer.addShortId(to, shortId)
        FlatInSignedComputer.addName(to, name)
        FlatInSignedComputer.addNamedBy(to, namedBy)
        FlatInSignedComputer.addNeedsId(to, from.needsId)
        return FlatInSignedComputer.endInSignedComputer(to)
    }

    fun inSignedSubject(from: SubjectOfSigned): Int {
        val name = inSignedNamed(from.name)
        val destination = from.destination?.let { inSignedDestination(it) } ?: 0
        FlatInSignedSubject.startInSignedSubject(to)
        FlatInSignedSubject.addKind(to, from.kind.ordinal)
        FlatInSignedSubject.addName(to, name)
        FlatInSignedSubject.addDestination(to, destination)
        return FlatInSignedSubject.endInSignedSubject(to)
    }

    fun inSignedDestination(from: DestinationOfSigned): Int = when (from) {
        is DestinationOfSigned.Key -> {
            val rules = places(from.rules) { inSignedRule(it) }
            val location = text(from.location)
            FlatInSignedDestination.startInSignedDestination(to)
            FlatInSignedDestination.addVariant(to, FlatInSignedDestinationVariant.Key)
            FlatInSignedDestination.addRules(to, rules)
            FlatInSignedDestination.addLocation(to, location)
            FlatInSignedDestination.endInSignedDestination(to)
        }
        is DestinationOfSigned.Login -> {
            val origins = places(from.origins) { text(it) }
            FlatInSignedDestination.startInSignedDestination(to)
            FlatInSignedDestination.addVariant(to, FlatInSignedDestinationVariant.Login)
            FlatInSignedDestination.addOrigins(to, origins)
            FlatInSignedDestination.endInSignedDestination(to)
        }
        is DestinationOfSigned.Sudo -> {
            val users = places(from.users) { text(it) }
            val computer = inSignedComputer(from.computer)
            FlatInSignedDestination.startInSignedDestination(to)
            FlatInSignedDestination.addVariant(to, FlatInSignedDestinationVariant.Sudo)
            FlatInSignedDestination.addUsers(to, users)
            FlatInSignedDestination.addComputer(to, computer)
            FlatInSignedDestination.endInSignedDestination(to)
        }
    }

    fun inSignedRule(from: RuleOfSigned): Int {
        val host = text(from.host)
        val pathPrefix = text(from.pathPrefix)
        val text = text(from.text)
        FlatInSignedRule.startInSignedRule(to)
        FlatInSignedRule.addHost(to, host)
        from.port?.let { present { FlatInSignedRule.addPort(to, it) } }
        FlatInSignedRule.addPathPrefix(to, pathPrefix)
        FlatInSignedRule.addText(to, text)
        return FlatInSignedRule.endInSignedRule(to)
    }

    fun inSignedResource(from: ResourceOfSigned): Int {
        val key = text(from.key)
        val label = text(from.label)
        FlatInSignedResource.startInSignedResource(to)
        FlatInSignedResource.addKind(to, from.kind.ordinal)
        FlatInSignedResource.addKey(to, key)
        FlatInSignedResource.addLabel(to, label)
        return FlatInSignedResource.endInSignedResource(to)
    }

    fun inSignedAbility(from: AbilityOfSigned): Int {
        val label = text(from.label)
        val id = text(from.id)
        val digest = text(from.digest)
        FlatInSignedAbility.startInSignedAbility(to)
        FlatInSignedAbility.addEffect(to, from.effect.ordinal)
        FlatInSignedAbility.addLabel(to, label)
        FlatInSignedAbility.addId(to, id)
        FlatInSignedAbility.addDigest(to, digest)
        FlatInSignedAbility.addIsSet(to, from.isSet)
        return FlatInSignedAbility.endInSignedAbility(to)
    }

    fun inSignedRecord(from: RecordOfSigned): Int {
        val grantId = text(from.grantId)
        val fleet = text(from.fleet)
        FlatInSignedRecord.startInSignedRecord(to)
        FlatInSignedRecord.addGrantId(to, grantId)
        FlatInSignedRecord.addFleet(to, fleet)
        FlatInSignedRecord.addIssuedAtMs(to, from.issuedAtMs)
        FlatInSignedRecord.addDeliverUntilMs(to, from.deliverUntilMs)
        from.endsAtMs?.let { present { FlatInSignedRecord.addEndsAtMs(to, it) } }
        return FlatInSignedRecord.endInSignedRecord(to)
    }

    fun inSignedVaultRequest(from: VaultRequestOfSigned): Int {
        val requestId = text(from.requestId)
        val vault = text(from.vault)
        val secretVersion = text(from.secretVersion)
        val chatOwner = text(from.chatOwner)
        val chat = text(from.chat)
        val durations = places(from.durations) { text(it) }
        FlatInSignedVaultRequest.startInSignedVaultRequest(to)
        FlatInSignedVaultRequest.addRequestId(to, requestId)
        FlatInSignedVaultRequest.addVault(to, vault)
        FlatInSignedVaultRequest.addSecretVersion(to, secretVersion)
        FlatInSignedVaultRequest.addChatOwner(to, chatOwner)
        FlatInSignedVaultRequest.addChat(to, chat)
        FlatInSignedVaultRequest.addChatEpoch(to, from.chatEpoch)
        FlatInSignedVaultRequest.addDurations(to, durations)
        FlatInSignedVaultRequest.addEndsAtMs(to, from.endsAtMs)
        return FlatInSignedVaultRequest.endInSignedVaultRequest(to)
    }

    fun inSignedLasts(from: LastsOfSigned): Int = when (from) {
        LastsOfSigned.Once -> {
            FlatInSignedLasts.startInSignedLasts(to)
            FlatInSignedLasts.addVariant(to, FlatInSignedLastsVariant.Once)
            FlatInSignedLasts.endInSignedLasts(to)
        }
        LastsOfSigned.Day -> {
            FlatInSignedLasts.startInSignedLasts(to)
            FlatInSignedLasts.addVariant(to, FlatInSignedLastsVariant.Day)
            FlatInSignedLasts.endInSignedLasts(to)
        }
        is LastsOfSigned.Hour -> {
            FlatInSignedLasts.startInSignedLasts(to)
            FlatInSignedLasts.addVariant(to, FlatInSignedLastsVariant.Hour)
            FlatInSignedLasts.addEndsAtMs(to, from.endsAtMs)
            FlatInSignedLasts.endInSignedLasts(to)
        }
        is LastsOfSigned.Until -> {
            FlatInSignedLasts.startInSignedLasts(to)
            FlatInSignedLasts.addVariant(to, FlatInSignedLastsVariant.Until)
            FlatInSignedLasts.addEndsAtMs(to, from.endsAtMs)
            FlatInSignedLasts.endInSignedLasts(to)
        }
        LastsOfSigned.UntilRevoked -> {
            FlatInSignedLasts.startInSignedLasts(to)
            FlatInSignedLasts.addVariant(to, FlatInSignedLastsVariant.UntilRevoked)
            FlatInSignedLasts.endInSignedLasts(to)
        }
        LastsOfSigned.HourFromNow -> {
            FlatInSignedLasts.startInSignedLasts(to)
            FlatInSignedLasts.addVariant(to, FlatInSignedLastsVariant.HourFromNow)
            FlatInSignedLasts.endInSignedLasts(to)
        }
        LastsOfSigned.WhileInstalled -> {
            FlatInSignedLasts.startInSignedLasts(to)
            FlatInSignedLasts.addVariant(to, FlatInSignedLastsVariant.WhileInstalled)
            FlatInSignedLasts.endInSignedLasts(to)
        }
    }

    fun inSignedOnlyNo(from: OnlyNoOfSigned): Int = when (from) {
        is OnlyNoOfSigned.Unreadable -> {
            val part = text(from.part)
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.Unreadable)
            FlatInSignedOnlyNo.addPart(to, part)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        is OnlyNoOfSigned.Contradiction -> {
            val about = text(from.about)
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.Contradiction)
            FlatInSignedOnlyNo.addAbout(to, about)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        OnlyNoOfSigned.HiddenCharacters -> {
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.HiddenCharacters)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        OnlyNoOfSigned.HiddenValue -> {
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.HiddenValue)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        is OnlyNoOfSigned.UnknownWord -> {
            val member = text(from.member)
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.UnknownWord)
            FlatInSignedOnlyNo.addMember(to, member)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        OnlyNoOfSigned.NewerVersion -> {
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.NewerVersion)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        OnlyNoOfSigned.MoreThanShown -> {
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.MoreThanShown)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        OnlyNoOfSigned.Choices -> {
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.Choices)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        OnlyNoOfSigned.NeedsMore -> {
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.NeedsMore)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        is OnlyNoOfSigned.TooManyThings -> {
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.TooManyThings)
            FlatInSignedOnlyNo.addNumber(to, from.number)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        OnlyNoOfSigned.OtherComputer -> {
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.OtherComputer)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        OnlyNoOfSigned.OtherVault -> {
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.OtherVault)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
        OnlyNoOfSigned.NoFonso -> {
            FlatInSignedOnlyNo.startInSignedOnlyNo(to)
            FlatInSignedOnlyNo.addVariant(to, FlatInSignedOnlyNoVariant.NoFonso)
            FlatInSignedOnlyNo.endInSignedOnlyNo(to)
        }
    }

    fun inSignedFacts(from: FactsOfSigned): Int = when (from) {
        is FactsOfSigned.Permission -> {
            val permission = inSignedPermission(from.permission)
            FlatInSignedFacts.startInSignedFacts(to)
            FlatInSignedFacts.addVariant(to, FlatInSignedFactsVariant.Permission)
            FlatInSignedFacts.addPermission(to, permission)
            FlatInSignedFacts.endInSignedFacts(to)
        }
        is FactsOfSigned.Permissions -> {
            val permissions = places(from.permissions) { inSignedPermission(it) }
            FlatInSignedFacts.startInSignedFacts(to)
            FlatInSignedFacts.addVariant(to, FlatInSignedFactsVariant.Permissions)
            FlatInSignedFacts.addPermissions(to, permissions)
            FlatInSignedFacts.endInSignedFacts(to)
        }
        is FactsOfSigned.Settings -> {
            val settings = inSignedSettings(from.settings)
            FlatInSignedFacts.startInSignedFacts(to)
            FlatInSignedFacts.addVariant(to, FlatInSignedFactsVariant.Settings)
            FlatInSignedFacts.addSettings(to, settings)
            FlatInSignedFacts.endInSignedFacts(to)
        }
        is FactsOfSigned.Install -> {
            val install = inSignedInstall(from.install)
            FlatInSignedFacts.startInSignedFacts(to)
            FlatInSignedFacts.addVariant(to, FlatInSignedFactsVariant.Install)
            FlatInSignedFacts.addInstall(to, install)
            FlatInSignedFacts.endInSignedFacts(to)
        }
        is FactsOfSigned.SecretUse -> {
            val secretUse = inSignedSecretUse(from.secretUse)
            FlatInSignedFacts.startInSignedFacts(to)
            FlatInSignedFacts.addVariant(to, FlatInSignedFactsVariant.SecretUse)
            FlatInSignedFacts.addSecretUse(to, secretUse)
            FlatInSignedFacts.endInSignedFacts(to)
        }
        is FactsOfSigned.VaultAccess -> {
            val vaultAccess = inSignedVaultAccess(from.vaultAccess)
            FlatInSignedFacts.startInSignedFacts(to)
            FlatInSignedFacts.addVariant(to, FlatInSignedFactsVariant.VaultAccess)
            FlatInSignedFacts.addVaultAccess(to, vaultAccess)
            FlatInSignedFacts.endInSignedFacts(to)
        }
        is FactsOfSigned.RecoveryTransfer -> {
            val recoveryTransfer = inSignedRecoveryTransfer(from.recoveryTransfer)
            FlatInSignedFacts.startInSignedFacts(to)
            FlatInSignedFacts.addVariant(to, FlatInSignedFactsVariant.RecoveryTransfer)
            FlatInSignedFacts.addRecoveryTransfer(to, recoveryTransfer)
            FlatInSignedFacts.endInSignedFacts(to)
        }
    }

    fun inSignedSettings(from: SettingsOfSigned): Int {
        val unverified = from.unverified?.let { text(it) } ?: 0
        val planDigest = text(from.planDigest)
        val baseRevision = text(from.baseRevision)
        val changes = places(from.changes) { inSignedChange(it) }
        val effect = from.effect?.let { inSignedTakesEffect(it) } ?: 0
        val projects = places(from.projects) { text(it) }
        val policies = places(from.policies) { inSignedPolicy(it) }
        val starts = places(from.starts) { inSignedModuleStart(it) }
        val files = places(from.files) { inSignedFile(it) }
        val safetyLevel = from.safetyLevel?.let { inSignedSafetyLevelChange(it) } ?: 0
        val replaces = from.replaces?.let { inSignedReplacesUnreadable(it) } ?: 0
        val notShown = places(from.notShown) { text(it) }
        FlatInSignedSettings.startInSignedSettings(to)
        FlatInSignedSettings.addRound(to, from.round)
        FlatInSignedSettings.addUnverified(to, unverified)
        FlatInSignedSettings.addPlanDigest(to, planDigest)
        FlatInSignedSettings.addBaseRevision(to, baseRevision)
        FlatInSignedSettings.addChanges(to, changes)
        FlatInSignedSettings.addEffect(to, effect)
        FlatInSignedSettings.addProjects(to, projects)
        FlatInSignedSettings.addPolicies(to, policies)
        FlatInSignedSettings.addStarts(to, starts)
        FlatInSignedSettings.addFiles(to, files)
        FlatInSignedSettings.addSafetyLevel(to, safetyLevel)
        FlatInSignedSettings.addReplaces(to, replaces)
        FlatInSignedSettings.addNotShown(to, notShown)
        return FlatInSignedSettings.endInSignedSettings(to)
    }

    fun inSignedChange(from: ChangeOfSigned): Int {
        val moduleId = text(from.moduleId)
        val projectId = from.projectId?.let { text(it) } ?: 0
        val path = text(from.path)
        val old = inSignedValue(from.old)
        val newIt = inSignedValue(from.new)
        val oldSource = inSignedSource(from.oldSource)
        val newSource = inSignedSource(from.newSource)
        val applies = inSignedApplies(from.applies)
        FlatInSignedChange.startInSignedChange(to)
        FlatInSignedChange.addModuleId(to, moduleId)
        FlatInSignedChange.addProjectId(to, projectId)
        FlatInSignedChange.addPath(to, path)
        FlatInSignedChange.addOld(to, old)
        FlatInSignedChange.addNewIt(to, newIt)
        FlatInSignedChange.addCompared(to, from.compared.ordinal)
        FlatInSignedChange.addOldSource(to, oldSource)
        FlatInSignedChange.addNewSource(to, newSource)
        FlatInSignedChange.addApplies(to, applies)
        from.heldUntil?.let { present { FlatInSignedChange.addHeldUntil(to, it.ordinal) } }
        return FlatInSignedChange.endInSignedChange(to)
    }

    fun inSignedValue(from: ValueOfSigned): Int = when (from) {
        ValueOfSigned.Null -> {
            FlatInSignedValue.startInSignedValue(to)
            FlatInSignedValue.addVariant(to, FlatInSignedValueVariant.Null)
            FlatInSignedValue.endInSignedValue(to)
        }
        is ValueOfSigned.Bool -> {
            FlatInSignedValue.startInSignedValue(to)
            FlatInSignedValue.addVariant(to, FlatInSignedValueVariant.Bool)
            FlatInSignedValue.addOn(to, from.on)
            FlatInSignedValue.endInSignedValue(to)
        }
        is ValueOfSigned.Number -> {
            val digits = text(from.digits)
            FlatInSignedValue.startInSignedValue(to)
            FlatInSignedValue.addVariant(to, FlatInSignedValueVariant.Number)
            FlatInSignedValue.addDigits(to, digits)
            FlatInSignedValue.endInSignedValue(to)
        }
        is ValueOfSigned.Text -> {
            val text = text(from.text)
            FlatInSignedValue.startInSignedValue(to)
            FlatInSignedValue.addVariant(to, FlatInSignedValueVariant.Text)
            FlatInSignedValue.addText(to, text)
            FlatInSignedValue.endInSignedValue(to)
        }
        is ValueOfSigned.List -> {
            val values = places(from.values) { inSignedValue(it) }
            FlatInSignedValue.startInSignedValue(to)
            FlatInSignedValue.addVariant(to, FlatInSignedValueVariant.List)
            FlatInSignedValue.addValues(to, values)
            FlatInSignedValue.endInSignedValue(to)
        }
        is ValueOfSigned.Object -> {
            val members = places(from.members) { pairOfTextAndInSignedValue(it) }
            FlatInSignedValue.startInSignedValue(to)
            FlatInSignedValue.addVariant(to, FlatInSignedValueVariant.Object)
            FlatInSignedValue.addMembers(to, members)
            FlatInSignedValue.endInSignedValue(to)
        }
        is ValueOfSigned.Hidden -> {
            val digest = from.digest?.let { text(it) } ?: 0
            FlatInSignedValue.startInSignedValue(to)
            FlatInSignedValue.addVariant(to, FlatInSignedValueVariant.Hidden)
            FlatInSignedValue.addDigest(to, digest)
            FlatInSignedValue.endInSignedValue(to)
        }
    }

    fun inSignedSource(from: SourceOfSigned): Int = when (from) {
        SourceOfSigned.Default -> {
            FlatInSignedSource.startInSignedSource(to)
            FlatInSignedSource.addVariant(to, FlatInSignedSourceVariant.Default)
            FlatInSignedSource.endInSignedSource(to)
        }
        SourceOfSigned.User -> {
            FlatInSignedSource.startInSignedSource(to)
            FlatInSignedSource.addVariant(to, FlatInSignedSourceVariant.User)
            FlatInSignedSource.endInSignedSource(to)
        }
        SourceOfSigned.Workspace -> {
            FlatInSignedSource.startInSignedSource(to)
            FlatInSignedSource.addVariant(to, FlatInSignedSourceVariant.Workspace)
            FlatInSignedSource.endInSignedSource(to)
        }
        SourceOfSigned.Project -> {
            FlatInSignedSource.startInSignedSource(to)
            FlatInSignedSource.addVariant(to, FlatInSignedSourceVariant.Project)
            FlatInSignedSource.endInSignedSource(to)
        }
        is SourceOfSigned.Other -> {
            val word = text(from.word)
            FlatInSignedSource.startInSignedSource(to)
            FlatInSignedSource.addVariant(to, FlatInSignedSourceVariant.Other)
            FlatInSignedSource.addWord(to, word)
            FlatInSignedSource.endInSignedSource(to)
        }
    }

    fun inSignedApplies(from: AppliesOfSigned): Int = when (from) {
        AppliesOfSigned.Live -> {
            FlatInSignedApplies.startInSignedApplies(to)
            FlatInSignedApplies.addVariant(to, FlatInSignedAppliesVariant.Live)
            FlatInSignedApplies.endInSignedApplies(to)
        }
        AppliesOfSigned.ModuleRestart -> {
            FlatInSignedApplies.startInSignedApplies(to)
            FlatInSignedApplies.addVariant(to, FlatInSignedAppliesVariant.ModuleRestart)
            FlatInSignedApplies.endInSignedApplies(to)
        }
        AppliesOfSigned.DaemonRestart -> {
            FlatInSignedApplies.startInSignedApplies(to)
            FlatInSignedApplies.addVariant(to, FlatInSignedAppliesVariant.DaemonRestart)
            FlatInSignedApplies.endInSignedApplies(to)
        }
        AppliesOfSigned.NextStart -> {
            FlatInSignedApplies.startInSignedApplies(to)
            FlatInSignedApplies.addVariant(to, FlatInSignedAppliesVariant.NextStart)
            FlatInSignedApplies.endInSignedApplies(to)
        }
        AppliesOfSigned.RouteRebind -> {
            FlatInSignedApplies.startInSignedApplies(to)
            FlatInSignedApplies.addVariant(to, FlatInSignedAppliesVariant.RouteRebind)
            FlatInSignedApplies.endInSignedApplies(to)
        }
        AppliesOfSigned.NewSessions -> {
            FlatInSignedApplies.startInSignedApplies(to)
            FlatInSignedApplies.addVariant(to, FlatInSignedAppliesVariant.NewSessions)
            FlatInSignedApplies.endInSignedApplies(to)
        }
        is AppliesOfSigned.Other -> {
            val word = text(from.word)
            FlatInSignedApplies.startInSignedApplies(to)
            FlatInSignedApplies.addVariant(to, FlatInSignedAppliesVariant.Other)
            FlatInSignedApplies.addWord(to, word)
            FlatInSignedApplies.endInSignedApplies(to)
        }
    }

    fun inSignedTakesEffect(from: TakesEffectOfSigned): Int {
        val rollsBackTo = from.rollsBackTo?.let { text(it) } ?: 0
        val modules = places(from.modules) { inSignedModuleEffect(it) }
        val programs = places(from.programs) { inSignedRollbackProgram(it) }
        FlatInSignedTakesEffect.startInSignedTakesEffect(to)
        FlatInSignedTakesEffect.addRollsBackTo(to, rollsBackTo)
        FlatInSignedTakesEffect.addModules(to, modules)
        FlatInSignedTakesEffect.addReconciles(to, from.reconciles)
        FlatInSignedTakesEffect.addPrograms(to, programs)
        return FlatInSignedTakesEffect.endInSignedTakesEffect(to)
    }

    fun inSignedModuleEffect(from: ModuleEffectOfSigned): Int {
        val moduleId = text(from.moduleId)
        val held = places(from.held) { text(it) }
        val explanation = text(from.explanation)
        FlatInSignedModuleEffect.startInSignedModuleEffect(to)
        FlatInSignedModuleEffect.addModuleId(to, moduleId)
        FlatInSignedModuleEffect.addTransition(to, from.transition.ordinal)
        FlatInSignedModuleEffect.addAllTogether(to, from.allTogether)
        FlatInSignedModuleEffect.addWaitsForStart(to, from.waitsForStart)
        FlatInSignedModuleEffect.addWaitsForDaemon(to, from.waitsForDaemon)
        FlatInSignedModuleEffect.addHeld(to, held)
        FlatInSignedModuleEffect.addExplanation(to, explanation)
        return FlatInSignedModuleEffect.endInSignedModuleEffect(to)
    }

    fun inSignedRollbackProgram(from: RollbackProgramOfSigned): Int {
        val moduleId = text(from.moduleId)
        val input = text(from.input)
        val approvedThen = inSignedProgramFile(from.approvedThen)
        val onDiskNow = inSignedProgramFile(from.onDiskNow)
        FlatInSignedRollbackProgram.startInSignedRollbackProgram(to)
        FlatInSignedRollbackProgram.addModuleId(to, moduleId)
        FlatInSignedRollbackProgram.addInput(to, input)
        FlatInSignedRollbackProgram.addApprovedThen(to, approvedThen)
        FlatInSignedRollbackProgram.addOnDiskNow(to, onDiskNow)
        return FlatInSignedRollbackProgram.endInSignedRollbackProgram(to)
    }

    fun inSignedProgramFile(from: ProgramFileOfSigned): Int = when (from) {
        ProgramFileOfSigned.Absent -> {
            FlatInSignedProgramFile.startInSignedProgramFile(to)
            FlatInSignedProgramFile.addVariant(to, FlatInSignedProgramFileVariant.Absent)
            FlatInSignedProgramFile.endInSignedProgramFile(to)
        }
        is ProgramFileOfSigned.File -> {
            val program = text(from.program)
            val sha256 = text(from.sha256)
            FlatInSignedProgramFile.startInSignedProgramFile(to)
            FlatInSignedProgramFile.addVariant(to, FlatInSignedProgramFileVariant.File)
            FlatInSignedProgramFile.addProgram(to, program)
            FlatInSignedProgramFile.addSha256(to, sha256)
            FlatInSignedProgramFile.endInSignedProgramFile(to)
        }
        is ProgramFileOfSigned.Other -> {
            val value = inSignedValue(from.value)
            FlatInSignedProgramFile.startInSignedProgramFile(to)
            FlatInSignedProgramFile.addVariant(to, FlatInSignedProgramFileVariant.Other)
            FlatInSignedProgramFile.addValue(to, value)
            FlatInSignedProgramFile.endInSignedProgramFile(to)
        }
    }

    fun inSignedPolicy(from: PolicyOfSigned): Int = when (from) {
        is PolicyOfSigned.Declaration -> {
            val moduleId = text(from.moduleId)
            val entries = places(from.entries) { inSignedEntry(it) }
            val reason = from.reason?.let { text(it) } ?: 0
            FlatInSignedPolicy.startInSignedPolicy(to)
            FlatInSignedPolicy.addVariant(to, FlatInSignedPolicyVariant.Declaration)
            FlatInSignedPolicy.addModuleId(to, moduleId)
            FlatInSignedPolicy.addEntries(to, entries)
            FlatInSignedPolicy.addIsNew(to, from.isNew)
            FlatInSignedPolicy.addIsGone(to, from.isGone)
            FlatInSignedPolicy.addReason(to, reason)
            FlatInSignedPolicy.endInSignedPolicy(to)
        }
        is PolicyOfSigned.OwnSettings -> {
            val ownSettingsEntries = from.entries?.let { places(it, evenIfEmpty = true) { inSignedEntry(it) } } ?: 0
            val reason = from.reason?.let { text(it) } ?: 0
            FlatInSignedPolicy.startInSignedPolicy(to)
            FlatInSignedPolicy.addVariant(to, FlatInSignedPolicyVariant.OwnSettings)
            FlatInSignedPolicy.addOwnSettingsEntries(to, ownSettingsEntries)
            FlatInSignedPolicy.addReason(to, reason)
            FlatInSignedPolicy.endInSignedPolicy(to)
        }
        is PolicyOfSigned.ReviewedProgram -> {
            val moduleId = text(from.moduleId)
            val old = from.old?.let { text(it) } ?: 0
            val newIt = from.new?.let { text(it) } ?: 0
            val reason = from.reason?.let { text(it) } ?: 0
            FlatInSignedPolicy.startInSignedPolicy(to)
            FlatInSignedPolicy.addVariant(to, FlatInSignedPolicyVariant.ReviewedProgram)
            FlatInSignedPolicy.addModuleId(to, moduleId)
            FlatInSignedPolicy.addOld(to, old)
            FlatInSignedPolicy.addNewIt(to, newIt)
            FlatInSignedPolicy.addReason(to, reason)
            FlatInSignedPolicy.endInSignedPolicy(to)
        }
        is PolicyOfSigned.LayerFile -> {
            val moduleId = text(from.moduleId)
            val layer = text(from.layer)
            val layerFileOld = inSignedFileState(from.old)
            val layerFileNewIt = inSignedFileState(from.new)
            FlatInSignedPolicy.startInSignedPolicy(to)
            FlatInSignedPolicy.addVariant(to, FlatInSignedPolicyVariant.LayerFile)
            FlatInSignedPolicy.addModuleId(to, moduleId)
            FlatInSignedPolicy.addLayer(to, layer)
            FlatInSignedPolicy.addLayerFileOld(to, layerFileOld)
            FlatInSignedPolicy.addLayerFileNewIt(to, layerFileNewIt)
            FlatInSignedPolicy.endInSignedPolicy(to)
        }
    }

    fun inSignedEntry(from: EntryOfSigned): Int {
        val path = places(from.path) { text(it) }
        val old = from.old?.let { inSignedValue(it) } ?: 0
        val newIt = from.new?.let { inSignedValue(it) } ?: 0
        FlatInSignedEntry.startInSignedEntry(to)
        FlatInSignedEntry.addPath(to, path)
        FlatInSignedEntry.addOld(to, old)
        FlatInSignedEntry.addNewIt(to, newIt)
        FlatInSignedEntry.addCompared(to, from.compared.ordinal)
        return FlatInSignedEntry.endInSignedEntry(to)
    }

    fun inSignedFileState(from: FileStateOfSigned): Int = when (from) {
        FileStateOfSigned.Absent -> {
            FlatInSignedFileState.startInSignedFileState(to)
            FlatInSignedFileState.addVariant(to, FlatInSignedFileStateVariant.Absent)
            FlatInSignedFileState.endInSignedFileState(to)
        }
        is FileStateOfSigned.There -> {
            val sha256 = text(from.sha256)
            FlatInSignedFileState.startInSignedFileState(to)
            FlatInSignedFileState.addVariant(to, FlatInSignedFileStateVariant.There)
            FlatInSignedFileState.addSha256(to, sha256)
            FlatInSignedFileState.addBytes(to, from.bytes)
            FlatInSignedFileState.endInSignedFileState(to)
        }
    }

    fun inSignedModuleStart(from: ModuleStartOfSigned): Int {
        val moduleId = text(from.moduleId)
        val origin = from.origin?.let { inSignedSource(it) } ?: 0
        val programs = places(from.programs) { inSignedProgramChange(it) }
        FlatInSignedModuleStart.startInSignedModuleStart(to)
        FlatInSignedModuleStart.addModuleId(to, moduleId)
        FlatInSignedModuleStart.addOrigin(to, origin)
        FlatInSignedModuleStart.addPrograms(to, programs)
        FlatInSignedModuleStart.addChangedSinceTarget(to, from.changedSinceTarget)
        FlatInSignedModuleStart.addChangedSinceActive(to, from.changedSinceActive)
        return FlatInSignedModuleStart.endInSignedModuleStart(to)
    }

    fun inSignedProgramChange(from: ProgramChangeOfSigned): Int {
        val input = text(from.input)
        val old = inSignedLaunch(from.old)
        val newIt = inSignedLaunch(from.new)
        FlatInSignedProgramChange.startInSignedProgramChange(to)
        FlatInSignedProgramChange.addInput(to, input)
        FlatInSignedProgramChange.addOld(to, old)
        FlatInSignedProgramChange.addNewIt(to, newIt)
        return FlatInSignedProgramChange.endInSignedProgramChange(to)
    }

    fun inSignedLaunch(from: LaunchOfSigned): Int = when (from) {
        LaunchOfSigned.Absent -> {
            FlatInSignedLaunch.startInSignedLaunch(to)
            FlatInSignedLaunch.addVariant(to, FlatInSignedLaunchVariant.Absent)
            FlatInSignedLaunch.endInSignedLaunch(to)
        }
        is LaunchOfSigned.Program -> {
            val program = text(from.program)
            val arguments = places(from.arguments) { text(it) }
            FlatInSignedLaunch.startInSignedLaunch(to)
            FlatInSignedLaunch.addVariant(to, FlatInSignedLaunchVariant.Program)
            FlatInSignedLaunch.addProgram(to, program)
            FlatInSignedLaunch.addArguments(to, arguments)
            FlatInSignedLaunch.endInSignedLaunch(to)
        }
        is LaunchOfSigned.Other -> {
            val value = inSignedValue(from.value)
            FlatInSignedLaunch.startInSignedLaunch(to)
            FlatInSignedLaunch.addVariant(to, FlatInSignedLaunchVariant.Other)
            FlatInSignedLaunch.addValue(to, value)
            FlatInSignedLaunch.endInSignedLaunch(to)
        }
    }

    fun inSignedFile(from: FileOfSigned): Int {
        val moduleId = text(from.moduleId)
        val scopeId = text(from.scopeId)
        val folder = text(from.folder)
        val file = text(from.file)
        FlatInSignedFile.startInSignedFile(to)
        FlatInSignedFile.addModuleId(to, moduleId)
        FlatInSignedFile.addOperation(to, from.operation.ordinal)
        FlatInSignedFile.addScope(to, from.scope.ordinal)
        FlatInSignedFile.addScopeId(to, scopeId)
        FlatInSignedFile.addFolder(to, folder)
        FlatInSignedFile.addFile(to, file)
        return FlatInSignedFile.endInSignedFile(to)
    }

    fun inSignedSafetyLevelChange(from: SafetyLevelChangeOfSigned): Int {
        FlatInSignedSafetyLevelChange.startInSignedSafetyLevelChange(to)
        from.old?.let { present { FlatInSignedSafetyLevelChange.addOld(to, it.ordinal) } }
        FlatInSignedSafetyLevelChange.addNewIt(to, from.new.ordinal)
        return FlatInSignedSafetyLevelChange.endInSignedSafetyLevelChange(to)
    }

    fun inSignedReplacesUnreadable(from: ReplacesUnreadableOfSigned): Int {
        val moduleId = text(from.moduleId)
        val message = text(from.message)
        val path = from.path?.let { text(it) } ?: 0
        FlatInSignedReplacesUnreadable.startInSignedReplacesUnreadable(to)
        FlatInSignedReplacesUnreadable.addModuleId(to, moduleId)
        FlatInSignedReplacesUnreadable.addMessage(to, message)
        FlatInSignedReplacesUnreadable.addPath(to, path)
        return FlatInSignedReplacesUnreadable.endInSignedReplacesUnreadable(to)
    }

    fun inSignedInstall(from: InstallOfSigned): Int {
        val automation = inSignedAutomation(from.automation)
        val runsOn = inSignedRunsOn(from.runsOn)
        val permissions = places(from.permissions) { inSignedInstallPermission(it) }
        val requests = places(from.requests) { inSignedInstallRequest(it) }
        val vault = from.vault?.let { text(it) } ?: 0
        FlatInSignedInstall.startInSignedInstall(to)
        FlatInSignedInstall.addAutomation(to, automation)
        FlatInSignedInstall.addRunsOn(to, runsOn)
        FlatInSignedInstall.addPermissions(to, permissions)
        FlatInSignedInstall.addRequests(to, requests)
        FlatInSignedInstall.addVault(to, vault)
        return FlatInSignedInstall.endInSignedInstall(to)
    }

    fun inSignedRunsOn(from: RunsOnOfSigned): Int = when (from) {
        RunsOnOfSigned.ThisComputer -> {
            FlatInSignedRunsOn.startInSignedRunsOn(to)
            FlatInSignedRunsOn.addVariant(to, FlatInSignedRunsOnVariant.ThisComputer)
            FlatInSignedRunsOn.endInSignedRunsOn(to)
        }
        RunsOnOfSigned.OtherComputer -> {
            FlatInSignedRunsOn.startInSignedRunsOn(to)
            FlatInSignedRunsOn.addVariant(to, FlatInSignedRunsOnVariant.OtherComputer)
            FlatInSignedRunsOn.endInSignedRunsOn(to)
        }
        RunsOnOfSigned.NotKnown -> {
            FlatInSignedRunsOn.startInSignedRunsOn(to)
            FlatInSignedRunsOn.addVariant(to, FlatInSignedRunsOnVariant.NotKnown)
            FlatInSignedRunsOn.endInSignedRunsOn(to)
        }
        is RunsOnOfSigned.Member -> {
            val computer = text(from.computer)
            FlatInSignedRunsOn.startInSignedRunsOn(to)
            FlatInSignedRunsOn.addVariant(to, FlatInSignedRunsOnVariant.Member)
            FlatInSignedRunsOn.addComputer(to, computer)
            FlatInSignedRunsOn.endInSignedRunsOn(to)
        }
    }

    fun inSignedInstallPermission(from: InstallPermissionOfSigned): Int {
        val requestId = text(from.requestId)
        val permission = inSignedPermission(from.permission)
        FlatInSignedInstallPermission.startInSignedInstallPermission(to)
        FlatInSignedInstallPermission.addRequestId(to, requestId)
        FlatInSignedInstallPermission.addPermission(to, permission)
        return FlatInSignedInstallPermission.endInSignedInstallPermission(to)
    }

    fun inSignedInstallRequest(from: InstallRequestOfSigned): Int {
        val id = text(from.id)
        val wants = inSignedInstallWants(from.wants)
        val goesTo = inSignedDestination(from.goesTo)
        val methods = places(from.methods) { text(it) }
        val lasts = inSignedLasts(from.lasts)
        FlatInSignedInstallRequest.startInSignedInstallRequest(to)
        FlatInSignedInstallRequest.addId(to, id)
        FlatInSignedInstallRequest.addWants(to, wants)
        FlatInSignedInstallRequest.addGoesTo(to, goesTo)
        FlatInSignedInstallRequest.addMethods(to, methods)
        FlatInSignedInstallRequest.addLasts(to, lasts)
        FlatInSignedInstallRequest.addEndsAtMs(to, from.endsAtMs)
        return FlatInSignedInstallRequest.endInSignedInstallRequest(to)
    }

    fun inSignedInstallWants(from: InstallWantsOfSigned): Int = when (from) {
        is InstallWantsOfSigned.Secret -> {
            val name = text(from.name)
            val secretVersion = text(from.secretVersion)
            FlatInSignedInstallWants.startInSignedInstallWants(to)
            FlatInSignedInstallWants.addVariant(to, FlatInSignedInstallWantsVariant.Secret)
            FlatInSignedInstallWants.addName(to, name)
            FlatInSignedInstallWants.addSecretVersion(to, secretVersion)
            FlatInSignedInstallWants.endInSignedInstallWants(to)
        }
        is InstallWantsOfSigned.SavedKey -> {
            val name = text(from.name)
            val id = text(from.id)
            val keyVersion = text(from.keyVersion)
            FlatInSignedInstallWants.startInSignedInstallWants(to)
            FlatInSignedInstallWants.addVariant(to, FlatInSignedInstallWantsVariant.SavedKey)
            FlatInSignedInstallWants.addName(to, name)
            FlatInSignedInstallWants.addId(to, id)
            FlatInSignedInstallWants.addKeyVersion(to, keyVersion)
            FlatInSignedInstallWants.endInSignedInstallWants(to)
        }
        is InstallWantsOfSigned.Connection -> {
            val name = text(from.name)
            val provider = text(from.provider)
            val reference = text(from.reference)
            FlatInSignedInstallWants.startInSignedInstallWants(to)
            FlatInSignedInstallWants.addVariant(to, FlatInSignedInstallWantsVariant.Connection)
            FlatInSignedInstallWants.addName(to, name)
            FlatInSignedInstallWants.addProvider(to, provider)
            FlatInSignedInstallWants.addReference(to, reference)
            FlatInSignedInstallWants.endInSignedInstallWants(to)
        }
    }

    fun inSignedSecretUse(from: SecretUseOfSigned): Int {
        val requests = places(from.requests) { inSignedRequest(it) }
        FlatInSignedSecretUse.startInSignedSecretUse(to)
        FlatInSignedSecretUse.addRequests(to, requests)
        return FlatInSignedSecretUse.endInSignedSecretUse(to)
    }

    fun inSignedRequest(from: RequestOfSigned): Int {
        val id = from.id?.let { text(it) } ?: 0
        val says = from.says?.let { inSignedUse(it) } ?: 0
        val onlyNo = from.onlyNo?.let { inSignedOnlyNo(it) } ?: 0
        FlatInSignedRequest.startInSignedRequest(to)
        FlatInSignedRequest.addId(to, id)
        FlatInSignedRequest.addSays(to, says)
        FlatInSignedRequest.addOnlyNo(to, onlyNo)
        return FlatInSignedRequest.endInSignedRequest(to)
    }

    fun inSignedUse(from: UseOfSigned): Int {
        val wants = inSignedWants(from.wants)
        val asks = inSignedAsker(from.asks)
        val vault = inSignedVault(from.vault)
        val askedFrom = from.askedFrom?.let { text(it) } ?: 0
        val lengths = places(from.lengths) { inSignedLasts(it) }
        FlatInSignedUse.startInSignedUse(to)
        FlatInSignedUse.addWants(to, wants)
        FlatInSignedUse.addSignsIn(to, from.signsIn)
        FlatInSignedUse.addAsks(to, asks)
        FlatInSignedUse.addWorkers(to, from.workers)
        FlatInSignedUse.addVault(to, vault)
        FlatInSignedUse.addAskedFrom(to, askedFrom)
        FlatInSignedUse.addLengths(to, lengths)
        FlatInSignedUse.addEndsAtMs(to, from.endsAtMs)
        return FlatInSignedUse.endInSignedUse(to)
    }

    fun inSignedWants(from: WantsOfSigned): Int = when (from) {
        is WantsOfSigned.Secret -> {
            val name = text(from.name)
            val secretVersion = text(from.secretVersion)
            val goesTo = inSignedDestination(from.goesTo)
            FlatInSignedWants.startInSignedWants(to)
            FlatInSignedWants.addVariant(to, FlatInSignedWantsVariant.Secret)
            FlatInSignedWants.addName(to, name)
            FlatInSignedWants.addSecretVersion(to, secretVersion)
            FlatInSignedWants.addGoesTo(to, goesTo)
            FlatInSignedWants.endInSignedWants(to)
        }
        is WantsOfSigned.Sudo -> {
            val name = text(from.name)
            val secretVersion = text(from.secretVersion)
            val user = text(from.user)
            val command = text(from.command)
            val folder = text(from.folder)
            val purpose = text(from.purpose)
            val expects = text(from.expects)
            FlatInSignedWants.startInSignedWants(to)
            FlatInSignedWants.addVariant(to, FlatInSignedWantsVariant.Sudo)
            FlatInSignedWants.addName(to, name)
            FlatInSignedWants.addSecretVersion(to, secretVersion)
            FlatInSignedWants.addUser(to, user)
            FlatInSignedWants.addCommand(to, command)
            FlatInSignedWants.addFolder(to, folder)
            FlatInSignedWants.addPurpose(to, purpose)
            FlatInSignedWants.addExpects(to, expects)
            FlatInSignedWants.addUndoable(to, from.undoable.ordinal)
            FlatInSignedWants.endInSignedWants(to)
        }
        is WantsOfSigned.Program -> {
            val name = text(from.name)
            val secretVersion = text(from.secretVersion)
            val program = text(from.program)
            val path = text(from.path)
            val file = from.file?.let { text(it) } ?: 0
            val argumentLines = places(from.argumentLines) { text(it) }
            val folder = text(from.folder)
            val purpose = text(from.purpose)
            val expects = text(from.expects)
            FlatInSignedWants.startInSignedWants(to)
            FlatInSignedWants.addVariant(to, FlatInSignedWantsVariant.Program)
            FlatInSignedWants.addName(to, name)
            FlatInSignedWants.addSecretVersion(to, secretVersion)
            FlatInSignedWants.addProgram(to, program)
            FlatInSignedWants.addPath(to, path)
            FlatInSignedWants.addFile(to, file)
            FlatInSignedWants.addArgumentLines(to, argumentLines)
            FlatInSignedWants.addFolder(to, folder)
            FlatInSignedWants.addPurpose(to, purpose)
            FlatInSignedWants.addExpects(to, expects)
            FlatInSignedWants.addUndoable(to, from.undoable.ordinal)
            FlatInSignedWants.endInSignedWants(to)
        }
        is WantsOfSigned.Ssh -> {
            val key = text(from.key)
            val keyVersion = text(from.keyVersion)
            val fingerprint = text(from.fingerprint)
            val user = text(from.user)
            val host = text(from.host)
            val command = text(from.command)
            val folder = text(from.folder)
            FlatInSignedWants.startInSignedWants(to)
            FlatInSignedWants.addVariant(to, FlatInSignedWantsVariant.Ssh)
            FlatInSignedWants.addKey(to, key)
            FlatInSignedWants.addKeyVersion(to, keyVersion)
            FlatInSignedWants.addFingerprint(to, fingerprint)
            FlatInSignedWants.addUser(to, user)
            FlatInSignedWants.addHost(to, host)
            FlatInSignedWants.addPort(to, from.port)
            FlatInSignedWants.addCommand(to, command)
            FlatInSignedWants.addFolder(to, folder)
            FlatInSignedWants.endInSignedWants(to)
        }
    }

    fun inSignedAsker(from: AskerOfSigned): Int {
        val fonso = from.fonso?.let { inSignedNamed(it) } ?: 0
        val part = inSignedPart(from.part)
        val chatOwner = text(from.chatOwner)
        val chat = text(from.chat)
        FlatInSignedAsker.startInSignedAsker(to)
        FlatInSignedAsker.addFonso(to, fonso)
        FlatInSignedAsker.addPart(to, part)
        FlatInSignedAsker.addChatOwner(to, chatOwner)
        FlatInSignedAsker.addChat(to, chat)
        FlatInSignedAsker.addChatEpoch(to, from.chatEpoch)
        return FlatInSignedAsker.endInSignedAsker(to)
    }

    fun inSignedVault(from: VaultOfSigned): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        FlatInSignedVault.startInSignedVault(to)
        FlatInSignedVault.addId(to, id)
        FlatInSignedVault.addName(to, name)
        return FlatInSignedVault.endInSignedVault(to)
    }

    fun inSignedVaultAccess(from: VaultAccessOfSigned): Int {
        val requestId = text(from.requestId)
        val vault = from.vault?.let { text(it) } ?: 0
        val who = inSignedWho(from.who)
        val change = inSignedVaultChange(from.change)
        val changeDigest = text(from.changeDigest)
        FlatInSignedVaultAccess.startInSignedVaultAccess(to)
        FlatInSignedVaultAccess.addRequestId(to, requestId)
        FlatInSignedVaultAccess.addVault(to, vault)
        FlatInSignedVaultAccess.addWho(to, who)
        FlatInSignedVaultAccess.addChange(to, change)
        FlatInSignedVaultAccess.addChangeDigest(to, changeDigest)
        FlatInSignedVaultAccess.addMadeAtMs(to, from.madeAtMs)
        FlatInSignedVaultAccess.addEndsAtMs(to, from.endsAtMs)
        return FlatInSignedVaultAccess.endInSignedVaultAccess(to)
    }

    fun inSignedVaultChange(from: VaultChangeOfSigned): Int = when (from) {
        is VaultChangeOfSigned.TakesIn -> {
            val askedName = text(from.askedName)
            val label = from.label?.let { text(it) } ?: 0
            val gets = places(from.gets) { inSignedVaultGrant(it) }
            FlatInSignedVaultChange.startInSignedVaultChange(to)
            FlatInSignedVaultChange.addVariant(to, FlatInSignedVaultChangeVariant.TakesIn)
            FlatInSignedVaultChange.addAskedName(to, askedName)
            FlatInSignedVaultChange.addLabel(to, label)
            FlatInSignedVaultChange.addGets(to, gets)
            FlatInSignedVaultChange.endInSignedVaultChange(to)
        }
        is VaultChangeOfSigned.Gives -> {
            val grant = inSignedVaultGrant(from.grant)
            FlatInSignedVaultChange.startInSignedVaultChange(to)
            FlatInSignedVaultChange.addVariant(to, FlatInSignedVaultChangeVariant.Gives)
            FlatInSignedVaultChange.addGrant(to, grant)
            FlatInSignedVaultChange.endInSignedVaultChange(to)
        }
    }

    fun inSignedVaultGrant(from: VaultGrantOfSigned): Int {
        val entries = inSignedVaultEntries(from.entries)
        FlatInSignedVaultGrant.startInSignedVaultGrant(to)
        FlatInSignedVaultGrant.addEntries(to, entries)
        FlatInSignedVaultGrant.addRight(to, from.right.ordinal)
        return FlatInSignedVaultGrant.endInSignedVaultGrant(to)
    }

    fun inSignedVaultEntries(from: VaultEntriesOfSigned): Int = when (from) {
        is VaultEntriesOfSigned.One -> {
            val id = text(from.id)
            FlatInSignedVaultEntries.startInSignedVaultEntries(to)
            FlatInSignedVaultEntries.addVariant(to, FlatInSignedVaultEntriesVariant.One)
            FlatInSignedVaultEntries.addId(to, id)
            FlatInSignedVaultEntries.endInSignedVaultEntries(to)
        }
        is VaultEntriesOfSigned.Category -> {
            val category = text(from.category)
            FlatInSignedVaultEntries.startInSignedVaultEntries(to)
            FlatInSignedVaultEntries.addVariant(to, FlatInSignedVaultEntriesVariant.Category)
            FlatInSignedVaultEntries.addCategory(to, category)
            FlatInSignedVaultEntries.endInSignedVaultEntries(to)
        }
    }

    fun inSignedRecoveryTransfer(from: RecoveryTransferOfSigned): Int {
        val names = from.names?.let { inSignedTransferNames(it) } ?: 0
        val statementSha256 = from.statementSha256?.let { text(it) } ?: 0
        val window = from.window?.let { pairOfI64AndI64(it) } ?: 0
        val end = from.end?.let { inSignedTransferEnd(it) } ?: 0
        FlatInSignedRecoveryTransfer.startInSignedRecoveryTransfer(to)
        FlatInSignedRecoveryTransfer.addState(to, from.state.ordinal)
        FlatInSignedRecoveryTransfer.addNames(to, names)
        FlatInSignedRecoveryTransfer.addStatementSha256(to, statementSha256)
        FlatInSignedRecoveryTransfer.addWindow(to, window)
        FlatInSignedRecoveryTransfer.addEnd(to, end)
        FlatInSignedRecoveryTransfer.addListable(to, from.listable)
        return FlatInSignedRecoveryTransfer.endInSignedRecoveryTransfer(to)
    }

    fun inSignedTransferEnd(from: TransferEndOfSigned): Int = when (from) {
        is TransferEndOfSigned.AllowedByDevice -> {
            val device = text(from.device.text)
            val envelopeSha256 = text(from.envelopeSha256)
            FlatInSignedTransferEnd.startInSignedTransferEnd(to)
            FlatInSignedTransferEnd.addVariant(to, FlatInSignedTransferEndVariant.AllowedByDevice)
            FlatInSignedTransferEnd.addDevice(to, device)
            FlatInSignedTransferEnd.addEnvelopeSha256(to, envelopeSha256)
            FlatInSignedTransferEnd.endInSignedTransferEnd(to)
        }
        is TransferEndOfSigned.AllowedAtComputer -> {
            val envelopeSha256 = text(from.envelopeSha256)
            FlatInSignedTransferEnd.startInSignedTransferEnd(to)
            FlatInSignedTransferEnd.addVariant(to, FlatInSignedTransferEndVariant.AllowedAtComputer)
            FlatInSignedTransferEnd.addEnvelopeSha256(to, envelopeSha256)
            FlatInSignedTransferEnd.endInSignedTransferEnd(to)
        }
        TransferEndOfSigned.Declined -> {
            FlatInSignedTransferEnd.startInSignedTransferEnd(to)
            FlatInSignedTransferEnd.addVariant(to, FlatInSignedTransferEndVariant.Declined)
            FlatInSignedTransferEnd.endInSignedTransferEnd(to)
        }
        TransferEndOfSigned.Withdrawn -> {
            FlatInSignedTransferEnd.startInSignedTransferEnd(to)
            FlatInSignedTransferEnd.addVariant(to, FlatInSignedTransferEndVariant.Withdrawn)
            FlatInSignedTransferEnd.endInSignedTransferEnd(to)
        }
        TransferEndOfSigned.Expired -> {
            FlatInSignedTransferEnd.startInSignedTransferEnd(to)
            FlatInSignedTransferEnd.addVariant(to, FlatInSignedTransferEndVariant.Expired)
            FlatInSignedTransferEnd.endInSignedTransferEnd(to)
        }
    }

    fun inSignedChoice(from: ChoiceOfSigned): Int {
        val id = text(from.id)
        val lasts = from.lasts?.let { inSignedLasts(it) } ?: 0
        val reach = inSignedReach(from.reach)
        val grantId = from.grantId?.let { text(it) } ?: 0
        FlatInSignedChoice.startInSignedChoice(to)
        FlatInSignedChoice.addId(to, id)
        FlatInSignedChoice.addLasts(to, lasts)
        from.workers?.let { present { FlatInSignedChoice.addWorkers(to, it) } }
        FlatInSignedChoice.addReach(to, reach)
        FlatInSignedChoice.addReachesFar(to, from.reachesFar)
        FlatInSignedChoice.addGrantId(to, grantId)
        return FlatInSignedChoice.endInSignedChoice(to)
    }

    fun inSignedReach(from: ReachOfSigned): Int = when (from) {
        ReachOfSigned.ListedComputers -> {
            FlatInSignedReach.startInSignedReach(to)
            FlatInSignedReach.addVariant(to, FlatInSignedReachVariant.ListedComputers)
            FlatInSignedReach.endInSignedReach(to)
        }
        is ReachOfSigned.OnlyVault -> {
            val vault = text(from.vault)
            FlatInSignedReach.startInSignedReach(to)
            FlatInSignedReach.addVariant(to, FlatInSignedReachVariant.OnlyVault)
            FlatInSignedReach.addVault(to, vault)
            FlatInSignedReach.endInSignedReach(to)
        }
        ReachOfSigned.ThisComputer -> {
            FlatInSignedReach.startInSignedReach(to)
            FlatInSignedReach.addVariant(to, FlatInSignedReachVariant.ThisComputer)
            FlatInSignedReach.endInSignedReach(to)
        }
        ReachOfSigned.EachPart -> {
            FlatInSignedReach.startInSignedReach(to)
            FlatInSignedReach.addVariant(to, FlatInSignedReachVariant.EachPart)
            FlatInSignedReach.endInSignedReach(to)
        }
    }

    fun inSignedTiming(from: TimingOfSigned): Int {
        FlatInSignedTiming.startInSignedTiming(to)
        FlatInSignedTiming.addState(to, from.state.ordinal)
        FlatInSignedTiming.addBy(to, from.by.ordinal)
        return FlatInSignedTiming.endInSignedTiming(to)
    }

    fun inSignedSyncedVersion(from: SyncedVersionOfSigned): Int {
        val itemId = text(from.itemId)
        FlatInSignedSyncedVersion.startInSignedSyncedVersion(to)
        FlatInSignedSyncedVersion.addItemId(to, itemId)
        FlatInSignedSyncedVersion.addVersion(to, from.version)
        return FlatInSignedSyncedVersion.endInSignedSyncedVersion(to)
    }

    private fun pairOfI64AndI64(from: Pair<Long, Long>): Int {
        FlatPairOfI64AndI64.startPairOfI64AndI64(to)
        FlatPairOfI64AndI64.addFirst(to, from.first)
        FlatPairOfI64AndI64.addSecond(to, from.second)
        return FlatPairOfI64AndI64.endPairOfI64AndI64(to)
    }

    private fun pairOfTextAndInSignedValue(from: Pair<String, ValueOfSigned>): Int {
        val first = text(from.first)
        val second = inSignedValue(from.second)
        FlatPairOfTextAndInSignedValue.startPairOfTextAndInSignedValue(to)
        FlatPairOfTextAndInSignedValue.addFirst(to, first)
        FlatPairOfTextAndInSignedValue.addSecond(to, second)
        return FlatPairOfTextAndInSignedValue.endPairOfTextAndInSignedValue(to)
    }
}
