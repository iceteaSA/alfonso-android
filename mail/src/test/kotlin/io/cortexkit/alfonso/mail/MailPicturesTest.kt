package io.cortexkit.alfonso.mail

import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalConfiguration
import io.cortexkit.alfonso.bridge.mail.Content
import io.cortexkit.alfonso.bridge.mail.MailContent
import io.cortexkit.alfonso.bridge.mailrules.PageWords
import io.cortexkit.alfonso.bridge.mailrules.Private
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import org.junit.Test

/** How each page of Mail looks. */
class MailPicturesTest : ScreenTest() {
    @Composable
    private fun Shown(content: MailContent?, below: MailContent? = null) {
        val kept = remember { MailKept() }
        // The core shows the page of the address before the question about it, and so does this.
        var isAsked by remember { mutableStateOf(below == null) }
        MailScreen(if (isAsked) content else below, 1, Means.Fingerprint, kept, isInFront = true, {}, {})
        if (!isAsked) SideEffect { isAsked = true }
    }

    /** In the language in which the page is drawn, if it has the page in that one. */
    private fun page(state: String, swaps: Map<String, String> = emptyMap()): @Composable () -> Unit = { Shown(InventedMail.page(state, language(state), swaps = swaps)) }

    @Composable
    private fun language(state: String) = LocalConfiguration.current.locales[0].language.takeIf { it == "tr" && InventedMail.isThere(state, it) } ?: "en"

    private val whole = Display.all + Display.LargeDark + Display.Tablet
    private val some = listOf(Display.Light, Display.Small, Display.Large, Display.Dark)

    // ---- The approved pages ----

    @Test
    fun `the approved pages`() {
        looks("02-list", whole) { Shown(InventedMail.approvedList()) }
        looks("03-pick", whole) { Shown(InventedMail.approvedPick()) }
        looks("04-rule", whole, content = page("a new address with a rule, its end seen"))
        looks("05-assigned", listOf(Display.Light, Display.Dark), content = page("an assigned address"))
        looks("06-unassign", whole) { Shown(InventedMail.page("unassign"), InventedMail.page("an assigned address", number = 21)) }
    }

    @Test
    fun `the words of another language`() {
        val turkish = listOf(Display.Light, Display.Small, Display.Large)
        looksInLanguage("02-list", "tr", turkish, page("a problem: Mail is closed"))
        looksInLanguage("03-pick", "tr", turkish, page("the list to pick from"))
        looksInLanguage("04-rule", "tr", turkish, page("a new address with a rule, its end seen"))
        // On the small one the foot happens to cover the lower edge of a link's room for the finger, and the button wins there.
        looksInLanguage("04-rule-two-boxes", "tr", turkish - Display.Small, page("a new address that another Fonso has, and the access gets limited"))
        looksInLanguage("06-unassign", "tr", turkish) {
            val later = "unassign while the computer that looks doesn't answer"
            Shown(InventedMail.page(later, language(later)), InventedMail.page("an assigned address with a problem", language(later), number = 21))
        }
    }

    // ---- What else can stand there ----

    private fun named(state: String) = state.lowercase().replace(Regex("[^a-z0-9]+"), "-").trim('-')

    private val lists = listOf(
        "nothing assigned", "the list is read for the first time", "no computer could say it", "no computer answers", "the change is under way, and its page is closed", "no more addresses fit",
    ) + InventedMail.states.filter { it.startsWith("a problem") || it.startsWith("the limit waits") || it == "mail may have been missed" }
    private val picks = InventedMail.states.filter { it.startsWith("the list to pick") || it == "nothing matches" || it == "nobody knows where Mira works" }
    private val rules = InventedMail.states - lists.toSet() - picks.toSet() - setOf(
        "the list", "the list, and the computer that looks doesn't answer", "a new address with a rule, its end seen", "an assigned address", "unassign", "unassign while the computer that looks doesn't answer",
    )

    @Test
    fun `every other list`() {
        for (state in lists) looks("10-" + named(state), if (state == "mail may have been missed" || state == "nothing assigned") some else listOf(Display.Light), content = page(state))
    }

    @Test
    fun `every other list to pick from`() {
        for (state in picks) looks("20-" + named(state), if (state == "the list to pick from") some else listOf(Display.Light), content = page(state))
    }

    @Test
    fun `every other page of an address`() {
        val inMore = setOf("a new address that another Fonso has, and the access gets limited", "nobody could say what became of it", "a new address", "what was typed isn't an address")
        for (state in rules) looks("30-" + named(state), if (state in inMore) some else listOf(Display.Light), content = page(state))
    }

    @Test
    fun `before the core has said anything`() = looks("01-not-yet") { Shown(null) }

    @Test
    fun `which mail counts`() = looks("40-help", some) { Shown(InventedMail.page("an assigned address", effect = 1L to InventedMail.help())) }

    @Test
    fun `the question and the computer that looks doesn't answer`() {
        looks("41-unassign-later", some) {
            Shown(InventedMail.page("unassign while the computer that looks doesn't answer"), InventedMail.page("an assigned address whose computer doesn't answer", number = 21))
        }
    }

    // ---- The longest texts ----

    private val long = mapOf(
        "billing@example.com" to "accounts.receivable.and.everything.else.that.comes.by.mail@the-northern-branch.example.com",
        "Mira" to "Maximiliane Konstantinopel", "ada@example.org" to "the.person.who.sends.all.of.the.invoices@correspondence.example.org",
        "“Invoice”" to "“Invoice for the lamps in the upper hall and the two on the stairs”", "Birch" to "the computer below the stairs",
        "Subject contains: Invoice" to "Subject contains: Invoice for the lamps in the upper hall and the two on the stairs",
    )

    @Test
    fun `the longest texts`() {
        looks("50-long-list", some, content = page("the list", long))
        looks("50-long-pick", some, content = page("the list to pick from", long))
        looks("50-long-rule", some, content = page("a new address with a rule, its end seen", long))
        looks("50-long-assigned", some, content = page("an assigned address whose computer doesn't answer", long))
        looks("50-long-unassign", some) { Shown(InventedMail.page("unassign", swaps = long), InventedMail.page("an assigned address", number = 21, swaps = long)) }
    }

    @Test
    fun `many senders`() = looks("51-many-senders", some) {
        val page = InventedMail.page("an assigned address")
        val rule = (page.page as Content.Rule).rule
        val senders = List(12) { Private("sender-$it@example.${listOf("com", "org", "net")[it % 3]}") }
        val words = (page.words as PageWords.Rule).ruleWords
        Shown(
            page.copy(
                page = Content.Rule(rule.copy(from = rule.from!!.copy(addresses = senders))),
                words = PageWords.Rule(words.copy(removeAddresses = List(12) { words.removeAddresses.single() })),
            ),
        )
    }

    @Test
    fun `while somebody types`() {
        looks("52-rule", listOf(Display.Keyboard, Display.KeyboardLarge, Display.SideKeyboard), content = page("a narrower rule"))
        looks("52-pick", listOf(Display.Keyboard, Display.SideKeyboard), content = page("the list to pick from"))
    }
}
