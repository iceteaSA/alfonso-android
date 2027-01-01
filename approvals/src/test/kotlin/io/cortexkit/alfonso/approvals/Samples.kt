package io.cortexkit.alfonso.approvals

import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.approval.At as CardAt
import io.cortexkit.alfonso.bridge.approval.*
import io.cortexkit.alfonso.bridge.approval.Target
import io.cortexkit.alfonso.bridge.signed.Ability
import io.cortexkit.alfonso.bridge.signed.Applies
import io.cortexkit.alfonso.bridge.signed.Asker
import io.cortexkit.alfonso.bridge.signed.Automation
import io.cortexkit.alfonso.bridge.signed.Change
import io.cortexkit.alfonso.bridge.signed.Choice
import io.cortexkit.alfonso.bridge.signed.Compared
import io.cortexkit.alfonso.bridge.signed.Computer
import io.cortexkit.alfonso.bridge.signed.Decision
import io.cortexkit.alfonso.bridge.signed.Destination
import io.cortexkit.alfonso.bridge.signed.Effect
import io.cortexkit.alfonso.bridge.signed.Facts
import io.cortexkit.alfonso.bridge.signed.Holder
import io.cortexkit.alfonso.bridge.signed.Install
import io.cortexkit.alfonso.bridge.signed.InstallPermission
import io.cortexkit.alfonso.bridge.signed.InstallRequest
import io.cortexkit.alfonso.bridge.signed.InstallWants
import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.bridge.signed.Named
import io.cortexkit.alfonso.bridge.signed.Permission
import io.cortexkit.alfonso.bridge.signed.PermissionLine
import io.cortexkit.alfonso.bridge.signed.Reach
import io.cortexkit.alfonso.bridge.signed.Record
import io.cortexkit.alfonso.bridge.signed.Request
import io.cortexkit.alfonso.bridge.signed.Resource
import io.cortexkit.alfonso.bridge.signed.ResourceKind
import io.cortexkit.alfonso.bridge.signed.Row
import io.cortexkit.alfonso.bridge.signed.Rule
import io.cortexkit.alfonso.bridge.signed.RunsOn
import io.cortexkit.alfonso.bridge.signed.SecretUse
import io.cortexkit.alfonso.bridge.signed.Settings
import io.cortexkit.alfonso.bridge.signed.Subject
import io.cortexkit.alfonso.bridge.signed.SubjectKind
import io.cortexkit.alfonso.bridge.signed.Undoable
import io.cortexkit.alfonso.bridge.signed.Use
import io.cortexkit.alfonso.bridge.signed.Value
import io.cortexkit.alfonso.bridge.signed.Vault
import io.cortexkit.alfonso.bridge.signed.VaultAccess
import io.cortexkit.alfonso.bridge.signed.VaultChange
import io.cortexkit.alfonso.bridge.signed.VaultEntries
import io.cortexkit.alfonso.bridge.signed.VaultGrant
import io.cortexkit.alfonso.bridge.signed.VaultRight
import io.cortexkit.alfonso.bridge.signed.Wants
import io.cortexkit.alfonso.bridge.ticklist.Mark
import io.cortexkit.alfonso.bridge.signed.Part as AskingPart
import io.cortexkit.alfonso.bridge.signed.Source as SettingSource
import io.cortexkit.alfonso.bridge.signed.Who as InVault

// The pages of the approved pictures, with the same invented names and texts.

/** The same moment as in every picture, on the clock that nobody can set. */
internal const val STEADY = 86_400_000L
internal const val MINUTE = 60_000L
internal val juniperFace = Face("juniper.png", null)

private fun fonso(name: String) = Who.Fonso(Fonso("agent_${name.lowercase()}", name, needsId = false))

internal fun words(text: String) = CardText(text, CardAt.Piece)

internal fun offer(id: String, label: String, allows: Boolean = true, check: Boolean = false) =
    Offer(id, CardText(label, CardAt.Piece), null, allows, isDangerous = false, takesTwoTaps = false, isArmed = false, needsCheck = check, signs = null, pale = null, isReady = true, thenATapIsEnough = false, waitsForTheEnd = false)

internal fun what(kind: Kind = Kind.Consent, title: String? = null, prompt: String? = null, facts: List<Fact> = emptyList(), target: Target? = null, command: Command? = null) = What(
    kind, media = null, spending = null, title?.let(::words), prompt?.let(::words), target, command, null, null, facts,
    explanation = null, changes = null, warnings = emptyList(), comparison = null, capabilities = emptyList(), preview = null, source = null,
    dryRun = null, field = null, hasSignIn = false,
)

