package io.cortexkit.alfonso.keys

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.features.LinkedServices
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.features.SignInsPage
import io.cortexkit.alfonso.bridge.signins.Access
import io.cortexkit.alfonso.bridge.signins.AccessPage
import io.cortexkit.alfonso.bridge.signins.Action
import io.cortexkit.alfonso.bridge.signins.Changing
import io.cortexkit.alfonso.bridge.signins.ComputerName
import io.cortexkit.alfonso.bridge.signins.ConditionReason
import io.cortexkit.alfonso.bridge.signins.Details
import io.cortexkit.alfonso.bridge.signins.Fix
import io.cortexkit.alfonso.bridge.signins.Group
import io.cortexkit.alfonso.bridge.signins.GroupKind
import io.cortexkit.alfonso.bridge.signins.Line
import io.cortexkit.alfonso.bridge.signins.Note
import io.cortexkit.alfonso.bridge.signins.Page
import io.cortexkit.alfonso.bridge.signins.Paid
import io.cortexkit.alfonso.bridge.signins.Plan
import io.cortexkit.alfonso.bridge.signins.Row
import io.cortexkit.alfonso.bridge.signins.Sheet
import io.cortexkit.alfonso.bridge.signins.ShownCost
import io.cortexkit.alfonso.bridge.signins.Shows
import io.cortexkit.alfonso.bridge.signins.SignInPage
import io.cortexkit.alfonso.bridge.signins.Standing
import io.cortexkit.alfonso.bridge.signins.What

// What the core would say of the sign-ins, with the invented names of the approved pictures.

internal const val MINUTE = 60_000L
internal const val HOUR = 60 * MINUTE
internal const val DAY = 24 * HOUR

internal val home = ComputerName(ComputerKey("home"), "home-pc", null)
internal val studio = ComputerName(ComputerKey("studio"), "studio", null)
internal const val MILA = "mila@example.com"

internal fun line(on: ComputerName, id: String, what: What, standing: Standing = Standing.Works, fix: Fix? = null, plan: Plan? = null, onlyHere: Boolean = false, change: Changing? = null) =
    Line(place(on.key, id), on, onlyHere, what, standing, fix, plan, change)

internal fun row(name: String, provider: String?, vararg lines: Line, plan: Plan? = null, standing: Standing = lines.first().standing) =
    Row(lines.first().place, listOf(name), provider, standing, plan, lines.asList())

internal val account = What.Account(MILA)
internal fun key(at: Long, label: String? = null) = What.Key(label, at)

internal class SignIns(now: Long) {
    private val december = now - 12 * DAY
    private val november = now - 50 * DAY
    val claude = row("Claude", "anthropic", line(home, "claude", account), line(studio, "claude", account), plan = Plan("Max 20x", false))
    val chatGpt = row("ChatGPT", "openai", line(studio, "chatgpt", account, Standing.NeedsSignIn, Fix.SignInAgain))
    val gemini = row("Google Gemini", "google", line(home, "gemini", key(december)), line(studio, "gemini", key(december)))
    val cerebras = row("Cerebras", "cerebras", line(home, "cerebras", key(november), Standing.SignedOut))
    val exa = row("Exa", "exa", line(home, "exa", key(december)), line(studio, "exa", key(december)))
    val mail = row("Mail for Mila", null, line(home, "mail", account))
    val groups = listOf(Group(GroupKind.AiModels, listOf(claude, chatGpt, gemini, cerebras)), Group(GroupKind.Search, listOf(exa)), Group(GroupKind.Communication, listOf(mail)))
    val list = Page(groups, null, null, emptyList(), isReading = false, nothing = false)
}

internal fun signIns(
    list: Page, at: SignInsAt = SignInsAt.List, search: String = "", row: Row? = null, one: SignInPage? = null, access: AccessPage? = null, sheet: Sheet? = null, linked: LinkedServices? = null,
) = SignInsPage(at, search, list, emptyList(), null, row, one, access, sheet, linkedServices = linked, troubles = emptyList())

internal val claudeAtHome = place(home.key, "claude")
internal val geminiAtStudio = place(studio.key, "gemini")

internal val claude = Details(
    seen(claudeAtHome), "Claude", "anthropic", account, MILA, MILA, onlyHere = false, Standing.Works, null, null, Plan("Max 20x", false), planOpens = true, ShownCost(Paid.ByPlan, false),
    costOpens = true, pricesWithdrawn = false, versions = 0, versionsOpen = false, listOf(Access("1", "Claude plugin for OpenCode", true, null), Access("2", "Model Runner", true, null)), 0,
    listOf(Action.SignOut, Action.Delete), canChange = true, readOnly = false, keptOn = null,
)

internal val held = claude.copy(
    seen = seen(geminiAtStudio), name = "Google Gemini", provider = "google", standing = Standing.Condition(ConditionReason.Verification, "Google"), link = "https://accounts.example/verify",
    plan = null, planOpens = false, cost = null, costOpens = false, access = emptyList(), actions = listOf(Action.ClearCondition(true), Action.SignOut, Action.Delete),
)

internal fun one(details: Details, on: ComputerName = home, change: Changing? = null, notes: List<Note> = emptyList(), isReading: Boolean = false) =
    SignInPage(details.seen.place, on, Shows.Row(details), change, notes, isReading)
