// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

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
import io.cortexkit.alfonso.bridge.signed.Clock as ClockOfSigned
import io.cortexkit.alfonso.bridge.signed.Compared as ComparedOfSigned
import io.cortexkit.alfonso.bridge.signed.Computer as ComputerOfSigned
import io.cortexkit.alfonso.bridge.signed.Decision as DecisionOfSigned
import io.cortexkit.alfonso.bridge.signed.Destination as DestinationOfSigned
import io.cortexkit.alfonso.bridge.signed.Effect as EffectOfSigned
import io.cortexkit.alfonso.bridge.signed.Entry as EntryOfSigned
import io.cortexkit.alfonso.bridge.signed.Facts as FactsOfSigned
import io.cortexkit.alfonso.bridge.signed.File as FileOfSigned
import io.cortexkit.alfonso.bridge.signed.FileOperation as FileOperationOfSigned
import io.cortexkit.alfonso.bridge.signed.FileScope as FileScopeOfSigned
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
import io.cortexkit.alfonso.bridge.signed.NothingOn as NothingOnOfSigned
import io.cortexkit.alfonso.bridge.signed.OnlyNo as OnlyNoOfSigned
import io.cortexkit.alfonso.bridge.signed.Pairing as PairingOfSigned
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
import io.cortexkit.alfonso.bridge.signed.ResourceKind as ResourceKindOfSigned
import io.cortexkit.alfonso.bridge.signed.RollbackProgram as RollbackProgramOfSigned
import io.cortexkit.alfonso.bridge.signed.Row as RowOfSigned
import io.cortexkit.alfonso.bridge.signed.Rule as RuleOfSigned
import io.cortexkit.alfonso.bridge.signed.RunsOn as RunsOnOfSigned
import io.cortexkit.alfonso.bridge.signed.SafetyLevel as SafetyLevelOfSigned
import io.cortexkit.alfonso.bridge.signed.SafetyLevelChange as SafetyLevelChangeOfSigned
import io.cortexkit.alfonso.bridge.signed.SecretUse as SecretUseOfSigned
import io.cortexkit.alfonso.bridge.signed.Settings as SettingsOfSigned
import io.cortexkit.alfonso.bridge.signed.Source as SourceOfSigned
import io.cortexkit.alfonso.bridge.signed.Subject as SubjectOfSigned
import io.cortexkit.alfonso.bridge.signed.SubjectKind as SubjectKindOfSigned
import io.cortexkit.alfonso.bridge.signed.SyncedVersion as SyncedVersionOfSigned
import io.cortexkit.alfonso.bridge.signed.TakesEffect as TakesEffectOfSigned
import io.cortexkit.alfonso.bridge.signed.TimeState as TimeStateOfSigned
import io.cortexkit.alfonso.bridge.signed.Timing as TimingOfSigned
import io.cortexkit.alfonso.bridge.signed.TransferEnd as TransferEndOfSigned
import io.cortexkit.alfonso.bridge.signed.TransferNames as TransferNamesOfSigned
import io.cortexkit.alfonso.bridge.signed.TransferState as TransferStateOfSigned
import io.cortexkit.alfonso.bridge.signed.Transition as TransitionOfSigned
import io.cortexkit.alfonso.bridge.signed.Undoable as UndoableOfSigned
import io.cortexkit.alfonso.bridge.signed.Use as UseOfSigned
import io.cortexkit.alfonso.bridge.signed.Value as ValueOfSigned
import io.cortexkit.alfonso.bridge.signed.Vault as VaultOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultAccess as VaultAccessOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultChange as VaultChangeOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultEntries as VaultEntriesOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultGrant as VaultGrantOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultRequest as VaultRequestOfSigned
import io.cortexkit.alfonso.bridge.signed.VaultRight as VaultRightOfSigned
import io.cortexkit.alfonso.bridge.signed.Wants as WantsOfSigned
import io.cortexkit.alfonso.bridge.signed.Who as WhoOfSigned

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class SignedReader(private val all: DownReader) {
    private val inSignedAskerFonso = FlatInSignedNamed()
    private val inSignedAskerPart = FlatInSignedPart()
    private val inSignedAutomationComputer = FlatInSignedComputer()
    private val inSignedChangeApplies = FlatInSignedApplies()
    private val inSignedChangeNewSource = FlatInSignedSource()
    private val inSignedChangeOldSource = FlatInSignedSource()
    private val inSignedChoiceLasts = FlatInSignedLasts()
    private val inSignedChoiceReach = FlatInSignedReach()
    private val inSignedDestinationKeyRules = FlatInSignedRule()
    private val inSignedDestinationSudoComputer = FlatInSignedComputer()
    private val inSignedFactsInstallInstall = FlatInSignedInstall()
    private val inSignedFactsPermissionPermission = FlatInSignedPermission()
    private val inSignedFactsPermissionsPermissions = FlatInSignedPermission()
    private val inSignedFactsRecoveryTransferRecoveryTransfer = FlatInSignedRecoveryTransfer()
    private val inSignedFactsSecretUseSecretUse = FlatInSignedSecretUse()
    private val inSignedFactsSettingsSettings = FlatInSignedSettings()
    private val inSignedFactsVaultAccessVaultAccess = FlatInSignedVaultAccess()
    private val inSignedHolderAutomationAutomation = FlatInSignedAutomation()
    private val inSignedHolderFonsoName = FlatInSignedNamed()
    private val inSignedHolderPackageNamed = FlatInSignedNamed()
    private val inSignedHolderProjectNamed = FlatInSignedNamed()
    private val inSignedInstallAutomation = FlatInSignedAutomation()
    private val inSignedInstallPermissionPermission = FlatInSignedPermission()
    private val inSignedInstallPermissions = FlatInSignedInstallPermission()
    private val inSignedInstallRequestGoesTo = FlatInSignedDestination()
    private val inSignedInstallRequestLasts = FlatInSignedLasts()
    private val inSignedInstallRequestWants = FlatInSignedInstallWants()
    private val inSignedInstallRequests = FlatInSignedInstallRequest()
    private val inSignedInstallRunsOn = FlatInSignedRunsOn()
    private val inSignedModuleStartOrigin = FlatInSignedSource()
    private val inSignedModuleStartPrograms = FlatInSignedProgramChange()
    private val inSignedPermissionComputers = FlatInSignedComputer()
    private val inSignedPermissionRecords = FlatInSignedRecord()
    private val inSignedPermissionRequest = FlatInSignedVaultRequest()
    private val inSignedPermissionRows = FlatInSignedRow()
    private val inSignedPolicyDeclarationEntries = FlatInSignedEntry()
    private val inSignedPolicyLayerFileLayerFileNewIt = FlatInSignedFileState()
    private val inSignedPolicyLayerFileLayerFileOld = FlatInSignedFileState()
    private val inSignedPolicyOwnSettingsOwnSettingsEntries = FlatInSignedEntry()
    private val inSignedProgramChangeNewIt = FlatInSignedLaunch()
    private val inSignedProgramChangeOld = FlatInSignedLaunch()
    private val inSignedRecoveryTransferEnd = FlatInSignedTransferEnd()
    private val inSignedRecoveryTransferNames = FlatInSignedTransferNames()
    private val inSignedRecoveryTransferWindow = FlatPairOfI64AndI64()
    private val inSignedRequestOnlyNo = FlatInSignedOnlyNo()
    private val inSignedRequestSays = FlatInSignedUse()
    private val inSignedRollbackProgramApprovedThen = FlatInSignedProgramFile()
    private val inSignedRollbackProgramOnDiskNow = FlatInSignedProgramFile()
    private val inSignedRowAbilities = FlatInSignedAbility()
    private val inSignedRowHolder = FlatInSignedHolder()
    private val inSignedRowResource = FlatInSignedResource()
    private val inSignedRowSubject = FlatInSignedSubject()
    private val inSignedSecretUseRequests = FlatInSignedRequest()
    private val inSignedSettingsChanges = FlatInSignedChange()
    private val inSignedSettingsEffect = FlatInSignedTakesEffect()
    private val inSignedSettingsFiles = FlatInSignedFile()
    private val inSignedSettingsPolicies = FlatInSignedPolicy()
    private val inSignedSettingsReplaces = FlatInSignedReplacesUnreadable()
    private val inSignedSettingsSafetyLevel = FlatInSignedSafetyLevelChange()
    private val inSignedSettingsStarts = FlatInSignedModuleStart()
    private val inSignedSubjectDestination = FlatInSignedDestination()
    private val inSignedSubjectName = FlatInSignedNamed()
    private val inSignedTakesEffectModules = FlatInSignedModuleEffect()
    private val inSignedTakesEffectPrograms = FlatInSignedRollbackProgram()
    private val inSignedUseAsks = FlatInSignedAsker()
    private val inSignedUseLengths = FlatInSignedLasts()
    private val inSignedUseVault = FlatInSignedVault()
    private val inSignedUseWants = FlatInSignedWants()
    private val inSignedVaultAccessChange = FlatInSignedVaultChange()
    private val inSignedVaultAccessWho = FlatInSignedWho()
    private val inSignedVaultChangeGivesGrant = FlatInSignedVaultGrant()
    private val inSignedVaultChangeTakesInGets = FlatInSignedVaultGrant()
    private val inSignedVaultGrantEntries = FlatInSignedVaultEntries()
    private val inSignedWantsSecretGoesTo = FlatInSignedDestination()

    fun inSignedDecision(number: Int): DecisionOfSigned = DecisionOfSigned.entries[number]

    fun inSignedPart(from: FlatInSignedPart): PartOfSigned = when (val variant = from.variant()) {
        FlatInSignedPartVariant.Itself -> PartOfSigned.Itself
        FlatInSignedPartVariant.Worker -> PartOfSigned.Worker
        FlatInSignedPartVariant.Other -> PartOfSigned.Other(word = from.word())
        else -> throw BadBytes("PartOfSigned $variant")
    }

    fun inSignedNamed(from: FlatInSignedNamed): NamedOfSigned = NamedOfSigned(
        id = from.id(),
        name = from.name(),
        namedBy = from.namedBy(),
        needsId = from.needsId(),
    )

    fun inSignedWho(from: FlatInSignedWho): WhoOfSigned = when (val variant = from.variant()) {
        FlatInSignedWhoVariant.Plugin -> WhoOfSigned.Plugin(name = from.name())
        FlatInSignedWhoVariant.Module -> WhoOfSigned.Module(name = from.name())
        else -> throw BadBytes("WhoOfSigned $variant")
    }

    fun inSignedTransferNames(from: FlatInSignedTransferNames): TransferNamesOfSigned = TransferNamesOfSigned(
        sender = from.sender(),
        senderId = from.senderId(),
        receiver = from.receiver(),
        receiverId = from.receiverId(),
    )

    fun inSignedPermissionLine(from: FlatInSignedPermissionLine): PermissionLineOfSigned = PermissionLineOfSigned(
        text = from.text(),
        leavesOut = list(from.leavesOutLength()) { from.leavesOut(it) },
    )

    fun inSignedPermission(from: FlatInSignedPermission): PermissionOfSigned = PermissionOfSigned(
        issuer = from.issuer(),
        decision = inSignedDecision(from.decision()),
        rows = list(from.rowsLength()) { inSignedRow(from.rows(inSignedPermissionRows, it)) },
        computers = list(from.computersLength()) { inSignedComputer(from.computers(inSignedPermissionComputers, it)) },
        replaces = list(from.replacesLength()) { from.replaces(it) },
        records = list(from.recordsLength()) { inSignedRecord(from.records(inSignedPermissionRecords, it)) },
        request = from.request(inSignedPermissionRequest)?.let { inSignedVaultRequest(it) },
    )

    fun inSignedRow(from: FlatInSignedRow): RowOfSigned = RowOfSigned(
        holder = inSignedHolder(from.holder(inSignedRowHolder)),
        subject = inSignedSubject(from.subject(inSignedRowSubject)),
        resource = from.resource(inSignedRowResource)?.let { inSignedResource(it) },
        abilities = list(from.abilitiesLength()) { inSignedAbility(from.abilities(inSignedRowAbilities, it)) },
        signsIn = from.signsIn(),
        methods = list(from.methodsLength()) { from.methods(it) },
    )

    fun inSignedHolder(from: FlatInSignedHolder): HolderOfSigned = when (val variant = from.variant()) {
        FlatInSignedHolderVariant.Fonso -> HolderOfSigned.Fonso(
            name = inSignedNamed(from.name(inSignedHolderFonsoName)),
            workers = if (from.hasWorkers()) from.workers() else null,
        )
        FlatInSignedHolderVariant.Project -> HolderOfSigned.Project(named = inSignedNamed(from.named(inSignedHolderProjectNamed)))
        FlatInSignedHolderVariant.Package -> HolderOfSigned.Package(named = inSignedNamed(from.named(inSignedHolderPackageNamed)))
        FlatInSignedHolderVariant.Computer -> HolderOfSigned.Computer
        FlatInSignedHolderVariant.Automation -> HolderOfSigned.Automation(
            automation = inSignedAutomation(from.automation(inSignedHolderAutomationAutomation)),
        )
        else -> throw BadBytes("HolderOfSigned $variant")
    }

    fun inSignedAutomation(from: FlatInSignedAutomation): AutomationOfSigned = AutomationOfSigned(
        flowId = from.flowId(),
        installId = from.installId(),
        version = from.version(),
        codeHash = from.codeHash(),
        computer = from.computer(inSignedAutomationComputer)?.let { inSignedComputer(it) },
    )

    fun inSignedComputer(from: FlatInSignedComputer): ComputerOfSigned = ComputerOfSigned(
        machineId = from.machineId(),
        shortId = from.shortId(),
        name = from.name(),
        namedBy = from.namedBy(),
        needsId = from.needsId(),
    )

    fun inSignedSubject(from: FlatInSignedSubject): SubjectOfSigned = SubjectOfSigned(
        kind = inSignedSubjectKind(from.kind()),
        name = inSignedNamed(from.name(inSignedSubjectName)),
        destination = from.destination(inSignedSubjectDestination)?.let { inSignedDestination(it) },
    )

    fun inSignedSubjectKind(number: Int): SubjectKindOfSigned = SubjectKindOfSigned.entries[number]

    fun inSignedDestination(from: FlatInSignedDestination): DestinationOfSigned = when (val variant = from.variant()) {
        FlatInSignedDestinationVariant.Key -> DestinationOfSigned.Key(
            rules = list(from.rulesLength()) { inSignedRule(from.rules(inSignedDestinationKeyRules, it)) },
            location = from.location(),
        )
        FlatInSignedDestinationVariant.Login -> DestinationOfSigned.Login(origins = list(from.originsLength()) { from.origins(it) })
        FlatInSignedDestinationVariant.Sudo -> DestinationOfSigned.Sudo(
            users = list(from.usersLength()) { from.users(it) },
            computer = inSignedComputer(from.computer(inSignedDestinationSudoComputer)),
        )
        else -> throw BadBytes("DestinationOfSigned $variant")
    }

    fun inSignedRule(from: FlatInSignedRule): RuleOfSigned = RuleOfSigned(
        host = from.host(),
        port = if (from.hasPort()) from.port() else null,
        pathPrefix = from.pathPrefix(),
        text = from.text(),
    )

    fun inSignedResource(from: FlatInSignedResource): ResourceOfSigned = ResourceOfSigned(
        kind = inSignedResourceKind(from.kind()),
        key = from.key(),
        label = from.label(),
    )

    fun inSignedResourceKind(number: Int): ResourceKindOfSigned = ResourceKindOfSigned.entries[number]

    fun inSignedAbility(from: FlatInSignedAbility): AbilityOfSigned = AbilityOfSigned(
        effect = inSignedEffect(from.effect()),
        label = from.label(),
        id = from.id(),
        digest = from.digest(),
        isSet = from.isSet(),
    )

    fun inSignedEffect(number: Int): EffectOfSigned = EffectOfSigned.entries[number]

    fun inSignedRecord(from: FlatInSignedRecord): RecordOfSigned = RecordOfSigned(
        grantId = from.grantId(),
        fleet = from.fleet(),
        issuedAtMs = from.issuedAtMs(),
        deliverUntilMs = from.deliverUntilMs(),
        endsAtMs = if (from.hasEndsAtMs()) from.endsAtMs() else null,
    )

    fun inSignedVaultRequest(from: FlatInSignedVaultRequest): VaultRequestOfSigned = VaultRequestOfSigned(
        requestId = from.requestId(),
        vault = from.vault(),
        secretVersion = from.secretVersion(),
        chatOwner = from.chatOwner(),
        chat = from.chat(),
        chatEpoch = from.chatEpoch(),
        durations = list(from.durationsLength()) { from.durations(it) },
        endsAtMs = from.endsAtMs(),
    )

    fun inSignedLasts(from: FlatInSignedLasts): LastsOfSigned = when (val variant = from.variant()) {
        FlatInSignedLastsVariant.Once -> LastsOfSigned.Once
        FlatInSignedLastsVariant.Day -> LastsOfSigned.Day
        FlatInSignedLastsVariant.Hour -> LastsOfSigned.Hour(endsAtMs = from.endsAtMs())
        FlatInSignedLastsVariant.Until -> LastsOfSigned.Until(endsAtMs = from.endsAtMs())
        FlatInSignedLastsVariant.UntilRevoked -> LastsOfSigned.UntilRevoked
        FlatInSignedLastsVariant.HourFromNow -> LastsOfSigned.HourFromNow
        FlatInSignedLastsVariant.WhileInstalled -> LastsOfSigned.WhileInstalled
        else -> throw BadBytes("LastsOfSigned $variant")
    }

    fun inSignedOnlyNo(from: FlatInSignedOnlyNo): OnlyNoOfSigned = when (val variant = from.variant()) {
        FlatInSignedOnlyNoVariant.Unreadable -> OnlyNoOfSigned.Unreadable(part = from.part())
        FlatInSignedOnlyNoVariant.Contradiction -> OnlyNoOfSigned.Contradiction(about = from.about())
        FlatInSignedOnlyNoVariant.HiddenCharacters -> OnlyNoOfSigned.HiddenCharacters
        FlatInSignedOnlyNoVariant.HiddenValue -> OnlyNoOfSigned.HiddenValue
        FlatInSignedOnlyNoVariant.UnknownWord -> OnlyNoOfSigned.UnknownWord(member = from.member())
        FlatInSignedOnlyNoVariant.NewerVersion -> OnlyNoOfSigned.NewerVersion
        FlatInSignedOnlyNoVariant.MoreThanShown -> OnlyNoOfSigned.MoreThanShown
        FlatInSignedOnlyNoVariant.Choices -> OnlyNoOfSigned.Choices
        FlatInSignedOnlyNoVariant.NeedsMore -> OnlyNoOfSigned.NeedsMore
        FlatInSignedOnlyNoVariant.TooManyThings -> OnlyNoOfSigned.TooManyThings(number = from.number())
        FlatInSignedOnlyNoVariant.OtherComputer -> OnlyNoOfSigned.OtherComputer
        FlatInSignedOnlyNoVariant.OtherVault -> OnlyNoOfSigned.OtherVault
        FlatInSignedOnlyNoVariant.NoFonso -> OnlyNoOfSigned.NoFonso
        else -> throw BadBytes("OnlyNoOfSigned $variant")
    }

    fun inSignedFacts(from: FlatInSignedFacts): FactsOfSigned = when (val variant = from.variant()) {
        FlatInSignedFactsVariant.Permission -> FactsOfSigned.Permission(
            permission = inSignedPermission(from.permission(inSignedFactsPermissionPermission)),
        )
        FlatInSignedFactsVariant.Permissions -> FactsOfSigned.Permissions(
            permissions = list(from.permissionsLength()) { inSignedPermission(from.permissions(inSignedFactsPermissionsPermissions, it)) },
        )
        FlatInSignedFactsVariant.Settings -> FactsOfSigned.Settings(
            settings = inSignedSettings(from.settings(inSignedFactsSettingsSettings)),
        )
        FlatInSignedFactsVariant.Install -> FactsOfSigned.Install(install = inSignedInstall(from.install(inSignedFactsInstallInstall)))
        FlatInSignedFactsVariant.SecretUse -> FactsOfSigned.SecretUse(
            secretUse = inSignedSecretUse(from.secretUse(inSignedFactsSecretUseSecretUse)),
        )
        FlatInSignedFactsVariant.VaultAccess -> FactsOfSigned.VaultAccess(
            vaultAccess = inSignedVaultAccess(from.vaultAccess(inSignedFactsVaultAccessVaultAccess)),
        )
        FlatInSignedFactsVariant.RecoveryTransfer -> FactsOfSigned.RecoveryTransfer(
            recoveryTransfer = inSignedRecoveryTransfer(from.recoveryTransfer(inSignedFactsRecoveryTransferRecoveryTransfer)),
        )
        else -> throw BadBytes("FactsOfSigned $variant")
    }

    fun inSignedSettings(from: FlatInSignedSettings): SettingsOfSigned = SettingsOfSigned(
        round = from.round(),
        unverified = from.unverified(),
        planDigest = from.planDigest(),
        baseRevision = from.baseRevision(),
        changes = list(from.changesLength()) { inSignedChange(from.changes(inSignedSettingsChanges, it)) },
        effect = from.effect(inSignedSettingsEffect)?.let { inSignedTakesEffect(it) },
        projects = list(from.projectsLength()) { from.projects(it) },
        policies = list(from.policiesLength()) { inSignedPolicy(from.policies(inSignedSettingsPolicies, it)) },
        starts = list(from.startsLength()) { inSignedModuleStart(from.starts(inSignedSettingsStarts, it)) },
        files = list(from.filesLength()) { inSignedFile(from.files(inSignedSettingsFiles, it)) },
        safetyLevel = from.safetyLevel(inSignedSettingsSafetyLevel)?.let { inSignedSafetyLevelChange(it) },
        replaces = from.replaces(inSignedSettingsReplaces)?.let { inSignedReplacesUnreadable(it) },
        notShown = list(from.notShownLength()) { from.notShown(it) },
    )

    fun inSignedChange(from: FlatInSignedChange): ChangeOfSigned = ChangeOfSigned(
        moduleId = from.moduleId(),
        projectId = from.projectId(),
        path = from.path(),
        old = inSignedValue(from.old(FlatInSignedValue())),
        new = inSignedValue(from.newIt(FlatInSignedValue())),
        compared = inSignedCompared(from.compared()),
        oldSource = inSignedSource(from.oldSource(inSignedChangeOldSource)),
        newSource = inSignedSource(from.newSource(inSignedChangeNewSource)),
        applies = inSignedApplies(from.applies(inSignedChangeApplies)),
        heldUntil = if (from.hasHeldUntil()) inSignedTransition(from.heldUntil()) else null,
    )

    fun inSignedValue(from: FlatInSignedValue): ValueOfSigned = when (val variant = from.variant()) {
        FlatInSignedValueVariant.Null -> ValueOfSigned.Null
        FlatInSignedValueVariant.Bool -> ValueOfSigned.Bool(on = from.on())
        FlatInSignedValueVariant.Number -> ValueOfSigned.Number(digits = from.digits())
        FlatInSignedValueVariant.Text -> ValueOfSigned.Text(text = from.text())
        FlatInSignedValueVariant.List -> ValueOfSigned.List(
            values = list(from.valuesLength()) { inSignedValue(from.values(FlatInSignedValue(), it)) },
        )
        FlatInSignedValueVariant.Object -> ValueOfSigned.Object(
            members = list(from.membersLength()) { pairOfTextAndInSignedValue(from.members(FlatPairOfTextAndInSignedValue(), it)) },
        )
        FlatInSignedValueVariant.Hidden -> ValueOfSigned.Hidden(digest = from.digest())
        else -> throw BadBytes("ValueOfSigned $variant")
    }

    fun inSignedCompared(number: Int): ComparedOfSigned = ComparedOfSigned.entries[number]

    fun inSignedSource(from: FlatInSignedSource): SourceOfSigned = when (val variant = from.variant()) {
        FlatInSignedSourceVariant.Default -> SourceOfSigned.Default
        FlatInSignedSourceVariant.User -> SourceOfSigned.User
        FlatInSignedSourceVariant.Workspace -> SourceOfSigned.Workspace
        FlatInSignedSourceVariant.Project -> SourceOfSigned.Project
        FlatInSignedSourceVariant.Other -> SourceOfSigned.Other(word = from.word())
        else -> throw BadBytes("SourceOfSigned $variant")
    }

    fun inSignedApplies(from: FlatInSignedApplies): AppliesOfSigned = when (val variant = from.variant()) {
        FlatInSignedAppliesVariant.Live -> AppliesOfSigned.Live
        FlatInSignedAppliesVariant.ModuleRestart -> AppliesOfSigned.ModuleRestart
        FlatInSignedAppliesVariant.DaemonRestart -> AppliesOfSigned.DaemonRestart
        FlatInSignedAppliesVariant.NextStart -> AppliesOfSigned.NextStart
        FlatInSignedAppliesVariant.RouteRebind -> AppliesOfSigned.RouteRebind
        FlatInSignedAppliesVariant.NewSessions -> AppliesOfSigned.NewSessions
        FlatInSignedAppliesVariant.Other -> AppliesOfSigned.Other(word = from.word())
        else -> throw BadBytes("AppliesOfSigned $variant")
    }

    fun inSignedTransition(number: Int): TransitionOfSigned = TransitionOfSigned.entries[number]

    fun inSignedTakesEffect(from: FlatInSignedTakesEffect): TakesEffectOfSigned = TakesEffectOfSigned(
        rollsBackTo = from.rollsBackTo(),
        modules = list(from.modulesLength()) { inSignedModuleEffect(from.modules(inSignedTakesEffectModules, it)) },
        reconciles = from.reconciles(),
        programs = list(from.programsLength()) { inSignedRollbackProgram(from.programs(inSignedTakesEffectPrograms, it)) },
    )

    fun inSignedModuleEffect(from: FlatInSignedModuleEffect): ModuleEffectOfSigned = ModuleEffectOfSigned(
        moduleId = from.moduleId(),
        transition = inSignedTransition(from.transition()),
        allTogether = from.allTogether(),
        waitsForStart = from.waitsForStart(),
        waitsForDaemon = from.waitsForDaemon(),
        held = list(from.heldLength()) { from.held(it) },
        explanation = from.explanation(),
    )

    fun inSignedRollbackProgram(from: FlatInSignedRollbackProgram): RollbackProgramOfSigned = RollbackProgramOfSigned(
        moduleId = from.moduleId(),
        input = from.input(),
        approvedThen = inSignedProgramFile(from.approvedThen(inSignedRollbackProgramApprovedThen)),
        onDiskNow = inSignedProgramFile(from.onDiskNow(inSignedRollbackProgramOnDiskNow)),
    )

    fun inSignedProgramFile(from: FlatInSignedProgramFile): ProgramFileOfSigned = when (val variant = from.variant()) {
        FlatInSignedProgramFileVariant.Absent -> ProgramFileOfSigned.Absent
        FlatInSignedProgramFileVariant.File -> ProgramFileOfSigned.File(program = from.program(), sha256 = from.sha256())
        FlatInSignedProgramFileVariant.Other -> ProgramFileOfSigned.Other(value = inSignedValue(from.value(FlatInSignedValue())))
        else -> throw BadBytes("ProgramFileOfSigned $variant")
    }

    fun inSignedPolicy(from: FlatInSignedPolicy): PolicyOfSigned = when (val variant = from.variant()) {
        FlatInSignedPolicyVariant.Declaration -> PolicyOfSigned.Declaration(
            moduleId = from.moduleId(),
            entries = list(from.entriesLength()) { inSignedEntry(from.entries(inSignedPolicyDeclarationEntries, it)) },
            isNew = from.isNew(),
            isGone = from.isGone(),
            reason = from.reason(),
        )
        FlatInSignedPolicyVariant.OwnSettings -> PolicyOfSigned.OwnSettings(
            entries = if (from.ownSettingsEntriesVector() == null) null else list(from.ownSettingsEntriesLength()) { inSignedEntry(from.ownSettingsEntries(inSignedPolicyOwnSettingsOwnSettingsEntries, it)) },
            reason = from.reason(),
        )
        FlatInSignedPolicyVariant.ReviewedProgram -> PolicyOfSigned.ReviewedProgram(
            moduleId = from.moduleId(),
            old = from.old(),
            new = from.newIt(),
            reason = from.reason(),
        )
        FlatInSignedPolicyVariant.LayerFile -> PolicyOfSigned.LayerFile(
            moduleId = from.moduleId(),
            layer = from.layer(),
            old = inSignedFileState(from.layerFileOld(inSignedPolicyLayerFileLayerFileOld)),
            new = inSignedFileState(from.layerFileNewIt(inSignedPolicyLayerFileLayerFileNewIt)),
        )
        else -> throw BadBytes("PolicyOfSigned $variant")
    }

    fun inSignedEntry(from: FlatInSignedEntry): EntryOfSigned = EntryOfSigned(
        path = list(from.pathLength()) { from.path(it) },
        old = from.old(FlatInSignedValue())?.let { inSignedValue(it) },
        new = from.newIt(FlatInSignedValue())?.let { inSignedValue(it) },
        compared = inSignedCompared(from.compared()),
    )

    fun inSignedFileState(from: FlatInSignedFileState): FileStateOfSigned = when (val variant = from.variant()) {
        FlatInSignedFileStateVariant.Absent -> FileStateOfSigned.Absent
        FlatInSignedFileStateVariant.There -> FileStateOfSigned.There(sha256 = from.sha256(), bytes = from.bytes())
        else -> throw BadBytes("FileStateOfSigned $variant")
    }

    fun inSignedModuleStart(from: FlatInSignedModuleStart): ModuleStartOfSigned = ModuleStartOfSigned(
        moduleId = from.moduleId(),
        origin = from.origin(inSignedModuleStartOrigin)?.let { inSignedSource(it) },
        programs = list(from.programsLength()) { inSignedProgramChange(from.programs(inSignedModuleStartPrograms, it)) },
        changedSinceTarget = from.changedSinceTarget(),
        changedSinceActive = from.changedSinceActive(),
    )

    fun inSignedProgramChange(from: FlatInSignedProgramChange): ProgramChangeOfSigned = ProgramChangeOfSigned(
        input = from.input(),
        old = inSignedLaunch(from.old(inSignedProgramChangeOld)),
        new = inSignedLaunch(from.newIt(inSignedProgramChangeNewIt)),
    )

    fun inSignedLaunch(from: FlatInSignedLaunch): LaunchOfSigned = when (val variant = from.variant()) {
        FlatInSignedLaunchVariant.Absent -> LaunchOfSigned.Absent
        FlatInSignedLaunchVariant.Program -> LaunchOfSigned.Program(
            program = from.program(),
            arguments = list(from.argumentsLength()) { from.arguments(it) },
        )
        FlatInSignedLaunchVariant.Other -> LaunchOfSigned.Other(value = inSignedValue(from.value(FlatInSignedValue())))
        else -> throw BadBytes("LaunchOfSigned $variant")
    }

    fun inSignedFile(from: FlatInSignedFile): FileOfSigned = FileOfSigned(
        moduleId = from.moduleId(),
        operation = inSignedFileOperation(from.operation()),
        scope = inSignedFileScope(from.scope()),
        scopeId = from.scopeId(),
        folder = from.folder(),
        file = from.file(),
    )

    fun inSignedFileOperation(number: Int): FileOperationOfSigned = FileOperationOfSigned.entries[number]

    fun inSignedFileScope(number: Int): FileScopeOfSigned = FileScopeOfSigned.entries[number]

    fun inSignedSafetyLevelChange(from: FlatInSignedSafetyLevelChange): SafetyLevelChangeOfSigned = SafetyLevelChangeOfSigned(
        old = if (from.hasOld()) inSignedSafetyLevel(from.old()) else null,
        new = inSignedSafetyLevel(from.newIt()),
    )

    fun inSignedSafetyLevel(number: Int): SafetyLevelOfSigned = SafetyLevelOfSigned.entries[number]

    fun inSignedReplacesUnreadable(from: FlatInSignedReplacesUnreadable): ReplacesUnreadableOfSigned = ReplacesUnreadableOfSigned(
        moduleId = from.moduleId(),
        message = from.message(),
        path = from.path(),
    )

    fun inSignedInstall(from: FlatInSignedInstall): InstallOfSigned = InstallOfSigned(
        automation = inSignedAutomation(from.automation(inSignedInstallAutomation)),
        runsOn = inSignedRunsOn(from.runsOn(inSignedInstallRunsOn)),
        permissions = list(from.permissionsLength()) { inSignedInstallPermission(from.permissions(inSignedInstallPermissions, it)) },
        requests = list(from.requestsLength()) { inSignedInstallRequest(from.requests(inSignedInstallRequests, it)) },
        vault = from.vault(),
    )

    fun inSignedRunsOn(from: FlatInSignedRunsOn): RunsOnOfSigned = when (val variant = from.variant()) {
        FlatInSignedRunsOnVariant.ThisComputer -> RunsOnOfSigned.ThisComputer
        FlatInSignedRunsOnVariant.OtherComputer -> RunsOnOfSigned.OtherComputer
        FlatInSignedRunsOnVariant.NotKnown -> RunsOnOfSigned.NotKnown
        FlatInSignedRunsOnVariant.Member -> RunsOnOfSigned.Member(computer = from.computer())
        else -> throw BadBytes("RunsOnOfSigned $variant")
    }

    fun inSignedInstallPermission(from: FlatInSignedInstallPermission): InstallPermissionOfSigned = InstallPermissionOfSigned(
        requestId = from.requestId(),
        permission = inSignedPermission(from.permission(inSignedInstallPermissionPermission)),
    )

    fun inSignedInstallRequest(from: FlatInSignedInstallRequest): InstallRequestOfSigned = InstallRequestOfSigned(
        id = from.id(),
        wants = inSignedInstallWants(from.wants(inSignedInstallRequestWants)),
        goesTo = inSignedDestination(from.goesTo(inSignedInstallRequestGoesTo)),
        methods = list(from.methodsLength()) { from.methods(it) },
        lasts = inSignedLasts(from.lasts(inSignedInstallRequestLasts)),
        endsAtMs = from.endsAtMs(),
    )

    fun inSignedInstallWants(from: FlatInSignedInstallWants): InstallWantsOfSigned = when (val variant = from.variant()) {
        FlatInSignedInstallWantsVariant.Secret -> InstallWantsOfSigned.Secret(name = from.name(), secretVersion = from.secretVersion())
        FlatInSignedInstallWantsVariant.SavedKey -> InstallWantsOfSigned.SavedKey(name = from.name(), id = from.id(), keyVersion = from.keyVersion())
        FlatInSignedInstallWantsVariant.Connection -> InstallWantsOfSigned.Connection(
            name = from.name(),
            provider = from.provider(),
            reference = from.reference(),
        )
        else -> throw BadBytes("InstallWantsOfSigned $variant")
    }

    fun inSignedSecretUse(from: FlatInSignedSecretUse): SecretUseOfSigned = SecretUseOfSigned(
        requests = list(from.requestsLength()) { inSignedRequest(from.requests(inSignedSecretUseRequests, it)) },
    )

    fun inSignedRequest(from: FlatInSignedRequest): RequestOfSigned = RequestOfSigned(
        id = from.id(),
        says = from.says(inSignedRequestSays)?.let { inSignedUse(it) },
        onlyNo = from.onlyNo(inSignedRequestOnlyNo)?.let { inSignedOnlyNo(it) },
    )

    fun inSignedUse(from: FlatInSignedUse): UseOfSigned = UseOfSigned(
        wants = inSignedWants(from.wants(inSignedUseWants)),
        signsIn = from.signsIn(),
        asks = inSignedAsker(from.asks(inSignedUseAsks)),
        workers = from.workers(),
        vault = inSignedVault(from.vault(inSignedUseVault)),
        askedFrom = from.askedFrom(),
        lengths = list(from.lengthsLength()) { inSignedLasts(from.lengths(inSignedUseLengths, it)) },
        endsAtMs = from.endsAtMs(),
    )

    fun inSignedWants(from: FlatInSignedWants): WantsOfSigned = when (val variant = from.variant()) {
        FlatInSignedWantsVariant.Secret -> WantsOfSigned.Secret(
            name = from.name(),
            secretVersion = from.secretVersion(),
            goesTo = inSignedDestination(from.goesTo(inSignedWantsSecretGoesTo)),
        )
        FlatInSignedWantsVariant.Sudo -> WantsOfSigned.Sudo(
            name = from.name(),
            secretVersion = from.secretVersion(),
            user = from.user(),
            command = from.command(),
            folder = from.folder(),
            purpose = from.purpose(),
            expects = from.expects(),
            undoable = inSignedUndoable(from.undoable()),
        )
        FlatInSignedWantsVariant.Program -> WantsOfSigned.Program(
            name = from.name(),
            secretVersion = from.secretVersion(),
            program = from.program(),
            path = from.path(),
            file = from.file(),
            argumentLines = list(from.argumentLinesLength()) { from.argumentLines(it) },
            folder = from.folder(),
            purpose = from.purpose(),
            expects = from.expects(),
            undoable = inSignedUndoable(from.undoable()),
        )
        FlatInSignedWantsVariant.Ssh -> WantsOfSigned.Ssh(
            key = from.key(),
            keyVersion = from.keyVersion(),
            fingerprint = from.fingerprint(),
            user = from.user(),
            host = from.host(),
            port = from.port(),
            command = from.command(),
            folder = from.folder(),
        )
        else -> throw BadBytes("WantsOfSigned $variant")
    }

    fun inSignedUndoable(number: Int): UndoableOfSigned = UndoableOfSigned.entries[number]

    fun inSignedAsker(from: FlatInSignedAsker): AskerOfSigned = AskerOfSigned(
        fonso = from.fonso(inSignedAskerFonso)?.let { inSignedNamed(it) },
        part = inSignedPart(from.part(inSignedAskerPart)),
        chatOwner = from.chatOwner(),
        chat = from.chat(),
        chatEpoch = from.chatEpoch(),
    )

    fun inSignedVault(from: FlatInSignedVault): VaultOfSigned = VaultOfSigned(
        id = from.id(),
        name = from.name(),
    )

    fun inSignedVaultAccess(from: FlatInSignedVaultAccess): VaultAccessOfSigned = VaultAccessOfSigned(
        requestId = from.requestId(),
        vault = from.vault(),
        who = inSignedWho(from.who(inSignedVaultAccessWho)),
        change = inSignedVaultChange(from.change(inSignedVaultAccessChange)),
        changeDigest = from.changeDigest(),
        madeAtMs = from.madeAtMs(),
        endsAtMs = from.endsAtMs(),
    )

    fun inSignedVaultChange(from: FlatInSignedVaultChange): VaultChangeOfSigned = when (val variant = from.variant()) {
        FlatInSignedVaultChangeVariant.TakesIn -> VaultChangeOfSigned.TakesIn(
            askedName = from.askedName(),
            label = from.label(),
            gets = list(from.getsLength()) { inSignedVaultGrant(from.gets(inSignedVaultChangeTakesInGets, it)) },
        )
        FlatInSignedVaultChangeVariant.Gives -> VaultChangeOfSigned.Gives(grant = inSignedVaultGrant(from.grant(inSignedVaultChangeGivesGrant)))
        else -> throw BadBytes("VaultChangeOfSigned $variant")
    }

    fun inSignedVaultGrant(from: FlatInSignedVaultGrant): VaultGrantOfSigned = VaultGrantOfSigned(
        entries = inSignedVaultEntries(from.entries(inSignedVaultGrantEntries)),
        right = inSignedVaultRight(from.right()),
    )

    fun inSignedVaultEntries(from: FlatInSignedVaultEntries): VaultEntriesOfSigned = when (val variant = from.variant()) {
        FlatInSignedVaultEntriesVariant.One -> VaultEntriesOfSigned.One(id = from.id())
        FlatInSignedVaultEntriesVariant.Category -> VaultEntriesOfSigned.Category(category = from.category())
        else -> throw BadBytes("VaultEntriesOfSigned $variant")
    }

    fun inSignedVaultRight(number: Int): VaultRightOfSigned = VaultRightOfSigned.entries[number]

    fun inSignedRecoveryTransfer(from: FlatInSignedRecoveryTransfer): RecoveryTransferOfSigned = RecoveryTransferOfSigned(
        state = inSignedTransferState(from.state()),
        names = from.names(inSignedRecoveryTransferNames)?.let { inSignedTransferNames(it) },
        statementSha256 = from.statementSha256(),
        window = from.window(inSignedRecoveryTransferWindow)?.let { pairOfI64AndI64(it) },
        end = from.end(inSignedRecoveryTransferEnd)?.let { inSignedTransferEnd(it) },
        listable = from.listable(),
    )

    fun inSignedTransferState(number: Int): TransferStateOfSigned = TransferStateOfSigned.entries[number]

    fun inSignedTransferEnd(from: FlatInSignedTransferEnd): TransferEndOfSigned = when (val variant = from.variant()) {
        FlatInSignedTransferEndVariant.AllowedByDevice -> TransferEndOfSigned.AllowedByDevice(
            device = PairingOfSigned(from.device()),
            envelopeSha256 = from.envelopeSha256(),
        )
        FlatInSignedTransferEndVariant.AllowedAtComputer -> TransferEndOfSigned.AllowedAtComputer(envelopeSha256 = from.envelopeSha256())
        FlatInSignedTransferEndVariant.Declined -> TransferEndOfSigned.Declined
        FlatInSignedTransferEndVariant.Withdrawn -> TransferEndOfSigned.Withdrawn
        FlatInSignedTransferEndVariant.Expired -> TransferEndOfSigned.Expired
        else -> throw BadBytes("TransferEndOfSigned $variant")
    }

    fun inSignedChoice(from: FlatInSignedChoice): ChoiceOfSigned = ChoiceOfSigned(
        id = from.id(),
        lasts = from.lasts(inSignedChoiceLasts)?.let { inSignedLasts(it) },
        workers = if (from.hasWorkers()) from.workers() else null,
        reach = inSignedReach(from.reach(inSignedChoiceReach)),
        reachesFar = from.reachesFar(),
        grantId = from.grantId(),
    )

    fun inSignedReach(from: FlatInSignedReach): ReachOfSigned = when (val variant = from.variant()) {
        FlatInSignedReachVariant.ListedComputers -> ReachOfSigned.ListedComputers
        FlatInSignedReachVariant.OnlyVault -> ReachOfSigned.OnlyVault(vault = from.vault())
        FlatInSignedReachVariant.ThisComputer -> ReachOfSigned.ThisComputer
        FlatInSignedReachVariant.EachPart -> ReachOfSigned.EachPart
        else -> throw BadBytes("ReachOfSigned $variant")
    }

    fun inSignedNothingOn(number: Int): NothingOnOfSigned = NothingOnOfSigned.entries[number]

    fun inSignedTiming(from: FlatInSignedTiming): TimingOfSigned = TimingOfSigned(
        state = inSignedTimeState(from.state()),
        by = inSignedClock(from.by()),
    )

    fun inSignedTimeState(number: Int): TimeStateOfSigned = TimeStateOfSigned.entries[number]

    fun inSignedClock(number: Int): ClockOfSigned = ClockOfSigned.entries[number]

    fun inSignedSyncedVersion(from: FlatInSignedSyncedVersion): SyncedVersionOfSigned = SyncedVersionOfSigned(
        itemId = from.itemId(),
        version = from.version(),
    )

    private fun pairOfI64AndI64(from: FlatPairOfI64AndI64) = Pair(from.first(), from.second())

    private fun pairOfTextAndInSignedValue(from: FlatPairOfTextAndInSignedValue) = Pair(from.first(), inSignedValue(from.second(FlatInSignedValue())))
}
