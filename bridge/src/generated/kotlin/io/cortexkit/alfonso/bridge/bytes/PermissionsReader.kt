// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.flat.InCausesParagraph as FlatInCausesParagraph
import io.cortexkit.alfonso.bridge.flat.InPermissionsAllowedOn as FlatInPermissionsAllowedOn
import io.cortexkit.alfonso.bridge.flat.InPermissionsAsking as FlatInPermissionsAsking
import io.cortexkit.alfonso.bridge.flat.InPermissionsAskingVariant as FlatInPermissionsAskingVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsChoice as FlatInPermissionsChoice
import io.cortexkit.alfonso.bridge.flat.InPermissionsChoiceVariant as FlatInPermissionsChoiceVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsComputerName as FlatInPermissionsComputerName
import io.cortexkit.alfonso.bridge.flat.InPermissionsConfirmAll as FlatInPermissionsConfirmAll
import io.cortexkit.alfonso.bridge.flat.InPermissionsElsewhere as FlatInPermissionsElsewhere
import io.cortexkit.alfonso.bridge.flat.InPermissionsEnds as FlatInPermissionsEnds
import io.cortexkit.alfonso.bridge.flat.InPermissionsFound as FlatInPermissionsFound
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKey as FlatInPermissionsHolderKey
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKeyVariant as FlatInPermissionsHolderKeyVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderPage as FlatInPermissionsHolderPage
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderRow as FlatInPermissionsHolderRow
import io.cortexkit.alfonso.bridge.flat.InPermissionsKept as FlatInPermissionsKept
import io.cortexkit.alfonso.bridge.flat.InPermissionsKeptVariant as FlatInPermissionsKeptVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsLeftOut as FlatInPermissionsLeftOut
import io.cortexkit.alfonso.bridge.flat.InPermissionsMail as FlatInPermissionsMail
import io.cortexkit.alfonso.bridge.flat.InPermissionsMailRule as FlatInPermissionsMailRule
import io.cortexkit.alfonso.bridge.flat.InPermissionsMailTo as FlatInPermissionsMailTo
import io.cortexkit.alfonso.bridge.flat.InPermissionsMailToVariant as FlatInPermissionsMailToVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsMailVariant as FlatInPermissionsMailVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsModule as FlatInPermissionsModule
import io.cortexkit.alfonso.bridge.flat.InPermissionsNotRevoked as FlatInPermissionsNotRevoked
import io.cortexkit.alfonso.bridge.flat.InPermissionsNotRevokedVariant as FlatInPermissionsNotRevokedVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsNotSigned as FlatInPermissionsNotSigned
import io.cortexkit.alfonso.bridge.flat.InPermissionsNotSignedVariant as FlatInPermissionsNotSignedVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsNote as FlatInPermissionsNote
import io.cortexkit.alfonso.bridge.flat.InPermissionsNoteVariant as FlatInPermissionsNoteVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsOtherRow as FlatInPermissionsOtherRow
import io.cortexkit.alfonso.bridge.flat.InPermissionsPage as FlatInPermissionsPage
import io.cortexkit.alfonso.bridge.flat.InPermissionsPermissionIdentity as FlatInPermissionsPermissionIdentity
import io.cortexkit.alfonso.bridge.flat.InPermissionsPermissionIdentityVariant as FlatInPermissionsPermissionIdentityVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsPermissionText as FlatInPermissionsPermissionText
import io.cortexkit.alfonso.bridge.flat.InPermissionsPlace as FlatInPermissionsPlace
import io.cortexkit.alfonso.bridge.flat.InPermissionsPlaceState as FlatInPermissionsPlaceState
import io.cortexkit.alfonso.bridge.flat.InPermissionsPlaceStateVariant as FlatInPermissionsPlaceStateVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsQuestion as FlatInPermissionsQuestion
import io.cortexkit.alfonso.bridge.flat.InPermissionsRemovalOn as FlatInPermissionsRemovalOn
import io.cortexkit.alfonso.bridge.flat.InPermissionsRow as FlatInPermissionsRow
import io.cortexkit.alfonso.bridge.flat.InPermissionsSaid as FlatInPermissionsSaid
import io.cortexkit.alfonso.bridge.flat.InPermissionsSeen as FlatInPermissionsSeen
import io.cortexkit.alfonso.bridge.flat.InPermissionsSeenVariant as FlatInPermissionsSeenVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsSheet as FlatInPermissionsSheet
import io.cortexkit.alfonso.bridge.flat.InPermissionsSheetPart as FlatInPermissionsSheetPart
import io.cortexkit.alfonso.bridge.flat.InPermissionsSheetState as FlatInPermissionsSheetState
import io.cortexkit.alfonso.bridge.flat.InPermissionsSheetStateVariant as FlatInPermissionsSheetStateVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsStoppedBy as FlatInPermissionsStoppedBy
import io.cortexkit.alfonso.bridge.flat.InPermissionsStoppedByVariant as FlatInPermissionsStoppedByVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsWentBackNotice as FlatInPermissionsWentBackNotice
import io.cortexkit.alfonso.bridge.flat.InPermissionsWhichComputer as FlatInPermissionsWhichComputer
import io.cortexkit.alfonso.bridge.flat.InPermissionsWhyLeftOut as FlatInPermissionsWhyLeftOut
import io.cortexkit.alfonso.bridge.flat.InPermissionsWhyLeftOutVariant as FlatInPermissionsWhyLeftOutVariant
import io.cortexkit.alfonso.bridge.flat.InSignedComputer as FlatInSignedComputer
import io.cortexkit.alfonso.bridge.flat.InSignedPermissionLine as FlatInSignedPermissionLine
import io.cortexkit.alfonso.bridge.permissions.AllowedOn as AllowedOnOfPermissions
import io.cortexkit.alfonso.bridge.permissions.AllowedState as AllowedStateOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Asking as AskingOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Change as ChangeOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Choice as ChoiceOfPermissions
import io.cortexkit.alfonso.bridge.permissions.ComputerName as ComputerNameOfPermissions
import io.cortexkit.alfonso.bridge.permissions.ConfirmAll as ConfirmAllOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Effect as EffectOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Elsewhere as ElsewhereOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Ends as EndsOfPermissions
import io.cortexkit.alfonso.bridge.permissions.EndsWith as EndsWithOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Found as FoundOfPermissions
import io.cortexkit.alfonso.bridge.permissions.HolderKey as HolderKeyOfPermissions
import io.cortexkit.alfonso.bridge.permissions.HolderPage as HolderPageOfPermissions
import io.cortexkit.alfonso.bridge.permissions.HolderRow as HolderRowOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Kept as KeptOfPermissions
import io.cortexkit.alfonso.bridge.permissions.LeftOut as LeftOutOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Mail as MailOfPermissions
import io.cortexkit.alfonso.bridge.permissions.MailRule as MailRuleOfPermissions
import io.cortexkit.alfonso.bridge.permissions.MailTo as MailToOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Module as ModuleOfPermissions
import io.cortexkit.alfonso.bridge.permissions.NotHere as NotHereOfPermissions
import io.cortexkit.alfonso.bridge.permissions.NotRevoked as NotRevokedOfPermissions
import io.cortexkit.alfonso.bridge.permissions.NotSigned as NotSignedOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Note as NoteOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Offer as OfferOfPermissions
import io.cortexkit.alfonso.bridge.permissions.OtherRow as OtherRowOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Page as PageOfPermissions
import io.cortexkit.alfonso.bridge.permissions.PermissionIdentity as PermissionIdentityOfPermissions
import io.cortexkit.alfonso.bridge.permissions.PermissionText as PermissionTextOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Place as PlaceOfPermissions
import io.cortexkit.alfonso.bridge.permissions.PlaceState as PlaceStateOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Question as QuestionOfPermissions
import io.cortexkit.alfonso.bridge.permissions.QuestionId as QuestionIdOfPermissions
import io.cortexkit.alfonso.bridge.permissions.RemovalOn as RemovalOnOfPermissions
import io.cortexkit.alfonso.bridge.permissions.RemovalState as RemovalStateOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Row as RowOfPermissions
import io.cortexkit.alfonso.bridge.permissions.RowKey as RowKeyOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Said as SaidOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Seen as SeenOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Sheet as SheetOfPermissions
import io.cortexkit.alfonso.bridge.permissions.SheetPart as SheetPartOfPermissions
import io.cortexkit.alfonso.bridge.permissions.SheetState as SheetStateOfPermissions
import io.cortexkit.alfonso.bridge.permissions.SignedChange as SignedChangeOfPermissions
import io.cortexkit.alfonso.bridge.permissions.SignedState as SignedStateOfPermissions
import io.cortexkit.alfonso.bridge.permissions.StoppedBy as StoppedByOfPermissions
import io.cortexkit.alfonso.bridge.permissions.TheirWords as TheirWordsOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Waiting as WaitingOfPermissions
import io.cortexkit.alfonso.bridge.permissions.WentBackNotice as WentBackNoticeOfPermissions
import io.cortexkit.alfonso.bridge.permissions.WhichComputer as WhichComputerOfPermissions
import io.cortexkit.alfonso.bridge.permissions.WhyLeftOut as WhyLeftOutOfPermissions

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class PermissionsReader(private val all: DownReader) {
    private val inPermissionsAllowedOnComputer = FlatInPermissionsWhichComputer()
    private val inPermissionsAskingAskQuestion = FlatInPermissionsQuestion()
    private val inPermissionsAskingCantReadComputer = FlatInPermissionsComputerName()
    private val inPermissionsAskingCantReadModule = FlatInPermissionsModule()
    private val inPermissionsAskingCantSignComputer = FlatInPermissionsComputerName()
    private val inPermissionsAskingNoAnswerComputer = FlatInPermissionsComputerName()
    private val inPermissionsAskingNotAllowedComputer = FlatInPermissionsComputerName()
    private val inPermissionsAskingNothingLeftList = FlatInPermissionsLeftOut()
    private val inPermissionsAskingSignSheet = FlatInPermissionsSheet()
    private val inPermissionsChoiceOnlyComputer = FlatInPermissionsComputerName()
    private val inPermissionsChoiceTheseComputers = FlatInPermissionsComputerName()
    private val inPermissionsConfirmAllComputer = FlatInPermissionsComputerName()
    private val inPermissionsElsewhereComputer = FlatInPermissionsWhichComputer()
    private val inPermissionsFoundHolder = FlatInPermissionsHolderRow()
    private val inPermissionsFoundRows = FlatInPermissionsRow()
    private val inPermissionsHolderPageConfirmAll = FlatInPermissionsConfirmAll()
    private val inPermissionsHolderPageHolder = FlatInPermissionsHolderRow()
    private val inPermissionsHolderPageNotes = FlatInPermissionsNote()
    private val inPermissionsHolderPageRows = FlatInPermissionsRow()
    private val inPermissionsHolderPageSaid = FlatInPermissionsSaid()
    private val inPermissionsHolderRowKey = FlatInPermissionsHolderKey()
    private val inPermissionsKeptEverywhereOn = FlatInPermissionsRemovalOn()
    private val inPermissionsKeptFailedFailedOn = FlatInPermissionsAllowedOn()
    private val inPermissionsKeptRemovingOn = FlatInPermissionsRemovalOn()
    private val inPermissionsLeftOutRow = FlatInPermissionsOtherRow()
    private val inPermissionsLeftOutWhy = FlatInPermissionsWhyLeftOut()
    private val inPermissionsMailRuleRule = FlatInPermissionsMailRule()
    private val inPermissionsMailRuleSentFrom = FlatInPermissionsWhichComputer()
    private val inPermissionsMailRuleTo = FlatInPermissionsMailTo()
    private val inPermissionsNoteModuleIncompleteComputer = FlatInPermissionsComputerName()
    private val inPermissionsNoteModuleIncompleteModule = FlatInPermissionsModule()
    private val inPermissionsNoteModuleOffComputer = FlatInPermissionsComputerName()
    private val inPermissionsNoteModuleOffModule = FlatInPermissionsModule()
    private val inPermissionsNoteModuleUnreadComputer = FlatInPermissionsComputerName()
    private val inPermissionsNoteModuleUnreadModule = FlatInPermissionsModule()
    private val inPermissionsNoteNotAllowedComputer = FlatInPermissionsComputerName()
    private val inPermissionsNoteNotKeptComputer = FlatInPermissionsComputerName()
    private val inPermissionsNoteNotKeptModule = FlatInPermissionsModule()
    private val inPermissionsNoteNotYetReadComputer = FlatInPermissionsComputerName()
    private val inPermissionsNoteRowsUnreadableComputer = FlatInPermissionsComputerName()
    private val inPermissionsNoteRowsUnreadableModule = FlatInPermissionsModule()
    private val inPermissionsNoteSilentComputer = FlatInPermissionsComputerName()
    private val inPermissionsNoteStillStartingComputer = FlatInPermissionsComputerName()
    private val inPermissionsOtherRowHolder = FlatInPermissionsHolderKey()
    private val inPermissionsOtherRowMail = FlatInPermissionsMail()
    private val inPermissionsPageHolders = FlatInPermissionsHolderRow()
    private val inPermissionsPageNotes = FlatInPermissionsNote()
    private val inPermissionsPageSaid = FlatInPermissionsSaid()
    private val inPermissionsPageWentBack = FlatInPermissionsWentBackNotice()
    private val inPermissionsPermissionTextLine = FlatInCausesParagraph()
    private val inPermissionsPermissionTextRemovalNote = FlatInCausesParagraph()
    private val inPermissionsPermissionTextScope = FlatInCausesParagraph()
    private val inPermissionsPermissionTextSubject = FlatInCausesParagraph()
    private val inPermissionsPlaceComputer = FlatInPermissionsComputerName()
    private val inPermissionsPlaceReadProblem = FlatInCausesParagraph()
    private val inPermissionsPlaceSeen = FlatInPermissionsSeen()
    private val inPermissionsPlaceState = FlatInPermissionsPlaceState()
    private val inPermissionsPlaceStateKeptKept = FlatInPermissionsKept()
    private val inPermissionsPlaceStateNotRevokedWhy = FlatInPermissionsNotRevoked()
    private val inPermissionsPlaceStoppedBy = FlatInPermissionsStoppedBy()
    private val inPermissionsQuestionChoices = FlatInPermissionsChoice()
    private val inPermissionsQuestionCountsAgain = FlatInPermissionsOtherRow()
    private val inPermissionsQuestionElsewhere = FlatInPermissionsElsewhere()
    private val inPermissionsQuestionFleetTargets = FlatInPermissionsWhichComputer()
    private val inPermissionsQuestionHolder = FlatInPermissionsHolderKey()
    private val inPermissionsQuestionMail = FlatInPermissionsMail()
    private val inPermissionsQuestionRead = FlatInPermissionsPermissionText()
    private val inPermissionsQuestionSilent = FlatInPermissionsComputerName()
    private val inPermissionsRemovalOnComputer = FlatInPermissionsWhichComputer()
    private val inPermissionsRowElsewhere = FlatInPermissionsElsewhere()
    private val inPermissionsRowEnds = FlatInPermissionsEnds()
    private val inPermissionsRowFonsoIsOn = FlatInPermissionsComputerName()
    private val inPermissionsRowHolder = FlatInPermissionsHolderKey()
    private val inPermissionsRowIdentity = FlatInPermissionsPermissionIdentity()
    private val inPermissionsRowMail = FlatInPermissionsMail()
    private val inPermissionsRowModule = FlatInPermissionsModule()
    private val inPermissionsRowPlaces = FlatInPermissionsPlace()
    private val inPermissionsRowRead = FlatInPermissionsPermissionText()
    private val inPermissionsSaidComputer = FlatInPermissionsComputerName()
    private val inPermissionsSaidModule = FlatInPermissionsModule()
    private val inPermissionsSheetComputer = FlatInPermissionsComputerName()
    private val inPermissionsSheetCountsAgain = FlatInPermissionsOtherRow()
    private val inPermissionsSheetHolder = FlatInPermissionsHolderKey()
    private val inPermissionsSheetLeftOut = FlatInPermissionsLeftOut()
    private val inPermissionsSheetNotKnown = FlatInPermissionsNote()
    private val inPermissionsSheetPartComputers = FlatInSignedComputer()
    private val inPermissionsSheetPartLines = FlatInSignedPermissionLine()
    private val inPermissionsSheetParts = FlatInPermissionsSheetPart()
    private val inPermissionsSheetState = FlatInPermissionsSheetState()
    private val inPermissionsSheetStateNotSignedNotSigned = FlatInPermissionsNotSigned()
    private val inPermissionsStoppedByRefusalOtherRow = FlatInPermissionsOtherRow()
    private val inPermissionsWentBackNoticeComputer = FlatInPermissionsComputerName()
    private val inPermissionsWhichComputerPaired = FlatInPermissionsComputerName()
    private val inPermissionsWhyLeftOutModuleAwayComputer = FlatInPermissionsComputerName()
    private val inPermissionsWhyLeftOutModuleAwayModule = FlatInPermissionsModule()

    fun inPermissionsPage(from: FlatInPermissionsPage): PageOfPermissions = PageOfPermissions(
        holders = list(from.holdersLength()) { inPermissionsHolderRow(from.holders(inPermissionsPageHolders, it)) },
        nothing = from.nothing(),
        checkedAt = if (from.hasCheckedAt()) from.checkedAt() else null,
        notes = list(from.notesLength()) { inPermissionsNote(from.notes(inPermissionsPageNotes, it)) },
        said = list(from.saidLength()) { inPermissionsSaid(from.said(inPermissionsPageSaid, it)) },
        wentBack = list(from.wentBackLength()) { inPermissionsWentBackNotice(from.wentBack(inPermissionsPageWentBack, it)) },
    )

    fun inPermissionsHolderRow(from: FlatInPermissionsHolderRow): HolderRowOfPermissions = HolderRowOfPermissions(
        key = inPermissionsHolderKey(from.key(inPermissionsHolderRowKey)),
        name = from.name(),
        needsId = from.needsId(),
        count = from.count(),
    )

    fun inPermissionsHolderKey(from: FlatInPermissionsHolderKey): HolderKeyOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsHolderKeyVariant.Fonso -> HolderKeyOfPermissions.Fonso(fonso = FonsoId(from.fonso()))
        FlatInPermissionsHolderKeyVariant.FonsoAndWorkers -> HolderKeyOfPermissions.FonsoAndWorkers(fonso = FonsoId(from.fonso()))
        FlatInPermissionsHolderKeyVariant.AnyFonso -> HolderKeyOfPermissions.AnyFonso
        FlatInPermissionsHolderKeyVariant.Project -> HolderKeyOfPermissions.Project(folder = from.folder())
        FlatInPermissionsHolderKeyVariant.Modules -> HolderKeyOfPermissions.Modules
        FlatInPermissionsHolderKeyVariant.Installed -> HolderKeyOfPermissions.Installed(text = from.text())
        FlatInPermissionsHolderKeyVariant.Programs -> HolderKeyOfPermissions.Programs
        FlatInPermissionsHolderKeyVariant.Flows -> HolderKeyOfPermissions.Flows
        FlatInPermissionsHolderKeyVariant.Yours -> HolderKeyOfPermissions.Yours
        FlatInPermissionsHolderKeyVariant.Others -> HolderKeyOfPermissions.Others
        else -> throw BadBytes("HolderKeyOfPermissions $variant")
    }

    fun inPermissionsNote(from: FlatInPermissionsNote): NoteOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsNoteVariant.NotYetRead -> NoteOfPermissions.NotYetRead(
            computer = inPermissionsComputerName(from.computer(inPermissionsNoteNotYetReadComputer)),
            since = if (from.hasSince()) from.since() else null,
        )
        FlatInPermissionsNoteVariant.Silent -> NoteOfPermissions.Silent(
            computer = inPermissionsComputerName(from.computer(inPermissionsNoteSilentComputer)),
            since = if (from.hasSince()) from.since() else null,
        )
        FlatInPermissionsNoteVariant.NotAllowed -> NoteOfPermissions.NotAllowed(
            computer = inPermissionsComputerName(from.computer(inPermissionsNoteNotAllowedComputer)),
        )
        FlatInPermissionsNoteVariant.StillStarting -> NoteOfPermissions.StillStarting(
            computer = inPermissionsComputerName(from.computer(inPermissionsNoteStillStartingComputer)),
            takesLong = from.takesLong(),
        )
        FlatInPermissionsNoteVariant.ModuleOff -> NoteOfPermissions.ModuleOff(
            computer = inPermissionsComputerName(from.computer(inPermissionsNoteModuleOffComputer)),
            module = inPermissionsModule(from.module(inPermissionsNoteModuleOffModule)),
            readAt = if (from.hasReadAt()) from.readAt() else null,
        )
        FlatInPermissionsNoteVariant.ModuleUnread -> NoteOfPermissions.ModuleUnread(
            computer = inPermissionsComputerName(from.computer(inPermissionsNoteModuleUnreadComputer)),
            module = inPermissionsModule(from.module(inPermissionsNoteModuleUnreadModule)),
            hasOlderRows = from.hasOlderRows(),
        )
        FlatInPermissionsNoteVariant.NotKept -> NoteOfPermissions.NotKept(
            computer = inPermissionsComputerName(from.computer(inPermissionsNoteNotKeptComputer)),
            module = inPermissionsModule(from.module(inPermissionsNoteNotKeptModule)),
            count = from.count(),
        )
        FlatInPermissionsNoteVariant.ModuleIncomplete -> NoteOfPermissions.ModuleIncomplete(
            computer = inPermissionsComputerName(from.computer(inPermissionsNoteModuleIncompleteComputer)),
            module = inPermissionsModule(from.module(inPermissionsNoteModuleIncompleteModule)),
        )
        FlatInPermissionsNoteVariant.RowsUnreadable -> NoteOfPermissions.RowsUnreadable(
            computer = inPermissionsComputerName(from.computer(inPermissionsNoteRowsUnreadableComputer)),
            module = inPermissionsModule(from.module(inPermissionsNoteRowsUnreadableModule)),
            count = from.count(),
        )
        else -> throw BadBytes("NoteOfPermissions $variant")
    }

    fun inPermissionsComputerName(from: FlatInPermissionsComputerName): ComputerNameOfPermissions = ComputerNameOfPermissions(
        key = ComputerKey(from.key()),
        name = from.name(),
        mark = from.mark(),
    )

    fun inPermissionsModule(from: FlatInPermissionsModule): ModuleOfPermissions = ModuleOfPermissions(
        id = from.id(),
        name = from.name(),
    )

    fun inPermissionsSaid(from: FlatInPermissionsSaid): SaidOfPermissions = SaidOfPermissions(
        id = from.id(),
        computer = inPermissionsComputerName(from.computer(inPermissionsSaidComputer)),
        module = inPermissionsModule(from.module(inPermissionsSaidModule)),
        subject = TheirWordsOfPermissions(from.subject()),
        message = TheirWordsOfPermissions(from.message()),
    )

    fun inPermissionsWentBackNotice(from: FlatInPermissionsWentBackNotice): WentBackNoticeOfPermissions = WentBackNoticeOfPermissions(
        computer = inPermissionsComputerName(from.computer(inPermissionsWentBackNoticeComputer)),
        toMs = from.toMs(),
        noticedAtMs = from.noticedAtMs(),
        canDismiss = from.canDismiss(),
    )

    fun inPermissionsHolderPage(from: FlatInPermissionsHolderPage): HolderPageOfPermissions = HolderPageOfPermissions(
        holder = inPermissionsHolderRow(from.holder(inPermissionsHolderPageHolder)),
        rows = list(from.rowsLength()) { inPermissionsRow(from.rows(inPermissionsHolderPageRows, it)) },
        checkedAt = if (from.hasCheckedAt()) from.checkedAt() else null,
        notes = list(from.notesLength()) { inPermissionsNote(from.notes(inPermissionsHolderPageNotes, it)) },
        said = list(from.saidLength()) { inPermissionsSaid(from.said(inPermissionsHolderPageSaid, it)) },
        changesAt = if (from.hasChangesAt()) from.changesAt() else null,
        confirmAll = list(from.confirmAllLength()) { inPermissionsConfirmAll(from.confirmAll(inPermissionsHolderPageConfirmAll, it)) },
    )

    fun inPermissionsRow(from: FlatInPermissionsRow): RowOfPermissions = RowOfPermissions(
        key = RowKeyOfPermissions(from.key()),
        parent = from.parent()?.let { RowKeyOfPermissions(it) },
        holder = inPermissionsHolderKey(from.holder(inPermissionsRowHolder)),
        heldBy = from.heldBy()?.let { TheirWordsOfPermissions(it) },
        throughWorker = from.throughWorker(),
        subject = TheirWordsOfPermissions(from.subject()),
        sentence = from.sentence()?.let { TheirWordsOfPermissions(it) },
        line = from.line()?.let { TheirWordsOfPermissions(it) },
        read = from.read(inPermissionsRowRead)?.let { inPermissionsPermissionText(it) },
        module = inPermissionsModule(from.module(inPermissionsRowModule)),
        identity = from.identity(inPermissionsRowIdentity)?.let { inPermissionsPermissionIdentity(it) },
        broad = from.broad(),
        effect = inPermissionsEffect(from.effect()),
        everywhere = from.everywhere(),
        counts = from.counts(),
        methods = list(from.methodsLength()) { from.methods(it) },
        mail = from.mail(inPermissionsRowMail)?.let { inPermissionsMail(it) },
        ends = inPermissionsEnds(from.ends(inPermissionsRowEnds)),
        fonsoIsOn = from.fonsoIsOn(inPermissionsRowFonsoIsOn)?.let { inPermissionsComputerName(it) },
        places = list(from.placesLength()) { inPermissionsPlace(from.places(inPermissionsRowPlaces, it)) },
        elsewhere = list(from.elsewhereLength()) { inPermissionsElsewhere(from.elsewhere(inPermissionsRowElsewhere, it)) },
        revoked = from.revoked(),
        removedOnlyOn = from.removedOnlyOn()?.let { ComputerKey(it) },
        offer = inPermissionsOffer(from.offer()),
    )

    fun inPermissionsPermissionText(from: FlatInPermissionsPermissionText): PermissionTextOfPermissions = PermissionTextOfPermissions(
        subject = if (from.subjectVector() == null) null else list(from.subjectLength()) { all.causes.inCausesParagraph(from.subject(inPermissionsPermissionTextSubject, it)) },
        scope = if (from.scopeVector() == null) null else list(from.scopeLength()) { all.causes.inCausesParagraph(from.scope(inPermissionsPermissionTextScope, it)) },
        line = if (from.lineVector() == null) null else list(from.lineLength()) { all.causes.inCausesParagraph(from.line(inPermissionsPermissionTextLine, it)) },
        removalNote = if (from.removalNoteVector() == null) null else list(from.removalNoteLength()) { all.causes.inCausesParagraph(from.removalNote(inPermissionsPermissionTextRemovalNote, it)) },
    )

    fun inPermissionsPermissionIdentity(from: FlatInPermissionsPermissionIdentity): PermissionIdentityOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsPermissionIdentityVariant.GitHub -> PermissionIdentityOfPermissions.GitHub
        FlatInPermissionsPermissionIdentityVariant.Plugin -> PermissionIdentityOfPermissions.Plugin(id = from.id())
        else -> throw BadBytes("PermissionIdentityOfPermissions $variant")
    }

    fun inPermissionsEffect(number: Int): EffectOfPermissions = EffectOfPermissions.entries[number]

    fun inPermissionsMail(from: FlatInPermissionsMail): MailOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsMailVariant.Rule -> MailOfPermissions.Rule(rule = inPermissionsMailRule(from.rule(inPermissionsMailRuleRule)))
        FlatInPermissionsMailVariant.Unreadable -> MailOfPermissions.Unreadable(id = from.id())
        else -> throw BadBytes("MailOfPermissions $variant")
    }

    fun inPermissionsMailRule(from: FlatInPermissionsMailRule): MailRuleOfPermissions = MailRuleOfPermissions(
        account = from.account(),
        from = list(from.fromLength()) { from.from(it) },
        to = inPermissionsMailTo(from.to(inPermissionsMailRuleTo)),
        connection = from.connection(),
        sentFrom = from.sentFrom(inPermissionsMailRuleSentFrom)?.let { inPermissionsWhichComputer(it) },
        readsLikeAnother = from.readsLikeAnother(),
    )

    fun inPermissionsMailTo(from: FlatInPermissionsMailTo): MailToOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsMailToVariant.Address -> MailToOfPermissions.Address(address = from.address())
        FlatInPermissionsMailToVariant.AnyoneAt -> MailToOfPermissions.AnyoneAt(domain = from.domain())
        FlatInPermissionsMailToVariant.Anyone -> MailToOfPermissions.Anyone
        FlatInPermissionsMailToVariant.RepliesTo -> MailToOfPermissions.RepliesTo(address = from.address())
        else -> throw BadBytes("MailToOfPermissions $variant")
    }

    fun inPermissionsWhichComputer(from: FlatInPermissionsWhichComputer): WhichComputerOfPermissions = WhichComputerOfPermissions(
        paired = from.paired(inPermissionsWhichComputerPaired)?.let { inPermissionsComputerName(it) },
        name = from.name(),
        shortId = from.shortId(),
    )

    fun inPermissionsEnds(from: FlatInPermissionsEnds): EndsOfPermissions = EndsOfPermissions(
        at = if (from.hasAt()) from.at() else null,
        over = from.over(),
        with = if (from.hasWith()) inPermissionsEndsWith(from.with()) else null,
    )

    fun inPermissionsEndsWith(number: Int): EndsWithOfPermissions = EndsWithOfPermissions.entries[number]

    fun inPermissionsPlace(from: FlatInPermissionsPlace): PlaceOfPermissions = PlaceOfPermissions(
        computer = inPermissionsComputerName(from.computer(inPermissionsPlaceComputer)),
        seen = inPermissionsSeen(from.seen(inPermissionsPlaceSeen)),
        state = inPermissionsPlaceState(from.state(inPermissionsPlaceState)),
        stoppedBy = from.stoppedBy(inPermissionsPlaceStoppedBy)?.let { inPermissionsStoppedBy(it) },
        waiting = if (from.hasWaiting()) inPermissionsWaiting(from.waiting()) else null,
        canConfirm = from.canConfirm(),
        problem = from.problem()?.let { TheirWordsOfPermissions(it) },
        readProblem = if (from.readProblemVector() == null) null else list(from.readProblemLength()) { all.causes.inCausesParagraph(from.readProblem(inPermissionsPlaceReadProblem, it)) },
    )

    fun inPermissionsSeen(from: FlatInPermissionsSeen): SeenOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsSeenVariant.WithTheList -> SeenOfPermissions.WithTheList
        FlatInPermissionsSeenVariant.NotSince -> SeenOfPermissions.NotSince(at = if (from.hasAt()) from.at() else null)
        else -> throw BadBytes("SeenOfPermissions $variant")
    }

    fun inPermissionsPlaceState(from: FlatInPermissionsPlaceState): PlaceStateOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsPlaceStateVariant.Allowed -> PlaceStateOfPermissions.Allowed
        FlatInPermissionsPlaceStateVariant.Revoking -> PlaceStateOfPermissions.Revoking(asksThePerson = from.asksThePerson())
        FlatInPermissionsPlaceStateVariant.Revoked -> PlaceStateOfPermissions.Revoked(stopping = from.stopping())
        FlatInPermissionsPlaceStateVariant.Pending -> PlaceStateOfPermissions.Pending(
            since = if (from.hasSince()) from.since() else null,
            message = from.message()?.let { TheirWordsOfPermissions(it) },
        )
        FlatInPermissionsPlaceStateVariant.NotKnown -> PlaceStateOfPermissions.NotKnown
        FlatInPermissionsPlaceStateVariant.NotReached -> PlaceStateOfPermissions.NotReached
        FlatInPermissionsPlaceStateVariant.NotRevoked -> PlaceStateOfPermissions.NotRevoked(
            why = inPermissionsNotRevoked(from.why(inPermissionsPlaceStateNotRevokedWhy)),
        )
        FlatInPermissionsPlaceStateVariant.Kept -> PlaceStateOfPermissions.Kept(kept = inPermissionsKept(from.kept(inPermissionsPlaceStateKeptKept)))
        FlatInPermissionsPlaceStateVariant.Signed -> PlaceStateOfPermissions.Signed(
            change = inPermissionsSignedChange(from.change()),
            state = inPermissionsSignedState(from.state()),
        )
        else -> throw BadBytes("PlaceStateOfPermissions $variant")
    }

    fun inPermissionsNotRevoked(from: FlatInPermissionsNotRevoked): NotRevokedOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsNotRevokedVariant.NotVerified -> NotRevokedOfPermissions.NotVerified
        FlatInPermissionsNotRevokedVariant.RowChanged -> NotRevokedOfPermissions.RowChanged
        FlatInPermissionsNotRevokedVariant.Unavailable -> NotRevokedOfPermissions.Unavailable
        FlatInPermissionsNotRevokedVariant.Refused -> NotRevokedOfPermissions.Refused(code = from.code())
        else -> throw BadBytes("NotRevokedOfPermissions $variant")
    }

    fun inPermissionsKept(from: FlatInPermissionsKept): KeptOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsKeptVariant.Here -> KeptOfPermissions.Here
        FlatInPermissionsKeptVariant.Removing -> KeptOfPermissions.Removing(
            on = list(from.onLength()) { inPermissionsRemovalOn(from.on(inPermissionsKeptRemovingOn, it)) },
        )
        FlatInPermissionsKeptVariant.Everywhere -> KeptOfPermissions.Everywhere(
            on = list(from.onLength()) { inPermissionsRemovalOn(from.on(inPermissionsKeptEverywhereOn, it)) },
        )
        FlatInPermissionsKeptVariant.Failed -> KeptOfPermissions.Failed(
            on = list(from.failedOnLength()) { inPermissionsAllowedOn(from.failedOn(inPermissionsKeptFailedFailedOn, it)) },
        )
        FlatInPermissionsKeptVariant.Unreadable -> KeptOfPermissions.Unreadable
        else -> throw BadBytes("KeptOfPermissions $variant")
    }

    fun inPermissionsRemovalOn(from: FlatInPermissionsRemovalOn): RemovalOnOfPermissions = RemovalOnOfPermissions(
        computer = inPermissionsWhichComputer(from.computer(inPermissionsRemovalOnComputer)),
        state = inPermissionsRemovalState(from.state()),
    )

    fun inPermissionsRemovalState(number: Int): RemovalStateOfPermissions = RemovalStateOfPermissions.entries[number]

    fun inPermissionsAllowedOn(from: FlatInPermissionsAllowedOn): AllowedOnOfPermissions = AllowedOnOfPermissions(
        computer = inPermissionsWhichComputer(from.computer(inPermissionsAllowedOnComputer)),
        state = inPermissionsAllowedState(from.state()),
    )

    fun inPermissionsAllowedState(number: Int): AllowedStateOfPermissions = AllowedStateOfPermissions.entries[number]

    fun inPermissionsSignedChange(number: Int): SignedChangeOfPermissions = SignedChangeOfPermissions.entries[number]

    fun inPermissionsSignedState(number: Int): SignedStateOfPermissions = SignedStateOfPermissions.entries[number]

    fun inPermissionsStoppedBy(from: FlatInPermissionsStoppedBy): StoppedByOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsStoppedByVariant.Refusal -> StoppedByOfPermissions.Refusal(
            otherRow = inPermissionsOtherRow(from.otherRow(inPermissionsStoppedByRefusalOtherRow)),
        )
        FlatInPermissionsStoppedByVariant.Another -> StoppedByOfPermissions.Another
        else -> throw BadBytes("StoppedByOfPermissions $variant")
    }

    fun inPermissionsOtherRow(from: FlatInPermissionsOtherRow): OtherRowOfPermissions = OtherRowOfPermissions(
        row = RowKeyOfPermissions(from.row()),
        holder = inPermissionsHolderKey(from.holder(inPermissionsOtherRowHolder)),
        words = TheirWordsOfPermissions(from.words()),
        namesActions = from.namesActions(),
        mail = from.mail(inPermissionsOtherRowMail)?.let { inPermissionsMail(it) },
    )

    fun inPermissionsWaiting(number: Int): WaitingOfPermissions = WaitingOfPermissions.entries[number]

    fun inPermissionsElsewhere(from: FlatInPermissionsElsewhere): ElsewhereOfPermissions = ElsewhereOfPermissions(
        computer = inPermissionsWhichComputer(from.computer(inPermissionsElsewhereComputer)),
        state = inPermissionsAllowedState(from.state()),
        why = inPermissionsNotHere(from.why()),
    )

    fun inPermissionsNotHere(number: Int): NotHereOfPermissions = NotHereOfPermissions.entries[number]

    fun inPermissionsOffer(number: Int): OfferOfPermissions = OfferOfPermissions.entries[number]

    fun inPermissionsConfirmAll(from: FlatInPermissionsConfirmAll): ConfirmAllOfPermissions = ConfirmAllOfPermissions(
        computer = inPermissionsComputerName(from.computer(inPermissionsConfirmAllComputer)),
        count = from.count(),
    )

    fun inPermissionsFound(from: FlatInPermissionsFound): FoundOfPermissions = FoundOfPermissions(
        holder = inPermissionsHolderRow(from.holder(inPermissionsFoundHolder)),
        rows = list(from.rowsLength()) { inPermissionsRow(from.rows(inPermissionsFoundRows, it)) },
    )

    fun inPermissionsAsking(from: FlatInPermissionsAsking): AskingOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsAskingVariant.Reading -> AskingOfPermissions.Reading
        FlatInPermissionsAskingVariant.Ask -> AskingOfPermissions.Ask(
            question = inPermissionsQuestion(from.question(inPermissionsAskingAskQuestion)),
        )
        FlatInPermissionsAskingVariant.Sign -> AskingOfPermissions.Sign(sheet = inPermissionsSheet(from.sheet(inPermissionsAskingSignSheet)))
        FlatInPermissionsAskingVariant.NothingLeft -> AskingOfPermissions.NothingLeft(
            list = list(from.listLength()) { inPermissionsLeftOut(from.list(inPermissionsAskingNothingLeftList, it)) },
        )
        FlatInPermissionsAskingVariant.CantSign -> AskingOfPermissions.CantSign(
            computer = inPermissionsComputerName(from.computer(inPermissionsAskingCantSignComputer)),
        )
        FlatInPermissionsAskingVariant.Over -> AskingOfPermissions.Over
        FlatInPermissionsAskingVariant.NotHere -> AskingOfPermissions.NotHere
        FlatInPermissionsAskingVariant.NoAnswer -> AskingOfPermissions.NoAnswer(
            computer = inPermissionsComputerName(from.computer(inPermissionsAskingNoAnswerComputer)),
        )
        FlatInPermissionsAskingVariant.NotAllowed -> AskingOfPermissions.NotAllowed(
            computer = inPermissionsComputerName(from.computer(inPermissionsAskingNotAllowedComputer)),
        )
        FlatInPermissionsAskingVariant.CantRead -> AskingOfPermissions.CantRead(
            computer = inPermissionsComputerName(from.computer(inPermissionsAskingCantReadComputer)),
            module = inPermissionsModule(from.module(inPermissionsAskingCantReadModule)),
        )
        else -> throw BadBytes("AskingOfPermissions $variant")
    }

    fun inPermissionsQuestion(from: FlatInPermissionsQuestion): QuestionOfPermissions = QuestionOfPermissions(
        id = QuestionIdOfPermissions(from.id()),
        change = inPermissionsChange(from.change()),
        row = RowKeyOfPermissions(from.row()),
        holder = inPermissionsHolderKey(from.holder(inPermissionsQuestionHolder)),
        holderName = from.holderName(),
        needsId = from.needsId(),
        heldBy = from.heldBy()?.let { TheirWordsOfPermissions(it) },
        subject = TheirWordsOfPermissions(from.subject()),
        sentence = from.sentence()?.let { TheirWordsOfPermissions(it) },
        namesActions = from.namesActions(),
        read = from.read(inPermissionsQuestionRead)?.let { inPermissionsPermissionText(it) },
        mail = from.mail(inPermissionsQuestionMail)?.let { inPermissionsMail(it) },
        removalNote = from.removalNote()?.let { TheirWordsOfPermissions(it) },
        asksAgain = from.asksAgain(),
        countsAgain = list(from.countsAgainLength()) { inPermissionsOtherRow(from.countsAgain(inPermissionsQuestionCountsAgain, it)) },
        choices = list(from.choicesLength()) { inPermissionsChoice(from.choices(inPermissionsQuestionChoices, it)) },
        fleetTargets = list(from.fleetTargetsLength()) { inPermissionsWhichComputer(from.fleetTargets(inPermissionsQuestionFleetTargets, it)) },
        silent = list(from.silentLength()) { inPermissionsComputerName(from.silent(inPermissionsQuestionSilent, it)) },
        elsewhere = list(from.elsewhereLength()) { inPermissionsElsewhere(from.elsewhere(inPermissionsQuestionElsewhere, it)) },
    )

    fun inPermissionsChange(number: Int): ChangeOfPermissions = ChangeOfPermissions.entries[number]

    fun inPermissionsChoice(from: FlatInPermissionsChoice): ChoiceOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsChoiceVariant.Everywhere -> ChoiceOfPermissions.Everywhere
        FlatInPermissionsChoiceVariant.These -> ChoiceOfPermissions.These(
            computers = list(from.computersLength()) { inPermissionsComputerName(from.computers(inPermissionsChoiceTheseComputers, it)) },
        )
        FlatInPermissionsChoiceVariant.Only -> ChoiceOfPermissions.Only(
            computer = inPermissionsComputerName(from.computer(inPermissionsChoiceOnlyComputer)),
        )
        else -> throw BadBytes("ChoiceOfPermissions $variant")
    }

    fun inPermissionsSheet(from: FlatInPermissionsSheet): SheetOfPermissions = SheetOfPermissions(
        id = QuestionIdOfPermissions(from.id()),
        change = inPermissionsSignedChange(from.change()),
        computer = inPermissionsComputerName(from.computer(inPermissionsSheetComputer)),
        holder = inPermissionsHolderKey(from.holder(inPermissionsSheetHolder)),
        holderName = from.holderName(),
        needsId = from.needsId(),
        parts = list(from.partsLength()) { inPermissionsSheetPart(from.parts(inPermissionsSheetParts, it)) },
        belongsTogether = from.belongsTogether(),
        waiting = if (from.hasWaiting()) from.waiting() else null,
        leftOut = list(from.leftOutLength()) { inPermissionsLeftOut(from.leftOut(inPermissionsSheetLeftOut, it)) },
        asksAgain = from.asksAgain(),
        countsAgain = list(from.countsAgainLength()) { inPermissionsOtherRow(from.countsAgain(inPermissionsSheetCountsAgain, it)) },
        notKnown = list(from.notKnownLength()) { inPermissionsNote(from.notKnown(inPermissionsSheetNotKnown, it)) },
        state = inPermissionsSheetState(from.state(inPermissionsSheetState)),
    )

    fun inPermissionsSheetPart(from: FlatInPermissionsSheetPart): SheetPartOfPermissions = SheetPartOfPermissions(
        lines = list(from.linesLength()) { all.signed.inSignedPermissionLine(from.lines(inPermissionsSheetPartLines, it)) },
        computers = if (from.computersVector() == null) null else list(from.computersLength()) { all.signed.inSignedComputer(from.computers(inPermissionsSheetPartComputers, it)) },
        endsAtMs = if (from.hasEndsAtMs()) from.endsAtMs() else null,
    )

    fun inPermissionsLeftOut(from: FlatInPermissionsLeftOut): LeftOutOfPermissions = LeftOutOfPermissions(
        row = inPermissionsOtherRow(from.row(inPermissionsLeftOutRow)),
        why = inPermissionsWhyLeftOut(from.why(inPermissionsLeftOutWhy)),
    )

    fun inPermissionsWhyLeftOut(from: FlatInPermissionsWhyLeftOut): WhyLeftOutOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsWhyLeftOutVariant.Changed -> WhyLeftOutOfPermissions.Changed
        FlatInPermissionsWhyLeftOutVariant.ModuleAway -> WhyLeftOutOfPermissions.ModuleAway(
            module = inPermissionsModule(from.module(inPermissionsWhyLeftOutModuleAwayModule)),
            computer = inPermissionsComputerName(from.computer(inPermissionsWhyLeftOutModuleAwayComputer)),
        )
        FlatInPermissionsWhyLeftOutVariant.NotReady -> WhyLeftOutOfPermissions.NotReady
        FlatInPermissionsWhyLeftOutVariant.NotBefore -> WhyLeftOutOfPermissions.NotBefore(number = if (from.hasNumber()) from.number() else null)
        FlatInPermissionsWhyLeftOutVariant.NotPossible -> WhyLeftOutOfPermissions.NotPossible
        else -> throw BadBytes("WhyLeftOutOfPermissions $variant")
    }

    fun inPermissionsSheetState(from: FlatInPermissionsSheetState): SheetStateOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsSheetStateVariant.Ready -> SheetStateOfPermissions.Ready
        FlatInPermissionsSheetStateVariant.Signing -> SheetStateOfPermissions.Signing
        FlatInPermissionsSheetStateVariant.NotSigned -> SheetStateOfPermissions.NotSigned(
            notSigned = inPermissionsNotSigned(from.notSigned(inPermissionsSheetStateNotSignedNotSigned)),
        )
        else -> throw BadBytes("SheetStateOfPermissions $variant")
    }

    fun inPermissionsNotSigned(from: FlatInPermissionsNotSigned): NotSignedOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsNotSignedVariant.NotVerified -> NotSignedOfPermissions.NotVerified
        FlatInPermissionsNotSignedVariant.Time -> NotSignedOfPermissions.Time(timeState = all.signed.inSignedTimeState(from.timeState()))
        FlatInPermissionsNotSignedVariant.NotPossible -> NotSignedOfPermissions.NotPossible
        else -> throw BadBytes("NotSignedOfPermissions $variant")
    }
}