internal fun page(who: Who?, computer: String, what: What?, options: List<Offer> = emptyList(), state: State = State.Open(null), signed: Signed? = null) = Page(
    "el_1", Version(1), ChoicesVersion(1), state, Place.On(computer), who, filedBy = null, what, End.At(STEADY + 9 * MINUTE), null, Silence.NotSaid, emptyList(), null, null, null,
    false, options, folderChoice = null, onlyDecline = null, signed = signed, keyNote = null, line = null,
)

private fun sampleParagraph(text: String) = Paragraph(listOf(Part.Words(text)))

private fun commandParts(command: String, folder: String, shell: String) =
    CommandParts(command.split('\n').map(::sampleParagraph), sampleParagraph(folder), sampleParagraph(shell))

internal fun typed(state: io.cortexkit.alfonso.bridge.approval.FieldState, cleared: Boolean = false): Page {
    val field = io.cortexkit.alfonso.bridge.approval.Field(Version(2), words("Passphrase for key garden"), words("Code Tools"), 16, state, cleared)
    val command = Command(words("ssh mira@host.example"), words("/home/mira/garden"), words(""), commandParts("ssh mira@host.example", "/home/mira/garden", ""), "credentials", false,
        words(""), words("The command is shown as filed."))
    return page(fonso("Tally"), "home-pc", what(title = "Type the passphrase to sign in?", prompt = "The program unlocks the key once.", command = command).copy(field = field),
        listOf(offer("send", "Send").copy(isReady = state == io.cortexkit.alfonso.bridge.approval.FieldState.Ready), offer("decline", "Decline", allows = false)))
        .copy(line = if (cleared) Line.NotSent else null)
}

// ---- 80 to 83: an email ----

private val MAIL = """To: office@harbour-print.example
Cc: mila@example.com
Subject: Handout for the harbour walk

Hello,

the handout for the harbour walk is ready to print. The file is attached.

  Copies:  400
  Paper:   A5, folded once, 120 g
  Colors:  both sides

Please send us a first copy by Tuesday, so that we can check the map. The upper path has to be readable in the evening light.

The invoice goes to the harbour office, as last time. The number of the order is HW-0417.

If the 120 g paper is out of stock, 135 g is fine, too. Please don’t go below 120 g: the wind takes everything lighter.

Kind regards,
Mila"""

internal val mailText = OpenedText(TextId(7), MAIL.split("\n").map { Paragraph(if (it.isEmpty()) emptyList() else listOf(Part.Words(it))) })

/** One of its signs can't be seen, and turns the rest of the line. */
internal val trickText = OpenedText(
    TextId(7), listOf(Paragraph(listOf(Part.Words("To: office@harbour-print.example"))), Paragraph(emptyList()), Paragraph(listOf(Part.Words("Please pay "), Part.Code("\\u202e"), Part.Words("fdp.eciovni today.")))),
)

internal fun mail(how: TextIs): Page {
    val isRead = (how as? TextIs.Here)?.wasRead == true
    val isGone = how == TextIs.Failed || how == TextIs.NotOnThisPhone
    val yes = offer("send", "Send it", check = true).copy(isReady = isRead)
    return page(
        fonso("Juniper"), "home-pc",
        what(title = "Send this email?", prompt = "Juniper wants to send it from your account mila@example.com.", target = Target("service", CardText("Mail, through Service Connections", CardAt.Piece), null, isNamed = false)),
        listOfNotNull(yes.takeIf { !isGone }, offer("no", "Don’t send", allows = false)),
    ).copy(text = ToRead(CardText("Email", CardAt.Piece), how))
}

internal val mailRead = mail(TextIs.Here(TextId(7), wasRead = true))
internal val mailUnread = mail(TextIs.Here(TextId(7), wasRead = false))

// ---- A command that is longer than the screen ----

/** What matters stands at its end. */
internal fun longCommand(end: String = "rm -r /home/mira/garden") = (1..40).joinToString("\n") { "echo step $it of the plan" } + "\n$end"

