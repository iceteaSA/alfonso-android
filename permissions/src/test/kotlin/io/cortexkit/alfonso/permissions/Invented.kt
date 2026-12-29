package io.cortexkit.alfonso.permissions

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.permissions.Choice
import io.cortexkit.alfonso.bridge.permissions.Change
import io.cortexkit.alfonso.bridge.permissions.ComputerName
import io.cortexkit.alfonso.bridge.permissions.Effect
import io.cortexkit.alfonso.bridge.permissions.Elsewhere
import io.cortexkit.alfonso.bridge.permissions.Ends
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.HolderPage
import io.cortexkit.alfonso.bridge.permissions.HolderRow
import io.cortexkit.alfonso.bridge.permissions.Mail
import io.cortexkit.alfonso.bridge.permissions.MailRule
import io.cortexkit.alfonso.bridge.permissions.MailTo
import io.cortexkit.alfonso.bridge.permissions.Module
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.Offer
import io.cortexkit.alfonso.bridge.permissions.OtherRow
import io.cortexkit.alfonso.bridge.permissions.Place
import io.cortexkit.alfonso.bridge.permissions.PlaceState
import io.cortexkit.alfonso.bridge.permissions.Question
import io.cortexkit.alfonso.bridge.permissions.QuestionId
import io.cortexkit.alfonso.bridge.permissions.Row
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.permissions.Seen
import io.cortexkit.alfonso.bridge.permissions.Sheet
import io.cortexkit.alfonso.bridge.permissions.SheetPart
import io.cortexkit.alfonso.bridge.permissions.SheetState
import io.cortexkit.alfonso.bridge.permissions.SignedChange
import io.cortexkit.alfonso.bridge.permissions.TheirWords
import io.cortexkit.alfonso.bridge.permissions.Waiting
import io.cortexkit.alfonso.bridge.permissions.WhichComputer
import io.cortexkit.alfonso.bridge.signed.Computer
import io.cortexkit.alfonso.bridge.signed.PermissionLine

// What the core would say, with invented names. They are those of the approved pictures.

internal const val MINUTE = 60_000L
internal const val HOUR = 60 * MINUTE

internal val harbour = FonsoId("harbour")
internal val juniper = FonsoId("juniper")
internal val tally = FonsoId("tally")
internal val faces = listOf(harbour, juniper, tally).associateWith { Face("${it.text}.png", null) }

internal fun computer(name: String, mark: String? = null) = ComputerName(ComputerKey("key of $name ${mark.orEmpty()}"), name, mark)
internal val home = computer("home-pc")
internal val studio = computer("studio")

internal val vault = Module("claustrum", "Credential Vault")
internal val gmail = Module("plexus", "Gmail")

internal fun holder(key: HolderKey, name: String?, count: Long, needsId: Boolean = false) = HolderRow(key, name, needsId, count)
internal fun one(fonso: FonsoId, name: String, count: Long) = holder(HolderKey.Fonso(fonso), name, count)

internal fun place(
    computer: ComputerName, state: PlaceState = PlaceState.Allowed, seen: Seen = Seen.WithTheList, waiting: Waiting? = null, canConfirm: Boolean = waiting == Waiting.NeedsCheck,
    stoppedBy: io.cortexkit.alfonso.bridge.permissions.StoppedBy? = null, problem: TheirWords? = null,
) = Place(computer, seen, state, stoppedBy, waiting, canConfirm, problem, readProblem = null)

internal fun permission(
    id: String, subject: String, sentence: String?, vararg places: Place, effect: Effect = Effect.Allowed, broad: Boolean = false, ends: Ends = Ends(null, false, null),
    mail: Mail? = null, offer: Offer = if (effect == Effect.Refused) Offer.AllowAgain else Offer.Revoke, elsewhere: List<Elsewhere> = emptyList(), line: String? = null,
    heldBy: String? = null, worker: Boolean = false, methods: List<String> = emptyList(), everywhere: Boolean = false, counts: Boolean = true, movedTo: ComputerName? = null,
    module: Module = vault, revoked: Boolean = false, holder: HolderKey = HolderKey.Fonso(juniper),
) = Row(
    RowKey(id), holder, heldBy?.let(::TheirWords), worker, TheirWords(subject), sentence?.let(::TheirWords), line?.let(::TheirWords), null, module, broad, effect, everywhere,
    counts, methods, mail, ends, movedTo, places.asList(), elsewhere, revoked, offer,
)

internal fun mail(to: MailTo, from: List<String> = emptyList()) = Mail.Rule(MailRule("mila@harbour.example", from, to, "work", null, false))

internal val sendsMail = permission("mail", "Send mail as Mila", null, place(home), broad = true, mail = mail(MailTo.AnyoneAt("harbour.example")), module = gmail)
internal val printerKey = permission("printer", "The key for the printer’s website", "Use it to order prints", place(home), place(studio))
internal fun repository(now: Long) = permission("github", "GitHub: harbour-walk", "Read and write files", place(home), ends = Ends(now + 20 * HOUR, false, null), module = gmail)
internal fun identify(state: PlaceState) = permission(
    "magick", "Run “magick identify”", "In the folder harbour-walk", place(studio, state), offer = if (state == PlaceState.Allowed) Offer.Revoke else Offer.Nothing,
)

internal val tides = permission("tides", "Open tides.example", "Website: reading only", place(studio), place(home))
internal val waits = permission(
    "anna", "Send mail as Mila", null, place(studio), place(home, waiting = Waiting.NeedsCheck), mail = mail(MailTo.Address("anna@harbour-print.example")), module = gmail,
)
internal val refused = permission(
    "press", "Send mail as Mila", null, place(studio), place(home), effect = Effect.Refused, mail = mail(MailTo.Address("press@harbour.example")), module = gmail,
)

internal fun of(rows: List<Row>, notes: List<Note> = emptyList(), holder: HolderRow = one(juniper, "Juniper", rows.size.toLong()), checkedAt: Long? = 0) =
    HolderPage(holder, rows, checkedAt, notes, emptyList(), null, emptyList())

internal fun other(row: Row) = OtherRow(row.key, row.holder, row.line ?: row.sentence ?: row.subject, row.mail)
internal fun which(name: String?, paired: ComputerName? = null) = WhichComputer(paired, name, "5c0e91ab")

internal fun question(row: Row, change: Change, choices: List<Choice>, silent: List<ComputerName> = emptyList(), note: String? = null, asksAgain: Boolean = true) = Question(
    QuestionId(7), change, row.key, row.holder, "Juniper", false, row.heldBy, row.subject, row.sentence, row.mail, note?.let(::TheirWords), asksAgain, emptyList(), choices, silent,
    row.elsewhere,
)

internal fun signed(name: String, needsId: Boolean = false) = Computer("5c0e91ab".repeat(4), "5c0e91ab", name, "this phone", needsId)
internal fun part(vararg lines: String, computers: List<Computer>? = listOf(signed("studio"), signed("home-pc")), endsAt: Long? = null, leavesOut: List<String> = emptyList()) =
    SheetPart(lines.map { PermissionLine(it, leavesOut) }, computers, endsAt)

internal fun sheet(change: SignedChange, parts: List<SheetPart>, state: SheetState = SheetState.Ready) = Sheet(
    QuestionId(9), change, home, HolderKey.Fonso(juniper), "Juniper", false, parts, false, null, emptyList(), null, change == SignedChange.AllowAgain, emptyList(), state,
)
