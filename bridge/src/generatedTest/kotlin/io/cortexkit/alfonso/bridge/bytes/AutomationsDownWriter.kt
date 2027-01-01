// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.automations.Details as DetailsOfAutomations
import io.cortexkit.alfonso.bridge.automations.DurationBound as DurationBoundOfAutomations
import io.cortexkit.alfonso.bridge.automations.Empty as EmptyOfAutomations
import io.cortexkit.alfonso.bridge.automations.Facts as FactsOfAutomations
import io.cortexkit.alfonso.bridge.automations.Filter as FilterOfAutomations
import io.cortexkit.alfonso.bridge.automations.Fires as FiresOfAutomations
import io.cortexkit.alfonso.bridge.automations.FiresOn as FiresOnOfAutomations
import io.cortexkit.alfonso.bridge.automations.Full as FullOfAutomations
import io.cortexkit.alfonso.bridge.automations.Head as HeadOfAutomations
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
import io.cortexkit.alfonso.bridge.automations.Name as NameOfAutomations
import io.cortexkit.alfonso.bridge.automations.NamePart as NamePartOfAutomations
import io.cortexkit.alfonso.bridge.automations.Note as NoteOfAutomations
import io.cortexkit.alfonso.bridge.automations.Offer as OfferOfAutomations
import io.cortexkit.alfonso.bridge.automations.Outcome as OutcomeOfAutomations
import io.cortexkit.alfonso.bridge.automations.ParamKind as ParamKindOfAutomations
import io.cortexkit.alfonso.bridge.automations.PausedLink as PausedLinkOfAutomations
import io.cortexkit.alfonso.bridge.automations.PersonaName as PersonaNameOfAutomations
import io.cortexkit.alfonso.bridge.automations.Question as QuestionOfAutomations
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
import io.cortexkit.alfonso.bridge.automations.Update as UpdateOfAutomations
import io.cortexkit.alfonso.bridge.automations.View as ViewOfAutomations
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