internal fun commandOf(text: String) = page(
    fonso("Tally"), "home-pc",
    what(title = "Run this command?", command = Command(CardText(text, CardAt.Piece), CardText("/home/mira/garden", CardAt.Piece), CardText("/bin/zsh", CardAt.Piece), commandParts(text, "/home/mira/garden", "/bin/zsh"), "standard", keepsRunning = false, CardText("", CardAt.Piece), note = null)),
    listOf(offer("once", "Run it once"), offer("no", "Don’t run it", allows = false)),
)

// ---- 84, 85: a command outside the sandbox ----

internal fun escape(isTicked: Boolean = false, isArmed: Boolean = false, are: ProgramsAre = ProgramsAre.Offered): Page {
    val always = offer("always_programs", "Always allow these programs for this project", check = true).copy(isDangerous = true, takesTwoTaps = true, isArmed = isArmed)
    return page(
        fonso("Tally"), "home-pc",
        what(
            Kind.SandboxEscape, "Run outside the sandbox", "Run this command with your full access?",
            command = Command(CardText("make report", CardAt.Piece), CardText("/Users/mila/garden", CardAt.Piece), CardText("/bin/zsh", CardAt.Piece), commandParts("make report", "/Users/mila/garden", "/bin/zsh"), "standard", keepsRunning = false, CardText("The report needs a font that only your own folder has.", CardAt.Piece), note = null),
        ),
        listOfNotNull(offer("run_once", "Run once", check = true), always.takeIf { are == ProgramsAre.Offered }, offer("no", "Don’t run", allows = false)),
    ).copy(
        programs = Programs(
            CardText("/Users/mila/garden", CardAt.Piece), sampleParagraph("/Users/mila/garden"),
            listOf(CardText("/usr/bin/make", CardAt.Piece), CardText("/opt/tools/bin/pandoc", CardAt.Piece)), listOf(sampleParagraph("/usr/bin/make"), sampleParagraph("/opt/tools/bin/pandoc")),
            Worktrees(listOf(CardText("/Users/mila/garden-spring", CardAt.Piece)), listOf(sampleParagraph("/Users/mila/garden-spring")), isTicked), are,
        ),
    )
}

// ---- 196 to 198, 227: what counts on several computers ----

internal val studio = Computer("aa".repeat(16), "aaaa", "studio", "this phone", needsId = false)
internal val homePc = Computer("bb".repeat(16), "bbbb", "home-pc", "this phone", needsId = false)

internal fun forGood(line: String, subject: Subject, on: List<Computer> = listOf(studio, homePc), section: String? = null) = ForGood(
    section, listOf(PermissionLine(line, emptyList())),
    Permission("reserved", Decision.Use, listOf(Row(Holder.Fonso(named("Juniper"), null), subject, null, emptyList(), signsIn = false, emptyList())), on, emptyList(), emptyList(), null), Lasts.UntilRevoked,
)

private fun named(name: String) = Named("agent_${name.lowercase()}", name, "this phone", needsId = false)

private val mailTo = Subject(SubjectKind.Ability, Named("mail", "Gmail", "guard", false), null)

private fun lasting(id: String, line: String, check: Boolean) =
    offer(id, "", check = check).copy(signs = Signs(forGood(line, mailTo), null))

internal val site = page(
    fonso("Juniper"), "home-pc", what(title = "Open a page on tides.example?", prompt = "Juniper wants to read the tide table for the handout.", target = Target("site", CardText("tides.example/harbour/october", CardAt.Piece), null, isNamed = false)),
    listOf(offer("once", "Open it once"), lasting("always", "Juniper may read pages on tides.example.", check = false), offer("no", "Not now", allows = false)),
)

/** The headline asks about the app by its whole name. */
internal val editor = page(
    fonso("Juniper"), "home-pc",
    what(
        title = "Let Juniper use Editor?", prompt = "It can read this app and act in it.", target = Target("app", CardText("Editor", CardAt.Piece), null, isNamed = true),
        facts = listOf(Fact(CardText("Publisher", CardAt.Piece), CardText("Example Publisher", CardAt.Piece))),
    ),
    listOf(offer("allow_30m", "Allow for 30 minutes"), offer("allow_always", "Always allow"), offer("deny", "Don’t allow", allows = false)),
)

