@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.permissions

import androidx.compose.runtime.Composable
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.OnPermissions
import io.cortexkit.alfonso.bridge.PagesInWords
import io.cortexkit.alfonso.bridge.PermissionsForm
import io.cortexkit.alfonso.bridge.PermissionsFound
import io.cortexkit.alfonso.bridge.PermissionsShown
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.permissions.AllowedOn
import io.cortexkit.alfonso.bridge.permissions.AllowedState
import io.cortexkit.alfonso.bridge.permissions.ConfirmAll
import io.cortexkit.alfonso.bridge.permissions.Effect
import io.cortexkit.alfonso.bridge.permissions.Elsewhere
import io.cortexkit.alfonso.bridge.permissions.Ends
import io.cortexkit.alfonso.bridge.permissions.EndsWith
import io.cortexkit.alfonso.bridge.permissions.Found
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.HolderPage
import io.cortexkit.alfonso.bridge.permissions.HolderRow
import io.cortexkit.alfonso.bridge.permissions.Kept
import io.cortexkit.alfonso.bridge.permissions.Mail
import io.cortexkit.alfonso.bridge.permissions.MailTo
import io.cortexkit.alfonso.bridge.permissions.NotHere
import io.cortexkit.alfonso.bridge.permissions.NotRevoked
import io.cortexkit.alfonso.bridge.permissions.Note
import io.cortexkit.alfonso.bridge.permissions.Offer
import io.cortexkit.alfonso.bridge.permissions.Page
import io.cortexkit.alfonso.bridge.permissions.Place
import io.cortexkit.alfonso.bridge.permissions.PlaceState
import io.cortexkit.alfonso.bridge.permissions.RemovalOn
import io.cortexkit.alfonso.bridge.permissions.RemovalState
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.permissions.Said
import io.cortexkit.alfonso.bridge.permissions.Seen
import io.cortexkit.alfonso.bridge.permissions.SignedChange
import io.cortexkit.alfonso.bridge.permissions.SignedState
import io.cortexkit.alfonso.bridge.permissions.StoppedBy
import io.cortexkit.alfonso.bridge.permissions.TheirWords
import io.cortexkit.alfonso.bridge.permissions.Waiting
import io.cortexkit.alfonso.bridge.permissions.WentBackNotice
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import org.junit.Assert.assertEquals
import org.junit.Test

/** The two levels of the page and the search: a picture for each state that the core knows, and each thing that can be pressed. */
class PermissionsTest : ScreenTest() {
    private val holders = listOf(
        one(harbour, "Harbour", 3), one(juniper, "Juniper", 4), holder(HolderKey.FonsoAndWorkers(juniper), "Juniper", 1), one(tally, "Tally", 2),
        holder(HolderKey.AnyFonso, null, 2), holder(HolderKey.Programs, null, 1),
    )
    private val silent = Note.Silent(studio, now - MINUTE)

    private fun first(
        holders: List<HolderRow>, notes: List<Note> = emptyList(), nothing: Boolean = false, said: List<Said> = emptyList(), checkedAt: Long? = steady,
        wentBack: List<WentBackNotice> = emptyList(),
    ) = PermissionsShown.Holders(Page(holders, nothing, checkedAt, notes, said, wentBack))