/** Each function puts one value into the buffer and returns its place there. */
internal class AutomationsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inAutomationsView(from: ViewOfAutomations): Int = when (from) {
        is ViewOfAutomations.All -> {
            val search = text(from.search)
            val filter = inAutomationsFilter(from.filter)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.All)
            FlatInAutomationsView.addSearch(to, search)
            FlatInAutomationsView.addFilter(to, filter)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Kind -> {
            val id = text(from.id)
            val filter = inAutomationsFilter(from.filter)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Kind)
            FlatInAutomationsView.addId(to, id)
            FlatInAutomationsView.addFilter(to, filter)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Paused -> {
            val filter = inAutomationsFilter(from.filter)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Paused)
            FlatInAutomationsView.addFilter(to, filter)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Templates -> {
            val search = text(from.search)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Templates)
            FlatInAutomationsView.addSearch(to, search)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Template -> {
            val text = text(from.text)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Template)
            FlatInAutomationsView.addText(to, text)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        ViewOfAutomations.Removed -> {
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Removed)
            FlatInAutomationsView.endInAutomationsView(to)
        }
    }

    fun inAutomationsFilter(from: FilterOfAutomations): Int {
        val fonsos = places(from.fonsos) { text(it.text) }
        val workspaces = places(from.workspaces) { text(it) }
        FlatInAutomationsFilter.startInAutomationsFilter(to)
        FlatInAutomationsFilter.addFonsos(to, fonsos)
        FlatInAutomationsFilter.addWorkspaces(to, workspaces)
        return FlatInAutomationsFilter.endInAutomationsFilter(to)
    }

    fun inAutomationsLine(from: LineOfAutomations): Int {
        val key = inAutomationsLineKey(from.key)
        val shows = inAutomationsShows(from.shows)
        FlatInAutomationsLine.startInAutomationsLine(to)
        FlatInAutomationsLine.addKey(to, key)
        FlatInAutomationsLine.addShows(to, shows)
        return FlatInAutomationsLine.endInAutomationsLine(to)
    }

    fun inAutomationsLineKey(from: LineKeyOfAutomations): Int = when (from) {
        is LineKeyOfAutomations.Heading -> {
            FlatInAutomationsLineKey.startInAutomationsLineKey(to)
            FlatInAutomationsLineKey.addVariant(to, FlatInAutomationsLineKeyVariant.Heading)
            FlatInAutomationsLineKey.addHeading(to, from.heading.ordinal)
            FlatInAutomationsLineKey.endInAutomationsLineKey(to)
        }
        is LineKeyOfAutomations.Kind -> {
            val text = text(from.text)
            FlatInAutomationsLineKey.startInAutomationsLineKey(to)
            FlatInAutomationsLineKey.addVariant(to, FlatInAutomationsLineKeyVariant.Kind)
            FlatInAutomationsLineKey.addText(to, text)
            FlatInAutomationsLineKey.endInAutomationsLineKey(to)
        }
        is LineKeyOfAutomations.KindInNeed -> {
            val id = text(from.id)
            FlatInAutomationsLineKey.startInAutomationsLineKey(to)
            FlatInAutomationsLineKey.addVariant(to, FlatInAutomationsLineKeyVariant.KindInNeed)
            FlatInAutomationsLineKey.addId(to, id)
            FlatInAutomationsLineKey.addNeed(to, from.need.ordinal)
            FlatInAutomationsLineKey.endInAutomationsLineKey(to)
        }
        is LineKeyOfAutomations.Automation -> {
            val automation = inAutomationsAutomationKey(from.automation)
            FlatInAutomationsLineKey.startInAutomationsLineKey(to)
            FlatInAutomationsLineKey.addVariant(to, FlatInAutomationsLineKeyVariant.Automation)
            FlatInAutomationsLineKey.addAutomation(to, automation)
            FlatInAutomationsLineKey.endInAutomationsLineKey(to)
        }
        is LineKeyOfAutomations.AutomationInNeed -> {
            val automation = inAutomationsAutomationKey(from.automation)
            FlatInAutomationsLineKey.startInAutomationsLineKey(to)
            FlatInAutomationsLineKey.addVariant(to, FlatInAutomationsLineKeyVariant.AutomationInNeed)
            FlatInAutomationsLineKey.addAutomation(to, automation)
            FlatInAutomationsLineKey.endInAutomationsLineKey(to)
        }
        is LineKeyOfAutomations.Template -> {
            val text = text(from.text)
            FlatInAutomationsLineKey.startInAutomationsLineKey(to)
            FlatInAutomationsLineKey.addVariant(to, FlatInAutomationsLineKeyVariant.Template)
            FlatInAutomationsLineKey.addText(to, text)
            FlatInAutomationsLineKey.endInAutomationsLineKey(to)
        }
        is LineKeyOfAutomations.Computer -> {
            val computer = text(from.computer.text)
            FlatInAutomationsLineKey.startInAutomationsLineKey(to)
            FlatInAutomationsLineKey.addVariant(to, FlatInAutomationsLineKeyVariant.Computer)
            FlatInAutomationsLineKey.addComputer(to, computer)
            FlatInAutomationsLineKey.endInAutomationsLineKey(to)
        }
    }

    fun inAutomationsAutomationKey(from: AutomationKeyOfAutomations): Int {
        val computer = text(from.computer.text)
        val id = text(from.id)
        FlatInAutomationsAutomationKey.startInAutomationsAutomationKey(to)
        FlatInAutomationsAutomationKey.addComputer(to, computer)
        FlatInAutomationsAutomationKey.addId(to, id)
        return FlatInAutomationsAutomationKey.endInAutomationsAutomationKey(to)
    }

    fun inAutomationsShows(from: ShowsOfAutomations): Int = when (from) {
        is ShowsOfAutomations.Heading -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInAutomationsShows.startInAutomationsShows(to)
            FlatInAutomationsShows.addVariant(to, FlatInAutomationsShowsVariant.Heading)
            FlatInAutomationsShows.addSentence(to, sentence)
            FlatInAutomationsShows.endInAutomationsShows(to)
        }
        is ShowsOfAutomations.Kind -> {
            val kindCard = inAutomationsKindCard(from.kindCard)
            FlatInAutomationsShows.startInAutomationsShows(to)
            FlatInAutomationsShows.addVariant(to, FlatInAutomationsShowsVariant.Kind)
            FlatInAutomationsShows.addKindCard(to, kindCard)
            FlatInAutomationsShows.endInAutomationsShows(to)
        }
        is ShowsOfAutomations.Automation -> {
            val card = inAutomationsCard(from.card)
            val beside = inAutomationsBeside(from.beside)
            FlatInAutomationsShows.startInAutomationsShows(to)
            FlatInAutomationsShows.addVariant(to, FlatInAutomationsShowsVariant.Automation)
            FlatInAutomationsShows.addCard(to, card)
            FlatInAutomationsShows.addBeside(to, beside)
            FlatInAutomationsShows.endInAutomationsShows(to)
        }
        is ShowsOfAutomations.Template -> {
            val templateCard = inAutomationsTemplateCard(from.templateCard)
            val marks = inAutomationsMarks(from.marks)
            FlatInAutomationsShows.startInAutomationsShows(to)
            FlatInAutomationsShows.addVariant(to, FlatInAutomationsShowsVariant.Template)
            FlatInAutomationsShows.addTemplateCard(to, templateCard)
            FlatInAutomationsShows.addMarks(to, marks)
            FlatInAutomationsShows.endInAutomationsShows(to)
        }
        is ShowsOfAutomations.Removed -> {
            val removedOn = inAutomationsRemovedOn(from.removedOn)
            FlatInAutomationsShows.startInAutomationsShows(to)
            FlatInAutomationsShows.addVariant(to, FlatInAutomationsShowsVariant.Removed)
            FlatInAutomationsShows.addRemovedOn(to, removedOn)
            FlatInAutomationsShows.endInAutomationsShows(to)
        }
    }

    fun inAutomationsKindCard(from: KindCardOfAutomations): Int {
        val id = text(from.id)
        val title = text(from.title.text)
        val icon = from.icon?.let { text(it) } ?: 0
        val below = from.below?.let { inAutomationsBelow(it) } ?: 0
        FlatInAutomationsKindCard.startInAutomationsKindCard(to)
        FlatInAutomationsKindCard.addId(to, id)
        FlatInAutomationsKindCard.addTitle(to, title)
        FlatInAutomationsKindCard.addIcon(to, icon)
        FlatInAutomationsKindCard.addBelow(to, below)
        from.count?.let { present { FlatInAutomationsKindCard.addCount(to, it) } }
        from.need?.let { present { FlatInAutomationsKindCard.addNeed(to, it.ordinal) } }
        return FlatInAutomationsKindCard.endInAutomationsKindCard(to)
    }

    fun inAutomationsBelow(from: BelowOfAutomations): Int = when (from) {
        is BelowOfAutomations.Theirs -> {
            val theirWords = text(from.theirWords.text)
            FlatInAutomationsBelow.startInAutomationsBelow(to)
            FlatInAutomationsBelow.addVariant(to, FlatInAutomationsBelowVariant.Theirs)
            FlatInAutomationsBelow.addTheirWords(to, theirWords)
            FlatInAutomationsBelow.endInAutomationsBelow(to)
        }
        is BelowOfAutomations.Ours -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInAutomationsBelow.startInAutomationsBelow(to)
            FlatInAutomationsBelow.addVariant(to, FlatInAutomationsBelowVariant.Ours)
            FlatInAutomationsBelow.addSentence(to, sentence)
            FlatInAutomationsBelow.endInAutomationsBelow(to)
        }
    }

    fun inAutomationsCard(from: CardOfAutomations): Int {
        val key = inAutomationsAutomationKey(from.key)
        val computer = from.computer?.let { inAutomationsComputerName(it) } ?: 0
        val name = inAutomationsName(from.name)
        val icon = from.icon?.let { text(it) } ?: 0
        val does = from.does?.let { text(it.text) } ?: 0
        val words = places(from.words) { text(it.text) }
        val reaches = inAutomationsReaches(from.reaches)
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        val installedBy = from.installedBy?.let { text(it.text) } ?: 0
        val installerName = from.installerName?.let { text(it) } ?: 0
        val standing = inAutomationsStanding(from.standing)
        val lastRun = from.lastRun?.let { inAutomationsLastRun(it) } ?: 0
        val update = from.update?.let { inAutomationsUpdate(it) } ?: 0
        val hold = from.hold?.let { inAutomationsHold(it) } ?: 0
        val offer = inAutomationsOffer(from.offer)
        val tapped = from.tapped?.let { inAutomationsTapped(it) } ?: 0
        FlatInAutomationsCard.startInAutomationsCard(to)
        FlatInAutomationsCard.addKey(to, key)
        FlatInAutomationsCard.addComputer(to, computer)
        FlatInAutomationsCard.addName(to, name)
        FlatInAutomationsCard.addIcon(to, icon)
        FlatInAutomationsCard.addDoes(to, does)
        FlatInAutomationsCard.addWords(to, words)
        FlatInAutomationsCard.addReaches(to, reaches)
        FlatInAutomationsCard.addFonso(to, fonso)
        FlatInAutomationsCard.addInstalledBy(to, installedBy)
        FlatInAutomationsCard.addInstallerName(to, installerName)
        FlatInAutomationsCard.addStanding(to, standing)
        from.version?.let { present { FlatInAutomationsCard.addVersion(to, it) } }
        FlatInAutomationsCard.addLastRun(to, lastRun)
        FlatInAutomationsCard.addUpdate(to, update)
        FlatInAutomationsCard.addHold(to, hold)
        FlatInAutomationsCard.addOffer(to, offer)
        FlatInAutomationsCard.addTapped(to, tapped)
        return FlatInAutomationsCard.endInAutomationsCard(to)
    }

    fun inAutomationsComputerName(from: ComputerNameOfAutomations): Int {
        val key = text(from.key.text)
        val name = text(from.name)
        val mark = from.mark?.let { text(it) } ?: 0
        FlatInAutomationsComputerName.startInAutomationsComputerName(to)
        FlatInAutomationsComputerName.addKey(to, key)
        FlatInAutomationsComputerName.addName(to, name)
        FlatInAutomationsComputerName.addMark(to, mark)
        return FlatInAutomationsComputerName.endInAutomationsComputerName(to)
    }

    fun inAutomationsName(from: NameOfAutomations): Int {
        val parts = places(from.parts) { inAutomationsNamePart(it) }
        FlatInAutomationsName.startInAutomationsName(to)
        FlatInAutomationsName.addParts(to, parts)
        return FlatInAutomationsName.endInAutomationsName(to)
    }

    fun inAutomationsNamePart(from: NamePartOfAutomations): Int = when (from) {
        is NamePartOfAutomations.Text -> {
            val theirWords = text(from.theirWords.text)
            FlatInAutomationsNamePart.startInAutomationsNamePart(to)
            FlatInAutomationsNamePart.addVariant(to, FlatInAutomationsNamePartVariant.Text)
            FlatInAutomationsNamePart.addTheirWords(to, theirWords)
            FlatInAutomationsNamePart.endInAutomationsNamePart(to)
        }
        is NamePartOfAutomations.At -> {
            FlatInAutomationsNamePart.startInAutomationsNamePart(to)
            FlatInAutomationsNamePart.addVariant(to, FlatInAutomationsNamePartVariant.At)
            FlatInAutomationsNamePart.addAt(to, from.at)
            FlatInAutomationsNamePart.endInAutomationsNamePart(to)
        }
    }

    fun inAutomationsReaches(from: ReachesOfAutomations): Int = when (from) {
        ReachesOfAutomations.EveryFonso -> {
            FlatInAutomationsReaches.startInAutomationsReaches(to)
            FlatInAutomationsReaches.addVariant(to, FlatInAutomationsReachesVariant.EveryFonso)
            FlatInAutomationsReaches.endInAutomationsReaches(to)
        }
        is ReachesOfAutomations.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatInAutomationsReaches.startInAutomationsReaches(to)
            FlatInAutomationsReaches.addVariant(to, FlatInAutomationsReachesVariant.Fonso)
            FlatInAutomationsReaches.addFonso(to, fonso)
            FlatInAutomationsReaches.endInAutomationsReaches(to)
        }
        is ReachesOfAutomations.Workspace -> {
            val id = from.id?.let { text(it) } ?: 0
            val name = from.name?.let { text(it.text) } ?: 0
            FlatInAutomationsReaches.startInAutomationsReaches(to)
            FlatInAutomationsReaches.addVariant(to, FlatInAutomationsReachesVariant.Workspace)
            FlatInAutomationsReaches.addId(to, id)
            FlatInAutomationsReaches.addName(to, name)
            FlatInAutomationsReaches.endInAutomationsReaches(to)
        }
        ReachesOfAutomations.Nobody -> {
            FlatInAutomationsReaches.startInAutomationsReaches(to)
            FlatInAutomationsReaches.addVariant(to, FlatInAutomationsReachesVariant.Nobody)
            FlatInAutomationsReaches.endInAutomationsReaches(to)
        }
        ReachesOfAutomations.Unknown -> {
            FlatInAutomationsReaches.startInAutomationsReaches(to)
            FlatInAutomationsReaches.addVariant(to, FlatInAutomationsReachesVariant.Unknown)
            FlatInAutomationsReaches.endInAutomationsReaches(to)
        }
    }

    fun inAutomationsStanding(from: StandingOfAutomations): Int = when (from) {
        StandingOfAutomations.Removed -> {
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.Removed)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        is StandingOfAutomations.TurnedOff -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.TurnedOff)
            FlatInAutomationsStanding.addFonso(to, fonso)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        is StandingOfAutomations.Paused -> {
            val by = from.by?.let { text(it.text) } ?: 0
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.Paused)
            FlatInAutomationsStanding.addBy(to, by)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        StandingOfAutomations.WaitsAfterMove -> {
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.WaitsAfterMove)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        is StandingOfAutomations.AfterMove -> {
            val says = text(from.says.text)
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.AfterMove)
            FlatInAutomationsStanding.addSays(to, says)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        is StandingOfAutomations.NotInstalled -> {
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.NotInstalled)
            FlatInAutomationsStanding.addDecline(to, from.decline.ordinal)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        StandingOfAutomations.WaitsForKey -> {
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.WaitsForKey)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        StandingOfAutomations.WaitsForApproval -> {
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.WaitsForApproval)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        StandingOfAutomations.LastRunFailed -> {
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.LastRunFailed)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        StandingOfAutomations.Waiting -> {
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.Waiting)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        StandingOfAutomations.Running -> {
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.Running)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        StandingOfAutomations.NeedsReconciling -> {
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.NeedsReconciling)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
        is StandingOfAutomations.Other -> {
            val word = from.word?.let { text(it) } ?: 0
            FlatInAutomationsStanding.startInAutomationsStanding(to)
            FlatInAutomationsStanding.addVariant(to, FlatInAutomationsStandingVariant.Other)
            FlatInAutomationsStanding.addWord(to, word)
            FlatInAutomationsStanding.endInAutomationsStanding(to)
        }
    }

    fun inAutomationsLastRun(from: LastRunOfAutomations): Int {
        val outcome = inAutomationsOutcome(from.outcome)
        FlatInAutomationsLastRun.startInAutomationsLastRun(to)
        FlatInAutomationsLastRun.addAt(to, from.at)
        FlatInAutomationsLastRun.addOutcome(to, outcome)
        return FlatInAutomationsLastRun.endInAutomationsLastRun(to)
    }

    fun inAutomationsOutcome(from: OutcomeOfAutomations): Int = when (from) {
        OutcomeOfAutomations.Succeeded -> {
            FlatInAutomationsOutcome.startInAutomationsOutcome(to)
            FlatInAutomationsOutcome.addVariant(to, FlatInAutomationsOutcomeVariant.Succeeded)
            FlatInAutomationsOutcome.endInAutomationsOutcome(to)
        }
        OutcomeOfAutomations.Failed -> {
            FlatInAutomationsOutcome.startInAutomationsOutcome(to)
            FlatInAutomationsOutcome.addVariant(to, FlatInAutomationsOutcomeVariant.Failed)
            FlatInAutomationsOutcome.endInAutomationsOutcome(to)
        }
        OutcomeOfAutomations.Cancelled -> {
            FlatInAutomationsOutcome.startInAutomationsOutcome(to)
            FlatInAutomationsOutcome.addVariant(to, FlatInAutomationsOutcomeVariant.Cancelled)
            FlatInAutomationsOutcome.endInAutomationsOutcome(to)
        }
        OutcomeOfAutomations.NeedsReconciling -> {
            FlatInAutomationsOutcome.startInAutomationsOutcome(to)
            FlatInAutomationsOutcome.addVariant(to, FlatInAutomationsOutcomeVariant.NeedsReconciling)
            FlatInAutomationsOutcome.endInAutomationsOutcome(to)
        }
        OutcomeOfAutomations.Pending -> {
            FlatInAutomationsOutcome.startInAutomationsOutcome(to)
            FlatInAutomationsOutcome.addVariant(to, FlatInAutomationsOutcomeVariant.Pending)
            FlatInAutomationsOutcome.endInAutomationsOutcome(to)
        }
        is OutcomeOfAutomations.Other -> {
            val word = from.word?.let { text(it) } ?: 0
            FlatInAutomationsOutcome.startInAutomationsOutcome(to)
            FlatInAutomationsOutcome.addVariant(to, FlatInAutomationsOutcomeVariant.Other)
            FlatInAutomationsOutcome.addWord(to, word)
            FlatInAutomationsOutcome.endInAutomationsOutcome(to)
        }
    }

    fun inAutomationsUpdate(from: UpdateOfAutomations): Int = when (from) {
        is UpdateOfAutomations.WaitsForKey -> {
            FlatInAutomationsUpdate.startInAutomationsUpdate(to)
            FlatInAutomationsUpdate.addVariant(to, FlatInAutomationsUpdateVariant.WaitsForKey)
            FlatInAutomationsUpdate.addVersion(to, from.version)
            FlatInAutomationsUpdate.endInAutomationsUpdate(to)
        }
        is UpdateOfAutomations.WaitsForApproval -> {
            FlatInAutomationsUpdate.startInAutomationsUpdate(to)
            FlatInAutomationsUpdate.addVariant(to, FlatInAutomationsUpdateVariant.WaitsForApproval)
            FlatInAutomationsUpdate.addVersion(to, from.version)
            FlatInAutomationsUpdate.endInAutomationsUpdate(to)
        }
        is UpdateOfAutomations.NeedsKey -> {
            FlatInAutomationsUpdate.startInAutomationsUpdate(to)
            FlatInAutomationsUpdate.addVariant(to, FlatInAutomationsUpdateVariant.NeedsKey)
            FlatInAutomationsUpdate.addVersion(to, from.version)
            FlatInAutomationsUpdate.endInAutomationsUpdate(to)
        }
        is UpdateOfAutomations.NotAsked -> {
            FlatInAutomationsUpdate.startInAutomationsUpdate(to)
            FlatInAutomationsUpdate.addVariant(to, FlatInAutomationsUpdateVariant.NotAsked)
            FlatInAutomationsUpdate.addVersion(to, from.version)
            FlatInAutomationsUpdate.endInAutomationsUpdate(to)
        }
        is UpdateOfAutomations.NotInstalled -> {
            FlatInAutomationsUpdate.startInAutomationsUpdate(to)
            FlatInAutomationsUpdate.addVariant(to, FlatInAutomationsUpdateVariant.NotInstalled)
            FlatInAutomationsUpdate.addDecline(to, from.decline.ordinal)
            FlatInAutomationsUpdate.endInAutomationsUpdate(to)
        }
    }

    fun inAutomationsHold(from: HoldOfAutomations): Int {
        FlatInAutomationsHold.startInAutomationsHold(to)
        FlatInAutomationsHold.addWaitsForComputer(to, from.waitsForComputer)
        from.since?.let { present { FlatInAutomationsHold.addSince(to, it) } }
        return FlatInAutomationsHold.endInAutomationsHold(to)
    }

    fun inAutomationsOffer(from: OfferOfAutomations): Int {
        FlatInAutomationsOffer.startInAutomationsOffer(to)
        FlatInAutomationsOffer.addPause(to, from.pause)
        FlatInAutomationsOffer.addResume(to, from.resume)
        FlatInAutomationsOffer.addUninstall(to, from.uninstall)
        return FlatInAutomationsOffer.endInAutomationsOffer(to)
    }

    fun inAutomationsTapped(from: TappedOfAutomations): Int = when (from) {
        is TappedOfAutomations.UnderWay -> {
            FlatInAutomationsTapped.startInAutomationsTapped(to)
            FlatInAutomationsTapped.addVariant(to, FlatInAutomationsTappedVariant.UnderWay)
            FlatInAutomationsTapped.addAction(to, from.action.ordinal)
            FlatInAutomationsTapped.endInAutomationsTapped(to)
        }
        is TappedOfAutomations.NotKnown -> {
            FlatInAutomationsTapped.startInAutomationsTapped(to)
            FlatInAutomationsTapped.addVariant(to, FlatInAutomationsTappedVariant.NotKnown)
            FlatInAutomationsTapped.addAction(to, from.action.ordinal)
            FlatInAutomationsTapped.endInAutomationsTapped(to)
        }
        is TappedOfAutomations.NotReached -> {
            FlatInAutomationsTapped.startInAutomationsTapped(to)
            FlatInAutomationsTapped.addVariant(to, FlatInAutomationsTappedVariant.NotReached)
            FlatInAutomationsTapped.addAction(to, from.action.ordinal)
            FlatInAutomationsTapped.endInAutomationsTapped(to)
        }
        is TappedOfAutomations.Refused -> {
            val refusal = inAutomationsRefusal(from.refusal)
            FlatInAutomationsTapped.startInAutomationsTapped(to)
            FlatInAutomationsTapped.addVariant(to, FlatInAutomationsTappedVariant.Refused)
            FlatInAutomationsTapped.addAction(to, from.action.ordinal)
            FlatInAutomationsTapped.addRefusal(to, refusal)
            FlatInAutomationsTapped.endInAutomationsTapped(to)
        }
    }

    fun inAutomationsRefusal(from: RefusalOfAutomations): Int = when (from) {
        RefusalOfAutomations.ManagedByCore -> {
            FlatInAutomationsRefusal.startInAutomationsRefusal(to)
            FlatInAutomationsRefusal.addVariant(to, FlatInAutomationsRefusalVariant.ManagedByCore)
            FlatInAutomationsRefusal.endInAutomationsRefusal(to)
        }
        RefusalOfAutomations.PersonaOff -> {
            FlatInAutomationsRefusal.startInAutomationsRefusal(to)
            FlatInAutomationsRefusal.addVariant(to, FlatInAutomationsRefusalVariant.PersonaOff)
            FlatInAutomationsRefusal.endInAutomationsRefusal(to)
        }
        RefusalOfAutomations.FonsoRetired -> {
            FlatInAutomationsRefusal.startInAutomationsRefusal(to)
            FlatInAutomationsRefusal.addVariant(to, FlatInAutomationsRefusalVariant.FonsoRetired)
            FlatInAutomationsRefusal.endInAutomationsRefusal(to)
        }
        RefusalOfAutomations.Removed -> {
            FlatInAutomationsRefusal.startInAutomationsRefusal(to)
            FlatInAutomationsRefusal.addVariant(to, FlatInAutomationsRefusalVariant.Removed)
            FlatInAutomationsRefusal.endInAutomationsRefusal(to)
        }
        RefusalOfAutomations.NotFound -> {
            FlatInAutomationsRefusal.startInAutomationsRefusal(to)
            FlatInAutomationsRefusal.addVariant(to, FlatInAutomationsRefusalVariant.NotFound)
            FlatInAutomationsRefusal.endInAutomationsRefusal(to)
        }
        RefusalOfAutomations.NotPermitted -> {
            FlatInAutomationsRefusal.startInAutomationsRefusal(to)
            FlatInAutomationsRefusal.addVariant(to, FlatInAutomationsRefusalVariant.NotPermitted)
            FlatInAutomationsRefusal.endInAutomationsRefusal(to)
        }
        RefusalOfAutomations.NotConfirmed -> {
            FlatInAutomationsRefusal.startInAutomationsRefusal(to)
            FlatInAutomationsRefusal.addVariant(to, FlatInAutomationsRefusalVariant.NotConfirmed)
            FlatInAutomationsRefusal.endInAutomationsRefusal(to)
        }
        is RefusalOfAutomations.Other -> {
            val code = from.code?.let { text(it) } ?: 0
            FlatInAutomationsRefusal.startInAutomationsRefusal(to)
            FlatInAutomationsRefusal.addVariant(to, FlatInAutomationsRefusalVariant.Other)
            FlatInAutomationsRefusal.addCode(to, code)
            FlatInAutomationsRefusal.endInAutomationsRefusal(to)
        }
    }

    fun inAutomationsBeside(from: BesideOfAutomations): Int {
        val below = from.below?.let { text(it.text) } ?: 0
        val end = from.end?.let { inAutomationsAtEnd(it) } ?: 0
        FlatInAutomationsBeside.startInAutomationsBeside(to)
        from.need?.let { present { FlatInAutomationsBeside.addNeed(to, it.ordinal) } }
        FlatInAutomationsBeside.addBelow(to, below)
        FlatInAutomationsBeside.addEnd(to, end)
        return FlatInAutomationsBeside.endInAutomationsBeside(to)
    }

    fun inAutomationsAtEnd(from: AtEndOfAutomations): Int = when (from) {
        is AtEndOfAutomations.Ran -> {
            FlatInAutomationsAtEnd.startInAutomationsAtEnd(to)
            FlatInAutomationsAtEnd.addVariant(to, FlatInAutomationsAtEndVariant.Ran)
            FlatInAutomationsAtEnd.addAt(to, from.at)
            FlatInAutomationsAtEnd.endInAutomationsAtEnd(to)
        }
        is AtEndOfAutomations.Says -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInAutomationsAtEnd.startInAutomationsAtEnd(to)
            FlatInAutomationsAtEnd.addVariant(to, FlatInAutomationsAtEndVariant.Says)
            FlatInAutomationsAtEnd.addSentence(to, sentence)
            FlatInAutomationsAtEnd.endInAutomationsAtEnd(to)
        }
    }

    fun inAutomationsTemplateCard(from: TemplateCardOfAutomations): Int {
        val key = text(from.key)
        val title = text(from.title.text)
        val icon = from.icon?.let { text(it) } ?: 0
        val does = from.does?.let { text(it.text) } ?: 0
        val makers = inAutomationsMakers(from.makers)
        val computer = from.computer?.let { inAutomationsComputerName(it) } ?: 0
        FlatInAutomationsTemplateCard.startInAutomationsTemplateCard(to)
        FlatInAutomationsTemplateCard.addKey(to, key)
        FlatInAutomationsTemplateCard.addTitle(to, title)
        FlatInAutomationsTemplateCard.addIcon(to, icon)
        FlatInAutomationsTemplateCard.addDoes(to, does)
        FlatInAutomationsTemplateCard.addMakers(to, makers)
        FlatInAutomationsTemplateCard.addMade(to, from.made)
        from.version?.let { present { FlatInAutomationsTemplateCard.addVersion(to, it) } }
        FlatInAutomationsTemplateCard.addComputer(to, computer)
        return FlatInAutomationsTemplateCard.endInAutomationsTemplateCard(to)
    }

    fun inAutomationsMakers(from: MakersOfAutomations): Int = when (from) {
        MakersOfAutomations.EveryFonso -> {
            FlatInAutomationsMakers.startInAutomationsMakers(to)
            FlatInAutomationsMakers.addVariant(to, FlatInAutomationsMakersVariant.EveryFonso)
            FlatInAutomationsMakers.endInAutomationsMakers(to)
        }
        is MakersOfAutomations.Personas -> {
            val list = places(from.list) { inAutomationsPersonaName(it) }
            FlatInAutomationsMakers.startInAutomationsMakers(to)
            FlatInAutomationsMakers.addVariant(to, FlatInAutomationsMakersVariant.Personas)
            FlatInAutomationsMakers.addList(to, list)
            FlatInAutomationsMakers.endInAutomationsMakers(to)
        }
        MakersOfAutomations.NoFonso -> {
            FlatInAutomationsMakers.startInAutomationsMakers(to)
            FlatInAutomationsMakers.addVariant(to, FlatInAutomationsMakersVariant.NoFonso)
            FlatInAutomationsMakers.endInAutomationsMakers(to)
        }
    }

    fun inAutomationsPersonaName(from: PersonaNameOfAutomations): Int {
        val id = text(from.id)
        val title = from.title?.let { text(it.text) } ?: 0
        FlatInAutomationsPersonaName.startInAutomationsPersonaName(to)
        FlatInAutomationsPersonaName.addId(to, id)
        FlatInAutomationsPersonaName.addTitle(to, title)
        return FlatInAutomationsPersonaName.endInAutomationsPersonaName(to)
    }

    fun inAutomationsMarks(from: MarksOfAutomations): Int {
        val name = places(from.name) { inAutomationsMark(it) }
        val does = places(from.does) { inAutomationsMark(it) }
        FlatInAutomationsMarks.startInAutomationsMarks(to)
        FlatInAutomationsMarks.addName(to, name)
        FlatInAutomationsMarks.addDoes(to, does)
        return FlatInAutomationsMarks.endInAutomationsMarks(to)
    }

    fun inAutomationsMark(from: MarkOfAutomations): Int {
        FlatInAutomationsMark.startInAutomationsMark(to)
        FlatInAutomationsMark.addFrom(to, from.from)
        FlatInAutomationsMark.addTo(to, from.to)
        return FlatInAutomationsMark.endInAutomationsMark(to)
    }

    fun inAutomationsRemovedOn(from: RemovedOnOfAutomations): Int {
        val computer = inAutomationsComputerName(from.computer)
        FlatInAutomationsRemovedOn.startInAutomationsRemovedOn(to)
        FlatInAutomationsRemovedOn.addComputer(to, computer)
        from.total?.let { present { FlatInAutomationsRemovedOn.addTotal(to, it) } }
        FlatInAutomationsRemovedOn.addHere(to, from.here)
        FlatInAutomationsRemovedOn.addMore(to, from.more.ordinal)
        return FlatInAutomationsRemovedOn.endInAutomationsRemovedOn(to)
    }

    fun inAutomationsFacts(from: FactsOfAutomations): Int {
        val head = inAutomationsHead(from.head)
        val notes = places(from.notes) { inAutomationsNote(it) }
        val empty = from.empty?.let { inAutomationsEmpty(it) } ?: 0
        FlatInAutomationsFacts.startInAutomationsFacts(to)
        FlatInAutomationsFacts.addHead(to, head)
        from.checkedAt?.let { present { FlatInAutomationsFacts.addCheckedAt(to, it) } }
        FlatInAutomationsFacts.addNotes(to, notes)
        FlatInAutomationsFacts.addEmpty(to, empty)
        return FlatInAutomationsFacts.endInAutomationsFacts(to)
    }

    fun inAutomationsHead(from: HeadOfAutomations): Int = when (from) {
        is HeadOfAutomations.All -> {
            val links = from.links?.let { inAutomationsLinks(it) } ?: 0
            FlatInAutomationsHead.startInAutomationsHead(to)
            FlatInAutomationsHead.addVariant(to, FlatInAutomationsHeadVariant.All)
            FlatInAutomationsHead.addLinks(to, links)
            FlatInAutomationsHead.endInAutomationsHead(to)
        }
        is HeadOfAutomations.Kind -> {
            val kindHead = from.kindHead?.let { inAutomationsKindHead(it) } ?: 0
            FlatInAutomationsHead.startInAutomationsHead(to)
            FlatInAutomationsHead.addVariant(to, FlatInAutomationsHeadVariant.Kind)
            FlatInAutomationsHead.addKindHead(to, kindHead)
            FlatInAutomationsHead.endInAutomationsHead(to)
        }
        is HeadOfAutomations.Paused -> {
            val title = all.sentences.inSentencesSentence(from.title)
            FlatInAutomationsHead.startInAutomationsHead(to)
            FlatInAutomationsHead.addVariant(to, FlatInAutomationsHeadVariant.Paused)
            FlatInAutomationsHead.addTitle(to, title)
            FlatInAutomationsHead.endInAutomationsHead(to)
        }
        is HeadOfAutomations.Templates -> {
            val title = all.sentences.inSentencesSentence(from.title)
            FlatInAutomationsHead.startInAutomationsHead(to)
            FlatInAutomationsHead.addVariant(to, FlatInAutomationsHeadVariant.Templates)
            FlatInAutomationsHead.addTitle(to, title)
            FlatInAutomationsHead.endInAutomationsHead(to)
        }
        is HeadOfAutomations.Template -> {
            val templatePage = from.templatePage?.let { inAutomationsTemplatePage(it) } ?: 0
            FlatInAutomationsHead.startInAutomationsHead(to)
            FlatInAutomationsHead.addVariant(to, FlatInAutomationsHeadVariant.Template)
            FlatInAutomationsHead.addTemplatePage(to, templatePage)
            FlatInAutomationsHead.endInAutomationsHead(to)
        }
        is HeadOfAutomations.Removed -> {
            val title = all.sentences.inSentencesSentence(from.title)
            FlatInAutomationsHead.startInAutomationsHead(to)
            FlatInAutomationsHead.addVariant(to, FlatInAutomationsHeadVariant.Removed)
            FlatInAutomationsHead.addTitle(to, title)
            FlatInAutomationsHead.endInAutomationsHead(to)
        }
    }

    fun inAutomationsLinks(from: LinksOfAutomations): Int {
        val paused = from.paused?.let { inAutomationsPausedLink(it) } ?: 0
        val removed = from.removed?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val canSetUp = all.sentences.inSentencesSentence(from.canSetUp)
        FlatInAutomationsLinks.startInAutomationsLinks(to)
        FlatInAutomationsLinks.addPaused(to, paused)
        FlatInAutomationsLinks.addRemoved(to, removed)
        FlatInAutomationsLinks.addCanSetUp(to, canSetUp)
        return FlatInAutomationsLinks.endInAutomationsLinks(to)
    }

    fun inAutomationsPausedLink(from: PausedLinkOfAutomations): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        FlatInAutomationsPausedLink.startInAutomationsPausedLink(to)
        FlatInAutomationsPausedLink.addLabel(to, label)
        FlatInAutomationsPausedLink.addCount(to, from.count)
        return FlatInAutomationsPausedLink.endInAutomationsPausedLink(to)
    }

    fun inAutomationsKindHead(from: KindHeadOfAutomations): Int {
        val title = text(from.title.text)
        val does = from.does?.let { text(it.text) } ?: 0
        FlatInAutomationsKindHead.startInAutomationsKindHead(to)
        FlatInAutomationsKindHead.addTitle(to, title)
        FlatInAutomationsKindHead.addDoes(to, does)
        FlatInAutomationsKindHead.addIsWhole(to, from.isWhole)
        return FlatInAutomationsKindHead.endInAutomationsKindHead(to)
    }

    fun inAutomationsTemplatePage(from: TemplatePageOfAutomations): Int {
        val card = inAutomationsTemplateCard(from.card)
        val asksFor = places(from.asksFor) { inAutomationsAsksFor(it) }
        val kind = from.kind?.let { text(it) } ?: 0
        FlatInAutomationsTemplatePage.startInAutomationsTemplatePage(to)
        FlatInAutomationsTemplatePage.addCard(to, card)
        FlatInAutomationsTemplatePage.addAsksFor(to, asksFor)
        FlatInAutomationsTemplatePage.addKind(to, kind)
        return FlatInAutomationsTemplatePage.endInAutomationsTemplatePage(to)
    }

    fun inAutomationsAsksFor(from: AsksForOfAutomations): Int {
        val title = text(from.title.text)
        val kind = inAutomationsParamKind(from.kind)
        FlatInAutomationsAsksFor.startInAutomationsAsksFor(to)
        FlatInAutomationsAsksFor.addTitle(to, title)
        FlatInAutomationsAsksFor.addKind(to, kind)
        FlatInAutomationsAsksFor.addRequired(to, from.required)
        return FlatInAutomationsAsksFor.endInAutomationsAsksFor(to)
    }

    fun inAutomationsParamKind(from: ParamKindOfAutomations): Int = when (from) {
        is ParamKindOfAutomations.Choice -> {
            val list = places(from.list) { text(it.text) }
            FlatInAutomationsParamKind.startInAutomationsParamKind(to)
            FlatInAutomationsParamKind.addVariant(to, FlatInAutomationsParamKindVariant.Choice)
            FlatInAutomationsParamKind.addList(to, list)
            FlatInAutomationsParamKind.endInAutomationsParamKind(to)
        }
        is ParamKindOfAutomations.Number -> {
            FlatInAutomationsParamKind.startInAutomationsParamKind(to)
            FlatInAutomationsParamKind.addVariant(to, FlatInAutomationsParamKindVariant.Number)
            from.min?.let { present { FlatInAutomationsParamKind.addMin(to, it) } }
            from.max?.let { present { FlatInAutomationsParamKind.addMax(to, it) } }
            FlatInAutomationsParamKind.endInAutomationsParamKind(to)
        }
        is ParamKindOfAutomations.Moment -> {
            FlatInAutomationsParamKind.startInAutomationsParamKind(to)
            FlatInAutomationsParamKind.addVariant(to, FlatInAutomationsParamKindVariant.Moment)
            from.within?.let { present { FlatInAutomationsParamKind.addWithin(to, it) } }
            FlatInAutomationsParamKind.endInAutomationsParamKind(to)
        }
        is ParamKindOfAutomations.Duration -> {
            val durationMin = inAutomationsDurationBound(from.min)
            val durationMax = inAutomationsDurationBound(from.max)
            FlatInAutomationsParamKind.startInAutomationsParamKind(to)
            FlatInAutomationsParamKind.addVariant(to, FlatInAutomationsParamKindVariant.Duration)
            FlatInAutomationsParamKind.addDurationMin(to, durationMin)
            FlatInAutomationsParamKind.addDurationMax(to, durationMax)
            FlatInAutomationsParamKind.endInAutomationsParamKind(to)
        }
        is ParamKindOfAutomations.Other -> {
            val word = from.word?.let { text(it) } ?: 0
            FlatInAutomationsParamKind.startInAutomationsParamKind(to)
            FlatInAutomationsParamKind.addVariant(to, FlatInAutomationsParamKindVariant.Other)
            FlatInAutomationsParamKind.addWord(to, word)
            FlatInAutomationsParamKind.endInAutomationsParamKind(to)
        }
    }

    fun inAutomationsDurationBound(from: DurationBoundOfAutomations): Int {
        FlatInAutomationsDurationBound.startInAutomationsDurationBound(to)
        FlatInAutomationsDurationBound.addCount(to, from.count)
        FlatInAutomationsDurationBound.addUnit(to, from.unit.ordinal)
        return FlatInAutomationsDurationBound.endInAutomationsDurationBound(to)
    }

    fun inAutomationsNote(from: NoteOfAutomations): Int = when (from) {
        is NoteOfAutomations.NotYetRead -> {
            val computer = inAutomationsComputerName(from.computer)
            FlatInAutomationsNote.startInAutomationsNote(to)
            FlatInAutomationsNote.addVariant(to, FlatInAutomationsNoteVariant.NotYetRead)
            FlatInAutomationsNote.addComputer(to, computer)
            FlatInAutomationsNote.endInAutomationsNote(to)
        }
        is NoteOfAutomations.Silent -> {
            val computer = inAutomationsComputerName(from.computer)
            FlatInAutomationsNote.startInAutomationsNote(to)
            FlatInAutomationsNote.addVariant(to, FlatInAutomationsNoteVariant.Silent)
            FlatInAutomationsNote.addComputer(to, computer)
            from.since?.let { present { FlatInAutomationsNote.addSince(to, it) } }
            FlatInAutomationsNote.endInAutomationsNote(to)
        }
        is NoteOfAutomations.NotAllowed -> {
            val computer = inAutomationsComputerName(from.computer)
            val why = inAutomationsRefusal(from.why)
            FlatInAutomationsNote.startInAutomationsNote(to)
            FlatInAutomationsNote.addVariant(to, FlatInAutomationsNoteVariant.NotAllowed)
            FlatInAutomationsNote.addComputer(to, computer)
            FlatInAutomationsNote.addWhy(to, why)
            FlatInAutomationsNote.endInAutomationsNote(to)
        }
        is NoteOfAutomations.NotOffered -> {
            val computer = inAutomationsComputerName(from.computer)
            FlatInAutomationsNote.startInAutomationsNote(to)
            FlatInAutomationsNote.addVariant(to, FlatInAutomationsNoteVariant.NotOffered)
            FlatInAutomationsNote.addComputer(to, computer)
            FlatInAutomationsNote.endInAutomationsNote(to)
        }
        is NoteOfAutomations.Unreadable -> {
            val computer = inAutomationsComputerName(from.computer)
            FlatInAutomationsNote.startInAutomationsNote(to)
            FlatInAutomationsNote.addVariant(to, FlatInAutomationsNoteVariant.Unreadable)
            FlatInAutomationsNote.addComputer(to, computer)
            FlatInAutomationsNote.addCount(to, from.count)
            FlatInAutomationsNote.endInAutomationsNote(to)
        }
        is NoteOfAutomations.NoTemplates -> {
            val computer = inAutomationsComputerName(from.computer)
            FlatInAutomationsNote.startInAutomationsNote(to)
            FlatInAutomationsNote.addVariant(to, FlatInAutomationsNoteVariant.NoTemplates)
            FlatInAutomationsNote.addComputer(to, computer)
            FlatInAutomationsNote.endInAutomationsNote(to)
        }
        is NoteOfAutomations.TemplatesUnreadable -> {
            val computer = inAutomationsComputerName(from.computer)
            FlatInAutomationsNote.startInAutomationsNote(to)
            FlatInAutomationsNote.addVariant(to, FlatInAutomationsNoteVariant.TemplatesUnreadable)
            FlatInAutomationsNote.addComputer(to, computer)
            FlatInAutomationsNote.addCount(to, from.count)
            FlatInAutomationsNote.endInAutomationsNote(to)
        }
    }

    fun inAutomationsEmpty(from: EmptyOfAutomations): Int = when (from) {
        EmptyOfAutomations.Reading -> {
            FlatInAutomationsEmpty.startInAutomationsEmpty(to)
            FlatInAutomationsEmpty.addVariant(to, FlatInAutomationsEmptyVariant.Reading)
            FlatInAutomationsEmpty.endInAutomationsEmpty(to)
        }
        EmptyOfAutomations.Nothing -> {
            FlatInAutomationsEmpty.startInAutomationsEmpty(to)
            FlatInAutomationsEmpty.addVariant(to, FlatInAutomationsEmptyVariant.Nothing)
            FlatInAutomationsEmpty.endInAutomationsEmpty(to)
        }
        is EmptyOfAutomations.NothingYet -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInAutomationsEmpty.startInAutomationsEmpty(to)
            FlatInAutomationsEmpty.addVariant(to, FlatInAutomationsEmptyVariant.NothingYet)
            FlatInAutomationsEmpty.addSentence(to, sentence)
            FlatInAutomationsEmpty.endInAutomationsEmpty(to)
        }
        EmptyOfAutomations.NoHits -> {
            FlatInAutomationsEmpty.startInAutomationsEmpty(to)
            FlatInAutomationsEmpty.addVariant(to, FlatInAutomationsEmptyVariant.NoHits)
            FlatInAutomationsEmpty.endInAutomationsEmpty(to)
        }
        EmptyOfAutomations.Hidden -> {
            FlatInAutomationsEmpty.startInAutomationsEmpty(to)
            FlatInAutomationsEmpty.addVariant(to, FlatInAutomationsEmptyVariant.Hidden)
            FlatInAutomationsEmpty.endInAutomationsEmpty(to)
        }
        EmptyOfAutomations.NotKnown -> {
            FlatInAutomationsEmpty.startInAutomationsEmpty(to)
            FlatInAutomationsEmpty.addVariant(to, FlatInAutomationsEmptyVariant.NotKnown)
            FlatInAutomationsEmpty.endInAutomationsEmpty(to)
        }
    }

    fun inAutomationsSheet(from: SheetOfAutomations): Int {
        val card = inAutomationsCard(from.card)
        val computer = inAutomationsComputerName(from.computer)
        val cameFrom = inAutomationsCameFrom(from.cameFrom)
        val fires = inAutomationsFires(from.fires)
        val keys = places(from.keys) { inAutomationsKeyNeeded(it) }
        val runs = from.runs?.let { inAutomationsRunsInShort(it) } ?: 0
        val keptBy = from.keptBy?.let { inAutomationsKeptBy(it) } ?: 0
        val details = inAutomationsDetails(from.details)
        val asking = from.asking?.let { inAutomationsQuestion(it) } ?: 0
        FlatInAutomationsSheet.startInAutomationsSheet(to)
        FlatInAutomationsSheet.addCard(to, card)
        FlatInAutomationsSheet.addComputer(to, computer)
        FlatInAutomationsSheet.addCameFrom(to, cameFrom)
        FlatInAutomationsSheet.addFires(to, fires)
        FlatInAutomationsSheet.addEndsWithFirstMatch(to, from.endsWithFirstMatch)
        from.endsAt?.let { present { FlatInAutomationsSheet.addEndsAt(to, it) } }
        FlatInAutomationsSheet.addKeys(to, keys)
        FlatInAutomationsSheet.addRuns(to, runs)
        FlatInAutomationsSheet.addKeptBy(to, keptBy)
        FlatInAutomationsSheet.addDetails(to, details)
        FlatInAutomationsSheet.addAsking(to, asking)
        return FlatInAutomationsSheet.endInAutomationsSheet(to)
    }

    fun inAutomationsCameFrom(from: CameFromOfAutomations): Int = when (from) {
        is CameFromOfAutomations.Persona -> {
            val personaName = inAutomationsPersonaName(from.personaName)
            FlatInAutomationsCameFrom.startInAutomationsCameFrom(to)
            FlatInAutomationsCameFrom.addVariant(to, FlatInAutomationsCameFromVariant.Persona)
            FlatInAutomationsCameFrom.addPersonaName(to, personaName)
            FlatInAutomationsCameFrom.endInAutomationsCameFrom(to)
        }
        is CameFromOfAutomations.Template -> {
            val name = text(from.name)
            val title = from.title?.let { text(it.text) } ?: 0
            val by = from.by?.let { inAutomationsMaker(it) } ?: 0
            FlatInAutomationsCameFrom.startInAutomationsCameFrom(to)
            FlatInAutomationsCameFrom.addVariant(to, FlatInAutomationsCameFromVariant.Template)
            FlatInAutomationsCameFrom.addName(to, name)
            FlatInAutomationsCameFrom.addTitle(to, title)
            FlatInAutomationsCameFrom.addBy(to, by)
            FlatInAutomationsCameFrom.endInAutomationsCameFrom(to)
        }
        is CameFromOfAutomations.Installed -> {
            val installedBy = text(from.by.text)
            FlatInAutomationsCameFrom.startInAutomationsCameFrom(to)
            FlatInAutomationsCameFrom.addVariant(to, FlatInAutomationsCameFromVariant.Installed)
            FlatInAutomationsCameFrom.addInstalledBy(to, installedBy)
            from.approvedAt?.let { present { FlatInAutomationsCameFrom.addApprovedAt(to, it) } }
            FlatInAutomationsCameFrom.endInAutomationsCameFrom(to)
        }
        CameFromOfAutomations.NotKnown -> {
            FlatInAutomationsCameFrom.startInAutomationsCameFrom(to)
            FlatInAutomationsCameFrom.addVariant(to, FlatInAutomationsCameFromVariant.NotKnown)
            FlatInAutomationsCameFrom.endInAutomationsCameFrom(to)
        }
    }

    fun inAutomationsMaker(from: MakerOfAutomations): Int = when (from) {
        MakerOfAutomations.You -> {
            FlatInAutomationsMaker.startInAutomationsMaker(to)
            FlatInAutomationsMaker.addVariant(to, FlatInAutomationsMakerVariant.You)
            FlatInAutomationsMaker.endInAutomationsMaker(to)
        }
        is MakerOfAutomations.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatInAutomationsMaker.startInAutomationsMaker(to)
            FlatInAutomationsMaker.addVariant(to, FlatInAutomationsMakerVariant.Fonso)
            FlatInAutomationsMaker.addFonso(to, fonso)
            FlatInAutomationsMaker.endInAutomationsMaker(to)
        }
    }

    fun inAutomationsFires(from: FiresOfAutomations): Int {
        val on = inAutomationsFiresOn(from.on)
        val line = from.line?.let { text(it.text) } ?: 0
        FlatInAutomationsFires.startInAutomationsFires(to)
        FlatInAutomationsFires.addOn(to, on)
        FlatInAutomationsFires.addLine(to, line)
        return FlatInAutomationsFires.endInAutomationsFires(to)
    }

    fun inAutomationsFiresOn(from: FiresOnOfAutomations): Int = when (from) {
        is FiresOnOfAutomations.Once -> {
            FlatInAutomationsFiresOn.startInAutomationsFiresOn(to)
            FlatInAutomationsFiresOn.addVariant(to, FlatInAutomationsFiresOnVariant.Once)
            FlatInAutomationsFiresOn.addAt(to, from.at)
            FlatInAutomationsFiresOn.endInAutomationsFiresOn(to)
        }
        is FiresOnOfAutomations.Daily -> {
            val zone = text(from.zone)
            FlatInAutomationsFiresOn.startInAutomationsFiresOn(to)
            FlatInAutomationsFiresOn.addVariant(to, FlatInAutomationsFiresOnVariant.Daily)
            FlatInAutomationsFiresOn.addOnWeekdays(to, from.onWeekdays)
            FlatInAutomationsFiresOn.addHour(to, from.hour)
            FlatInAutomationsFiresOn.addMinute(to, from.minute)
            FlatInAutomationsFiresOn.addZone(to, zone)
            FlatInAutomationsFiresOn.endInAutomationsFiresOn(to)
        }
        is FiresOnOfAutomations.Weekly -> {
            val zone = text(from.zone)
            FlatInAutomationsFiresOn.startInAutomationsFiresOn(to)
            FlatInAutomationsFiresOn.addVariant(to, FlatInAutomationsFiresOnVariant.Weekly)
            FlatInAutomationsFiresOn.addDay(to, from.day.ordinal)
            FlatInAutomationsFiresOn.addHour(to, from.hour)
            FlatInAutomationsFiresOn.addMinute(to, from.minute)
            FlatInAutomationsFiresOn.addZone(to, zone)
            FlatInAutomationsFiresOn.endInAutomationsFiresOn(to)
        }
        is FiresOnOfAutomations.Every -> {
            FlatInAutomationsFiresOn.startInAutomationsFiresOn(to)
            FlatInAutomationsFiresOn.addVariant(to, FlatInAutomationsFiresOnVariant.Every)
            FlatInAutomationsFiresOn.addSeconds(to, from.seconds)
            FlatInAutomationsFiresOn.endInAutomationsFiresOn(to)
        }
        is FiresOnOfAutomations.Event -> {
            val module = text(from.module)
            val name = text(from.name)
            FlatInAutomationsFiresOn.startInAutomationsFiresOn(to)
            FlatInAutomationsFiresOn.addVariant(to, FlatInAutomationsFiresOnVariant.Event)
            FlatInAutomationsFiresOn.addModule(to, module)
            FlatInAutomationsFiresOn.addName(to, name)
            FlatInAutomationsFiresOn.endInAutomationsFiresOn(to)
        }
        FiresOnOfAutomations.AsItSays -> {
            FlatInAutomationsFiresOn.startInAutomationsFiresOn(to)
            FlatInAutomationsFiresOn.addVariant(to, FlatInAutomationsFiresOnVariant.AsItSays)
            FlatInAutomationsFiresOn.endInAutomationsFiresOn(to)
        }
    }

    fun inAutomationsKeyNeeded(from: KeyNeededOfAutomations): Int {
        val provider = text(from.provider)
        val connection = text(from.connection.text)
        FlatInAutomationsKeyNeeded.startInAutomationsKeyNeeded(to)
        FlatInAutomationsKeyNeeded.addProvider(to, provider)
        FlatInAutomationsKeyNeeded.addConnection(to, connection)
        from.until?.let { present { FlatInAutomationsKeyNeeded.addUntil(to, it) } }
        return FlatInAutomationsKeyNeeded.endInAutomationsKeyNeeded(to)
    }

    fun inAutomationsRunsInShort(from: RunsInShortOfAutomations): Int {
        val heading = all.sentences.inSentencesSentence(from.heading)
        val says = inAutomationsLastRuns(from.says)
        FlatInAutomationsRunsInShort.startInAutomationsRunsInShort(to)
        FlatInAutomationsRunsInShort.addHeading(to, heading)
        FlatInAutomationsRunsInShort.addSays(to, says)
        return FlatInAutomationsRunsInShort.endInAutomationsRunsInShort(to)
    }

    fun inAutomationsLastRuns(from: LastRunsOfAutomations): Int = when (from) {
        is LastRunsOfAutomations.Never -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInAutomationsLastRuns.startInAutomationsLastRuns(to)
            FlatInAutomationsLastRuns.addVariant(to, FlatInAutomationsLastRunsVariant.Never)
            FlatInAutomationsLastRuns.addSentence(to, sentence)
            FlatInAutomationsLastRuns.endInAutomationsLastRuns(to)
        }
        is LastRunsOfAutomations.Ran -> {
            val label = all.sentences.inSentencesSentence(from.label)
            val result = all.sentences.inSentencesSentence(from.result)
            FlatInAutomationsLastRuns.startInAutomationsLastRuns(to)
            FlatInAutomationsLastRuns.addVariant(to, FlatInAutomationsLastRunsVariant.Ran)
            FlatInAutomationsLastRuns.addLabel(to, label)
            FlatInAutomationsLastRuns.addResult(to, result)
            FlatInAutomationsLastRuns.addHasFailed(to, from.hasFailed)
            from.lastFailure?.let { present { FlatInAutomationsLastRuns.addLastFailure(to, it) } }
            FlatInAutomationsLastRuns.endInAutomationsLastRuns(to)
        }
    }

    fun inAutomationsKeptBy(from: KeptByOfAutomations): Int = when (from) {
        is KeptByOfAutomations.Persona -> {
            val personaName = inAutomationsPersonaName(from.personaName)
            FlatInAutomationsKeptBy.startInAutomationsKeptBy(to)
            FlatInAutomationsKeptBy.addVariant(to, FlatInAutomationsKeptByVariant.Persona)
            FlatInAutomationsKeptBy.addPersonaName(to, personaName)
            FlatInAutomationsKeptBy.endInAutomationsKeptBy(to)
        }
        is KeptByOfAutomations.Module -> {
            val text = text(from.text)
            FlatInAutomationsKeptBy.startInAutomationsKeptBy(to)
            FlatInAutomationsKeptBy.addVariant(to, FlatInAutomationsKeptByVariant.Module)
            FlatInAutomationsKeptBy.addText(to, text)
            FlatInAutomationsKeptBy.endInAutomationsKeptBy(to)
        }
        KeptByOfAutomations.Other -> {
            FlatInAutomationsKeptBy.startInAutomationsKeptBy(to)
            FlatInAutomationsKeptBy.addVariant(to, FlatInAutomationsKeptByVariant.Other)
            FlatInAutomationsKeptBy.endInAutomationsKeptBy(to)
        }
    }

    fun inAutomationsDetails(from: DetailsOfAutomations): Int = when (from) {
        DetailsOfAutomations.Reading -> {
            FlatInAutomationsDetails.startInAutomationsDetails(to)
            FlatInAutomationsDetails.addVariant(to, FlatInAutomationsDetailsVariant.Reading)
            FlatInAutomationsDetails.endInAutomationsDetails(to)
        }
        DetailsOfAutomations.NotRead -> {
            FlatInAutomationsDetails.startInAutomationsDetails(to)
            FlatInAutomationsDetails.addVariant(to, FlatInAutomationsDetailsVariant.NotRead)
            FlatInAutomationsDetails.endInAutomationsDetails(to)
        }
        DetailsOfAutomations.NotYet -> {
            FlatInAutomationsDetails.startInAutomationsDetails(to)
            FlatInAutomationsDetails.addVariant(to, FlatInAutomationsDetailsVariant.NotYet)
            FlatInAutomationsDetails.endInAutomationsDetails(to)
        }
        DetailsOfAutomations.Gone -> {
            FlatInAutomationsDetails.startInAutomationsDetails(to)
            FlatInAutomationsDetails.addVariant(to, FlatInAutomationsDetailsVariant.Gone)
            FlatInAutomationsDetails.endInAutomationsDetails(to)
        }
        is DetailsOfAutomations.Here -> {
            val full = inAutomationsFull(from.full)
            FlatInAutomationsDetails.startInAutomationsDetails(to)
            FlatInAutomationsDetails.addVariant(to, FlatInAutomationsDetailsVariant.Here)
            FlatInAutomationsDetails.addFull(to, full)
            FlatInAutomationsDetails.endInAutomationsDetails(to)
        }
    }

    fun inAutomationsFull(from: FullOfAutomations): Int {
        val changes = from.changes?.let { text(it.text) } ?: 0
        val explanation = from.explanation?.let { text(it.text) } ?: 0
        val runs = places(from.runs) { inAutomationsRun(it) }
        val installs = places(from.installs) { inAutomationsInstall(it) }
        val manifest = from.manifest?.let { text(it.text) } ?: 0
        FlatInAutomationsFull.startInAutomationsFull(to)
        FlatInAutomationsFull.addChanges(to, changes)
        FlatInAutomationsFull.addExplanation(to, explanation)
        FlatInAutomationsFull.addRuns(to, runs)
        FlatInAutomationsFull.addInstalls(to, installs)
        FlatInAutomationsFull.addUnreadable(to, from.unreadable)
        FlatInAutomationsFull.addManifest(to, manifest)
        return FlatInAutomationsFull.endInAutomationsFull(to)
    }

    fun inAutomationsRun(from: RunOfAutomations): Int {
        val id = text(from.id)
        val began = inAutomationsBegan(from.began)
        val outcome = from.outcome?.let { inAutomationsOutcome(it) } ?: 0
        val error = from.error?.let { text(it.text) } ?: 0
        FlatInAutomationsRun.startInAutomationsRun(to)
        FlatInAutomationsRun.addId(to, id)
        FlatInAutomationsRun.addBegan(to, began)
        from.at?.let { present { FlatInAutomationsRun.addAt(to, it) } }
        from.endedAt?.let { present { FlatInAutomationsRun.addEndedAt(to, it) } }
        FlatInAutomationsRun.addOutcome(to, outcome)
        FlatInAutomationsRun.addError(to, error)
        return FlatInAutomationsRun.endInAutomationsRun(to)
    }

    fun inAutomationsBegan(from: BeganOfAutomations): Int = when (from) {
        BeganOfAutomations.Schedule -> {
            FlatInAutomationsBegan.startInAutomationsBegan(to)
            FlatInAutomationsBegan.addVariant(to, FlatInAutomationsBeganVariant.Schedule)
            FlatInAutomationsBegan.endInAutomationsBegan(to)
        }
        BeganOfAutomations.ByHand -> {
            FlatInAutomationsBegan.startInAutomationsBegan(to)
            FlatInAutomationsBegan.addVariant(to, FlatInAutomationsBeganVariant.ByHand)
            FlatInAutomationsBegan.endInAutomationsBegan(to)
        }
        is BeganOfAutomations.Event -> {
            val theirWords = text(from.theirWords.text)
            FlatInAutomationsBegan.startInAutomationsBegan(to)
            FlatInAutomationsBegan.addVariant(to, FlatInAutomationsBeganVariant.Event)
            FlatInAutomationsBegan.addTheirWords(to, theirWords)
            FlatInAutomationsBegan.endInAutomationsBegan(to)
        }
        BeganOfAutomations.NotKnown -> {
            FlatInAutomationsBegan.startInAutomationsBegan(to)
            FlatInAutomationsBegan.addVariant(to, FlatInAutomationsBeganVariant.NotKnown)
            FlatInAutomationsBegan.endInAutomationsBegan(to)
        }
    }

    fun inAutomationsInstall(from: InstallOfAutomations): Int {
        val askedBy = from.askedBy?.let { inAutomationsMaker(it) } ?: 0
        val approval = from.approval?.let { inAutomationsApproval(it) } ?: 0
        val state = inAutomationsInstallState(from.state)
        FlatInAutomationsInstall.startInAutomationsInstall(to)
        FlatInAutomationsInstall.addVersion(to, from.version)
        FlatInAutomationsInstall.addAskedBy(to, askedBy)
        from.askedAt?.let { present { FlatInAutomationsInstall.addAskedAt(to, it) } }
        FlatInAutomationsInstall.addApproval(to, approval)
        FlatInAutomationsInstall.addState(to, state)
        from.decidedAt?.let { present { FlatInAutomationsInstall.addDecidedAt(to, it) } }
        return FlatInAutomationsInstall.endInAutomationsInstall(to)
    }

    fun inAutomationsApproval(from: ApprovalOfAutomations): Int = when (from) {
        ApprovalOfAutomations.Card -> {
            FlatInAutomationsApproval.startInAutomationsApproval(to)
            FlatInAutomationsApproval.addVariant(to, FlatInAutomationsApprovalVariant.Card)
            FlatInAutomationsApproval.endInAutomationsApproval(to)
        }
        is ApprovalOfAutomations.EarlierCard -> {
            FlatInAutomationsApproval.startInAutomationsApproval(to)
            FlatInAutomationsApproval.addVariant(to, FlatInAutomationsApprovalVariant.EarlierCard)
            from.from?.let { present { FlatInAutomationsApproval.addFrom(to, it) } }
            FlatInAutomationsApproval.endInAutomationsApproval(to)
        }
        is ApprovalOfAutomations.Rule -> {
            val theirWords = from.theirWords?.let { text(it.text) } ?: 0
            FlatInAutomationsApproval.startInAutomationsApproval(to)
            FlatInAutomationsApproval.addVariant(to, FlatInAutomationsApprovalVariant.Rule)
            FlatInAutomationsApproval.addTheirWords(to, theirWords)
            FlatInAutomationsApproval.endInAutomationsApproval(to)
        }
        ApprovalOfAutomations.Other -> {
            FlatInAutomationsApproval.startInAutomationsApproval(to)
            FlatInAutomationsApproval.addVariant(to, FlatInAutomationsApprovalVariant.Other)
            FlatInAutomationsApproval.endInAutomationsApproval(to)
        }
    }

    fun inAutomationsInstallState(from: InstallStateOfAutomations): Int = when (from) {
        InstallStateOfAutomations.Pending -> {
            FlatInAutomationsInstallState.startInAutomationsInstallState(to)
            FlatInAutomationsInstallState.addVariant(to, FlatInAutomationsInstallStateVariant.Pending)
            FlatInAutomationsInstallState.endInAutomationsInstallState(to)
        }
        InstallStateOfAutomations.Approved -> {
            FlatInAutomationsInstallState.startInAutomationsInstallState(to)
            FlatInAutomationsInstallState.addVariant(to, FlatInAutomationsInstallStateVariant.Approved)
            FlatInAutomationsInstallState.endInAutomationsInstallState(to)
        }
        InstallStateOfAutomations.Declined -> {
            FlatInAutomationsInstallState.startInAutomationsInstallState(to)
            FlatInAutomationsInstallState.addVariant(to, FlatInAutomationsInstallStateVariant.Declined)
            FlatInAutomationsInstallState.endInAutomationsInstallState(to)
        }
        is InstallStateOfAutomations.NotInstalled -> {
            FlatInAutomationsInstallState.startInAutomationsInstallState(to)
            FlatInAutomationsInstallState.addVariant(to, FlatInAutomationsInstallStateVariant.NotInstalled)
            FlatInAutomationsInstallState.addDecline(to, from.decline.ordinal)
            FlatInAutomationsInstallState.endInAutomationsInstallState(to)
        }
        InstallStateOfAutomations.Expired -> {
            FlatInAutomationsInstallState.startInAutomationsInstallState(to)
            FlatInAutomationsInstallState.addVariant(to, FlatInAutomationsInstallStateVariant.Expired)
            FlatInAutomationsInstallState.endInAutomationsInstallState(to)
        }
        InstallStateOfAutomations.Rejected -> {
            FlatInAutomationsInstallState.startInAutomationsInstallState(to)
            FlatInAutomationsInstallState.addVariant(to, FlatInAutomationsInstallStateVariant.Rejected)
            FlatInAutomationsInstallState.endInAutomationsInstallState(to)
        }
        InstallStateOfAutomations.Stale -> {
            FlatInAutomationsInstallState.startInAutomationsInstallState(to)
            FlatInAutomationsInstallState.addVariant(to, FlatInAutomationsInstallStateVariant.Stale)
            FlatInAutomationsInstallState.endInAutomationsInstallState(to)
        }
        is InstallStateOfAutomations.Other -> {
            val word = from.word?.let { text(it) } ?: 0
            FlatInAutomationsInstallState.startInAutomationsInstallState(to)
            FlatInAutomationsInstallState.addVariant(to, FlatInAutomationsInstallStateVariant.Other)
            FlatInAutomationsInstallState.addWord(to, word)
            FlatInAutomationsInstallState.endInAutomationsInstallState(to)
        }
    }

    fun inAutomationsQuestion(from: QuestionOfAutomations): Int {
        val key = inAutomationsAutomationKey(from.key)
        val name = inAutomationsName(from.name)
        val computer = inAutomationsComputerName(from.computer)
        FlatInAutomationsQuestion.startInAutomationsQuestion(to)
        FlatInAutomationsQuestion.addId(to, from.id.number)
        FlatInAutomationsQuestion.addKey(to, key)
        FlatInAutomationsQuestion.addName(to, name)
        FlatInAutomationsQuestion.addComputer(to, computer)
        FlatInAutomationsQuestion.addForEveryFonso(to, from.forEveryFonso)
        return FlatInAutomationsQuestion.endInAutomationsQuestion(to)
    }
}
