// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.flat.PairOfI64AndI64 as FlatPairOfI64AndI64
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndInSentencesSentence as FlatPairOfInSentencesSentenceAndInSentencesSentence
import io.cortexkit.alfonso.bridge.mailrules.AccessLimit as AccessLimitOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.AssignedWords as AssignedWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Assignment as AssignmentOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Availability as AvailabilityOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Computer as ComputerOfMailrules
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
import io.cortexkit.alfonso.bridge.mailrules.PickRowWords as PickRowWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.PickWords as PickWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Reading as ReadingOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Refusal as RefusalOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Revision as RevisionOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Row as RowOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.RowWords as RowWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Rule as RuleOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.RuleWords as RuleWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.SignIn as SignInOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Status as StatusOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.SubjectField as SubjectFieldOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Twice as TwiceOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.UnassignWords as UnassignWordsOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.Waiting as WaitingOfMailrules
import io.cortexkit.alfonso.bridge.mailrules.WhyNot as WhyNotOfMailrules
import io.cortexkit.alfonso.bridge.sentences.Sentence as SentenceOfSentences

/** Each function puts one value into the buffer and returns its place there. */
internal class MailrulesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inMailrulesRow(from: RowOfMailrules): Int {
        FlatInMailrulesRow.startInMailrulesRow(to)
        FlatInMailrulesRow.addIsShown(to, from.isShown)
        from.addresses?.let { present { FlatInMailrulesRow.addAddresses(to, it) } }
        return FlatInMailrulesRow.endInMailrulesRow(to)
    }

    fun inMailrulesRowWords(from: RowWordsOfMailrules): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        val value = from.value?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInMailrulesRowWords.startInMailrulesRowWords(to)
        FlatInMailrulesRowWords.addLabel(to, label)
        FlatInMailrulesRowWords.addValue(to, value)
        return FlatInMailrulesRowWords.endInMailrulesRowWords(to)
    }

    fun inMailrulesFonso(from: FonsoOfMailrules): Int {
        val id = text(from.id)
        val name = text(from.name.text)
        FlatInMailrulesFonso.startInMailrulesFonso(to)
        FlatInMailrulesFonso.addId(to, id)
        FlatInMailrulesFonso.addName(to, name)
        return FlatInMailrulesFonso.endInMailrulesFonso(to)
    }

    fun inMailrulesReading(from: ReadingOfMailrules): Int = when (from) {
        ReadingOfMailrules.Current -> {
            FlatInMailrulesReading.startInMailrulesReading(to)
            FlatInMailrulesReading.addVariant(to, FlatInMailrulesReadingVariant.Current)
            FlatInMailrulesReading.endInMailrulesReading(to)
        }
        ReadingOfMailrules.Now -> {
            FlatInMailrulesReading.startInMailrulesReading(to)
            FlatInMailrulesReading.addVariant(to, FlatInMailrulesReadingVariant.Now)
            FlatInMailrulesReading.endInMailrulesReading(to)
        }
        ReadingOfMailrules.Failed -> {
            FlatInMailrulesReading.startInMailrulesReading(to)
            FlatInMailrulesReading.addVariant(to, FlatInMailrulesReadingVariant.Failed)
            FlatInMailrulesReading.endInMailrulesReading(to)
        }
        is ReadingOfMailrules.Since -> {
            FlatInMailrulesReading.startInMailrulesReading(to)
            FlatInMailrulesReading.addVariant(to, FlatInMailrulesReadingVariant.Since)
            FlatInMailrulesReading.addAt(to, from.at)
            FlatInMailrulesReading.endInMailrulesReading(to)
        }
    }

    fun inMailrulesLimit(from: LimitOfMailrules): Int {
        val revision = text(from.revision)
        val waiting = places(from.waiting) { inMailrulesWaiting(it) }
        FlatInMailrulesLimit.startInMailrulesLimit(to)
        FlatInMailrulesLimit.addActive(to, from.active)
        FlatInMailrulesLimit.addRevision(to, revision)
        FlatInMailrulesLimit.addWaiting(to, waiting)
        return FlatInMailrulesLimit.endInMailrulesLimit(to)
    }

    fun inMailrulesWaiting(from: WaitingOfMailrules): Int {
        val computer = inMailrulesComputer(from.computer)
        FlatInMailrulesWaiting.startInMailrulesWaiting(to)
        FlatInMailrulesWaiting.addComputer(to, computer)
        FlatInMailrulesWaiting.addForWhat(to, from.forWhat.ordinal)
        return FlatInMailrulesWaiting.endInMailrulesWaiting(to)
    }

    fun inMailrulesComputer(from: ComputerOfMailrules): Int {
        val id = text(from.id)
        val name = text(from.name.text)
        val mark = from.mark?.let { text(it) } ?: 0
        FlatInMailrulesComputer.startInMailrulesComputer(to)
        FlatInMailrulesComputer.addId(to, id)
        FlatInMailrulesComputer.addName(to, name)
        FlatInMailrulesComputer.addMark(to, mark)
        FlatInMailrulesComputer.addHere(to, from.here)
        return FlatInMailrulesComputer.endInMailrulesComputer(to)
    }

    fun inMailrulesAssignment(from: AssignmentOfMailrules): Int {
        val key = inMailrulesRevision(from.key)
        val mailbox = inMailrulesMailbox(from.mailbox)
        val rule = inMailrulesRule(from.rule)
        val state = from.state?.let { inMailrulesStatus(it) } ?: 0
        FlatInMailrulesAssignment.startInMailrulesAssignment(to)
        FlatInMailrulesAssignment.addKey(to, key)
        FlatInMailrulesAssignment.addMailbox(to, mailbox)
        FlatInMailrulesAssignment.addRule(to, rule)
        from.lastChecked?.let { present { FlatInMailrulesAssignment.addLastChecked(to, it) } }
        FlatInMailrulesAssignment.addChecksLessOften(to, from.checksLessOften)
        FlatInMailrulesAssignment.addState(to, state)
        return FlatInMailrulesAssignment.endInMailrulesAssignment(to)
    }

    fun inMailrulesRevision(from: RevisionOfMailrules): Int {
        val assignmentId = text(from.assignmentId)
        val revision = text(from.revision)
        FlatInMailrulesRevision.startInMailrulesRevision(to)
        FlatInMailrulesRevision.addAssignmentId(to, assignmentId)
        FlatInMailrulesRevision.addRevision(to, revision)
        return FlatInMailrulesRevision.endInMailrulesRevision(to)
    }

    fun inMailrulesMailbox(from: MailboxOfMailrules): Int {
        val address = text(from.address.text)
        val computer = inMailrulesComputer(from.computer)
        FlatInMailrulesMailbox.startInMailrulesMailbox(to)
        FlatInMailrulesMailbox.addAddress(to, address)
        FlatInMailrulesMailbox.addSource(to, from.source.ordinal)
        FlatInMailrulesMailbox.addComputer(to, computer)
        return FlatInMailrulesMailbox.endInMailrulesMailbox(to)
    }

    fun inMailrulesRule(from: RuleOfMailrules): Int {
        val itsFrom = places(from.from) { text(it.text) }
        val subject = from.subject?.let { text(it.text) } ?: 0
        FlatInMailrulesRule.startInMailrulesRule(to)
        FlatInMailrulesRule.addFrom(to, itsFrom)
        FlatInMailrulesRule.addSubject(to, subject)
        return FlatInMailrulesRule.endInMailrulesRule(to)
    }

    fun inMailrulesStatus(from: StatusOfMailrules): Int = when (from) {
        StatusOfMailrules.Ok -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.Ok)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        StatusOfMailrules.Pending -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.Pending)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        StatusOfMailrules.Starting -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.Starting)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        StatusOfMailrules.Unknown -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.Unknown)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        StatusOfMailrules.MailClosed -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.MailClosed)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        is StatusOfMailrules.SignInNeeded -> {
            val signIn = inMailrulesSignIn(from.signIn)
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.SignInNeeded)
            FlatInMailrulesStatus.addSignIn(to, signIn)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        is StatusOfMailrules.LimitReached -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.LimitReached)
            from.resumes?.let { present { FlatInMailrulesStatus.addResumes(to, it) } }
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        StatusOfMailrules.Unreachable -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.Unreachable)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        StatusOfMailrules.NotAnswering -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.NotAnswering)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        is StatusOfMailrules.Missed -> {
            val gap = inMailrulesGap(from.gap)
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.Missed)
            FlatInMailrulesStatus.addGap(to, gap)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        is StatusOfMailrules.FonsoElsewhere -> {
            val computer = inMailrulesComputer(from.computer)
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.FonsoElsewhere)
            FlatInMailrulesStatus.addComputer(to, computer)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        is StatusOfMailrules.PermissionMissing -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.PermissionMissing)
            from.permissionState?.let { present { FlatInMailrulesStatus.addPermissionState(to, it.ordinal) } }
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        StatusOfMailrules.TooOld -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.TooOld)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
        StatusOfMailrules.ClockWrong -> {
            FlatInMailrulesStatus.startInMailrulesStatus(to)
            FlatInMailrulesStatus.addVariant(to, FlatInMailrulesStatusVariant.ClockWrong)
            FlatInMailrulesStatus.endInMailrulesStatus(to)
        }
    }

    fun inMailrulesSignIn(from: SignInOfMailrules): Int = when (from) {
        is SignInOfMailrules.Again -> {
            val on = inMailrulesComputer(from.on)
            val credential = text(from.credential.text)
            FlatInMailrulesSignIn.startInMailrulesSignIn(to)
            FlatInMailrulesSignIn.addVariant(to, FlatInMailrulesSignInVariant.Again)
            FlatInMailrulesSignIn.addOn(to, on)
            FlatInMailrulesSignIn.addCredential(to, credential)
            FlatInMailrulesSignIn.endInMailrulesSignIn(to)
        }
        SignInOfMailrules.Removed -> {
            FlatInMailrulesSignIn.startInMailrulesSignIn(to)
            FlatInMailrulesSignIn.addVariant(to, FlatInMailrulesSignInVariant.Removed)
            FlatInMailrulesSignIn.endInMailrulesSignIn(to)
        }
    }

    fun inMailrulesGap(from: GapOfMailrules): Int {
        val id = text(from.id)
        val span = from.span?.let { pairOfI64AndI64(it) } ?: 0
        FlatInMailrulesGap.startInMailrulesGap(to)
        FlatInMailrulesGap.addId(to, id)
        FlatInMailrulesGap.addSpan(to, span)
        return FlatInMailrulesGap.endInMailrulesGap(to)
    }

    fun inMailrulesNote(from: NoteOfMailrules): Int = when (from) {
        NoteOfMailrules.Changing -> {
            FlatInMailrulesNote.startInMailrulesNote(to)
            FlatInMailrulesNote.addVariant(to, FlatInMailrulesNoteVariant.Changing)
            FlatInMailrulesNote.endInMailrulesNote(to)
        }
        NoteOfMailrules.Uncertain -> {
            FlatInMailrulesNote.startInMailrulesNote(to)
            FlatInMailrulesNote.addVariant(to, FlatInMailrulesNoteVariant.Uncertain)
            FlatInMailrulesNote.endInMailrulesNote(to)
        }
        NoteOfMailrules.ResultUnknown -> {
            FlatInMailrulesNote.startInMailrulesNote(to)
            FlatInMailrulesNote.addVariant(to, FlatInMailrulesNoteVariant.ResultUnknown)
            FlatInMailrulesNote.endInMailrulesNote(to)
        }
        is NoteOfMailrules.Refused -> {
            val refusal = inMailrulesRefusal(from.refusal)
            FlatInMailrulesNote.startInMailrulesNote(to)
            FlatInMailrulesNote.addVariant(to, FlatInMailrulesNoteVariant.Refused)
            FlatInMailrulesNote.addRefusal(to, refusal)
            FlatInMailrulesNote.endInMailrulesNote(to)
        }
        is NoteOfMailrules.Conflict -> {
            FlatInMailrulesNote.startInMailrulesNote(to)
            FlatInMailrulesNote.addVariant(to, FlatInMailrulesNoteVariant.Conflict)
            FlatInMailrulesNote.addConflict(to, from.conflict.ordinal)
            FlatInMailrulesNote.endInMailrulesNote(to)
        }
        is NoteOfMailrules.WhyNot -> {
            val why = inMailrulesWhyNot(from.why)
            val on = inMailrulesComputer(from.on)
            FlatInMailrulesNote.startInMailrulesNote(to)
            FlatInMailrulesNote.addVariant(to, FlatInMailrulesNoteVariant.WhyNot)
            FlatInMailrulesNote.addWhy(to, why)
            FlatInMailrulesNote.addOn(to, on)
            FlatInMailrulesNote.addSource(to, from.source.ordinal)
            FlatInMailrulesNote.endInMailrulesNote(to)
        }
        is NoteOfMailrules.NotCheckedSince -> {
            FlatInMailrulesNote.startInMailrulesNote(to)
            FlatInMailrulesNote.addVariant(to, FlatInMailrulesNoteVariant.NotCheckedSince)
            FlatInMailrulesNote.addAt(to, from.at)
            FlatInMailrulesNote.endInMailrulesNote(to)
        }
    }

    fun inMailrulesRefusal(from: RefusalOfMailrules): Int = when (from) {
        is RefusalOfMailrules.AddressTaken -> {
            val owner = inMailrulesFonso(from.owner)
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.AddressTaken)
            FlatInMailrulesRefusal.addOwner(to, owner)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
        RefusalOfMailrules.Changed -> {
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.Changed)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
        RefusalOfMailrules.Expired -> {
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.Expired)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
        RefusalOfMailrules.NotVerified -> {
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.NotVerified)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
        is RefusalOfMailrules.TooMany -> {
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.TooMany)
            FlatInMailrulesRefusal.addNumber(to, from.number)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
        RefusalOfMailrules.NotAnAddress -> {
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.NotAnAddress)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
        is RefusalOfMailrules.SubjectTooLong -> {
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.SubjectTooLong)
            FlatInMailrulesRefusal.addNumber(to, from.number)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
        is RefusalOfMailrules.Unreachable -> {
            val computer = inMailrulesComputer(from.computer)
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.Unreachable)
            FlatInMailrulesRefusal.addComputer(to, computer)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
        is RefusalOfMailrules.CantReachOthers -> {
            val computer = inMailrulesComputer(from.computer)
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.CantReachOthers)
            FlatInMailrulesRefusal.addComputer(to, computer)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
        is RefusalOfMailrules.TooOld -> {
            val computer = inMailrulesComputer(from.computer)
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.TooOld)
            FlatInMailrulesRefusal.addComputer(to, computer)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
        RefusalOfMailrules.Other -> {
            FlatInMailrulesRefusal.startInMailrulesRefusal(to)
            FlatInMailrulesRefusal.addVariant(to, FlatInMailrulesRefusalVariant.Other)
            FlatInMailrulesRefusal.endInMailrulesRefusal(to)
        }
    }

    fun inMailrulesWhyNot(from: WhyNotOfMailrules): Int = when (from) {
        WhyNotOfMailrules.Has -> {
            FlatInMailrulesWhyNot.startInMailrulesWhyNot(to)
            FlatInMailrulesWhyNot.addVariant(to, FlatInMailrulesWhyNotVariant.Has)
            FlatInMailrulesWhyNot.endInMailrulesWhyNot(to)
        }
        WhyNotOfMailrules.UseGmail -> {
            FlatInMailrulesWhyNot.startInMailrulesWhyNot(to)
            FlatInMailrulesWhyNot.addVariant(to, FlatInMailrulesWhyNotVariant.UseGmail)
            FlatInMailrulesWhyNot.endInMailrulesWhyNot(to)
        }
        is WhyNotOfMailrules.UseHome -> {
            val computer = inMailrulesComputer(from.computer)
            FlatInMailrulesWhyNot.startInMailrulesWhyNot(to)
            FlatInMailrulesWhyNot.addVariant(to, FlatInMailrulesWhyNotVariant.UseHome)
            FlatInMailrulesWhyNot.addComputer(to, computer)
            FlatInMailrulesWhyNot.endInMailrulesWhyNot(to)
        }
        is WhyNotOfMailrules.Elsewhere -> {
            val home = inMailrulesComputer(from.home)
            FlatInMailrulesWhyNot.startInMailrulesWhyNot(to)
            FlatInMailrulesWhyNot.addVariant(to, FlatInMailrulesWhyNotVariant.Elsewhere)
            FlatInMailrulesWhyNot.addHome(to, home)
            FlatInMailrulesWhyNot.endInMailrulesWhyNot(to)
        }
        WhyNotOfMailrules.HomeUnknown -> {
            FlatInMailrulesWhyNot.startInMailrulesWhyNot(to)
            FlatInMailrulesWhyNot.addVariant(to, FlatInMailrulesWhyNotVariant.HomeUnknown)
            FlatInMailrulesWhyNot.endInMailrulesWhyNot(to)
        }
        is WhyNotOfMailrules.Source -> {
            val availability = inMailrulesAvailability(from.availability)
            FlatInMailrulesWhyNot.startInMailrulesWhyNot(to)
            FlatInMailrulesWhyNot.addVariant(to, FlatInMailrulesWhyNotVariant.Source)
            FlatInMailrulesWhyNot.addAvailability(to, availability)
            FlatInMailrulesWhyNot.endInMailrulesWhyNot(to)
        }
    }

    fun inMailrulesAvailability(from: AvailabilityOfMailrules): Int = when (from) {
        AvailabilityOfMailrules.Available -> {
            FlatInMailrulesAvailability.startInMailrulesAvailability(to)
            FlatInMailrulesAvailability.addVariant(to, FlatInMailrulesAvailabilityVariant.Available)
            FlatInMailrulesAvailability.endInMailrulesAvailability(to)
        }
        AvailabilityOfMailrules.UseGmail -> {
            FlatInMailrulesAvailability.startInMailrulesAvailability(to)
            FlatInMailrulesAvailability.addVariant(to, FlatInMailrulesAvailabilityVariant.UseGmail)
            FlatInMailrulesAvailability.endInMailrulesAvailability(to)
        }
        is AvailabilityOfMailrules.Twice -> {
            val accounts = places(from.accounts) { text(it.text) }
            FlatInMailrulesAvailability.startInMailrulesAvailability(to)
            FlatInMailrulesAvailability.addVariant(to, FlatInMailrulesAvailabilityVariant.Twice)
            FlatInMailrulesAvailability.addAccounts(to, accounts)
            FlatInMailrulesAvailability.endInMailrulesAvailability(to)
        }
        AvailabilityOfMailrules.MailClosed -> {
            FlatInMailrulesAvailability.startInMailrulesAvailability(to)
            FlatInMailrulesAvailability.addVariant(to, FlatInMailrulesAvailabilityVariant.MailClosed)
            FlatInMailrulesAvailability.endInMailrulesAvailability(to)
        }
        AvailabilityOfMailrules.NotReadable -> {
            FlatInMailrulesAvailability.startInMailrulesAvailability(to)
            FlatInMailrulesAvailability.addVariant(to, FlatInMailrulesAvailabilityVariant.NotReadable)
            FlatInMailrulesAvailability.endInMailrulesAvailability(to)
        }
        AvailabilityOfMailrules.Unreachable -> {
            FlatInMailrulesAvailability.startInMailrulesAvailability(to)
            FlatInMailrulesAvailability.addVariant(to, FlatInMailrulesAvailabilityVariant.Unreachable)
            FlatInMailrulesAvailability.endInMailrulesAvailability(to)
        }
        AvailabilityOfMailrules.TooOld -> {
            FlatInMailrulesAvailability.startInMailrulesAvailability(to)
            FlatInMailrulesAvailability.addVariant(to, FlatInMailrulesAvailabilityVariant.TooOld)
            FlatInMailrulesAvailability.endInMailrulesAvailability(to)
        }
        AvailabilityOfMailrules.NotYet -> {
            FlatInMailrulesAvailability.startInMailrulesAvailability(to)
            FlatInMailrulesAvailability.addVariant(to, FlatInMailrulesAvailabilityVariant.NotYet)
            FlatInMailrulesAvailability.endInMailrulesAvailability(to)
        }
        AvailabilityOfMailrules.Unknown -> {
            FlatInMailrulesAvailability.startInMailrulesAvailability(to)
            FlatInMailrulesAvailability.addVariant(to, FlatInMailrulesAvailabilityVariant.Unknown)
            FlatInMailrulesAvailability.endInMailrulesAvailability(to)
        }
    }

    fun inMailrulesTwice(from: TwiceOfMailrules): Int {
        val computer = inMailrulesComputer(from.computer)
        val name = from.name?.let { text(it.text) } ?: 0
        FlatInMailrulesTwice.startInMailrulesTwice(to)
        FlatInMailrulesTwice.addComputer(to, computer)
        FlatInMailrulesTwice.addName(to, name)
        FlatInMailrulesTwice.addCount(to, from.count)
        return FlatInMailrulesTwice.endInMailrulesTwice(to)
    }

    fun inMailrulesNotCounted(from: NotCountedOfMailrules): Int {
        val computer = inMailrulesComputer(from.computer)
        FlatInMailrulesNotCounted.startInMailrulesNotCounted(to)
        FlatInMailrulesNotCounted.addWhy(to, from.why.ordinal)
        FlatInMailrulesNotCounted.addComputer(to, computer)
        FlatInMailrulesNotCounted.addDevice(to, from.device.ordinal)
        return FlatInMailrulesNotCounted.endInMailrulesNotCounted(to)
    }

    fun inMailrulesAccessLimit(from: AccessLimitOfMailrules): Int {
        val itsTo = ordinals(from.to) { it.ordinal }
        FlatInMailrulesAccessLimit.startInMailrulesAccessLimit(to)
        FlatInMailrulesAccessLimit.addTo(to, itsTo)
        from.fromMs?.let { present { FlatInMailrulesAccessLimit.addFromMs(to, it) } }
        return FlatInMailrulesAccessLimit.endInMailrulesAccessLimit(to)
    }

    fun inMailrulesFromField(from: FromFieldOfMailrules): Int {
        val addresses = places(from.addresses) { text(it.text) }
        val typed = text(from.typed.text)
        val issue = from.issue?.let { inMailrulesIssue(it) } ?: 0
        FlatInMailrulesFromField.startInMailrulesFromField(to)
        FlatInMailrulesFromField.addAddresses(to, addresses)
        FlatInMailrulesFromField.addTyped(to, typed)
        FlatInMailrulesFromField.addIssue(to, issue)
        return FlatInMailrulesFromField.endInMailrulesFromField(to)
    }

    fun inMailrulesIssue(from: IssueOfMailrules): Int = when (from) {
        is IssueOfMailrules.Invalid -> {
            val invalid = inMailrulesInvalid(from.invalid)
            FlatInMailrulesIssue.startInMailrulesIssue(to)
            FlatInMailrulesIssue.addVariant(to, FlatInMailrulesIssueVariant.Invalid)
            FlatInMailrulesIssue.addInvalid(to, invalid)
            FlatInMailrulesIssue.endInMailrulesIssue(to)
        }
        is IssueOfMailrules.Refused -> {
            val refusal = inMailrulesRefusal(from.refusal)
            FlatInMailrulesIssue.startInMailrulesIssue(to)
            FlatInMailrulesIssue.addVariant(to, FlatInMailrulesIssueVariant.Refused)
            FlatInMailrulesIssue.addRefusal(to, refusal)
            FlatInMailrulesIssue.endInMailrulesIssue(to)
        }
    }

    fun inMailrulesInvalid(from: InvalidOfMailrules): Int = when (from) {
        InvalidOfMailrules.From -> {
            FlatInMailrulesInvalid.startInMailrulesInvalid(to)
            FlatInMailrulesInvalid.addVariant(to, FlatInMailrulesInvalidVariant.From)
            FlatInMailrulesInvalid.endInMailrulesInvalid(to)
        }
        is InvalidOfMailrules.TooMany -> {
            FlatInMailrulesInvalid.startInMailrulesInvalid(to)
            FlatInMailrulesInvalid.addVariant(to, FlatInMailrulesInvalidVariant.TooMany)
            FlatInMailrulesInvalid.addNumber(to, from.number)
            FlatInMailrulesInvalid.endInMailrulesInvalid(to)
        }
        is InvalidOfMailrules.SubjectTooLong -> {
            FlatInMailrulesInvalid.startInMailrulesInvalid(to)
            FlatInMailrulesInvalid.addVariant(to, FlatInMailrulesInvalidVariant.SubjectTooLong)
            FlatInMailrulesInvalid.addNumber(to, from.number)
            FlatInMailrulesInvalid.endInMailrulesInvalid(to)
        }
    }

    fun inMailrulesSubjectField(from: SubjectFieldOfMailrules): Int {
        val typed = text(from.typed.text)
        val issue = from.issue?.let { inMailrulesIssue(it) } ?: 0
        FlatInMailrulesSubjectField.startInMailrulesSubjectField(to)
        FlatInMailrulesSubjectField.addTyped(to, typed)
        FlatInMailrulesSubjectField.addIssue(to, issue)
        return FlatInMailrulesSubjectField.endInMailrulesSubjectField(to)
    }

    fun inMailrulesPageWords(from: PageWordsOfMailrules): Int = when (from) {
        is PageWordsOfMailrules.List -> {
            val listWords = inMailrulesListWords(from.listWords)
            FlatInMailrulesPageWords.startInMailrulesPageWords(to)
            FlatInMailrulesPageWords.addVariant(to, FlatInMailrulesPageWordsVariant.List)
            FlatInMailrulesPageWords.addListWords(to, listWords)
            FlatInMailrulesPageWords.endInMailrulesPageWords(to)
        }
        is PageWordsOfMailrules.Pick -> {
            val pickWords = inMailrulesPickWords(from.pickWords)
            FlatInMailrulesPageWords.startInMailrulesPageWords(to)
            FlatInMailrulesPageWords.addVariant(to, FlatInMailrulesPageWordsVariant.Pick)
            FlatInMailrulesPageWords.addPickWords(to, pickWords)
            FlatInMailrulesPageWords.endInMailrulesPageWords(to)
        }
        is PageWordsOfMailrules.Rule -> {
            val ruleWords = inMailrulesRuleWords(from.ruleWords)
            FlatInMailrulesPageWords.startInMailrulesPageWords(to)
            FlatInMailrulesPageWords.addVariant(to, FlatInMailrulesPageWordsVariant.Rule)
            FlatInMailrulesPageWords.addRuleWords(to, ruleWords)
            FlatInMailrulesPageWords.endInMailrulesPageWords(to)
        }
        is PageWordsOfMailrules.Unassign -> {
            val unassignWords = inMailrulesUnassignWords(from.unassignWords)
            FlatInMailrulesPageWords.startInMailrulesPageWords(to)
            FlatInMailrulesPageWords.addVariant(to, FlatInMailrulesPageWordsVariant.Unassign)
            FlatInMailrulesPageWords.addUnassignWords(to, unassignWords)
            FlatInMailrulesPageWords.endInMailrulesPageWords(to)
        }
    }

    fun inMailrulesListWords(from: ListWordsOfMailrules): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val told = from.told?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val limit = from.limit?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val reading = from.reading?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val full = from.full?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val rows = places(from.rows) { inMailrulesAssignedWords(it) }
        val empty = from.empty?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val checkAgain = from.checkAgain?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val tryAgain = from.tryAgain?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val assign = all.sentences.inSentencesSentence(from.assign)
        FlatInMailrulesListWords.startInMailrulesListWords(to)
        FlatInMailrulesListWords.addTitle(to, title)
        FlatInMailrulesListWords.addTold(to, told)
        FlatInMailrulesListWords.addLimit(to, limit)
        FlatInMailrulesListWords.addReading(to, reading)
        FlatInMailrulesListWords.addNote(to, note)
        FlatInMailrulesListWords.addFull(to, full)
        FlatInMailrulesListWords.addRows(to, rows)
        FlatInMailrulesListWords.addEmpty(to, empty)
        FlatInMailrulesListWords.addCheckAgain(to, checkAgain)
        FlatInMailrulesListWords.addTryAgain(to, tryAgain)
        FlatInMailrulesListWords.addAssign(to, assign)
        return FlatInMailrulesListWords.endInMailrulesListWords(to)
    }

    fun inMailrulesAssignedWords(from: AssignedWordsOfMailrules): Int {
        val address = all.sentences.inSentencesSentence(from.address)
        val lines = places(from.lines) { inMailrulesLine(it) }
        val actions = places(from.actions) { all.sentences.inSentencesSentence(it) }
        FlatInMailrulesAssignedWords.startInMailrulesAssignedWords(to)
        FlatInMailrulesAssignedWords.addAddress(to, address)
        FlatInMailrulesAssignedWords.addLines(to, lines)
        FlatInMailrulesAssignedWords.addActions(to, actions)
        return FlatInMailrulesAssignedWords.endInMailrulesAssignedWords(to)
    }

    fun inMailrulesLine(from: LineOfMailrules): Int {
        val text = all.sentences.inSentencesSentence(from.text)
        FlatInMailrulesLine.startInMailrulesLine(to)
        FlatInMailrulesLine.addText(to, text)
        FlatInMailrulesLine.addTone(to, from.tone.ordinal)
        return FlatInMailrulesLine.endInMailrulesLine(to)
    }

    fun inMailrulesPickWords(from: PickWordsOfMailrules): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val search = all.sentences.inSentencesSentence(from.search)
        val rows = places(from.rows) { inMailrulesPickRowWords(it) }
        val noMatch = from.noMatch?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val below = places(from.below) { all.sentences.inSentencesSentence(it) }
        val connect = all.sentences.inSentencesSentence(from.connect)
        val addThere = from.addThere?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInMailrulesPickWords.startInMailrulesPickWords(to)
        FlatInMailrulesPickWords.addTitle(to, title)
        FlatInMailrulesPickWords.addSearch(to, search)
        FlatInMailrulesPickWords.addRows(to, rows)
        FlatInMailrulesPickWords.addNoMatch(to, noMatch)
        FlatInMailrulesPickWords.addBelow(to, below)
        FlatInMailrulesPickWords.addConnect(to, connect)
        FlatInMailrulesPickWords.addAddThere(to, addThere)
        return FlatInMailrulesPickWords.endInMailrulesPickWords(to)
    }

    fun inMailrulesPickRowWords(from: PickRowWordsOfMailrules): Int {
        val address = all.sentences.inSentencesSentence(from.address)
        val line = from.line?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInMailrulesPickRowWords.startInMailrulesPickRowWords(to)
        FlatInMailrulesPickRowWords.addAddress(to, address)
        FlatInMailrulesPickRowWords.addLine(to, line)
        return FlatInMailrulesPickRowWords.endInMailrulesPickRowWords(to)
    }

    fun inMailrulesRuleWords(from: RuleWordsOfMailrules): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val address = all.sentences.inSentencesSentence(from.address)
        val notCounted = from.notCounted?.let { all.approvalwords.inApprovalwordsHeading(it) } ?: 0
        val status = places(from.status) { inMailrulesLine(it) }
        val actions = places(from.actions) { all.sentences.inSentencesSentence(it) }
        val movesFrom = from.movesFrom?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val limit = from.limit?.let { pairOfInSentencesSentenceAndInSentencesSentence(it) } ?: 0
        val receiving = all.sentences.inSentencesSentence(from.receiving)
        val whatCounts = all.sentences.inSentencesSentence(from.whatCounts)
        val itsFrom = from.from?.let { inMailrulesFieldWords(it) } ?: 0
        val addAddress = all.sentences.inSentencesSentence(from.addAddress)
        val removeAddresses = places(from.removeAddresses) { all.sentences.inSentencesSentence(it) }
        val subject = from.subject?.let { inMailrulesFieldWords(it) } ?: 0
        val addRule = from.addRule?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val missing = places(from.missing) { all.sentences.inSentencesSentence(it) }
        val means = all.sentences.inSentencesSentence(from.means)
        val below = places(from.below) { all.sentences.inSentencesSentence(it) }
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val checkAgain = from.checkAgain?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val main = from.main?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val scroll = from.scroll?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val verify = from.verify?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val unassign = from.unassign?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInMailrulesRuleWords.startInMailrulesRuleWords(to)
        FlatInMailrulesRuleWords.addTitle(to, title)
        FlatInMailrulesRuleWords.addAddress(to, address)
        FlatInMailrulesRuleWords.addNotCounted(to, notCounted)
        FlatInMailrulesRuleWords.addStatus(to, status)
        FlatInMailrulesRuleWords.addActions(to, actions)
        FlatInMailrulesRuleWords.addMovesFrom(to, movesFrom)
        FlatInMailrulesRuleWords.addLimit(to, limit)
        FlatInMailrulesRuleWords.addReceiving(to, receiving)
        FlatInMailrulesRuleWords.addWhatCounts(to, whatCounts)
        FlatInMailrulesRuleWords.addFrom(to, itsFrom)
        FlatInMailrulesRuleWords.addAddAddress(to, addAddress)
        FlatInMailrulesRuleWords.addRemoveAddresses(to, removeAddresses)
        FlatInMailrulesRuleWords.addSubject(to, subject)
        FlatInMailrulesRuleWords.addAddRule(to, addRule)
        FlatInMailrulesRuleWords.addMissing(to, missing)
        FlatInMailrulesRuleWords.addMeans(to, means)
        FlatInMailrulesRuleWords.addBelow(to, below)
        FlatInMailrulesRuleWords.addNote(to, note)
        FlatInMailrulesRuleWords.addCheckAgain(to, checkAgain)
        FlatInMailrulesRuleWords.addMain(to, main)
        FlatInMailrulesRuleWords.addScroll(to, scroll)
        FlatInMailrulesRuleWords.addVerify(to, verify)
        FlatInMailrulesRuleWords.addUnassign(to, unassign)
        return FlatInMailrulesRuleWords.endInMailrulesRuleWords(to)
    }

    fun inMailrulesFieldWords(from: FieldWordsOfMailrules): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        val issue = from.issue?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val remove = all.sentences.inSentencesSentence(from.remove)
        FlatInMailrulesFieldWords.startInMailrulesFieldWords(to)
        FlatInMailrulesFieldWords.addLabel(to, label)
        FlatInMailrulesFieldWords.addIssue(to, issue)
        FlatInMailrulesFieldWords.addRemove(to, remove)
        return FlatInMailrulesFieldWords.endInMailrulesFieldWords(to)
    }

    fun inMailrulesUnassignWords(from: UnassignWordsOfMailrules): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val texts = places(from.texts) { all.sentences.inSentencesSentence(it) }
        val notCounted = from.notCounted?.let { all.approvalwords.inApprovalwordsHeading(it) } ?: 0
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val checkAgain = from.checkAgain?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val unassign = from.unassign?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val cancel = all.sentences.inSentencesSentence(from.cancel)
        FlatInMailrulesUnassignWords.startInMailrulesUnassignWords(to)
        FlatInMailrulesUnassignWords.addTitle(to, title)
        FlatInMailrulesUnassignWords.addTexts(to, texts)
        FlatInMailrulesUnassignWords.addNotCounted(to, notCounted)
        FlatInMailrulesUnassignWords.addNote(to, note)
        FlatInMailrulesUnassignWords.addCheckAgain(to, checkAgain)
        FlatInMailrulesUnassignWords.addUnassign(to, unassign)
        FlatInMailrulesUnassignWords.addCancel(to, cancel)
        return FlatInMailrulesUnassignWords.endInMailrulesUnassignWords(to)
    }

    private fun pairOfI64AndI64(from: Pair<Long, Long>): Int {
        FlatPairOfI64AndI64.startPairOfI64AndI64(to)
        FlatPairOfI64AndI64.addFirst(to, from.first)
        FlatPairOfI64AndI64.addSecond(to, from.second)
        return FlatPairOfI64AndI64.endPairOfI64AndI64(to)
    }

    private fun pairOfInSentencesSentenceAndInSentencesSentence(from: Pair<SentenceOfSentences, SentenceOfSentences>): Int {
        val first = all.sentences.inSentencesSentence(from.first)
        val second = all.sentences.inSentencesSentence(from.second)
        FlatPairOfInSentencesSentenceAndInSentencesSentence.startPairOfInSentencesSentenceAndInSentencesSentence(to)
        FlatPairOfInSentencesSentenceAndInSentencesSentence.addFirst(to, first)
        FlatPairOfInSentencesSentenceAndInSentencesSentence.addSecond(to, second)
        return FlatPairOfInSentencesSentenceAndInSentencesSentence.endPairOfInSentencesSentenceAndInSentencesSentence(to)
    }
}