    private fun page(shown: PermissionsShown?, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit =
        { PermissionsScreen(shown, faces, { heard += it }, { heard += it }) }

    private fun of(page: HolderPage?, heard: MutableList<Any> = ArrayList(), row: RowKey? = null): @Composable () -> Unit =
        { HolderScreen(page, faces[page?.holder?.key?.fonso], row, { heard += it }, { heard += it }) }

    // ---- The first level ----

    @Test
    fun `who may do something`() = looks("44-holders", Display.all, content = page(first(holders, listOf(silent))))

    @Test
    fun `permissions of an older day`() {
        val notice = WentBackNotice(home, 1_797_796_800_000L, 1_798_059_600_000L, true)
        val shown = first(holders, wentBack = listOf(notice))
        looks("295-permissions-of-an-older-day", listOf(Display.Light, Display.Dark, Display.Large, Display.LargeDark), content = page(shown))
        val readOnly = notice.copy(computer = studio, canDismiss = false)
        val both = first(holders, wentBack = listOf(readOnly, notice))
        taps(page(both, heard), "Dismiss" to OnPermissions.DismissWentBack(home.key, notice.noticedAtMs))
    }

    @Test
    fun `an empty list, and why`() {
        looks("44-holders-not-come", content = page(null))
        looks("44-holders-reading", content = page(first(emptyList(), listOf(Note.NotYetRead(home, null), Note.NotYetRead(studio, null)), checkedAt = null)))
        looks("44-holders-nothing", content = page(first(emptyList(), nothing = true)))
        looks("44-holders-none-known", content = page(first(emptyList(), listOf(Note.Silent(home, null), Note.NotAllowed(studio)), checkedAt = null)))
    }

    /** Two of one name, a project whose name is there twice, and plugins that call themselves whatever they like. */
    @Test
    fun `whose name does not say who it is`() {
        val strange = FonsoId("agent_7b1e0c44d2aa4f19")
        looks(
            "44-holders-unclear", listOf(Display.Light, Display.Large),
            content = page(
                first(
                    listOf(
                        one(juniper, "Juniper", 4), holder(HolderKey.Fonso(strange), "Juniper", 1, needsId = true),
                        holder(HolderKey.Fonso(FonsoId("agent_90ff31ab7e2244c1")), null, 2, needsId = true),
                        holder(HolderKey.Project("/work/harbour-walk"), "harbour-walk", 2, needsId = true),
                        holder(HolderKey.Project("/home/mila/old/harbour-walk"), "harbour-walk", 1, needsId = true),
                        holder(HolderKey.Project("/work/tides"), "tides", 1), holder(HolderKey.Modules, null, 3),
                        holder(HolderKey.Installed("key-guard"), "Key Guard", 2, needsId = true), holder(HolderKey.Installed("mint"), null, 1, needsId = true),
                        holder(HolderKey.Flows, null, 2), holder(HolderKey.Yours, null, 1), holder(HolderKey.Others, null, 1),
                    ),
                ),
            ),
        )
    }

    @Test
    fun `everything that is not known`() {
        val notes = listOf(
            Note.NotYetRead(home, now - 3 * HOUR), Note.Silent(studio, null), Note.NotAllowed(computer("attic", "3f0a")), Note.ModuleOff(home, vault, now - HOUR),
            Note.ModuleUnread(home, gmail, hasOlderRows = false), Note.NotKept(home, gmail, 2), Note.ModuleIncomplete(home, vault), Note.RowsUnreadable(home, vault, 1),
        )
        looks("44-holders-notes", content = page(first(holders.take(1), notes)))
    }

    /** Its parts come one after the other. So nobody can say yet that nothing is allowed, and what's there may not be all. */
    @Test
    fun `a computer that is still starting`() {
        val starting = Note.StillStarting(studio, takesLong = false)
        val sizes = listOf(Display.Light, Display.Small, Display.Large)
        looks("44-holders-starting", sizes, content = page(first(emptyList(), listOf(starting, Note.NotAllowed(home)))))
        looks("45-starting-nothing", content = of(of(emptyList(), listOf(starting), one(juniper, "Juniper", 0))))
        val notes = listOf(Note.StillStarting(studio, takesLong = true), Note.ModuleUnread(home, vault, hasOlderRows = true))
        looks("45-starting", sizes, content = of(of(listOf(tides), notes)))
    }

    @Test
    fun `what a module said after a revoke`() {
        val said = Said(3, home, gmail, TheirWords("GitHub: harbour-walk"), TheirWords("The token still works at GitHub until midnight."))
        looks("44-holders-said", content = page(first(holders.take(2), said = listOf(said))))
        taps(page(first(holders, said = listOf(said)), heard), "Done, GitHub: harbour-walk" to OnPermissions.PutAway(3))
    }

    @Test
    fun search() {
        val found = PermissionsFound(
            "printer", listOf(Found(one(juniper, "Juniper", 4), listOf(printerKey)), Found(holders.last(), listOf(identify(PlaceState.Allowed).copy(heldBy = TheirWords("opencode"))))), steady,
            emptyList(), emptyList(),
        )
        looks("44-search", Display.all, content = page(PermissionsShown.Search(found)))
        looks("44-search-nothing", content = page(PermissionsShown.Search(found.copy(text = "lighthouse", found = emptyList(), notes = listOf(silent)))))
    }

    // ---- One holder ----

    @Test
    fun `one Fonso's permissions`() =
        looks("45-juniper", Display.all, content = of(of(listOf(sendsMail, printerKey, repository(now), identify(PlaceState.Pending(null, null))))))

    @Test
    fun `what waits and what is refused`() {
        looks("199-waits", Display.all, content = of(of(listOf(tides, waits, refused))))
        val many = of(listOf(waits, waits.copy(key = RowKey("bo"), mail = mail(MailTo.Address("bo@harbour.example")))))
        looks("199-waits-many", content = of(many.copy(confirmAll = listOf(ConfirmAll(home, 2)))))
    }

    @Test
    fun `an empty page of one holder`() {
        looks("45-not-come", content = of(null))
        looks("45-none", content = of(of(emptyList(), holder = holder(HolderKey.Programs, null, 0))))
        looks("45-nothing", content = of(of(emptyList(), listOf(silent), one(juniper, "Juniper", 0))))
        looks("45-reading", content = of(of(emptyList(), listOf(Note.NotYetRead(home, null)), one(juniper, "Juniper", 0), checkedAt = null)))
        val strange = HolderKey.Fonso(FonsoId("agent_7b1e0c44d2aa4f19"))
        looks("45-unclear", content = of(of(listOf(tides), holder = holder(strange, "Juniper", 1, needsId = true))))
    }

    /** The computer's own sentence. The permission counts as before, and it can be revoked. */
    @Test
    fun `one that is allowed and doesn't work`() {
        val plugin = holder(HolderKey.Installed("key-guard"), "Key Guard", 1, needsId = true)
        fun chats(vararg places: Place) = of(
            of(
                listOf(
                    permission(
                        "chats", "Your chats",
                        "Can read your messages and change them before the model sees them. Can see what tools return and change it before the model or a program sees it.",
                        *places,
                    ),
                ),
                holder = plugin,
            ),
            heard,
        )
        val problem = TheirWords(
            "The module key-guard runs, but its description of what it does in chats is faulty. Another version of the module can change that. New chats " +
                "wait until that changes, or until you turn the module off or remove it on the Permissions page. Chats that already run go on as they are.",
        )
        looks("230-plugin", content = chats(place(studio), place(home)))
        looks("231-problem", Display.all, content = chats(place(studio, problem = problem), place(home)))
        looks("231-problem-one", content = chats(place(studio, problem = problem)))
        taps(chats(place(studio, problem = problem), place(home)), "Revoke, Your chats" to OnPermissions.Press(RowKey("chats")))
    }

    /** On its way, over, and in between. As long as a computer still has it, the card says where. */
    @Test
    fun `taking back`() {
        val away = Offer.Nothing
        looks(
            "45-removing",
            content = of(
                of(
                    listOf(
                        printerKey.copy(key = RowKey("1"), places = listOf(place(home, PlaceState.Revoked(false)), place(studio, PlaceState.Revoking(false))), offer = away),
                        printerKey.copy(key = RowKey("2"), places = listOf(place(home, PlaceState.Revoking(false)), place(studio, PlaceState.Revoking(false))), offer = away),
                        identify(PlaceState.Pending(now - HOUR, TheirWords("It ends when the print is done."))),
                        identify(PlaceState.NotKnown).copy(key = RowKey("4"), offer = Offer.Revoke),
                    ),
                ),
            ),
        )
        looks(
            "45-removed",
            content = of(
                of(
                    listOf(
                        printerKey.copy(key = RowKey("1"), places = listOf(place(home, PlaceState.Revoked(false)), place(studio, PlaceState.Revoked(true))), offer = away, revoked = true),
                        printerKey.copy(key = RowKey("2"), places = listOf(place(home, PlaceState.Revoked(false)), place(studio)), removedOnlyOn = home.key),
                        printerKey.copy(
                            key = RowKey("3"), offer = away,
                            places = listOf(place(home, PlaceState.Kept(Kept.Removing(listOf(RemovalOn(which(null, home), RemovalState.Removed), RemovalOn(which("attic"), RemovalState.Queued)))))),
                        ),
                        printerKey.copy(
                            key = RowKey("4"), offer = away, revoked = true,
                            places = listOf(place(home, PlaceState.Kept(Kept.Everywhere(listOf(RemovalOn(which(null, home), RemovalState.Removed), RemovalOn(which("attic"), RemovalState.Removed)))))),
                        ),
                    ),
                ),
            ),
        )
        looks(
            "45-not-removed",
            content = of(
                of(
                    listOf(
                        printerKey.copy(
                            key = RowKey("1"), places = listOf(place(home, PlaceState.Revoked(false)), place(studio, PlaceState.NotReached)), removedOnlyOn = home.key,
                        ),
                        identify(PlaceState.NotRevoked(NotRevoked.Refused("busy"))).copy(offer = Offer.Revoke),
                        identify(PlaceState.NotRevoked(NotRevoked.RowChanged)).copy(key = RowKey("3"), offer = Offer.Revoke),
                        printerKey.copy(
                            key = RowKey("4"),
                            places = listOf(place(home, PlaceState.Kept(Kept.Failed(listOf(AllowedOn(which(null, home), AllowedState.Removed), AllowedOn(which(null, studio), AllowedState.Active)))))),
                        ),
                    ),
                ),
            ),
        )
        looks(
            "45-not-removed-more",
            content = of(
                of(
                    listOf(
                        identify(PlaceState.NotRevoked(NotRevoked.NotVerified)).copy(offer = Offer.Revoke),
                        identify(PlaceState.NotRevoked(NotRevoked.Unavailable)).copy(key = RowKey("2"), offer = Offer.Revoke),
                        identify(PlaceState.Kept(Kept.Unreadable)).copy(key = RowKey("3")),
                        identify(PlaceState.Kept(Kept.Here)).copy(key = RowKey("4")),
                    ),
                ),
            ),
        )
    }

    @Test
    fun `a refusal on its way out`() {
        fun lifted(id: String, vararg states: PlaceState) = refused.copy(
            key = RowKey(id), places = states.zip(listOf(home, studio)) { state, on -> place(on, state) }, offer = Offer.Nothing,
        )
        fun signed(state: SignedState) = PlaceState.Signed(SignedChange.AllowAgain, state)
        looks(
            "199-again",
            content = of(
                of(
                    listOf(
                        lifted("1", PlaceState.Revoking(true)), lifted("2", signed(SignedState.Telling), signed(SignedState.Telling)), lifted("3", signed(SignedState.Unsure)),
                        lifted("4", PlaceState.Revoked(false)).copy(revoked = true),
                    ),
                ),
            ),
        )
        looks(
            "199-again-not",
            content = of(
                of(
                    listOf(
                        lifted("1", PlaceState.NotRevoked(NotRevoked.NotVerified)).copy(offer = Offer.AllowAgain), lifted("2", signed(SignedState.Refused)).copy(offer = Offer.AllowAgain),
                        lifted("3", signed(SignedState.NotReached)).copy(offer = Offer.AllowAgain), lifted("4", PlaceState.Pending(null, null)),
                    ),
                ),
            ),
        )
    }

    @Test
    fun `a confirmation on its way`() {
        fun confirmed(state: SignedState, canConfirm: Boolean) = waits.copy(
            key = RowKey("$state"), places = listOf(place(studio), place(home, PlaceState.Signed(SignedChange.Confirm, state), waiting = Waiting.NeedsCheck, canConfirm = canConfirm)),
        )
        looks(
            "199-confirmed",
            content = of(
                of(
                    listOf(
                        confirmed(SignedState.Telling, false), confirmed(SignedState.NotKnown, false), confirmed(SignedState.Refused, true),
                        waits.copy(key = RowKey("other"), places = listOf(place(studio), place(home, waiting = Waiting.Other))),
                    ),
                ),
            ),
        )
    }

    @Test
    fun `what keeps one from counting, and where else it counts`() {
        val no = refused.copy(line = TheirWords("No Fonso may send email with Gmail to press@harbour.example."), holder = HolderKey.AnyFonso)
        val stopped = StoppedBy.Refusal(other(no))
        looks(
            "45-stopped",
            content = of(
                of(
                    listOf(
                        waits.copy(key = RowKey("1"), places = listOf(place(studio, stoppedBy = stopped), place(home, stoppedBy = stopped)), counts = false),
                        waits.copy(key = RowKey("2"), places = listOf(place(studio, stoppedBy = StoppedBy.Another), place(home))),
                        no.copy(holder = HolderKey.Fonso(juniper), everywhere = true, elsewhere = listOf(Elsewhere(which("attic"), AllowedState.NotConfirmed, NotHere.NotThereYet))),
                    ),
                ),
            ),
        )
        looks(
            "45-elsewhere",
            content = of(
                of(
                    listOf(
                        printerKey.copy(
                            key = RowKey("1"), places = listOf(place(home)),
                            elsewhere = listOf(
                                Elsewhere(which("work-mac"), AllowedState.Active, NotHere.NotPaired), Elsewhere(which(null, studio), AllowedState.Active, NotHere.NotRead),
                                Elsewhere(which(null), AllowedState.Active, NotHere.NotKnown),
                            ),
                        ),
                        printerKey.copy(key = RowKey("2"), places = listOf(place(home), place(studio, seen = Seen.NotSince(now - 2 * HOUR))), offer = Offer.Revoke),
                        identify(PlaceState.Allowed).copy(places = listOf(place(studio, seen = Seen.NotSince(null))), offer = Offer.Nothing),
                    ),
                    listOf(silent),
                ),
            ),
        )
    }

    // ---- In another language ----

    /** German has the longest words, and the smallest phone the least room for them. */
    @Test
    fun `a page in German on a small phone`() {
        val rows = listOf(
            identify(PlaceState.Pending(now - HOUR, null)),
            printerKey.copy(
                offer = Offer.Nothing,
                places = listOf(place(home, PlaceState.Kept(Kept.Removing(listOf(RemovalOn(which(null, home), RemovalState.Removed), RemovalOn(which("attic"), RemovalState.NotConfirmed)))))),
            ),
            waits, refused,
        )
        val page = of(rows, listOf(silent, Note.NotAllowed(computer("attic"))))
        looks("45-german", listOf(Display.Small, Display.Large)) {
            HolderScreen(page, inWords(PermissionsShown.Holder(page), language = "de").words, faces[juniper], null, {}, {})
        }
    }

    /** A phone can lack a sentence in its language and get it in another one. The voice has to be that of the sentence. */
    @Test
    fun `TalkBack reads each sentence in its own language`() {
        val shown = first(holders)
        fun voices(language: String): Set<String> {
            val intro = checkNotNull(PagesInWords(language).permissions(shown, now, steady).words.list).intro.pieces.joinToString("") { (it as Piece.Words).text }
            var voices = emptySet<String>()
            screen({ PermissionsScreen(shown, inWords(shown, language = language).words, faces, {}, {}) }) {
                val text = onNodeWithText(intro, substring = true).fetchSemanticsNode().config[SemanticsProperties.Text].single()
                voices = text.spanStyles.flatMap { span -> span.item.localeList?.map { it.language }.orEmpty() }.toSet()
            }
            return voices
        }
        assertEquals(setOf("de"), voices("de"))
        assertEquals("that of the phone needs no word about it", emptySet<String>(), voices("en"))
    }

    @Test
    fun `everything that can stand on a card`() = looks(
        "45-kinds",
        content = of(
            of(
                listOf(
                    permission("1", "A key", "Use it on api.harbour-print.example", place(home), worker = true, ends = Ends(null, false, EndsWith.Worker), methods = listOf("GET", "HEAD"), broad = true),
                    permission("2", "Something new", "The sentence of a newer computer", place(home), effect = Effect.Unknown, ends = Ends(now - MINUTE, true, null)),
                    permission("3", "Send mail as Mila", null, place(home), effect = Effect.Refused, mail = Mail.Unreadable("rule_4417"), offer = Offer.OnComputer, module = gmail),
                    permission("4", "GitHub: tides", "Read files", place(home), movedTo = studio),
                    permission(
                        "5", "Send mail as Mila", null, place(home), mail = mail(MailTo.RepliesTo("orders@harbour-print.example"), listOf("mila@harbour.example", "walks@harbour.example")),
                    ),
                ),
            ),
        ),
    )

    // ---- What is pressed ----

    private val heard = ArrayList<Any>()

    private fun taps(content: @Composable () -> Unit, vararg expected: Pair<String, Any>) = screen(content) {
        for ((name, wanted) in expected) {
            heard.clear()
            val node = if (", " in name || name == "Back") onNodeWithContentDescription(name) else onNodeWithText(name)
            node.performTouchInput { click() }
            waitForIdle()
            assertEquals(name, listOf(wanted), heard)
        }
    }

    @Test
    fun `each tap on the first level`() {
        taps(
            page(first(holders), heard), "Back" to ToPermissions.Back, "Harbour" to ToPermissions.Holder(HolderKey.Fonso(harbour)),
            "Juniper and its workers" to ToPermissions.Holder(HolderKey.FonsoAndWorkers(juniper)), "Any Fonso" to ToPermissions.Holder(HolderKey.AnyFonso),
            "Programs" to ToPermissions.Holder(HolderKey.Programs),
        )
        screen(page(first(holders), heard)) {
            heard.clear()
            onNode(hasSetTextAction()).performTextInput("pri")
            waitForIdle()
            onNode(hasSetTextAction()).performTextInput("nter")
            waitForIdle()
            onNode(hasSetTextAction()).performTextClearance()
            waitForIdle()
            val forms = listOf(PermissionsForm.Search("pri"), PermissionsForm.Search("printer"), PermissionsForm.Holders)
            assertEquals(forms.map { OnPermissions.Look(it) }, heard)
        }
    }

    @Test
    fun `each tap on one holder's page`() {
        val stopped = printerKey.copy(places = listOf(place(home, stoppedBy = StoppedBy.Refusal(other(refused.copy(key = RowKey("no"), holder = HolderKey.AnyFonso, sentence = TheirWords("Any Fonso: never")))))))
        taps(
            of(of(listOf(stopped, waits, refused)).copy(confirmAll = listOf(ConfirmAll(home, 2))), heard),
            "Back" to ToPermissions.Back, "Revoke, The key for the printer’s website" to OnPermissions.Press(RowKey("printer")),
            "Stopped by “Any Fonso: never”" to ToPermissions.Holder(HolderKey.AnyFonso, RowKey("no")),
            "Confirm all…, Needs your confirmation for home-pc" to OnPermissions.PressConfirmAll(HolderKey.Fonso(juniper), home.key),
            "Revoke, Send mail as Mila" to OnPermissions.Press(RowKey("anna")), "Confirm…, Send mail as Mila" to OnPermissions.PressConfirm(RowKey("anna"), home.key),
            "Allow again…, Send mail as Mila" to OnPermissions.Press(RowKey("press")),
        )
    }

    /** A permission that another one keeps from counting leads to that one, on the same page or from another holder's. */
    @Test
    fun `the way to another row`() {
        val many = List(60) { permission("p$it", "Permission $it", null, place(home)) }
        screen(of(of(many), row = RowKey("p40"))) {
            mainClock.advanceTimeBy(2_000)
            waitForIdle()
            onNodeWithText("Permission 40").assertExists()
            onNodeWithText("Permission 0").assertDoesNotExist()
        }
        val last = many.last().copy(sentence = TheirWords("Never"))
        val stopped = many[0].copy(places = listOf(place(home, stoppedBy = StoppedBy.Refusal(other(last)))))
        screen(of(of(listOf(stopped) + many.drop(1).dropLast(1) + last), heard)) {
            heard.clear()
            onNodeWithText("Stopped by “Never”").performTouchInput { click() }
            mainClock.advanceTimeBy(2_000)
            waitForIdle()
            onNodeWithText("Permission 59").assertExists()
            assertEquals("it stays on this page", emptyList<Any>(), heard)
        }
    }
}
