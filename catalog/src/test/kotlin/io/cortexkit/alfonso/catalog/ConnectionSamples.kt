package io.cortexkit.alfonso.catalog

import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.connections.ActionChoice
import io.cortexkit.alfonso.bridge.connections.Approve
import io.cortexkit.alfonso.bridge.connections.ComputerName
import io.cortexkit.alfonso.bridge.connections.ConnectionKey
import io.cortexkit.alfonso.bridge.connections.ConnectionPage
import io.cortexkit.alfonso.bridge.connections.DraftPage
import io.cortexkit.alfonso.bridge.connections.Effect
import io.cortexkit.alfonso.bridge.connections.Facts
import io.cortexkit.alfonso.bridge.connections.HistoryItem
import io.cortexkit.alfonso.bridge.connections.HistoryPage
import io.cortexkit.alfonso.bridge.connections.ListPage
import io.cortexkit.alfonso.bridge.connections.ListRow
import io.cortexkit.alfonso.bridge.connections.Listing
import io.cortexkit.alfonso.bridge.connections.Note
import io.cortexkit.alfonso.bridge.connections.PartOfPolicies
import io.cortexkit.alfonso.bridge.connections.PartOfTools
import io.cortexkit.alfonso.bridge.connections.Policies
import io.cortexkit.alfonso.bridge.connections.Reach
import io.cortexkit.alfonso.bridge.connections.Reached
import io.cortexkit.alfonso.bridge.connections.RefusedBecause
import io.cortexkit.alfonso.bridge.connections.Removal
import io.cortexkit.alfonso.bridge.connections.RuleAction
import io.cortexkit.alfonso.bridge.connections.RuleEffect
import io.cortexkit.alfonso.bridge.connections.RuleRow
import io.cortexkit.alfonso.bridge.connections.RuleSentence
import io.cortexkit.alfonso.bridge.connections.RuleSheet
import io.cortexkit.alfonso.bridge.connections.Seen
import io.cortexkit.alfonso.bridge.connections.SettingChoice
import io.cortexkit.alfonso.bridge.connections.SettingFrom
import io.cortexkit.alfonso.bridge.connections.SettingName
import io.cortexkit.alfonso.bridge.connections.SettingNow
import io.cortexkit.alfonso.bridge.connections.SettingRow
import io.cortexkit.alfonso.bridge.connections.Stamp
import io.cortexkit.alfonso.bridge.connections.Standing
import io.cortexkit.alfonso.bridge.connections.State
import io.cortexkit.alfonso.bridge.connections.TargetKind
import io.cortexkit.alfonso.bridge.connections.TheirWords
import io.cortexkit.alfonso.bridge.connections.Title
import io.cortexkit.alfonso.bridge.connections.ToolCounts
import io.cortexkit.alfonso.bridge.connections.ToolKey
import io.cortexkit.alfonso.bridge.connections.ToolLabel
import io.cortexkit.alfonso.bridge.connections.ToolRow
import io.cortexkit.alfonso.bridge.connections.ToolStanding
import io.cortexkit.alfonso.bridge.connections.ToolSwitch
import io.cortexkit.alfonso.bridge.connections.Tools
import io.cortexkit.alfonso.bridge.connections.ToolsPage
import io.cortexkit.alfonso.bridge.connections.UseId
import io.cortexkit.alfonso.bridge.connections.UseRow
import io.cortexkit.alfonso.bridge.connections.UsesState
import io.cortexkit.alfonso.bridge.connections.Verdict
import io.cortexkit.alfonso.bridge.connections.WaitsBecause
import io.cortexkit.alfonso.bridge.connections.Who
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.features.ConnectionsPage
import io.cortexkit.alfonso.bridge.features.FaceOf
import io.cortexkit.alfonso.bridge.features.OpenConnection
import io.cortexkit.alfonso.bridge.permissions.ComputerName as SheetComputer
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.QuestionId
import io.cortexkit.alfonso.bridge.permissions.Sheet
import io.cortexkit.alfonso.bridge.permissions.SheetPart
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.bridge.permissions.SignedChange
import io.cortexkit.alfonso.bridge.signed.Computer
import io.cortexkit.alfonso.bridge.signed.PermissionLine

// The invented connections of the approved pictures.

internal val onStudio = ComputerName(studio.key, "studio", null)
internal val onHomePc = ComputerName(homePc.key, "home-pc", null)

internal fun words(text: String) = TheirWords(text)
internal fun title(name: String, account: String? = null, purpose: String? = null, address: String? = null) =
    Title(words(name), purpose?.let(::words), account?.let(::words), address?.let(::words))

