// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InApprovalwordsHeading as FlatInApprovalwordsHeading
import io.cortexkit.alfonso.bridge.flat.InMailrulesAccessLimit as FlatInMailrulesAccessLimit
import io.cortexkit.alfonso.bridge.flat.InMailrulesAssignedWords as FlatInMailrulesAssignedWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesAssignment as FlatInMailrulesAssignment
import io.cortexkit.alfonso.bridge.flat.InMailrulesAvailability as FlatInMailrulesAvailability
import io.cortexkit.alfonso.bridge.flat.InMailrulesAvailabilityVariant as FlatInMailrulesAvailabilityVariant
import io.cortexkit.alfonso.bridge.flat.InMailrulesComputer as FlatInMailrulesComputer
import io.cortexkit.alfonso.bridge.flat.InMailrulesFieldWords as FlatInMailrulesFieldWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesFonso as FlatInMailrulesFonso
import io.cortexkit.alfonso.bridge.flat.InMailrulesFromField as FlatInMailrulesFromField
import io.cortexkit.alfonso.bridge.flat.InMailrulesGap as FlatInMailrulesGap
import io.cortexkit.alfonso.bridge.flat.InMailrulesInvalid as FlatInMailrulesInvalid
import io.cortexkit.alfonso.bridge.flat.InMailrulesInvalidVariant as FlatInMailrulesInvalidVariant
import io.cortexkit.alfonso.bridge.flat.InMailrulesIssue as FlatInMailrulesIssue
import io.cortexkit.alfonso.bridge.flat.InMailrulesIssueVariant as FlatInMailrulesIssueVariant
import io.cortexkit.alfonso.bridge.flat.InMailrulesLimit as FlatInMailrulesLimit
import io.cortexkit.alfonso.bridge.flat.InMailrulesLine as FlatInMailrulesLine
import io.cortexkit.alfonso.bridge.flat.InMailrulesListWords as FlatInMailrulesListWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesMailbox as FlatInMailrulesMailbox
import io.cortexkit.alfonso.bridge.flat.InMailrulesNotCounted as FlatInMailrulesNotCounted
import io.cortexkit.alfonso.bridge.flat.InMailrulesNote as FlatInMailrulesNote
import io.cortexkit.alfonso.bridge.flat.InMailrulesNoteVariant as FlatInMailrulesNoteVariant
import io.cortexkit.alfonso.bridge.flat.InMailrulesPageWords as FlatInMailrulesPageWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesPageWordsVariant as FlatInMailrulesPageWordsVariant
import io.cortexkit.alfonso.bridge.flat.InMailrulesPickRowWords as FlatInMailrulesPickRowWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesPickWords as FlatInMailrulesPickWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesReading as FlatInMailrulesReading
import io.cortexkit.alfonso.bridge.flat.InMailrulesReadingVariant as FlatInMailrulesReadingVariant
import io.cortexkit.alfonso.bridge.flat.InMailrulesRefusal as FlatInMailrulesRefusal
import io.cortexkit.alfonso.bridge.flat.InMailrulesRefusalVariant as FlatInMailrulesRefusalVariant
import io.cortexkit.alfonso.bridge.flat.InMailrulesRevision as FlatInMailrulesRevision
import io.cortexkit.alfonso.bridge.flat.InMailrulesRow as FlatInMailrulesRow
import io.cortexkit.alfonso.bridge.flat.InMailrulesRowWords as FlatInMailrulesRowWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesRule as FlatInMailrulesRule
import io.cortexkit.alfonso.bridge.flat.InMailrulesRuleWords as FlatInMailrulesRuleWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesSignIn as FlatInMailrulesSignIn
import io.cortexkit.alfonso.bridge.flat.InMailrulesSignInVariant as FlatInMailrulesSignInVariant
import io.cortexkit.alfonso.bridge.flat.InMailrulesStatus as FlatInMailrulesStatus
import io.cortexkit.alfonso.bridge.flat.InMailrulesStatusVariant as FlatInMailrulesStatusVariant
import io.cortexkit.alfonso.bridge.flat.InMailrulesSubjectField as FlatInMailrulesSubjectField
import io.cortexkit.alfonso.bridge.flat.InMailrulesTwice as FlatInMailrulesTwice
import io.cortexkit.alfonso.bridge.flat.InMailrulesUnassignWords as FlatInMailrulesUnassignWords
import io.cortexkit.alfonso.bridge.flat.InMailrulesWaiting as FlatInMailrulesWaiting
import io.cortexkit.alfonso.bridge.flat.InMailrulesWhyNot as FlatInMailrulesWhyNot
import io.cortexkit.alfonso.bridge.flat.InMailrulesWhyNotVariant as FlatInMailrulesWhyNotVariant
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.PairOfI64AndI64 as FlatPairOfI64AndI64
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndInSentencesSentence as FlatPairOfInSentencesSentenceAndInSentencesSentence
import io.cortexkit.alfonso.bridge.mailrules.AccessLimit as AccessLimitOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.AssignedWords as AssignedWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Assignment as AssignmentOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Availability as AvailabilityOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Computer as ComputerOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Conflict as ConflictOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Field as FieldOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.FieldWords as FieldWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Fonso as FonsoOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.FromField as FromFieldOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Gap as GapOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Invalid as InvalidOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Issue as IssueOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Limit as LimitOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Line as LineOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.ListWords as ListWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Mailbox as MailboxOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.NotCounted as NotCountedOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Note as NoteOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.PageWords as PageWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.PermissionState as PermissionStateOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.PickRowWords as PickRowWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.PickWords as PickWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Press as PressOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Private as PrivateOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Reading as ReadingOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Refusal as RefusalOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Revision as RevisionOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Row as RowOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.RowWords as RowWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Rule as RuleOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.RuleWords as RuleWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.SignIn as SignInOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Source as SourceOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Status as StatusOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.SubjectField as SubjectFieldOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Tone as ToneOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Twice as TwiceOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.UnassignWords as UnassignWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Waiting as WaitingOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.WaitingFor as WaitingForOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.WhyNot as WhyNotOfMailrules

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class MailrulesReader(private val all: DownReader) {
    private val inMailrulesAssignedWordsActions = FlatInSentencesSentence()
    private val inMailrulesAssignedWordsAddress = FlatInSentencesSentence()
    private val inMailrulesAssignedWordsLines = FlatInMailrulesLine()
    private val inMailrulesAssignmentKey = FlatInMailrulesRevision()
    private val inMailrulesAssignmentMailbox = FlatInMailrulesMailbox()
    private val inMailrulesAssignmentRule = FlatInMailrulesRule()
    private val inMailrulesAssignmentState = FlatInMailrulesStatus()
    private val inMailrulesFieldWordsIssue = FlatInSentencesSentence()
    private val inMailrulesFieldWordsLabel = FlatInSentencesSentence()
    private val inMailrulesFieldWordsRemove = FlatInSentencesSentence()
    private val inMailrulesFromFieldIssue = FlatInMailrulesIssue()
    private val inMailrulesGapSpan = FlatPairOfI64AndI64()
    private val inMailrulesIssueInvalidInvalid = FlatInMailrulesInvalid()
    private val inMailrulesIssueRefusedRefusal = FlatInMailrulesRefusal()
    private val inMailrulesLimitWaiting = FlatInMailrulesWaiting()
    private val inMailrulesLineText = FlatInSentencesSentence()
    private val inMailrulesListWordsAssign = FlatInSentencesSentence()
    private val inMailrulesListWordsCheckAgain = FlatInSentencesSentence()
    private val inMailrulesListWordsEmpty = FlatInSentencesSentence()
    private val inMailrulesListWordsFull = FlatInSentencesSentence()
    private val inMailrulesListWordsLimit = FlatInSentencesSentence()
    private val inMailrulesListWordsNote = FlatInSentencesSentence()
    private val inMailrulesListWordsReading = FlatInSentencesSentence()
    private val inMailrulesListWordsRows = FlatInMailrulesAssignedWords()
    private val inMailrulesListWordsTitle = FlatInSentencesSentence()
    private val inMailrulesListWordsTold = FlatInSentencesSentence()
    private val inMailrulesListWordsTryAgain = FlatInSentencesSentence()
    private val inMailrulesMailboxComputer = FlatInMailrulesComputer()
    private val inMailrulesNotCountedComputer = FlatInMailrulesComputer()
    private val inMailrulesNoteRefusedRefusal = FlatInMailrulesRefusal()
    private val inMailrulesNoteWhyNotOn = FlatInMailrulesComputer()
    private val inMailrulesNoteWhyNotWhy = FlatInMailrulesWhyNot()
    private val inMailrulesPageWordsListListWords = FlatInMailrulesListWords()
    private val inMailrulesPageWordsPickPickWords = FlatInMailrulesPickWords()
    private val inMailrulesPageWordsRuleRuleWords = FlatInMailrulesRuleWords()
    private val inMailrulesPageWordsUnassignUnassignWords = FlatInMailrulesUnassignWords()
    private val inMailrulesPickRowWordsAddress = FlatInSentencesSentence()
    private val inMailrulesPickRowWordsLine = FlatInSentencesSentence()
    private val inMailrulesPickWordsAddThere = FlatInSentencesSentence()
    private val inMailrulesPickWordsBelow = FlatInSentencesSentence()
    private val inMailrulesPickWordsConnect = FlatInSentencesSentence()
    private val inMailrulesPickWordsNoMatch = FlatInSentencesSentence()
    private val inMailrulesPickWordsRows = FlatInMailrulesPickRowWords()
    private val inMailrulesPickWordsSearch = FlatInSentencesSentence()
    private val inMailrulesPickWordsTitle = FlatInSentencesSentence()
    private val inMailrulesRefusalAddressTakenOwner = FlatInMailrulesFonso()
    private val inMailrulesRefusalCantReachOthersComputer = FlatInMailrulesComputer()
    private val inMailrulesRefusalTooOldComputer = FlatInMailrulesComputer()
    private val inMailrulesRefusalUnreachableComputer = FlatInMailrulesComputer()
    private val inMailrulesRowWordsLabel = FlatInSentencesSentence()
    private val inMailrulesRowWordsValue = FlatInSentencesSentence()
    private val inMailrulesRuleWordsActions = FlatInSentencesSentence()
    private val inMailrulesRuleWordsAddAddress = FlatInSentencesSentence()
    private val inMailrulesRuleWordsAddRule = FlatInSentencesSentence()
    private val inMailrulesRuleWordsAddress = FlatInSentencesSentence()
    private val inMailrulesRuleWordsBelow = FlatInSentencesSentence()
    private val inMailrulesRuleWordsCheckAgain = FlatInSentencesSentence()
    private val inMailrulesRuleWordsFrom = FlatInMailrulesFieldWords()
    private val inMailrulesRuleWordsLimit = FlatPairOfInSentencesSentenceAndInSentencesSentence()
    private val inMailrulesRuleWordsMain = FlatInSentencesSentence()
    private val inMailrulesRuleWordsMeans = FlatInSentencesSentence()
    private val inMailrulesRuleWordsMissing = FlatInSentencesSentence()
    private val inMailrulesRuleWordsMovesFrom = FlatInSentencesSentence()
    private val inMailrulesRuleWordsNotCounted = FlatInApprovalwordsHeading()
    private val inMailrulesRuleWordsNote = FlatInSentencesSentence()
    private val inMailrulesRuleWordsReceiving = FlatInSentencesSentence()
    private val inMailrulesRuleWordsRemoveAddresses = FlatInSentencesSentence()
    private val inMailrulesRuleWordsScroll = FlatInSentencesSentence()
    private val inMailrulesRuleWordsStatus = FlatInMailrulesLine()
    private val inMailrulesRuleWordsSubject = FlatInMailrulesFieldWords()
    private val inMailrulesRuleWordsTitle = FlatInSentencesSentence()
    private val inMailrulesRuleWordsUnassign = FlatInSentencesSentence()
    private val inMailrulesRuleWordsVerify = FlatInSentencesSentence()
    private val inMailrulesRuleWordsWhatCounts = FlatInSentencesSentence()
    private val inMailrulesSignInAgainOn = FlatInMailrulesComputer()
    private val inMailrulesStatusFonsoElsewhereComputer = FlatInMailrulesComputer()
    private val inMailrulesStatusMissedGap = FlatInMailrulesGap()
    private val inMailrulesStatusSignInNeededSignIn = FlatInMailrulesSignIn()
    private val inMailrulesSubjectFieldIssue = FlatInMailrulesIssue()
    private val inMailrulesTwiceComputer = FlatInMailrulesComputer()
    private val inMailrulesUnassignWordsCancel = FlatInSentencesSentence()
    private val inMailrulesUnassignWordsCheckAgain = FlatInSentencesSentence()
    private val inMailrulesUnassignWordsNotCounted = FlatInApprovalwordsHeading()
    private val inMailrulesUnassignWordsNote = FlatInSentencesSentence()
    private val inMailrulesUnassignWordsTexts = FlatInSentencesSentence()
    private val inMailrulesUnassignWordsTitle = FlatInSentencesSentence()
    private val inMailrulesUnassignWordsUnassign = FlatInSentencesSentence()
    private val inMailrulesWaitingComputer = FlatInMailrulesComputer()
    private val inMailrulesWhyNotElsewhereHome = FlatInMailrulesComputer()
    private val inMailrulesWhyNotSourceAvailability = FlatInMailrulesAvailability()
    private val inMailrulesWhyNotUseHomeComputer = FlatInMailrulesComputer()
    private val pairOfInSentencesSentenceAndInSentencesSentenceFirst = FlatInSentencesSentence()
    private val pairOfInSentencesSentenceAndInSentencesSentenceSecond = FlatInSentencesSentence()

    fun inMailrulesRow(from: FlatInMailrulesRow): RowOfMailrules = RowOfMailrules(
        isShown = from.isShown(),
        addresses = if (from.hasAddresses()) from.addresses() else null,
    )

    fun inMailrulesRowWords(from: FlatInMailrulesRowWords): RowWordsOfMailrules = RowWordsOfMailrules(
        label = all.sentences.inSentencesSentence(from.label(inMailrulesRowWordsLabel)),
        value = from.value(inMailrulesRowWordsValue)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inMailrulesFonso(from: FlatInMailrulesFonso): FonsoOfMailrules = FonsoOfMailrules(
        id = from.id(),
        name = PrivateOfMailrules(from.name()),
    )

    fun inMailrulesReading(from: FlatInMailrulesReading): ReadingOfMailrules = when (val variant = from.variant()) {
        FlatInMailrulesReadingVariant.Current -> ReadingOfMailrules.Current
        FlatInMailrulesReadingVariant.Now -> ReadingOfMailrules.Now
        FlatInMailrulesReadingVariant.Failed -> ReadingOfMailrules.Failed
        FlatInMailrulesReadingVariant.Since -> ReadingOfMailrules.Since(at = from.at())
        else -> throw BadBytes("ReadingOfMailrules $variant")
    }

    fun inMailrulesLimit(from: FlatInMailrulesLimit): LimitOfMailrules = LimitOfMailrules(
        active = from.active(),
        revision = from.revision(),
        waiting = list(from.waitingLength()) { inMailrulesWaiting(from.waiting(inMailrulesLimitWaiting, it)) },
    )

    fun inMailrulesWaiting(from: FlatInMailrulesWaiting): WaitingOfMailrules = WaitingOfMailrules(
        computer = inMailrulesComputer(from.computer(inMailrulesWaitingComputer)),
        forWhat = inMailrulesWaitingFor(from.forWhat()),
    )

    fun inMailrulesComputer(from: FlatInMailrulesComputer): ComputerOfMailrules = ComputerOfMailrules(
        id = from.id(),
        name = PrivateOfMailrules(from.name()),
        mark = from.mark(),
        here = from.here(),
    )

    fun inMailrulesWaitingFor(number: Int): WaitingForOfMailrules = WaitingForOfMailrules.entries[number]

    fun inMailrulesAssignment(from: FlatInMailrulesAssignment): AssignmentOfMailrules = AssignmentOfMailrules(
        key = inMailrulesRevision(from.key(inMailrulesAssignmentKey)),
        mailbox = inMailrulesMailbox(from.mailbox(inMailrulesAssignmentMailbox)),
        rule = inMailrulesRule(from.rule(inMailrulesAssignmentRule)),
        lastChecked = if (from.hasLastChecked()) from.lastChecked() else null,
        checksLessOften = from.checksLessOften(),
        state = from.state(inMailrulesAssignmentState)?.let { inMailrulesStatus(it) },
    )

    fun inMailrulesRevision(from: FlatInMailrulesRevision): RevisionOfMailrules = RevisionOfMailrules(
        assignmentId = from.assignmentId(),
        revision = from.revision(),
    )

    fun inMailrulesMailbox(from: FlatInMailrulesMailbox): MailboxOfMailrules = MailboxOfMailrules(
        address = PrivateOfMailrules(from.address()),
        source = inMailrulesSource(from.source()),
        computer = inMailrulesComputer(from.computer(inMailrulesMailboxComputer)),
    )

    fun inMailrulesSource(number: Int): SourceOfMailrules = SourceOfMailrules.entries[number]

    fun inMailrulesRule(from: FlatInMailrulesRule): RuleOfMailrules = RuleOfMailrules(
        from = list(from.fromLength()) { PrivateOfMailrules(from.from(it)) },
        subject = from.subject()?.let { PrivateOfMailrules(it) },
    )

    fun inMailrulesStatus(from: FlatInMailrulesStatus): StatusOfMailrules = when (val variant = from.variant()) {
        FlatInMailrulesStatusVariant.Ok -> StatusOfMailrules.Ok
        FlatInMailrulesStatusVariant.Pending -> StatusOfMailrules.Pending
        FlatInMailrulesStatusVariant.Starting -> StatusOfMailrules.Starting
        FlatInMailrulesStatusVariant.Unknown -> StatusOfMailrules.Unknown
        FlatInMailrulesStatusVariant.MailClosed -> StatusOfMailrules.MailClosed
        FlatInMailrulesStatusVariant.SignInNeeded -> StatusOfMailrules.SignInNeeded(
            signIn = inMailrulesSignIn(from.signIn(inMailrulesStatusSignInNeededSignIn)),
        )
        FlatInMailrulesStatusVariant.LimitReached -> StatusOfMailrules.LimitReached(resumes = if (from.hasResumes()) from.resumes() else null)
        FlatInMailrulesStatusVariant.Unreachable -> StatusOfMailrules.Unreachable
        FlatInMailrulesStatusVariant.NotAnswering -> StatusOfMailrules.NotAnswering
        FlatInMailrulesStatusVariant.Missed -> StatusOfMailrules.Missed(gap = inMailrulesGap(from.gap(inMailrulesStatusMissedGap)))
        FlatInMailrulesStatusVariant.FonsoElsewhere -> StatusOfMailrules.FonsoElsewhere(
            computer = inMailrulesComputer(from.computer(inMailrulesStatusFonsoElsewhereComputer)),
        )
        FlatInMailrulesStatusVariant.PermissionMissing -> StatusOfMailrules.PermissionMissing(
            permissionState = if (from.hasPermissionState()) inMailrulesPermissionState(from.permissionState()) else null,
        )
        FlatInMailrulesStatusVariant.TooOld -> StatusOfMailrules.TooOld
        FlatInMailrulesStatusVariant.ClockWrong -> StatusOfMailrules.ClockWrong
        else -> throw BadBytes("StatusOfMailrules $variant")
    }

    fun inMailrulesSignIn(from: FlatInMailrulesSignIn): SignInOfMailrules = when (val variant = from.variant()) {
        FlatInMailrulesSignInVariant.Again -> SignInOfMailrules.Again(
            on = inMailrulesComputer(from.on(inMailrulesSignInAgainOn)),
            credential = PrivateOfMailrules(from.credential()),
        )
        FlatInMailrulesSignInVariant.Removed -> SignInOfMailrules.Removed
        else -> throw BadBytes("SignInOfMailrules $variant")
    }

    fun inMailrulesGap(from: FlatInMailrulesGap): GapOfMailrules = GapOfMailrules(
        id = from.id(),
        span = from.span(inMailrulesGapSpan)?.let { pairOfI64AndI64(it) },
    )

    fun inMailrulesPermissionState(number: Int): PermissionStateOfMailrules = PermissionStateOfMailrules.entries[number]

    fun inMailrulesPress(number: Int): PressOfMailrules = PressOfMailrules.entries[number]

    fun inMailrulesNote(from: FlatInMailrulesNote): NoteOfMailrules = when (val variant = from.variant()) {
        FlatInMailrulesNoteVariant.Changing -> NoteOfMailrules.Changing
        FlatInMailrulesNoteVariant.Uncertain -> NoteOfMailrules.Uncertain
        FlatInMailrulesNoteVariant.ResultUnknown -> NoteOfMailrules.ResultUnknown
        FlatInMailrulesNoteVariant.Refused -> NoteOfMailrules.Refused(
            refusal = inMailrulesRefusal(from.refusal(inMailrulesNoteRefusedRefusal)),
        )
        FlatInMailrulesNoteVariant.Conflict -> NoteOfMailrules.Conflict(conflict = inMailrulesConflict(from.conflict()))
        FlatInMailrulesNoteVariant.WhyNot -> NoteOfMailrules.WhyNot(
            why = inMailrulesWhyNot(from.why(inMailrulesNoteWhyNotWhy)),
            on = inMailrulesComputer(from.on(inMailrulesNoteWhyNotOn)),
            source = inMailrulesSource(from.source()),
        )
        FlatInMailrulesNoteVariant.NotCheckedSince -> NoteOfMailrules.NotCheckedSince(at = from.at())
        else -> throw BadBytes("NoteOfMailrules $variant")
    }

    fun inMailrulesRefusal(from: FlatInMailrulesRefusal): RefusalOfMailrules = when (val variant = from.variant()) {
        FlatInMailrulesRefusalVariant.AddressTaken -> RefusalOfMailrules.AddressTaken(
            owner = inMailrulesFonso(from.owner(inMailrulesRefusalAddressTakenOwner)),
        )
        FlatInMailrulesRefusalVariant.Changed -> RefusalOfMailrules.Changed
        FlatInMailrulesRefusalVariant.Expired -> RefusalOfMailrules.Expired
        FlatInMailrulesRefusalVariant.NotVerified -> RefusalOfMailrules.NotVerified
        FlatInMailrulesRefusalVariant.TooMany -> RefusalOfMailrules.TooMany(number = from.number())
        FlatInMailrulesRefusalVariant.NotAnAddress -> RefusalOfMailrules.NotAnAddress
        FlatInMailrulesRefusalVariant.SubjectTooLong -> RefusalOfMailrules.SubjectTooLong(number = from.number())
        FlatInMailrulesRefusalVariant.Unreachable -> RefusalOfMailrules.Unreachable(
            computer = inMailrulesComputer(from.computer(inMailrulesRefusalUnreachableComputer)),
        )
        FlatInMailrulesRefusalVariant.CantReachOthers -> RefusalOfMailrules.CantReachOthers(
            computer = inMailrulesComputer(from.computer(inMailrulesRefusalCantReachOthersComputer)),
        )
        FlatInMailrulesRefusalVariant.TooOld -> RefusalOfMailrules.TooOld(
            computer = inMailrulesComputer(from.computer(inMailrulesRefusalTooOldComputer)),
        )
        FlatInMailrulesRefusalVariant.Other -> RefusalOfMailrules.Other
        else -> throw BadBytes("RefusalOfMailrules $variant")
    }

    fun inMailrulesConflict(number: Int): ConflictOfMailrules = ConflictOfMailrules.entries[number]

    fun inMailrulesWhyNot(from: FlatInMailrulesWhyNot): WhyNotOfMailrules = when (val variant = from.variant()) {
        FlatInMailrulesWhyNotVariant.Has -> WhyNotOfMailrules.Has
        FlatInMailrulesWhyNotVariant.UseGmail -> WhyNotOfMailrules.UseGmail
        FlatInMailrulesWhyNotVariant.UseHome -> WhyNotOfMailrules.UseHome(
            computer = inMailrulesComputer(from.computer(inMailrulesWhyNotUseHomeComputer)),
        )
        FlatInMailrulesWhyNotVariant.Elsewhere -> WhyNotOfMailrules.Elsewhere(home = inMailrulesComputer(from.home(inMailrulesWhyNotElsewhereHome)))
        FlatInMailrulesWhyNotVariant.HomeUnknown -> WhyNotOfMailrules.HomeUnknown
        FlatInMailrulesWhyNotVariant.Source -> WhyNotOfMailrules.Source(
            availability = inMailrulesAvailability(from.availability(inMailrulesWhyNotSourceAvailability)),
        )
        else -> throw BadBytes("WhyNotOfMailrules $variant")
    }

    fun inMailrulesAvailability(from: FlatInMailrulesAvailability): AvailabilityOfMailrules = when (val variant = from.variant()) {
        FlatInMailrulesAvailabilityVariant.Available -> AvailabilityOfMailrules.Available
        FlatInMailrulesAvailabilityVariant.UseGmail -> AvailabilityOfMailrules.UseGmail
        FlatInMailrulesAvailabilityVariant.Twice -> AvailabilityOfMailrules.Twice(
            accounts = list(from.accountsLength()) { PrivateOfMailrules(from.accounts(it)) },
        )
        FlatInMailrulesAvailabilityVariant.MailClosed -> AvailabilityOfMailrules.MailClosed
        FlatInMailrulesAvailabilityVariant.NotReadable -> AvailabilityOfMailrules.NotReadable
        FlatInMailrulesAvailabilityVariant.Unreachable -> AvailabilityOfMailrules.Unreachable
        FlatInMailrulesAvailabilityVariant.TooOld -> AvailabilityOfMailrules.TooOld
        FlatInMailrulesAvailabilityVariant.NotYet -> AvailabilityOfMailrules.NotYet
        FlatInMailrulesAvailabilityVariant.Unknown -> AvailabilityOfMailrules.Unknown
        else -> throw BadBytes("AvailabilityOfMailrules $variant")
    }

    fun inMailrulesTwice(from: FlatInMailrulesTwice): TwiceOfMailrules = TwiceOfMailrules(
        computer = inMailrulesComputer(from.computer(inMailrulesTwiceComputer)),
        name = from.name()?.let { PrivateOfMailrules(it) },
        count = from.count(),
    )

    fun inMailrulesNotCounted(from: FlatInMailrulesNotCounted): NotCountedOfMailrules = NotCountedOfMailrules(
        why = all.approvalstanding.inApprovalstandingNote(from.why()),
        computer = inMailrulesComputer(from.computer(inMailrulesNotCountedComputer)),
        device = all.approvalwords.inApprovalwordsDevice(from.device()),
    )

    fun inMailrulesAccessLimit(from: FlatInMailrulesAccessLimit): AccessLimitOfMailrules = AccessLimitOfMailrules(
        to = list(from.toLength()) { inMailrulesSource(from.to(it)) },
        fromMs = if (from.hasFromMs()) from.fromMs() else null,
    )

    fun inMailrulesFromField(from: FlatInMailrulesFromField): FromFieldOfMailrules = FromFieldOfMailrules(
        addresses = list(from.addressesLength()) { PrivateOfMailrules(from.addresses(it)) },
        typed = PrivateOfMailrules(from.typed()),
        issue = from.issue(inMailrulesFromFieldIssue)?.let { inMailrulesIssue(it) },
    )

    fun inMailrulesIssue(from: FlatInMailrulesIssue): IssueOfMailrules = when (val variant = from.variant()) {
        FlatInMailrulesIssueVariant.Invalid -> IssueOfMailrules.Invalid(
            invalid = inMailrulesInvalid(from.invalid(inMailrulesIssueInvalidInvalid)),
        )
        FlatInMailrulesIssueVariant.Refused -> IssueOfMailrules.Refused(
            refusal = inMailrulesRefusal(from.refusal(inMailrulesIssueRefusedRefusal)),
        )
        else -> throw BadBytes("IssueOfMailrules $variant")
    }

    fun inMailrulesInvalid(from: FlatInMailrulesInvalid): InvalidOfMailrules = when (val variant = from.variant()) {
        FlatInMailrulesInvalidVariant.From -> InvalidOfMailrules.From
        FlatInMailrulesInvalidVariant.TooMany -> InvalidOfMailrules.TooMany(number = from.number())
        FlatInMailrulesInvalidVariant.SubjectTooLong -> InvalidOfMailrules.SubjectTooLong(number = from.number())
        else -> throw BadBytes("InvalidOfMailrules $variant")
    }

    fun inMailrulesSubjectField(from: FlatInMailrulesSubjectField): SubjectFieldOfMailrules = SubjectFieldOfMailrules(
        typed = PrivateOfMailrules(from.typed()),
        issue = from.issue(inMailrulesSubjectFieldIssue)?.let { inMailrulesIssue(it) },
    )

    fun inMailrulesField(number: Int): FieldOfMailrules = FieldOfMailrules.entries[number]

    fun inMailrulesPageWords(from: FlatInMailrulesPageWords): PageWordsOfMailrules = when (val variant = from.variant()) {
        FlatInMailrulesPageWordsVariant.List -> PageWordsOfMailrules.List(
            listWords = inMailrulesListWords(from.listWords(inMailrulesPageWordsListListWords)),
        )
        FlatInMailrulesPageWordsVariant.Pick -> PageWordsOfMailrules.Pick(
            pickWords = inMailrulesPickWords(from.pickWords(inMailrulesPageWordsPickPickWords)),
        )
        FlatInMailrulesPageWordsVariant.Rule -> PageWordsOfMailrules.Rule(
            ruleWords = inMailrulesRuleWords(from.ruleWords(inMailrulesPageWordsRuleRuleWords)),
        )
        FlatInMailrulesPageWordsVariant.Unassign -> PageWordsOfMailrules.Unassign(
            unassignWords = inMailrulesUnassignWords(from.unassignWords(inMailrulesPageWordsUnassignUnassignWords)),
        )
        else -> throw BadBytes("PageWordsOfMailrules $variant")
    }

    fun inMailrulesListWords(from: FlatInMailrulesListWords): ListWordsOfMailrules = ListWordsOfMailrules(
        title = all.sentences.inSentencesSentence(from.title(inMailrulesListWordsTitle)),
        told = from.told(inMailrulesListWordsTold)?.let { all.sentences.inSentencesSentence(it) },
        limit = from.limit(inMailrulesListWordsLimit)?.let { all.sentences.inSentencesSentence(it) },
        reading = from.reading(inMailrulesListWordsReading)?.let { all.sentences.inSentencesSentence(it) },
        note = from.note(inMailrulesListWordsNote)?.let { all.sentences.inSentencesSentence(it) },
        full = from.full(inMailrulesListWordsFull)?.let { all.sentences.inSentencesSentence(it) },
        rows = list(from.rowsLength()) { inMailrulesAssignedWords(from.rows(inMailrulesListWordsRows, it)) },
        empty = from.empty(inMailrulesListWordsEmpty)?.let { all.sentences.inSentencesSentence(it) },
        checkAgain = from.checkAgain(inMailrulesListWordsCheckAgain)?.let { all.sentences.inSentencesSentence(it) },
        tryAgain = from.tryAgain(inMailrulesListWordsTryAgain)?.let { all.sentences.inSentencesSentence(it) },
        assign = all.sentences.inSentencesSentence(from.assign(inMailrulesListWordsAssign)),
    )

    fun inMailrulesAssignedWords(from: FlatInMailrulesAssignedWords): AssignedWordsOfMailrules = AssignedWordsOfMailrules(
        address = all.sentences.inSentencesSentence(from.address(inMailrulesAssignedWordsAddress)),
        lines = list(from.linesLength()) { inMailrulesLine(from.lines(inMailrulesAssignedWordsLines, it)) },
        actions = list(from.actionsLength()) { all.sentences.inSentencesSentence(from.actions(inMailrulesAssignedWordsActions, it)) },
    )

    fun inMailrulesLine(from: FlatInMailrulesLine): LineOfMailrules = LineOfMailrules(
        text = all.sentences.inSentencesSentence(from.text(inMailrulesLineText)),
        tone = inMailrulesTone(from.tone()),
    )

    fun inMailrulesTone(number: Int): ToneOfMailrules = ToneOfMailrules.entries[number]

    fun inMailrulesPickWords(from: FlatInMailrulesPickWords): PickWordsOfMailrules = PickWordsOfMailrules(
        title = all.sentences.inSentencesSentence(from.title(inMailrulesPickWordsTitle)),
        search = all.sentences.inSentencesSentence(from.search(inMailrulesPickWordsSearch)),
        rows = list(from.rowsLength()) { inMailrulesPickRowWords(from.rows(inMailrulesPickWordsRows, it)) },
        noMatch = from.noMatch(inMailrulesPickWordsNoMatch)?.let { all.sentences.inSentencesSentence(it) },
        below = list(from.belowLength()) { all.sentences.inSentencesSentence(from.below(inMailrulesPickWordsBelow, it)) },
        connect = all.sentences.inSentencesSentence(from.connect(inMailrulesPickWordsConnect)),
        addThere = from.addThere(inMailrulesPickWordsAddThere)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inMailrulesPickRowWords(from: FlatInMailrulesPickRowWords): PickRowWordsOfMailrules = PickRowWordsOfMailrules(
        address = all.sentences.inSentencesSentence(from.address(inMailrulesPickRowWordsAddress)),
        line = from.line(inMailrulesPickRowWordsLine)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inMailrulesRuleWords(from: FlatInMailrulesRuleWords): RuleWordsOfMailrules = RuleWordsOfMailrules(
        title = all.sentences.inSentencesSentence(from.title(inMailrulesRuleWordsTitle)),
        address = all.sentences.inSentencesSentence(from.address(inMailrulesRuleWordsAddress)),
        notCounted = from.notCounted(inMailrulesRuleWordsNotCounted)?.let { all.approvalwords.inApprovalwordsHeading(it) },
        status = list(from.statusLength()) { inMailrulesLine(from.status(inMailrulesRuleWordsStatus, it)) },
        actions = list(from.actionsLength()) { all.sentences.inSentencesSentence(from.actions(inMailrulesRuleWordsActions, it)) },
        movesFrom = from.movesFrom(inMailrulesRuleWordsMovesFrom)?.let { all.sentences.inSentencesSentence(it) },
        limit = from.limit(inMailrulesRuleWordsLimit)?.let { pairOfInSentencesSentenceAndInSentencesSentence(it) },
        receiving = all.sentences.inSentencesSentence(from.receiving(inMailrulesRuleWordsReceiving)),
        whatCounts = all.sentences.inSentencesSentence(from.whatCounts(inMailrulesRuleWordsWhatCounts)),
        from = from.from(inMailrulesRuleWordsFrom)?.let { inMailrulesFieldWords(it) },
        addAddress = all.sentences.inSentencesSentence(from.addAddress(inMailrulesRuleWordsAddAddress)),
        removeAddresses = list(from.removeAddressesLength()) { all.sentences.inSentencesSentence(from.removeAddresses(inMailrulesRuleWordsRemoveAddresses, it)) },
        subject = from.subject(inMailrulesRuleWordsSubject)?.let { inMailrulesFieldWords(it) },
        addRule = from.addRule(inMailrulesRuleWordsAddRule)?.let { all.sentences.inSentencesSentence(it) },
        missing = list(from.missingLength()) { all.sentences.inSentencesSentence(from.missing(inMailrulesRuleWordsMissing, it)) },
        means = all.sentences.inSentencesSentence(from.means(inMailrulesRuleWordsMeans)),
        below = list(from.belowLength()) { all.sentences.inSentencesSentence(from.below(inMailrulesRuleWordsBelow, it)) },
        note = from.note(inMailrulesRuleWordsNote)?.let { all.sentences.inSentencesSentence(it) },
        checkAgain = from.checkAgain(inMailrulesRuleWordsCheckAgain)?.let { all.sentences.inSentencesSentence(it) },
        main = from.main(inMailrulesRuleWordsMain)?.let { all.sentences.inSentencesSentence(it) },
        scroll = from.scroll(inMailrulesRuleWordsScroll)?.let { all.sentences.inSentencesSentence(it) },
        verify = from.verify(inMailrulesRuleWordsVerify)?.let { all.sentences.inSentencesSentence(it) },
        unassign = from.unassign(inMailrulesRuleWordsUnassign)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inMailrulesFieldWords(from: FlatInMailrulesFieldWords): FieldWordsOfMailrules = FieldWordsOfMailrules(
        label = all.sentences.inSentencesSentence(from.label(inMailrulesFieldWordsLabel)),
        issue = from.issue(inMailrulesFieldWordsIssue)?.let { all.sentences.inSentencesSentence(it) },
        remove = all.sentences.inSentencesSentence(from.remove(inMailrulesFieldWordsRemove)),
    )

    fun inMailrulesUnassignWords(from: FlatInMailrulesUnassignWords): UnassignWordsOfMailrules = UnassignWordsOfMailrules(
        title = all.sentences.inSentencesSentence(from.title(inMailrulesUnassignWordsTitle)),
        texts = list(from.textsLength()) { all.sentences.inSentencesSentence(from.texts(inMailrulesUnassignWordsTexts, it)) },
        notCounted = from.notCounted(inMailrulesUnassignWordsNotCounted)?.let { all.approvalwords.inApprovalwordsHeading(it) },
        note = from.note(inMailrulesUnassignWordsNote)?.let { all.sentences.inSentencesSentence(it) },
        checkAgain = from.checkAgain(inMailrulesUnassignWordsCheckAgain)?.let { all.sentences.inSentencesSentence(it) },
        unassign = from.unassign(inMailrulesUnassignWordsUnassign)?.let { all.sentences.inSentencesSentence(it) },
        cancel = all.sentences.inSentencesSentence(from.cancel(inMailrulesUnassignWordsCancel)),
    )

    private fun pairOfI64AndI64(from: FlatPairOfI64AndI64) = Pair(from.first(), from.second())

    private fun pairOfInSentencesSentenceAndInSentencesSentence(from: FlatPairOfInSentencesSentenceAndInSentencesSentence) = Pair(all.sentences.inSentencesSentence(from.first(pairOfInSentencesSentenceAndInSentencesSentenceFirst)), all.sentences.inSentencesSentence(from.second(pairOfInSentencesSentenceAndInSentencesSentenceSecond)))
}
