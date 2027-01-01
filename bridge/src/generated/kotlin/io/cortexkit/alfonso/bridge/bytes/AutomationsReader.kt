// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.Action as ActionOfAutomations
import io.cortexkit.alfonso.bridge.automations.Approval as ApprovalOfAutomations
import io.cortexkit.alfonso.bridge.automations.AsksFor as AsksForOfAutomations
import io.cortexkit.alfonso.bridge.automations.AtEnd as AtEndOfAutomations
import io.cortexkit.alfonso.bridge.automations.AutomationKey as AutomationKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.Began as BeganOfAutomations
import io.cortexkit.alfonso.bridge.automations.Below as BelowOfAutomations
import io.cortexkit.alfonso.bridge.automations.Beside as BesideOfAutomations
import io.cortexkit.alfonso.bridge.automations.CameFrom as CameFromOfAutomations
import io.cortexkit.alfonso.bridge.automations.Card as CardOfAutomations
import io.cortexkit.alfonso.bridge.automations.ComputerName as ComputerNameOfAutomations
import io.cortexkit.alfonso.bridge.automations.Decline as DeclineOfAutomations
import io.cortexkit.alfonso.bridge.automations.Details as DetailsOfAutomations
import io.cortexkit.alfonso.bridge.automations.DurationBound as DurationBoundOfAutomations
import io.cortexkit.alfonso.bridge.automations.DurationUnit as DurationUnitOfAutomations
import io.cortexkit.alfonso.bridge.automations.Empty as EmptyOfAutomations
import io.cortexkit.alfonso.bridge.automations.Facts as FactsOfAutomations
import io.cortexkit.alfonso.bridge.automations.Filter as FilterOfAutomations
import io.cortexkit.alfonso.bridge.automations.Fires as FiresOfAutomations
import io.cortexkit.alfonso.bridge.automations.FiresOn as FiresOnOfAutomations
import io.cortexkit.alfonso.bridge.automations.Full as FullOfAutomations
import io.cortexkit.alfonso.bridge.automations.Head as HeadOfAutomations
import io.cortexkit.alfonso.bridge.automations.Heading as HeadingOfAutomations
import io.cortexkit.alfonso.bridge.automations.Hold as HoldOfAutomations
import io.cortexkit.alfonso.bridge.automations.Install as InstallOfAutomations
import io.cortexkit.alfonso.bridge.automations.InstallState as InstallStateOfAutomations
import io.cortexkit.alfonso.bridge.automations.KeptBy as KeptByOfAutomations
import io.cortexkit.alfonso.bridge.automations.KeyNeeded as KeyNeededOfAutomations
import io.cortexkit.alfonso.bridge.automations.KindCard as KindCardOfAutomations
import io.cortexkit.alfonso.bridge.automations.KindHead as KindHeadOfAutomations
import io.cortexkit.alfonso.bridge.automations.LastRun as LastRunOfAutomations
import io.cortexkit.alfonso.bridge.automations.LastRuns as LastRunsOfAutomations
import io.cortexkit.alfonso.bridge.automations.Line as LineOfAutomations
import io.cortexkit.alfonso.bridge.automations.LineKey as LineKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.Links as LinksOfAutomations
import io.cortexkit.alfonso.bridge.automations.Maker as MakerOfAutomations
import io.cortexkit.alfonso.bridge.automations.Makers as MakersOfAutomations
import io.cortexkit.alfonso.bridge.automations.Mark as MarkOfAutomations
import io.cortexkit.alfonso.bridge.automations.Marks as MarksOfAutomations
import io.cortexkit.alfonso.bridge.automations.More as MoreOfAutomations
import io.cortexkit.alfonso.bridge.automations.Name as NameOfAutomations
import io.cortexkit.alfonso.bridge.automations.NamePart as NamePartOfAutomations
import io.cortexkit.alfonso.bridge.automations.Need as NeedOfAutomations
import io.cortexkit.alfonso.bridge.automations.Note as NoteOfAutomations
import io.cortexkit.alfonso.bridge.automations.Offer as OfferOfAutomations
import io.cortexkit.alfonso.bridge.automations.Outcome as OutcomeOfAutomations
import io.cortexkit.alfonso.bridge.automations.ParamKind as ParamKindOfAutomations
import io.cortexkit.alfonso.bridge.automations.PausedLink as PausedLinkOfAutomations
import io.cortexkit.alfonso.bridge.automations.PersonaName as PersonaNameOfAutomations
import io.cortexkit.alfonso.bridge.automations.Question as QuestionOfAutomations
import io.cortexkit.alfonso.bridge.automations.QuestionId as QuestionIdOfAutomations
import io.cortexkit.alfonso.bridge.automations.Reaches as ReachesOfAutomations
import io.cortexkit.alfonso.bridge.automations.Refusal as RefusalOfAutomations
import io.cortexkit.alfonso.bridge.automations.RemovedOn as RemovedOnOfAutomations
import io.cortexkit.alfonso.bridge.automations.Run as RunOfAutomations
import io.cortexkit.alfonso.bridge.automations.RunsInShort as RunsInShortOfAutomations
import io.cortexkit.alfonso.bridge.automations.Sheet as SheetOfAutomations
import io.cortexkit.alfonso.bridge.automations.Shows as ShowsOfAutomations
import io.cortexkit.alfonso.bridge.automations.Standing as StandingOfAutomations
import io.cortexkit.alfonso.bridge.automations.Tapped as TappedOfAutomations
import io.cortexkit.alfonso.bridge.automations.TemplateCard as TemplateCardOfAutomations
import io.cortexkit.alfonso.bridge.automations.TemplatePage as TemplatePageOfAutomations
import io.cortexkit.alfonso.bridge.automations.TheirWords as TheirWordsOfAutomations
import io.cortexkit.alfonso.bridge.automations.Update as UpdateOfAutomations
import io.cortexkit.alfonso.bridge.automations.View as ViewOfAutomations
import io.cortexkit.alfonso.bridge.automations.Weekday as WeekdayOfAutomations
import io.cortexkit.alfonso.bridge.flat.InAutomationsApproval as FlatInAutomationsApproval
import io.cortexkit.alfonso.bridge.flat.InAutomationsApprovalVariant as FlatInAutomationsApprovalVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsAsksFor as FlatInAutomationsAsksFor
import io.cortexkit.alfonso.bridge.flat.InAutomationsAtEnd as FlatInAutomationsAtEnd
import io.cortexkit.alfonso.bridge.flat.InAutomationsAtEndVariant as FlatInAutomationsAtEndVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsAutomationKey as FlatInAutomationsAutomationKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsBegan as FlatInAutomationsBegan
import io.cortexkit.alfonso.bridge.flat.InAutomationsBeganVariant as FlatInAutomationsBeganVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsBelow as FlatInAutomationsBelow
import io.cortexkit.alfonso.bridge.flat.InAutomationsBelowVariant as FlatInAutomationsBelowVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsBeside as FlatInAutomationsBeside
import io.cortexkit.alfonso.bridge.flat.InAutomationsCameFrom as FlatInAutomationsCameFrom
import io.cortexkit.alfonso.bridge.flat.InAutomationsCameFromVariant as FlatInAutomationsCameFromVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsCard as FlatInAutomationsCard
import io.cortexkit.alfonso.bridge.flat.InAutomationsComputerName as FlatInAutomationsComputerName
import io.cortexkit.alfonso.bridge.flat.InAutomationsDetails as FlatInAutomationsDetails
import io.cortexkit.alfonso.bridge.flat.InAutomationsDetailsVariant as FlatInAutomationsDetailsVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsDurationBound as FlatInAutomationsDurationBound
import io.cortexkit.alfonso.bridge.flat.InAutomationsEmpty as FlatInAutomationsEmpty
import io.cortexkit.alfonso.bridge.flat.InAutomationsEmptyVariant as FlatInAutomationsEmptyVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsFacts as FlatInAutomationsFacts
import io.cortexkit.alfonso.bridge.flat.InAutomationsFilter as FlatInAutomationsFilter
import io.cortexkit.alfonso.bridge.flat.InAutomationsFires as FlatInAutomationsFires
import io.cortexkit.alfonso.bridge.flat.InAutomationsFiresOn as FlatInAutomationsFiresOn
import io.cortexkit.alfonso.bridge.flat.InAutomationsFiresOnVariant as FlatInAutomationsFiresOnVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsFull as FlatInAutomationsFull
import io.cortexkit.alfonso.bridge.flat.InAutomationsHead as FlatInAutomationsHead
import io.cortexkit.alfonso.bridge.flat.InAutomationsHeadVariant as FlatInAutomationsHeadVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsHold as FlatInAutomationsHold
import io.cortexkit.alfonso.bridge.flat.InAutomationsInstall as FlatInAutomationsInstall
import io.cortexkit.alfonso.bridge.flat.InAutomationsInstallState as FlatInAutomationsInstallState
import io.cortexkit.alfonso.bridge.flat.InAutomationsInstallStateVariant as FlatInAutomationsInstallStateVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsKeptBy as FlatInAutomationsKeptBy
import io.cortexkit.alfonso.bridge.flat.InAutomationsKeptByVariant as FlatInAutomationsKeptByVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsKeyNeeded as FlatInAutomationsKeyNeeded
import io.cortexkit.alfonso.bridge.flat.InAutomationsKindCard as FlatInAutomationsKindCard
import io.cortexkit.alfonso.bridge.flat.InAutomationsKindHead as FlatInAutomationsKindHead
import io.cortexkit.alfonso.bridge.flat.InAutomationsLastRun as FlatInAutomationsLastRun
import io.cortexkit.alfonso.bridge.flat.InAutomationsLastRuns as FlatInAutomationsLastRuns
import io.cortexkit.alfonso.bridge.flat.InAutomationsLastRunsVariant as FlatInAutomationsLastRunsVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsLine as FlatInAutomationsLine
import io.cortexkit.alfonso.bridge.flat.InAutomationsLineKey as FlatInAutomationsLineKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsLineKeyVariant as FlatInAutomationsLineKeyVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsLinks as FlatInAutomationsLinks
import io.cortexkit.alfonso.bridge.flat.InAutomationsMaker as FlatInAutomationsMaker
import io.cortexkit.alfonso.bridge.flat.InAutomationsMakerVariant as FlatInAutomationsMakerVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsMakers as FlatInAutomationsMakers
import io.cortexkit.alfonso.bridge.flat.InAutomationsMakersVariant as FlatInAutomationsMakersVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsMark as FlatInAutomationsMark
import io.cortexkit.alfonso.bridge.flat.InAutomationsMarks as FlatInAutomationsMarks
import io.cortexkit.alfonso.bridge.flat.InAutomationsName as FlatInAutomationsName
import io.cortexkit.alfonso.bridge.flat.InAutomationsNamePart as FlatInAutomationsNamePart
import io.cortexkit.alfonso.bridge.flat.InAutomationsNamePartVariant as FlatInAutomationsNamePartVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsNote as FlatInAutomationsNote
import io.cortexkit.alfonso.bridge.flat.InAutomationsNoteVariant as FlatInAutomationsNoteVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsOffer as FlatInAutomationsOffer
import io.cortexkit.alfonso.bridge.flat.InAutomationsOutcome as FlatInAutomationsOutcome
import io.cortexkit.alfonso.bridge.flat.InAutomationsOutcomeVariant as FlatInAutomationsOutcomeVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsParamKind as FlatInAutomationsParamKind
import io.cortexkit.alfonso.bridge.flat.InAutomationsParamKindVariant as FlatInAutomationsParamKindVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsPausedLink as FlatInAutomationsPausedLink
import io.cortexkit.alfonso.bridge.flat.InAutomationsPersonaName as FlatInAutomationsPersonaName
import io.cortexkit.alfonso.bridge.flat.InAutomationsQuestion as FlatInAutomationsQuestion
import io.cortexkit.alfonso.bridge.flat.InAutomationsReaches as FlatInAutomationsReaches
import io.cortexkit.alfonso.bridge.flat.InAutomationsReachesVariant as FlatInAutomationsReachesVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsRefusal as FlatInAutomationsRefusal
import io.cortexkit.alfonso.bridge.flat.InAutomationsRefusalVariant as FlatInAutomationsRefusalVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsRemovedOn as FlatInAutomationsRemovedOn
import io.cortexkit.alfonso.bridge.flat.InAutomationsRun as FlatInAutomationsRun
import io.cortexkit.alfonso.bridge.flat.InAutomationsRunsInShort as FlatInAutomationsRunsInShort
import io.cortexkit.alfonso.bridge.flat.InAutomationsSheet as FlatInAutomationsSheet
import io.cortexkit.alfonso.bridge.flat.InAutomationsShows as FlatInAutomationsShows
import io.cortexkit.alfonso.bridge.flat.InAutomationsShowsVariant as FlatInAutomationsShowsVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsStanding as FlatInAutomationsStanding
import io.cortexkit.alfonso.bridge.flat.InAutomationsStandingVariant as FlatInAutomationsStandingVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsTapped as FlatInAutomationsTapped
import io.cortexkit.alfonso.bridge.flat.InAutomationsTappedVariant as FlatInAutomationsTappedVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsTemplateCard as FlatInAutomationsTemplateCard
import io.cortexkit.alfonso.bridge.flat.InAutomationsTemplatePage as FlatInAutomationsTemplatePage
import io.cortexkit.alfonso.bridge.flat.InAutomationsUpdate as FlatInAutomationsUpdate
import io.cortexkit.alfonso.bridge.flat.InAutomationsUpdateVariant as FlatInAutomationsUpdateVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsView as FlatInAutomationsView
import io.cortexkit.alfonso.bridge.flat.InAutomationsViewVariant as FlatInAutomationsViewVariant
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class AutomationsReader(private val all: DownReader) {
    private val inAutomationsAsksForKind = FlatInAutomationsParamKind()
    private val inAutomationsAtEndSaysSentence = FlatInSentencesSentence()
    private val inAutomationsBelowOursSentence = FlatInSentencesSentence()
    private val inAutomationsBesideEnd = FlatInAutomationsAtEnd()
    private val inAutomationsCameFromPersonaPersonaName = FlatInAutomationsPersonaName()
    private val inAutomationsCameFromTemplateBy = FlatInAutomationsMaker()
    private val inAutomationsCardComputer = FlatInAutomationsComputerName()
    private val inAutomationsCardHold = FlatInAutomationsHold()
    private val inAutomationsCardKey = FlatInAutomationsAutomationKey()
    private val inAutomationsCardLastRun = FlatInAutomationsLastRun()
    private val inAutomationsCardName = FlatInAutomationsName()
    private val inAutomationsCardOffer = FlatInAutomationsOffer()
    private val inAutomationsCardReaches = FlatInAutomationsReaches()
    private val inAutomationsCardStanding = FlatInAutomationsStanding()
    private val inAutomationsCardTapped = FlatInAutomationsTapped()
    private val inAutomationsCardUpdate = FlatInAutomationsUpdate()
    private val inAutomationsDetailsHereFull = FlatInAutomationsFull()
    private val inAutomationsEmptyNothingYetSentence = FlatInSentencesSentence()
    private val inAutomationsFactsEmpty = FlatInAutomationsEmpty()
    private val inAutomationsFactsHead = FlatInAutomationsHead()
    private val inAutomationsFactsNotes = FlatInAutomationsNote()
    private val inAutomationsFiresOn = FlatInAutomationsFiresOn()
    private val inAutomationsFullInstalls = FlatInAutomationsInstall()
    private val inAutomationsFullRuns = FlatInAutomationsRun()
    private val inAutomationsHeadAllLinks = FlatInAutomationsLinks()
    private val inAutomationsHeadKindKindHead = FlatInAutomationsKindHead()
    private val inAutomationsHeadPausedTitle = FlatInSentencesSentence()
    private val inAutomationsHeadRemovedTitle = FlatInSentencesSentence()
    private val inAutomationsHeadTemplateTemplatePage = FlatInAutomationsTemplatePage()
    private val inAutomationsHeadTemplatesTitle = FlatInSentencesSentence()
    private val inAutomationsInstallApproval = FlatInAutomationsApproval()
    private val inAutomationsInstallAskedBy = FlatInAutomationsMaker()
    private val inAutomationsInstallState = FlatInAutomationsInstallState()
    private val inAutomationsKeptByPersonaPersonaName = FlatInAutomationsPersonaName()
    private val inAutomationsKindCardBelow = FlatInAutomationsBelow()
    private val inAutomationsLastRunOutcome = FlatInAutomationsOutcome()
    private val inAutomationsLastRunsNeverSentence = FlatInSentencesSentence()
    private val inAutomationsLastRunsRanLabel = FlatInSentencesSentence()
    private val inAutomationsLastRunsRanResult = FlatInSentencesSentence()
    private val inAutomationsLineKey = FlatInAutomationsLineKey()
    private val inAutomationsLineKeyAutomationAutomation = FlatInAutomationsAutomationKey()
    private val inAutomationsLineKeyAutomationInNeedAutomation = FlatInAutomationsAutomationKey()
    private val inAutomationsLineShows = FlatInAutomationsShows()
    private val inAutomationsLinksCanSetUp = FlatInSentencesSentence()
    private val inAutomationsLinksPaused = FlatInAutomationsPausedLink()
    private val inAutomationsLinksRemoved = FlatInSentencesSentence()
    private val inAutomationsMakersPersonasList = FlatInAutomationsPersonaName()
    private val inAutomationsMarksDoes = FlatInAutomationsMark()
    private val inAutomationsMarksName = FlatInAutomationsMark()
    private val inAutomationsNameParts = FlatInAutomationsNamePart()
    private val inAutomationsNoteNoTemplatesComputer = FlatInAutomationsComputerName()
    private val inAutomationsNoteNotAllowedComputer = FlatInAutomationsComputerName()
    private val inAutomationsNoteNotAllowedWhy = FlatInAutomationsRefusal()
    private val inAutomationsNoteNotOfferedComputer = FlatInAutomationsComputerName()
    private val inAutomationsNoteNotYetReadComputer = FlatInAutomationsComputerName()
    private val inAutomationsNoteSilentComputer = FlatInAutomationsComputerName()
    private val inAutomationsNoteTemplatesUnreadableComputer = FlatInAutomationsComputerName()
    private val inAutomationsNoteUnreadableComputer = FlatInAutomationsComputerName()
    private val inAutomationsParamKindDurationDurationMax = FlatInAutomationsDurationBound()
    private val inAutomationsParamKindDurationDurationMin = FlatInAutomationsDurationBound()
    private val inAutomationsPausedLinkLabel = FlatInSentencesSentence()
    private val inAutomationsQuestionComputer = FlatInAutomationsComputerName()
    private val inAutomationsQuestionKey = FlatInAutomationsAutomationKey()
    private val inAutomationsQuestionName = FlatInAutomationsName()
    private val inAutomationsRemovedOnComputer = FlatInAutomationsComputerName()
    private val inAutomationsRunBegan = FlatInAutomationsBegan()
    private val inAutomationsRunOutcome = FlatInAutomationsOutcome()
    private val inAutomationsRunsInShortHeading = FlatInSentencesSentence()
    private val inAutomationsRunsInShortSays = FlatInAutomationsLastRuns()
    private val inAutomationsSheetAsking = FlatInAutomationsQuestion()
    private val inAutomationsSheetCameFrom = FlatInAutomationsCameFrom()
    private val inAutomationsSheetCard = FlatInAutomationsCard()
    private val inAutomationsSheetComputer = FlatInAutomationsComputerName()
    private val inAutomationsSheetDetails = FlatInAutomationsDetails()
    private val inAutomationsSheetFires = FlatInAutomationsFires()
    private val inAutomationsSheetKeptBy = FlatInAutomationsKeptBy()
    private val inAutomationsSheetKeys = FlatInAutomationsKeyNeeded()
    private val inAutomationsSheetRuns = FlatInAutomationsRunsInShort()
    private val inAutomationsShowsAutomationBeside = FlatInAutomationsBeside()
    private val inAutomationsShowsAutomationCard = FlatInAutomationsCard()
    private val inAutomationsShowsHeadingSentence = FlatInSentencesSentence()
    private val inAutomationsShowsKindKindCard = FlatInAutomationsKindCard()
    private val inAutomationsShowsRemovedRemovedOn = FlatInAutomationsRemovedOn()
    private val inAutomationsShowsTemplateMarks = FlatInAutomationsMarks()
    private val inAutomationsShowsTemplateTemplateCard = FlatInAutomationsTemplateCard()
    private val inAutomationsTappedRefusedRefusal = FlatInAutomationsRefusal()
    private val inAutomationsTemplateCardComputer = FlatInAutomationsComputerName()
    private val inAutomationsTemplateCardMakers = FlatInAutomationsMakers()
    private val inAutomationsTemplatePageAsksFor = FlatInAutomationsAsksFor()
    private val inAutomationsTemplatePageCard = FlatInAutomationsTemplateCard()
    private val inAutomationsViewAllFilter = FlatInAutomationsFilter()
    private val inAutomationsViewKindFilter = FlatInAutomationsFilter()
    private val inAutomationsViewPausedFilter = FlatInAutomationsFilter()

    fun inAutomationsView(from: FlatInAutomationsView): ViewOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsViewVariant.All -> ViewOfAutomations.All(
            search = from.search(),
            filter = inAutomationsFilter(from.filter(inAutomationsViewAllFilter)),
        )
        FlatInAutomationsViewVariant.Kind -> ViewOfAutomations.Kind(
            id = from.id(),
            filter = inAutomationsFilter(from.filter(inAutomationsViewKindFilter)),
        )
        FlatInAutomationsViewVariant.Paused -> ViewOfAutomations.Paused(
            filter = inAutomationsFilter(from.filter(inAutomationsViewPausedFilter)),
        )
        FlatInAutomationsViewVariant.Templates -> ViewOfAutomations.Templates(search = from.search())
        FlatInAutomationsViewVariant.Template -> ViewOfAutomations.Template(text = from.text())
        FlatInAutomationsViewVariant.Removed -> ViewOfAutomations.Removed
        else -> throw BadBytes("ViewOfAutomations $variant")
    }

    fun inAutomationsFilter(from: FlatInAutomationsFilter): FilterOfAutomations = FilterOfAutomations(
        fonsos = list(from.fonsosLength()) { FonsoId(from.fonsos(it)) },
        workspaces = list(from.workspacesLength()) { from.workspaces(it) },
    )

    fun inAutomationsLine(from: FlatInAutomationsLine): LineOfAutomations = LineOfAutomations(
        key = inAutomationsLineKey(from.key(inAutomationsLineKey)),
        shows = inAutomationsShows(from.shows(inAutomationsLineShows)),
    )

    fun inAutomationsLineKey(from: FlatInAutomationsLineKey): LineKeyOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsLineKeyVariant.Heading -> LineKeyOfAutomations.Heading(heading = inAutomationsHeading(from.heading()))
        FlatInAutomationsLineKeyVariant.Kind -> LineKeyOfAutomations.Kind(text = from.text())
        FlatInAutomationsLineKeyVariant.KindInNeed -> LineKeyOfAutomations.KindInNeed(id = from.id(), need = inAutomationsNeed(from.need()))
        FlatInAutomationsLineKeyVariant.Automation -> LineKeyOfAutomations.Automation(
            automation = inAutomationsAutomationKey(from.automation(inAutomationsLineKeyAutomationAutomation)),
        )
        FlatInAutomationsLineKeyVariant.AutomationInNeed -> LineKeyOfAutomations.AutomationInNeed(
            automation = inAutomationsAutomationKey(from.automation(inAutomationsLineKeyAutomationInNeedAutomation)),
        )
        FlatInAutomationsLineKeyVariant.Template -> LineKeyOfAutomations.Template(text = from.text())
        FlatInAutomationsLineKeyVariant.Computer -> LineKeyOfAutomations.Computer(computer = ComputerKey(from.computer()))
        else -> throw BadBytes("LineKeyOfAutomations $variant")
    }

    fun inAutomationsHeading(number: Int): HeadingOfAutomations = HeadingOfAutomations.entries[number]

    fun inAutomationsNeed(number: Int): NeedOfAutomations = NeedOfAutomations.entries[number]

    fun inAutomationsAutomationKey(from: FlatInAutomationsAutomationKey): AutomationKeyOfAutomations = AutomationKeyOfAutomations(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inAutomationsShows(from: FlatInAutomationsShows): ShowsOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsShowsVariant.Heading -> ShowsOfAutomations.Heading(
            sentence = all.sentences.inSentencesSentence(from.sentence(inAutomationsShowsHeadingSentence)),
        )
        FlatInAutomationsShowsVariant.Kind -> ShowsOfAutomations.Kind(
            kindCard = inAutomationsKindCard(from.kindCard(inAutomationsShowsKindKindCard)),
        )
        FlatInAutomationsShowsVariant.Automation -> ShowsOfAutomations.Automation(
            card = inAutomationsCard(from.card(inAutomationsShowsAutomationCard)),
            beside = inAutomationsBeside(from.beside(inAutomationsShowsAutomationBeside)),
        )
        FlatInAutomationsShowsVariant.Template -> ShowsOfAutomations.Template(
            templateCard = inAutomationsTemplateCard(from.templateCard(inAutomationsShowsTemplateTemplateCard)),
            marks = inAutomationsMarks(from.marks(inAutomationsShowsTemplateMarks)),
        )
        FlatInAutomationsShowsVariant.Removed -> ShowsOfAutomations.Removed(
            removedOn = inAutomationsRemovedOn(from.removedOn(inAutomationsShowsRemovedRemovedOn)),
        )
        else -> throw BadBytes("ShowsOfAutomations $variant")
    }

    fun inAutomationsKindCard(from: FlatInAutomationsKindCard): KindCardOfAutomations = KindCardOfAutomations(
        id = from.id(),
        title = TheirWordsOfAutomations(from.title()),
        icon = from.icon(),
        below = from.below(inAutomationsKindCardBelow)?.let { inAutomationsBelow(it) },
        count = if (from.hasCount()) from.count() else null,
        need = if (from.hasNeed()) inAutomationsNeed(from.need()) else null,
    )

    fun inAutomationsBelow(from: FlatInAutomationsBelow): BelowOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsBelowVariant.Theirs -> BelowOfAutomations.Theirs(theirWords = TheirWordsOfAutomations(from.theirWords()))
        FlatInAutomationsBelowVariant.Ours -> BelowOfAutomations.Ours(
            sentence = all.sentences.inSentencesSentence(from.sentence(inAutomationsBelowOursSentence)),
        )
        else -> throw BadBytes("BelowOfAutomations $variant")
    }

    fun inAutomationsCard(from: FlatInAutomationsCard, last: CardOfAutomations? = null): CardOfAutomations = CardOfAutomations(
        key = inAutomationsAutomationKey(from.key(inAutomationsCardKey)),
        computer = from.computer(inAutomationsCardComputer)?.let { inAutomationsComputerName(it) },
        name = inAutomationsName(from.name(inAutomationsCardName), last?.name),
        icon = from.icon(),
        does = from.does()?.let { TheirWordsOfAutomations(it) },
        words = if (from.wordsSame()) before(last).words else list(from.wordsLength()) { TheirWordsOfAutomations(from.words(it)) },
        reaches = inAutomationsReaches(from.reaches(inAutomationsCardReaches)),
        fonso = from.fonso()?.let { FonsoId(it) },
        installedBy = from.installedBy()?.let { FonsoId(it) },
        installerName = from.installerName(),
        standing = inAutomationsStanding(from.standing(inAutomationsCardStanding)),
        version = if (from.hasVersion()) from.version() else null,
        lastRun = from.lastRun(inAutomationsCardLastRun)?.let { inAutomationsLastRun(it) },
        update = from.update(inAutomationsCardUpdate)?.let { inAutomationsUpdate(it) },
        hold = from.hold(inAutomationsCardHold)?.let { inAutomationsHold(it) },
        offer = inAutomationsOffer(from.offer(inAutomationsCardOffer)),
        tapped = from.tapped(inAutomationsCardTapped)?.let { inAutomationsTapped(it) },
    )

    fun inAutomationsComputerName(from: FlatInAutomationsComputerName): ComputerNameOfAutomations = ComputerNameOfAutomations(
        key = ComputerKey(from.key()),
        name = from.name(),
        mark = from.mark(),
    )

    fun inAutomationsName(from: FlatInAutomationsName, last: NameOfAutomations? = null): NameOfAutomations = NameOfAutomations(
        parts = if (from.partsSame()) before(last).parts else list(from.partsLength()) { inAutomationsNamePart(from.parts(inAutomationsNameParts, it)) },
    )

    fun inAutomationsNamePart(from: FlatInAutomationsNamePart): NamePartOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsNamePartVariant.Text -> NamePartOfAutomations.Text(theirWords = TheirWordsOfAutomations(from.theirWords()))
        FlatInAutomationsNamePartVariant.At -> NamePartOfAutomations.At(at = from.at())
        else -> throw BadBytes("NamePartOfAutomations $variant")
    }

    fun inAutomationsReaches(from: FlatInAutomationsReaches): ReachesOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsReachesVariant.EveryFonso -> ReachesOfAutomations.EveryFonso
        FlatInAutomationsReachesVariant.Fonso -> ReachesOfAutomations.Fonso(fonso = FonsoId(from.fonso()))
        FlatInAutomationsReachesVariant.Workspace -> ReachesOfAutomations.Workspace(
            id = from.id(),
            name = from.name()?.let { TheirWordsOfAutomations(it) },
        )
        FlatInAutomationsReachesVariant.Nobody -> ReachesOfAutomations.Nobody
        FlatInAutomationsReachesVariant.Unknown -> ReachesOfAutomations.Unknown
        else -> throw BadBytes("ReachesOfAutomations $variant")
    }

    fun inAutomationsStanding(from: FlatInAutomationsStanding): StandingOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsStandingVariant.Removed -> StandingOfAutomations.Removed
        FlatInAutomationsStandingVariant.TurnedOff -> StandingOfAutomations.TurnedOff(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInAutomationsStandingVariant.Paused -> StandingOfAutomations.Paused(by = from.by()?.let { FonsoId(it) })
        FlatInAutomationsStandingVariant.WaitsAfterMove -> StandingOfAutomations.WaitsAfterMove
        FlatInAutomationsStandingVariant.AfterMove -> StandingOfAutomations.AfterMove(says = TheirWordsOfAutomations(from.says()))
        FlatInAutomationsStandingVariant.NotInstalled -> StandingOfAutomations.NotInstalled(decline = inAutomationsDecline(from.decline()))
        FlatInAutomationsStandingVariant.WaitsForKey -> StandingOfAutomations.WaitsForKey
        FlatInAutomationsStandingVariant.WaitsForApproval -> StandingOfAutomations.WaitsForApproval
        FlatInAutomationsStandingVariant.LastRunFailed -> StandingOfAutomations.LastRunFailed
        FlatInAutomationsStandingVariant.Waiting -> StandingOfAutomations.Waiting
        FlatInAutomationsStandingVariant.Running -> StandingOfAutomations.Running
        FlatInAutomationsStandingVariant.NeedsReconciling -> StandingOfAutomations.NeedsReconciling
        FlatInAutomationsStandingVariant.Other -> StandingOfAutomations.Other(word = from.word())
        else -> throw BadBytes("StandingOfAutomations $variant")
    }

    fun inAutomationsDecline(number: Int): DeclineOfAutomations = DeclineOfAutomations.entries[number]

    fun inAutomationsLastRun(from: FlatInAutomationsLastRun): LastRunOfAutomations = LastRunOfAutomations(
        at = from.at(),
        outcome = inAutomationsOutcome(from.outcome(inAutomationsLastRunOutcome)),
    )

    fun inAutomationsOutcome(from: FlatInAutomationsOutcome): OutcomeOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsOutcomeVariant.Succeeded -> OutcomeOfAutomations.Succeeded
        FlatInAutomationsOutcomeVariant.Failed -> OutcomeOfAutomations.Failed
        FlatInAutomationsOutcomeVariant.Cancelled -> OutcomeOfAutomations.Cancelled
        FlatInAutomationsOutcomeVariant.NeedsReconciling -> OutcomeOfAutomations.NeedsReconciling
        FlatInAutomationsOutcomeVariant.Pending -> OutcomeOfAutomations.Pending
        FlatInAutomationsOutcomeVariant.Other -> OutcomeOfAutomations.Other(word = from.word())
        else -> throw BadBytes("OutcomeOfAutomations $variant")
    }

    fun inAutomationsUpdate(from: FlatInAutomationsUpdate): UpdateOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsUpdateVariant.WaitsForKey -> UpdateOfAutomations.WaitsForKey(version = from.version())
        FlatInAutomationsUpdateVariant.WaitsForApproval -> UpdateOfAutomations.WaitsForApproval(version = from.version())
        FlatInAutomationsUpdateVariant.NeedsKey -> UpdateOfAutomations.NeedsKey(version = from.version())
        FlatInAutomationsUpdateVariant.NotAsked -> UpdateOfAutomations.NotAsked(version = from.version())
        FlatInAutomationsUpdateVariant.NotInstalled -> UpdateOfAutomations.NotInstalled(decline = inAutomationsDecline(from.decline()))
        else -> throw BadBytes("UpdateOfAutomations $variant")
    }

    fun inAutomationsHold(from: FlatInAutomationsHold): HoldOfAutomations = HoldOfAutomations(
        waitsForComputer = from.waitsForComputer(),
        since = if (from.hasSince()) from.since() else null,
    )

    fun inAutomationsOffer(from: FlatInAutomationsOffer): OfferOfAutomations = OfferOfAutomations(
        pause = from.pause(),
        resume = from.resume(),
        uninstall = from.uninstall(),
    )

    fun inAutomationsTapped(from: FlatInAutomationsTapped): TappedOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsTappedVariant.UnderWay -> TappedOfAutomations.UnderWay(action = inAutomationsAction(from.action()))
        FlatInAutomationsTappedVariant.NotKnown -> TappedOfAutomations.NotKnown(action = inAutomationsAction(from.action()))
        FlatInAutomationsTappedVariant.NotReached -> TappedOfAutomations.NotReached(action = inAutomationsAction(from.action()))
        FlatInAutomationsTappedVariant.Refused -> TappedOfAutomations.Refused(
            action = inAutomationsAction(from.action()),
            refusal = inAutomationsRefusal(from.refusal(inAutomationsTappedRefusedRefusal)),
        )
        else -> throw BadBytes("TappedOfAutomations $variant")
    }

    fun inAutomationsAction(number: Int): ActionOfAutomations = ActionOfAutomations.entries[number]

    fun inAutomationsRefusal(from: FlatInAutomationsRefusal): RefusalOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsRefusalVariant.ManagedByCore -> RefusalOfAutomations.ManagedByCore
        FlatInAutomationsRefusalVariant.PersonaOff -> RefusalOfAutomations.PersonaOff
        FlatInAutomationsRefusalVariant.FonsoRetired -> RefusalOfAutomations.FonsoRetired
        FlatInAutomationsRefusalVariant.Removed -> RefusalOfAutomations.Removed
        FlatInAutomationsRefusalVariant.NotFound -> RefusalOfAutomations.NotFound
        FlatInAutomationsRefusalVariant.NotPermitted -> RefusalOfAutomations.NotPermitted
        FlatInAutomationsRefusalVariant.NotConfirmed -> RefusalOfAutomations.NotConfirmed
        FlatInAutomationsRefusalVariant.Other -> RefusalOfAutomations.Other(code = from.code())
        else -> throw BadBytes("RefusalOfAutomations $variant")
    }

    fun inAutomationsBeside(from: FlatInAutomationsBeside): BesideOfAutomations = BesideOfAutomations(
        need = if (from.hasNeed()) inAutomationsNeed(from.need()) else null,
        below = from.below()?.let { TheirWordsOfAutomations(it) },
        end = from.end(inAutomationsBesideEnd)?.let { inAutomationsAtEnd(it) },
    )

    fun inAutomationsAtEnd(from: FlatInAutomationsAtEnd): AtEndOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsAtEndVariant.Ran -> AtEndOfAutomations.Ran(at = from.at())
        FlatInAutomationsAtEndVariant.Says -> AtEndOfAutomations.Says(
            sentence = all.sentences.inSentencesSentence(from.sentence(inAutomationsAtEndSaysSentence)),
        )
        else -> throw BadBytes("AtEndOfAutomations $variant")
    }

    fun inAutomationsTemplateCard(from: FlatInAutomationsTemplateCard, last: TemplateCardOfAutomations? = null): TemplateCardOfAutomations = TemplateCardOfAutomations(
        key = from.key(),
        title = TheirWordsOfAutomations(from.title()),
        icon = from.icon(),
        does = from.does()?.let { TheirWordsOfAutomations(it) },
        makers = inAutomationsMakers(from.makers(inAutomationsTemplateCardMakers), last?.makers),
        made = from.made(),
        version = if (from.hasVersion()) from.version() else null,
        computer = from.computer(inAutomationsTemplateCardComputer)?.let { inAutomationsComputerName(it) },
    )

    fun inAutomationsMakers(from: FlatInAutomationsMakers, last: MakersOfAutomations? = null): MakersOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsMakersVariant.EveryFonso -> MakersOfAutomations.EveryFonso
        FlatInAutomationsMakersVariant.Personas -> MakersOfAutomations.Personas(
            list = if (from.listSame()) before((last as? MakersOfAutomations.Personas)).list else list(from.listLength()) { inAutomationsPersonaName(from.list(inAutomationsMakersPersonasList, it)) },
        )
        FlatInAutomationsMakersVariant.NoFonso -> MakersOfAutomations.NoFonso
        else -> throw BadBytes("MakersOfAutomations $variant")
    }

    fun inAutomationsPersonaName(from: FlatInAutomationsPersonaName): PersonaNameOfAutomations = PersonaNameOfAutomations(
        id = from.id(),
        title = from.title()?.let { TheirWordsOfAutomations(it) },
    )

    fun inAutomationsMarks(from: FlatInAutomationsMarks): MarksOfAutomations = MarksOfAutomations(
        name = list(from.nameLength()) { inAutomationsMark(from.name(inAutomationsMarksName, it)) },
        does = list(from.doesLength()) { inAutomationsMark(from.does(inAutomationsMarksDoes, it)) },
    )

    fun inAutomationsMark(from: FlatInAutomationsMark): MarkOfAutomations = MarkOfAutomations(
        from = from.from(),
        to = from.to(),
    )

    fun inAutomationsRemovedOn(from: FlatInAutomationsRemovedOn): RemovedOnOfAutomations = RemovedOnOfAutomations(
        computer = inAutomationsComputerName(from.computer(inAutomationsRemovedOnComputer)),
        total = if (from.hasTotal()) from.total() else null,
        here = from.here(),
        more = inAutomationsMore(from.more()),
    )

    fun inAutomationsMore(number: Int): MoreOfAutomations = MoreOfAutomations.entries[number]

    fun inAutomationsFacts(from: FlatInAutomationsFacts, last: FactsOfAutomations? = null): FactsOfAutomations = FactsOfAutomations(
        head = inAutomationsHead(from.head(inAutomationsFactsHead), last?.head),
        checkedAt = if (from.hasCheckedAt()) from.checkedAt() else null,
        notes = if (from.notesSame()) before(last).notes else list(from.notesLength()) { inAutomationsNote(from.notes(inAutomationsFactsNotes, it)) },
        empty = from.empty(inAutomationsFactsEmpty)?.let { inAutomationsEmpty(it) },
    )

    fun inAutomationsHead(from: FlatInAutomationsHead, last: HeadOfAutomations? = null): HeadOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsHeadVariant.All -> HeadOfAutomations.All(
            links = from.links(inAutomationsHeadAllLinks)?.let { inAutomationsLinks(it) },
        )
        FlatInAutomationsHeadVariant.Kind -> HeadOfAutomations.Kind(
            kindHead = from.kindHead(inAutomationsHeadKindKindHead)?.let { inAutomationsKindHead(it) },
        )
        FlatInAutomationsHeadVariant.Paused -> HeadOfAutomations.Paused(
            title = all.sentences.inSentencesSentence(from.title(inAutomationsHeadPausedTitle)),
        )
        FlatInAutomationsHeadVariant.Templates -> HeadOfAutomations.Templates(
            title = all.sentences.inSentencesSentence(from.title(inAutomationsHeadTemplatesTitle)),
        )
        FlatInAutomationsHeadVariant.Template -> HeadOfAutomations.Template(
            templatePage = if (from.templatePageSame()) before((last as? HeadOfAutomations.Template)).templatePage else from.templatePage(inAutomationsHeadTemplateTemplatePage)?.let { inAutomationsTemplatePage(it, (last as? HeadOfAutomations.Template)?.templatePage) },
        )
        FlatInAutomationsHeadVariant.Removed -> HeadOfAutomations.Removed(
            title = all.sentences.inSentencesSentence(from.title(inAutomationsHeadRemovedTitle)),
        )
        else -> throw BadBytes("HeadOfAutomations $variant")
    }

    fun inAutomationsLinks(from: FlatInAutomationsLinks): LinksOfAutomations = LinksOfAutomations(
        paused = from.paused(inAutomationsLinksPaused)?.let { inAutomationsPausedLink(it) },
        removed = from.removed(inAutomationsLinksRemoved)?.let { all.sentences.inSentencesSentence(it) },
        canSetUp = all.sentences.inSentencesSentence(from.canSetUp(inAutomationsLinksCanSetUp)),
    )

    fun inAutomationsPausedLink(from: FlatInAutomationsPausedLink): PausedLinkOfAutomations = PausedLinkOfAutomations(
        label = all.sentences.inSentencesSentence(from.label(inAutomationsPausedLinkLabel)),
        count = from.count(),
    )

    fun inAutomationsKindHead(from: FlatInAutomationsKindHead): KindHeadOfAutomations = KindHeadOfAutomations(
        title = TheirWordsOfAutomations(from.title()),
        does = from.does()?.let { TheirWordsOfAutomations(it) },
        isWhole = from.isWhole(),
    )

    fun inAutomationsTemplatePage(from: FlatInAutomationsTemplatePage, last: TemplatePageOfAutomations? = null): TemplatePageOfAutomations = TemplatePageOfAutomations(
        card = if (from.cardSame()) before(last).card else inAutomationsTemplateCard(from.card(inAutomationsTemplatePageCard), last?.card),
        asksFor = if (from.asksForSame()) before(last).asksFor else list(from.asksForLength()) { inAutomationsAsksFor(from.asksFor(inAutomationsTemplatePageAsksFor, it)) },
        kind = from.kind(),
    )

    fun inAutomationsAsksFor(from: FlatInAutomationsAsksFor): AsksForOfAutomations = AsksForOfAutomations(
        title = TheirWordsOfAutomations(from.title()),
        kind = inAutomationsParamKind(from.kind(inAutomationsAsksForKind)),
        required = from.required(),
    )

    fun inAutomationsParamKind(from: FlatInAutomationsParamKind): ParamKindOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsParamKindVariant.Choice -> ParamKindOfAutomations.Choice(
            list = list(from.listLength()) { TheirWordsOfAutomations(from.list(it)) },
        )
        FlatInAutomationsParamKindVariant.Number -> ParamKindOfAutomations.Number(
            min = if (from.hasMin()) from.min() else null,
            max = if (from.hasMax()) from.max() else null,
        )
        FlatInAutomationsParamKindVariant.Moment -> ParamKindOfAutomations.Moment(within = if (from.hasWithin()) from.within() else null)
        FlatInAutomationsParamKindVariant.Duration -> ParamKindOfAutomations.Duration(
            min = inAutomationsDurationBound(from.durationMin(inAutomationsParamKindDurationDurationMin)),
            max = inAutomationsDurationBound(from.durationMax(inAutomationsParamKindDurationDurationMax)),
        )
        FlatInAutomationsParamKindVariant.Other -> ParamKindOfAutomations.Other(word = from.word())
        else -> throw BadBytes("ParamKindOfAutomations $variant")
    }

    fun inAutomationsDurationBound(from: FlatInAutomationsDurationBound): DurationBoundOfAutomations = DurationBoundOfAutomations(
        count = from.count(),
        unit = inAutomationsDurationUnit(from.unit()),
    )

    fun inAutomationsDurationUnit(number: Int): DurationUnitOfAutomations = DurationUnitOfAutomations.entries[number]

    fun inAutomationsNote(from: FlatInAutomationsNote): NoteOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsNoteVariant.NotYetRead -> NoteOfAutomations.NotYetRead(
            computer = inAutomationsComputerName(from.computer(inAutomationsNoteNotYetReadComputer)),
        )
        FlatInAutomationsNoteVariant.Silent -> NoteOfAutomations.Silent(
            computer = inAutomationsComputerName(from.computer(inAutomationsNoteSilentComputer)),
            since = if (from.hasSince()) from.since() else null,
        )
        FlatInAutomationsNoteVariant.NotAllowed -> NoteOfAutomations.NotAllowed(
            computer = inAutomationsComputerName(from.computer(inAutomationsNoteNotAllowedComputer)),
            why = inAutomationsRefusal(from.why(inAutomationsNoteNotAllowedWhy)),
        )
        FlatInAutomationsNoteVariant.NotOffered -> NoteOfAutomations.NotOffered(
            computer = inAutomationsComputerName(from.computer(inAutomationsNoteNotOfferedComputer)),
        )
        FlatInAutomationsNoteVariant.Unreadable -> NoteOfAutomations.Unreadable(
            computer = inAutomationsComputerName(from.computer(inAutomationsNoteUnreadableComputer)),
            count = from.count(),
        )
        FlatInAutomationsNoteVariant.NoTemplates -> NoteOfAutomations.NoTemplates(
            computer = inAutomationsComputerName(from.computer(inAutomationsNoteNoTemplatesComputer)),
        )
        FlatInAutomationsNoteVariant.TemplatesUnreadable -> NoteOfAutomations.TemplatesUnreadable(
            computer = inAutomationsComputerName(from.computer(inAutomationsNoteTemplatesUnreadableComputer)),
            count = from.count(),
        )
        else -> throw BadBytes("NoteOfAutomations $variant")
    }

    fun inAutomationsEmpty(from: FlatInAutomationsEmpty): EmptyOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsEmptyVariant.Reading -> EmptyOfAutomations.Reading
        FlatInAutomationsEmptyVariant.Nothing -> EmptyOfAutomations.Nothing
        FlatInAutomationsEmptyVariant.NothingYet -> EmptyOfAutomations.NothingYet(
            sentence = all.sentences.inSentencesSentence(from.sentence(inAutomationsEmptyNothingYetSentence)),
        )
        FlatInAutomationsEmptyVariant.NoHits -> EmptyOfAutomations.NoHits
        FlatInAutomationsEmptyVariant.Hidden -> EmptyOfAutomations.Hidden
        FlatInAutomationsEmptyVariant.NotKnown -> EmptyOfAutomations.NotKnown
        else -> throw BadBytes("EmptyOfAutomations $variant")
    }

    fun inAutomationsSheet(from: FlatInAutomationsSheet, last: SheetOfAutomations? = null): SheetOfAutomations = SheetOfAutomations(
        card = if (from.cardSame()) before(last).card else inAutomationsCard(from.card(inAutomationsSheetCard), last?.card),
        computer = inAutomationsComputerName(from.computer(inAutomationsSheetComputer)),
        cameFrom = inAutomationsCameFrom(from.cameFrom(inAutomationsSheetCameFrom)),
        fires = inAutomationsFires(from.fires(inAutomationsSheetFires)),
        endsWithFirstMatch = from.endsWithFirstMatch(),
        endsAt = if (from.hasEndsAt()) from.endsAt() else null,
        keys = if (from.keysSame()) before(last).keys else list(from.keysLength()) { inAutomationsKeyNeeded(from.keys(inAutomationsSheetKeys, it)) },
        runs = from.runs(inAutomationsSheetRuns)?.let { inAutomationsRunsInShort(it) },
        keptBy = from.keptBy(inAutomationsSheetKeptBy)?.let { inAutomationsKeptBy(it) },
        details = inAutomationsDetails(from.details(inAutomationsSheetDetails), last?.details),
        asking = from.asking(inAutomationsSheetAsking)?.let { inAutomationsQuestion(it, last?.asking) },
    )

    fun inAutomationsCameFrom(from: FlatInAutomationsCameFrom): CameFromOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsCameFromVariant.Persona -> CameFromOfAutomations.Persona(
            personaName = inAutomationsPersonaName(from.personaName(inAutomationsCameFromPersonaPersonaName)),
        )
        FlatInAutomationsCameFromVariant.Template -> CameFromOfAutomations.Template(
            name = from.name(),
            title = from.title()?.let { TheirWordsOfAutomations(it) },
            by = from.by(inAutomationsCameFromTemplateBy)?.let { inAutomationsMaker(it) },
        )
        FlatInAutomationsCameFromVariant.Installed -> CameFromOfAutomations.Installed(
            by = FonsoId(from.installedBy()),
            approvedAt = if (from.hasApprovedAt()) from.approvedAt() else null,
        )
        FlatInAutomationsCameFromVariant.NotKnown -> CameFromOfAutomations.NotKnown
        else -> throw BadBytes("CameFromOfAutomations $variant")
    }

    fun inAutomationsMaker(from: FlatInAutomationsMaker): MakerOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsMakerVariant.You -> MakerOfAutomations.You
        FlatInAutomationsMakerVariant.Fonso -> MakerOfAutomations.Fonso(fonso = FonsoId(from.fonso()))
        else -> throw BadBytes("MakerOfAutomations $variant")
    }

    fun inAutomationsFires(from: FlatInAutomationsFires): FiresOfAutomations = FiresOfAutomations(
        on = inAutomationsFiresOn(from.on(inAutomationsFiresOn)),
        line = from.line()?.let { TheirWordsOfAutomations(it) },
    )

    fun inAutomationsFiresOn(from: FlatInAutomationsFiresOn): FiresOnOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsFiresOnVariant.Once -> FiresOnOfAutomations.Once(at = from.at())
        FlatInAutomationsFiresOnVariant.Daily -> FiresOnOfAutomations.Daily(
            onWeekdays = from.onWeekdays(),
            hour = from.hour(),
            minute = from.minute(),
            zone = from.zone(),
        )
        FlatInAutomationsFiresOnVariant.Weekly -> FiresOnOfAutomations.Weekly(
            day = inAutomationsWeekday(from.day()),
            hour = from.hour(),
            minute = from.minute(),
            zone = from.zone(),
        )
        FlatInAutomationsFiresOnVariant.Every -> FiresOnOfAutomations.Every(seconds = from.seconds())
        FlatInAutomationsFiresOnVariant.Event -> FiresOnOfAutomations.Event(module = from.module(), name = from.name())
        FlatInAutomationsFiresOnVariant.AsItSays -> FiresOnOfAutomations.AsItSays
        else -> throw BadBytes("FiresOnOfAutomations $variant")
    }

    fun inAutomationsWeekday(number: Int): WeekdayOfAutomations = WeekdayOfAutomations.entries[number]

    fun inAutomationsKeyNeeded(from: FlatInAutomationsKeyNeeded): KeyNeededOfAutomations = KeyNeededOfAutomations(
        provider = from.provider(),
        connection = TheirWordsOfAutomations(from.connection()),
        until = if (from.hasUntil()) from.until() else null,
    )

    fun inAutomationsRunsInShort(from: FlatInAutomationsRunsInShort): RunsInShortOfAutomations = RunsInShortOfAutomations(
        heading = all.sentences.inSentencesSentence(from.heading(inAutomationsRunsInShortHeading)),
        says = inAutomationsLastRuns(from.says(inAutomationsRunsInShortSays)),
    )

    fun inAutomationsLastRuns(from: FlatInAutomationsLastRuns): LastRunsOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsLastRunsVariant.Never -> LastRunsOfAutomations.Never(
            sentence = all.sentences.inSentencesSentence(from.sentence(inAutomationsLastRunsNeverSentence)),
        )
        FlatInAutomationsLastRunsVariant.Ran -> LastRunsOfAutomations.Ran(
            label = all.sentences.inSentencesSentence(from.label(inAutomationsLastRunsRanLabel)),
            result = all.sentences.inSentencesSentence(from.result(inAutomationsLastRunsRanResult)),
            hasFailed = from.hasFailed(),
            lastFailure = if (from.hasLastFailure()) from.lastFailure() else null,
        )
        else -> throw BadBytes("LastRunsOfAutomations $variant")
    }

    fun inAutomationsKeptBy(from: FlatInAutomationsKeptBy): KeptByOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsKeptByVariant.Persona -> KeptByOfAutomations.Persona(
            personaName = inAutomationsPersonaName(from.personaName(inAutomationsKeptByPersonaPersonaName)),
        )
        FlatInAutomationsKeptByVariant.Module -> KeptByOfAutomations.Module(text = from.text())
        FlatInAutomationsKeptByVariant.Other -> KeptByOfAutomations.Other
        else -> throw BadBytes("KeptByOfAutomations $variant")
    }

    fun inAutomationsDetails(from: FlatInAutomationsDetails, last: DetailsOfAutomations? = null): DetailsOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsDetailsVariant.Reading -> DetailsOfAutomations.Reading
        FlatInAutomationsDetailsVariant.NotRead -> DetailsOfAutomations.NotRead
        FlatInAutomationsDetailsVariant.NotYet -> DetailsOfAutomations.NotYet
        FlatInAutomationsDetailsVariant.Gone -> DetailsOfAutomations.Gone
        FlatInAutomationsDetailsVariant.Here -> DetailsOfAutomations.Here(
            full = if (from.fullSame()) before((last as? DetailsOfAutomations.Here)).full else inAutomationsFull(from.full(inAutomationsDetailsHereFull), (last as? DetailsOfAutomations.Here)?.full),
        )
        else -> throw BadBytes("DetailsOfAutomations $variant")
    }

    fun inAutomationsFull(from: FlatInAutomationsFull, last: FullOfAutomations? = null): FullOfAutomations = FullOfAutomations(
        changes = from.changes()?.let { TheirWordsOfAutomations(it) },
        explanation = from.explanation()?.let { TheirWordsOfAutomations(it) },
        runs = if (from.runsSame()) before(last).runs else list(from.runsLength()) { inAutomationsRun(from.runs(inAutomationsFullRuns, it)) },
        installs = if (from.installsSame()) before(last).installs else list(from.installsLength()) { inAutomationsInstall(from.installs(inAutomationsFullInstalls, it)) },
        unreadable = from.unreadable(),
        manifest = from.manifest()?.let { TheirWordsOfAutomations(it) },
    )

    fun inAutomationsRun(from: FlatInAutomationsRun): RunOfAutomations = RunOfAutomations(
        id = from.id(),
        began = inAutomationsBegan(from.began(inAutomationsRunBegan)),
        at = if (from.hasAt()) from.at() else null,
        endedAt = if (from.hasEndedAt()) from.endedAt() else null,
        outcome = from.outcome(inAutomationsRunOutcome)?.let { inAutomationsOutcome(it) },
        error = from.error()?.let { TheirWordsOfAutomations(it) },
    )

    fun inAutomationsBegan(from: FlatInAutomationsBegan): BeganOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsBeganVariant.Schedule -> BeganOfAutomations.Schedule
        FlatInAutomationsBeganVariant.ByHand -> BeganOfAutomations.ByHand
        FlatInAutomationsBeganVariant.Event -> BeganOfAutomations.Event(theirWords = TheirWordsOfAutomations(from.theirWords()))
        FlatInAutomationsBeganVariant.NotKnown -> BeganOfAutomations.NotKnown
        else -> throw BadBytes("BeganOfAutomations $variant")
    }

    fun inAutomationsInstall(from: FlatInAutomationsInstall): InstallOfAutomations = InstallOfAutomations(
        version = from.version(),
        askedBy = from.askedBy(inAutomationsInstallAskedBy)?.let { inAutomationsMaker(it) },
        askedAt = if (from.hasAskedAt()) from.askedAt() else null,
        approval = from.approval(inAutomationsInstallApproval)?.let { inAutomationsApproval(it) },
        state = inAutomationsInstallState(from.state(inAutomationsInstallState)),
        decidedAt = if (from.hasDecidedAt()) from.decidedAt() else null,
    )

    fun inAutomationsApproval(from: FlatInAutomationsApproval): ApprovalOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsApprovalVariant.Card -> ApprovalOfAutomations.Card
        FlatInAutomationsApprovalVariant.EarlierCard -> ApprovalOfAutomations.EarlierCard(from = if (from.hasFrom()) from.from() else null)
        FlatInAutomationsApprovalVariant.Rule -> ApprovalOfAutomations.Rule(theirWords = from.theirWords()?.let { TheirWordsOfAutomations(it) })
        FlatInAutomationsApprovalVariant.Other -> ApprovalOfAutomations.Other
        else -> throw BadBytes("ApprovalOfAutomations $variant")
    }

    fun inAutomationsInstallState(from: FlatInAutomationsInstallState): InstallStateOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsInstallStateVariant.Pending -> InstallStateOfAutomations.Pending
        FlatInAutomationsInstallStateVariant.Approved -> InstallStateOfAutomations.Approved
        FlatInAutomationsInstallStateVariant.Declined -> InstallStateOfAutomations.Declined
        FlatInAutomationsInstallStateVariant.NotInstalled -> InstallStateOfAutomations.NotInstalled(decline = inAutomationsDecline(from.decline()))
        FlatInAutomationsInstallStateVariant.Expired -> InstallStateOfAutomations.Expired
        FlatInAutomationsInstallStateVariant.Rejected -> InstallStateOfAutomations.Rejected
        FlatInAutomationsInstallStateVariant.Stale -> InstallStateOfAutomations.Stale
        FlatInAutomationsInstallStateVariant.Other -> InstallStateOfAutomations.Other(word = from.word())
        else -> throw BadBytes("InstallStateOfAutomations $variant")
    }

    fun inAutomationsQuestion(from: FlatInAutomationsQuestion, last: QuestionOfAutomations? = null): QuestionOfAutomations = QuestionOfAutomations(
        id = QuestionIdOfAutomations(from.id()),
        key = inAutomationsAutomationKey(from.key(inAutomationsQuestionKey)),
        name = inAutomationsName(from.name(inAutomationsQuestionName), last?.name),
        computer = inAutomationsComputerName(from.computer(inAutomationsQuestionComputer)),
        forEveryFonso = from.forEveryFonso(),
    )
}