private fun listed(app: String, title: Title, computer: ComputerName, state: State = State.Active, waiting: Long = 0, site: String? = null) =
    ListRow(ConnectionKey(computer.key, app), Seen(Bytes(byteArrayOf(1))), title, computer, app, site, state, null, waiting, false)

internal val connections = listOf(
    listed("gmail", title("Gmail", "mila@harbour.example"), onStudio),
    listed("cortexkit__google_calendar", title("Google Calendar", "mila@harbour.example"), onStudio),
    listed("ck__notion", title("Notion", "mila@harbour.example", "Harbour walk"), onStudio, State.NeedsSignIn),
    listed("ck__linear", title("Linear", "harbour"), onHomePc),
    listed("added__teamdocs", title("Teamdocs", address = "docs.harbour.example"), onHomePc, waiting = 2, site = "https://docs.harbour.example/mcp"),
)
internal val allConnections = ListPage(connections, listOf(Note.NotAnswering(ComputerName(attic.key, "attic", null))), false, false)

private val choices = listOf(SettingChoice(Effect.AskFirst, false, false), SettingChoice(Effect.Allow, false, true), SettingChoice(Effect.Block, false, false))
internal fun setting(action: String, name: String, effect: Effect, from: SettingFrom? = null, mail: Boolean = false) =
    SettingRow(action, Stamp(4), SettingName.Action(words(name)), SettingNow.Is(effect), from, mail, choices.map { it.copy(isSet = from == null && it.effect == effect) }, false)

private val juniper = Who.Fonso(fonsos[0].id, "Juniper")
private val wren = Who.Fonso(fonsos[1].id, "Wren")
internal val mayMail = RuleRow(
    "rule-1", Stamp(6), juniper, RuleAction.One(words("Send mail")), Reach.AnyoneAt(words("harbour-print.example")), RuleEffect.Allow, null, false, true, Removal.Offered(asksThePerson = false),
)
internal val policies = Policies(
    listOf(
        setting("read", "Read mail", Effect.Allow, SettingFrom.Default), setting("draft", "Write drafts", Effect.Allow), setting("send", "Send mail", Effect.AskFirst, mail = true),
        setting("delete", "Delete mail", Effect.Block),
    ),
    listOf(mayMail), noRules = false, unreadableRules = 0, omittedRules = 0, mailIsApart = false, canAddRule = true,
)

private const val MINUTE = 60_000L
private const val HOUR = 60 * MINUTE
internal fun use(id: Long, action: String, at: Long, who: Who = juniper, to: Reached = Reached.Nothing, verdict: Verdict = Verdict.Allowed, because: RefusedBecause? = null) =
    UseRow(UseId(id), words(action), to, who, at, verdict, because, null)
private val print = Reached.One(words("orders@harbour-print.example"))

/** 14:06 is now in every picture. */
internal val uses = listOf(
    use(9, "Send mail", AT - 18 * MINUTE, to = print), use(8, "Send mail", AT - 25 * MINUTE, to = Reached.Addresses(2), verdict = Verdict.Waits), use(7, "Read mail", AT - 166 * MINUTE, wren),
    use(6, "Delete mail", AT - 20 * HOUR - 4 * MINUTE, wren, verdict = Verdict.Refused, because = RefusedBecause.Setting), use(5, "Write drafts", AT - 21 * HOUR - 36 * MINUTE),
    use(4, "Send mail", AT - 28 * HOUR - 54 * MINUTE, to = Reached.One(words("news@tickets.example")), verdict = Verdict.Refused, because = RefusedBecause.Person),
)
internal val allIsRead = UsesState(reading = false, cantRead = false, someUnreadable = false, nothing = false)

internal val gmailFacts = Facts(connections[0].title, State.Active, null, null, "gmail", null, null, true, null, null, null)
internal val gmail = ConnectionPage(
    connections[0].key, Standing.Here, false, onStudio, true, gmailFacts, true, null, PartOfPolicies.Is(policies), null, listOf(uses[0], uses[2]), allIsRead,
)
internal val teamdocs = gmail.copy(
    key = connections[4].key, computer = onHomePc, facts = gmailFacts.copy(title = connections[4].title, site = connections[4].site, app = "added__teamdocs", tools = ToolCounts(3, 2), askForAccess = null), uses = emptyList(),
    usesState = allIsRead.copy(nothing = true),
)

internal fun at(key: ConnectionKey) = OpenConnection(key, connections.find { it.key == key }?.seen)
internal fun connections(one: ConnectionPage? = null, at: ConnectionsAt = one?.let { ConnectionsAt.One(at(it.key)) } ?: ConnectionsAt.List, list: ListPage = allConnections) =
    ConnectionsPage(
        at = at,
        list = list,
        one = one,
        problemExplanation = null,
        changeExplanation = null,
        draftExplanation = null,
        tools = null,
        history = null,
        draft = null,
        onlyHere = null,
        ruleSheet = null,
        cannotSign = null,
        sharing = null,
        oneUse = null,
        isChanging = false,
        isAdding = false,
        faces = fonsos.map { FaceOf(it.id, face(it.id.text)) },
    )