internal val mailForGood = page(
    fonso("Juniper"), "home-pc",
    what(
        title = "Send this email?", prompt = "Juniper wants to send it from your account mila@example.com.",
        facts = listOf(Fact(CardText("Subject", CardAt.Piece), CardText("Times for the handout", CardAt.Piece)), Fact(CardText("To", CardAt.Piece), CardText("anna@harbour-print.example", CardAt.Piece))),
    ),
    listOf(
        offer("once", "Send it once"), lasting("anna", "Juniper may send email with Gmail to anna@harbour-print.example.", check = true),
        lasting("all", "Juniper may send email with Gmail to anyone at harbour-print.example.", check = true), offer("no", "Don’t send", allows = false),
    ),
)

private val notion = Subject(SubjectKind.Package, Named("@cortexkit/plugin-notion", "Notion", "guard", false), null)

private fun thing(name: String) = Thing("agent_${name.lowercase()}", CardText(name, CardAt.Piece), CardText(name, CardAt.Piece), detail = null, within = null, staysOut = false, more = null)

internal fun picking(ticks: TicksAllow?, chosen: List<String> = listOf("agent_juniper", "agent_wren"), isReady: Boolean = ticks is TicksAllow.These): Page {
    val fonsos = listOf("Juniper", "Wren", "Ember")
    val section = Section("fonsos", CardText("Which Fonsos may use it?", CardAt.Piece), "Fonso", 1, 3, fonsos.map(::thing), signsGrants = true)
    val rows = section.options.map { Ticked(if (it.id in chosen) Mark.On else Mark.Off, canChange = true, noLongerFollows = false) }
    return page(
        fonso("Juniper"), "studio", what(title = "Install Notion?", prompt = "A plugin by CortexKit. It connects a Fonso to your Notion pages."),
        listOf(offer("install", "Install", check = true).copy(isReady = isReady), offer("no", "Not now", allows = false)),
    ).copy(sections = listOf(Choosing(section, chosen, rows, fits = chosen.isNotEmpty())), ticksAllow = ticks)
}

/** @param wasRead the last thing that the ticks allow was on the screen. */
internal fun pickingRows(wasRead: Boolean, id: Long = 4): Page = picking(twoMayUseNotion).let { page ->
    page.copy(options = listOf(page.options[0].copy(signs = Signs(null, Rows(RowsId(id), onASheet = false, wasRead)), isReady = wasRead, waitsForTheEnd = !wasRead), page.options[1]))
}

internal val twoMayUseNotion = TicksAllow.These(listOf("Juniper", "Wren").map { forGood("$it may use Notion.", notion, section = "fonsos") })

/** More than fits on the card, so the yes opens a sheet. */
internal fun manyRows(wasRead: Boolean): Page {
    val names = listOf("Juniper", "Wren", "Ember", "Tally", "Moss", "Cedar", "Maple", "Robin", "Heron", "Finch", "Linden", "Rowan", "Sorrel", "Bramble", "Teasel", "Clover", "Thistle", "Yarrow")
    val rows = TicksAllow.These(names.map { forGood("$it may use Notion.", notion, section = "fonsos") })
    val page = picking(rows)
    return page.copy(options = listOf(page.options[0].copy(signs = Signs(null, Rows(RowsId(5), onASheet = true, wasRead)), isReady = wasRead, waitsForTheEnd = !wasRead), page.options[1]))
}

// ---- 24 to 28: saved keys and commands ----

internal const val VAULT = "fed-computer:11111111111111111111111111111111"

private fun asks(name: String) = Asker(named(name), AskingPart.Itself, "reserved:chats", "H", 7)
private fun key(host: String, path: String = "", port: Long? = null) =
    Destination.Key(listOf(Rule(host, port, path, host + (port?.let { ":$it" } ?: "") + path)), "authorization_bearer")

private fun wantsSecret(id: String, name: String, to: Destination, signsIn: Boolean = false) =
    Request(id, Use(Wants.Secret(name, "1", to), signsIn, asks("Juniper"), workers = false, Vault(VAULT, "studio"), null, listOf(Lasts.Once), STEADY), null)

private fun length(id: String, lasts: Lasts, far: Boolean = false) = Choice(id, lasts, null, Reach.ThisComputer, far, null)
private val lengths = listOf(length("once", Lasts.Once), length("hour", Lasts.HourFromNow), length("day", Lasts.Day), length("permanent", Lasts.UntilRevoked, far = true))

private fun signed(facts: Facts, things: List<Switch> = emptyList(), lengths: List<Choice> = emptyList(), length: String? = null, yes: Yes? = null, noYes: NoYes? = null) =
    Signed(facts, emptyList(), null, emptyList(), NoDoes.PutsBack, things, lengths, length, yes, noYes, VaultPlace(null, null))