private fun tool(name: String, label: ToolLabel, standing: ToolStanding, description: String? = null, switch: ToolSwitch? = ToolSwitch.Off) =
    ToolRow(ToolKey(name, "r1"), words(name), description?.let(::words), label, standing, null, switch, false)
private val waits = ToolStanding.Waits(WaitsBecause.New, canBeApproved = true, chosen = true, isNewHere = false)
private val changes = ToolLabel.Changes(false)
internal val tools = Tools(
    Listing.Listed,
    listOf(tool("move_page", changes, waits, "Moves a page to another space.", null), tool("list_comments", ToolLabel.Reads, waits, "Reads the comments of a page.", null)),
    listOf(
        tool("search_pages", ToolLabel.Reads, ToolStanding.Usable, "Searches all pages."), tool("read_page", ToolLabel.Reads, ToolStanding.Usable), tool("write_page", changes, ToolStanding.Usable),
        tool("delete_page", changes, ToolStanding.SwitchedOff, switch = ToolSwitch.On),
    ),
    0, Approve(Stamp(8), 2, 2, false),
)
internal fun toolsPage(of: Tools = tools, one: ConnectionPage = teamdocs) = connections(one, ConnectionsAt.Tools(at(one.key))).copy(tools = ToolsPage(PartOfTools.Is(of), true, null))
internal fun historyPage(items: List<HistoryItem> = uses.map { HistoryItem.Use(it) }, state: UsesState = allIsRead) =
    connections(gmail.copy(namesComputer = false), ConnectionsAt.History(at(gmail.key))).copy(history = HistoryPage(items, state))

internal val webreader = gmail.copy(
    facts = gmailFacts.copy(title = title("Webreader")),
    policies = PartOfPolicies.Is(policies.copy(settings = listOf(setting("open", "Open pages", Effect.AskFirst, SettingFrom.Default), setting("shot", "Take a picture of a page", Effect.Allow)), rules = emptyList(), noRules = true)),
)
private val opens = ActionChoice("open", RuleAction.One(words("Open pages")))
internal val draft = DraftPage(
    Stamp(3), title("Webreader"), RuleEffect.Allow, juniper, listOf(Who.AnyFonso, juniper, wren), opens, listOf(ActionChoice("every", RuleAction.Every(false)), opens), TargetKind.Site, listOf(TargetKind.Site),
    "harbour-tickets.example", true, true, null, null,
    RuleSentence(juniper, RuleEffect.Allow, opens.action, null, Reach.SiteAndBelow(words("harbour-tickets.example"))), true, true, null,
)
internal val emptyDraft = draft.copy(who = null, action = null, kind = null, kindChoices = emptyList(), text = "", wholeDomain = false, canBeWholeDomain = false, rule = null, canAdd = false, asksThePerson = false)

/** With one rule that names no address, because the action has none. */
internal val readsEveryTime = gmail.copy(policies = PartOfPolicies.Is(policies.copy(rules = listOf(mayMail.copy(action = RuleAction.One(words("Read mail")), reach = Reach.Everything)))))

/** A rule for one action without a target: the only kind that can count on all computers. */
internal val anyPage = draft.copy(
    kind = null, kindChoices = emptyList(), text = "", wholeDomain = false, canBeWholeDomain = false, asksThePerson = false, rule = RuleSentence(juniper, RuleEffect.Allow, opens.action, null, Reach.Everything),
)

private fun computer(name: String, needsId: Boolean = false) = Computer(name.padEnd(32, '0'), name, name, name.take(4), needsId)

/** The sheet over [anyPage]. */
internal fun asks(id: Long = 5, lines: Int = 1, takesATap: Boolean = false, hasChanged: Boolean = false, state: SheetState = SheetState.Ready, needsId: Boolean = false) = RuleSheet(
    Sheet(
        QuestionId(id), SignedChange.Confirm, SheetComputer(studio.key, "studio", null), HolderKey.Fonso(fonsos[0].id), "Juniper", needsId,
        listOf(
            SheetPart(
                (1..lines).map { PermissionLine("Juniper may use “Open pages” of Webreader without asking" + if (lines == 1) "." else ", part $it.", listOf("@cortexkit/plugin-webreader")) },
                listOf(computer("studio"), computer("home-pc"), computer("attic"), computer("boat")), AT + 30 * DAY,
            ),
        ),
        false, null, emptyList(), false, emptyList(), emptyList(), state,
    ),
    hasChanged, takesATap,
)