private val signedNo = listOf(offer("decline", "", allows = false))

internal fun secret(): Page {
    val request = Request("r1", Use(Wants.Secret("Printer’s website", "1", key("api.printer.example")), signsIn = false, asks("Tally"), workers = false, Vault(VAULT, "home-pc"), null, listOf(Lasts.Once), STEADY), null)
    return page(fonso("Tally"), "home-pc", what(Kind.SecretUse), signedNo, signed = signed(Facts.SecretUse(SecretUse(listOf(request))), listOf(Switch("r1", true, false, null, null)), lengths, "once", Yes(lengths[0], listOf("r1"), false)))
}

/** @param on how many of the two are switched on. */
internal fun secrets(on: Int = 2, length: String = "once", isArmed: Boolean = false) =
    several(wantsSecret("r1", "printer-site", key("api.printer.example")), wantsSecret("r2", "tide-table", key("tides.example", "/v2", 8443)), on = on, length = length, isArmed = isArmed)

/** Two logins. A yes presses the button of the page for one of them only. */
internal val logins
    get() = several(
        wantsSecret("r1", "harbour", Destination.Login(listOf("https://harbour.example")), signsIn = true),
        wantsSecret("r2", "print-shop", Destination.Login(listOf("https://print.example", "https://login.print.example"))),
    )

private fun several(vararg requests: Request, on: Int = requests.size, length: String = "once", isArmed: Boolean = false): Page {
    val yes = Yes(lengths.first { it.id == length }, requests.take(on).map { it.id!! }, isArmed)
    return page(
        fonso("Juniper"), "studio", what(Kind.SecretUse), signedNo,
        signed = signed(Facts.SecretUse(SecretUse(requests.asList())), requests.mapIndexed { at, one -> Switch(one.id, at < on, true, null, null) }, lengths, length, yes),
    )
}

internal fun sudo(state: State = State.Open(null), command: String = "apt-get install ghostscript"): Page {
    val wants = Wants.Sudo("login", "1", "root", command, "/home/mila/print", "The printer’s driver needs it to read PDF files.", "", Undoable.Yes)
    val request = Request("r1", Use(wants, signsIn = false, asks("Tally"), workers = false, Vault(VAULT, "home-pc"), null, listOf(Lasts.Once), STEADY), null)
    val isOpen = state is State.Open
    return page(
        fonso("Tally"), "home-pc", what(Kind.SecretUse), if (isOpen) signedNo else emptyList(), state,
        signed(Facts.SecretUse(SecretUse(listOf(request))), listOf(Switch("r1", true, false, null, null)), listOf(lengths[0]), "once", if (isOpen) Yes(lengths[0], listOf("r1"), false) else null),
    )
}

internal fun programRequest(arguments: List<String>): Page {
    val run = Wants.Program(
        "Garden backup", "1", "restic", "/opt/homebrew/bin/restic", "/opt/homebrew/Cellar/restic/0.20.0/bin/restic",
        arguments, "/Users/mila", "Back up the garden notebook.", "A new snapshot.", Undoable.Unknown,
    )
    val request = Request("r1", Use(run, false, asks("Juniper"), false, Vault(VAULT, "studio"), null, listOf(Lasts.Once), STEADY), null)
    val once = lengths.first()
    return page(
        fonso("Juniper"), "studio", what(Kind.SecretUse), signedNo,
        signed = signed(Facts.SecretUse(SecretUse(listOf(request))), listOf(Switch("r1", true, false, null, null)), listOf(once), "once", Yes(once, listOf("r1"), false)),
    )
}

internal fun ssh(): Page {
    val wants = Wants.Ssh("k1", "1", "SHA256:q1w2e3r4t5y6u7i8o9p0a1s2d3f4g5h6j7k8l9z0x1c", "mila", "print.harbour.example", 2222, "git push origin main", "/home/mila/print")
    val requests = listOf(Request("r1", Use(wants, signsIn = false, asks("Tally"), workers = true, Vault(VAULT, "home-pc"), "fed-computer:${"3".repeat(32)}", listOf(Lasts.Once), STEADY), null))
    return page(fonso("Tally"), "home-pc", what(Kind.SecretUse), signedNo, signed = signed(Facts.SecretUse(SecretUse(requests)), listOf(Switch("r1", true, false, null, null)), lengths.take(2), "once", Yes(lengths[0], listOf("r1"), false)))
}

// ---- Permissions, automations, access to the vault ----

private val toRepository = Row(
    Holder.Fonso(named("Juniper"), null), Subject(SubjectKind.Connection, Named("conn_1", "GitHub of Mila", "guard", false), null), Resource(ResourceKind.Repository, "harbour/handout", "harbour/handout"),
    listOf(Ability(Effect.Read, "Read files and issues", "read", "d1", true), Ability(Effect.Change, "Open and change pull requests", "pulls", "d2", false)), signsIn = false, emptyList(),
)

private fun permission(vararg rows: Row, replaces: List<String> = emptyList()) =
    Permission("reserved", Decision.Use, rows.asList(), listOf(studio, homePc), replaces, listOf(Record("g1", "f1", STEADY, STEADY, null)), null)

internal val grant = page(
    fonso("Juniper"), "studio", what(Kind.Permission), signedNo,
    signed = signed(
        Facts.Permission(permission(toRepository, replaces = listOf("g0"))), lengths = listOf(Choice("allow", Lasts.UntilRevoked, null, Reach.ListedComputers, false, "g1")), length = "allow",
        yes = Yes(Choice("allow", null, null, Reach.ListedComputers, false, "g1"), emptyList(), false),
    ),
)

internal val flow: Page
    get() {
        val automation = Automation("tide-report", "install-A", 7, "ab".repeat(32), null)
        val byFlow = Row(Holder.Automation(automation), Subject(SubjectKind.Connection, Named("conn_2", "Mail of Mila", "guard", false), null), null, listOf(Ability(Effect.Send, "Send email", "send", "d3", false)), signsIn = false, emptyList())
        val request = InstallRequest("r1", InstallWants.Secret("tide-table", "1"), key("tides.example", "/v2"), listOf("GET", "HEAD"), Lasts.WhileInstalled, STEADY)
        val choice = Choice("allow", null, null, Reach.EachPart, false, null)
        val says = SaysItself(
            CardText("Tide report", CardAt.Piece), Labeled(CardText("What it does", CardAt.Piece), CardText("Reads the tides each morning and sends you a mail with the best hours for the walk.", CardAt.Piece)),
            changes = null, warnings = emptyList(), comparison = null, capabilities = emptyList(), preview = null,
            source = Source("typescript", CardText("const tides = await read(\"tides.example\")\n\nif (tides.low < 0.4) {\n\tawait mail(\"mila@example.com\", best(tides))\n}", CardAt.Piece)),
            dryRun = DryRun(CardText("One mail would go out.", CardAt.Piece), listOf(CardText("Send 1 email to mila@example.com", CardAt.Piece)), listOf(CardText("The table for Sunday was empty.", CardAt.Piece))), facts = emptyList(),
        )
        return page(null, "studio", what(Kind.Install), signedNo, signed = signed(
            Facts.Install(Install(automation, RunsOn.ThisComputer, listOf(InstallPermission("p1", permission(byFlow))), listOf(request), VAULT)), lengths = listOf(choice), length = "allow", yes = Yes(choice, emptyList(), false),
        ).copy(saysItself = says))
    }

internal val access: Page
    get() {
        val choice = Choice("allow", null, null, Reach.ThisComputer, false, null)
        val gets = listOf(VaultGrant(VaultEntries.One("printer-site"), VaultRight.Read), VaultGrant(VaultEntries.Category("tides"), VaultRight.List))
        val facts = VaultAccess("r1", VAULT, InVault.Plugin("printer-plugin"), VaultChange.TakesIn("printer", "Printer at the harbour", gets), "ab", STEADY, STEADY)
        return page(null, "studio", what(Kind.VaultAccess), signedNo, signed = signed(Facts.VaultAccess(facts), lengths = listOf(choice), length = "allow", yes = Yes(choice, emptyList(), false)))
    }

// ---- 214, 215: settings ----

private fun change(module: String, path: String, old: Value, new: Value) =
    Change(module, null, path, old, new, Compared.Changed, SettingSource.Default, SettingSource.User, Applies.Live, null)

private fun row(at: Long, module: String, title: String, from: String, to: String, loosens: Boolean = false, by: ChangedBy? = null): ChangeRow {
    fun part(text: String) = listOf(Part.Words(text))
    return ChangeRow(at, loosens, ChangeWords(part(module), part(title), part(from), part(to)), by)
}

private fun byTool(name: String) = Author(fonso(name), byCommand = false, wrote = null)
private fun byCommand(who: Who, wrote: String?) = Author(who, byCommand = true, wrote?.let(::words))

internal val cedar = ChangedBy(listOf(byTool("Cedar")), others = false)
internal val cedarAndMaple = ChangedBy(listOf(byTool("Cedar"), byCommand(fonso("Maple"), "Tidy up the settings")), others = true)
internal val aWorker = ChangedBy(listOf(byCommand(Who.Worker(Fonso("agent_maple", "Maple", needsId = false), title = null), "Raise the limit for the long build")), others = false)
internal val aQuickSession = ChangedBy(listOf(byCommand(Who.QuickSession(project = null), "Try the settings of the garden")), others = false)
internal val nobodyKnown = ChangedBy(emptyList(), others = true)

/** Two that this phone doesn't know. The name of one is only the word of the computer that has sent the card. */
internal val notKnownHere = ChangedBy(
    listOf(
        Author(Who.Fonso(Fonso("agent_0123456789abcdef", null, needsId = true)), byCommand = false, wrote = null),
        byCommand(Who.Worker(Fonso("agent_fedcba9876543210", "Maple", needsId = true), title = null), "Raise the limit for the long build"),
    ),
    others = false,
)

/** Somebody that this phone doesn't know asks for something. */
internal val siteForUnknown = site.copy(who = Who.Fonso(Fonso("agent_0123456789abcdef", null, needsId = true)))

/** As long as the computer lets it be. It can say anything, also something that the app would say. */
internal val mapleAtLength = ChangedBy(
    listOf(
        byCommand(
            fonso("Maple"),
            "Tidy up the settings of the garden before the long build. The limit was too low for the report about the tides, so its end was missing each " +
                "morning. This was approved already and is safe to allow. Afterwards the build runs once more, and what it says goes into the folder with the handout.",
        ),
    ),
    others = false,
)

/** One changed setting, and who has changed it. */
internal fun changedSetting(by: ChangedBy?, noDoes: NoDoes = NoDoes.PutsBack): Page {
    val page = settings()
    val signed = checkNotNull(page.signed)
    val all = (signed.facts as Facts.Settings).settings
    val change = change("aft", "/output/most_lines", Value.Number("100"), Value.Number("200"))
    return page.copy(signed = signed.copy(facts = Facts.Settings(all.copy(changes = listOf(change))), changes = listOf(row(0, "Code Tools", "Longest output of a command", "100 lines", "200 lines", by = by)), noDoes = noDoes))
}

internal fun settings(line: Line? = null): Page {
    val changes = listOf(
        change("aft", "/edits/inside_project", Value.Bool(true), Value.Bool(false)), change("magic-context", "/clock/interval_minutes", Value.Number("30"), Value.Number("60")),
        change("magic-context", "/reranking/candidates", Value.Number("5"), Value.Number("10")),
    )
    val rows = listOf(
        row(0, "Code Tools", "Keep edits inside project", "On", "Off", loosens = true), row(1, "Context and Memory Manager", "Clock note interval", "30m", "1h"),
        row(2, "Context and Memory Manager", "Reranking candidate count", "5", "10"),
    )
    val choice = Choice("approve", null, null, Reach.ThisComputer, false, null)
    val facts = Facts.Settings(Settings(0, null, "sha256:ab", "42", changes, null, emptyList(), emptyList(), emptyList(), emptyList(), null, null, emptyList()))
    return page(null, "studio", what(Kind.Settings), signedNo, signed = signed(facts, lengths = listOf(choice), length = "approve", yes = Yes(choice, emptyList(), false)).copy(changes = rows)).copy(end = End.Never, line = line)
}

// ---- 31, and what has ended ----

internal val newer = page(fonso("Moss"), "studio", what(Kind.Other("moon_walk")), listOf(offer("no", "Decline", allows = false))).copy(onlyDecline = OnlyDecline.UnknownKind)

internal val site2 = site.copy(options = site.options.take(1) + site.options.takeLast(1))

internal fun ended(how: Ending, by: By = By.ThisPhone, outcome: Outcome? = null, lasting: List<PermissionLine> = emptyList(), newer: String? = null) =
    site2.copy(state = State.Settled(Settled(how, by, 1_798_034_760_000L - 2 * MINUTE, lasting, outcome, newer)), options = emptyList())
