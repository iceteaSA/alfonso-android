@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.catalog

import android.graphics.Bitmap
import android.graphics.Color
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.assertHasClickAction
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasScrollToKeyAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToKey
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextClearance
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.catalog.Blocker
import io.cortexkit.alfonso.bridge.catalog.Filter
import io.cortexkit.alfonso.bridge.catalog.GitHub
import io.cortexkit.alfonso.bridge.catalog.Kind
import io.cortexkit.alfonso.bridge.catalog.Newer
import io.cortexkit.alfonso.bridge.catalog.Package
import io.cortexkit.alfonso.bridge.catalog.PackageId
import io.cortexkit.alfonso.bridge.catalog.Reason
import io.cortexkit.alfonso.bridge.catalog.Seen
import io.cortexkit.alfonso.bridge.catalog.State
import io.cortexkit.alfonso.bridge.catalog.SwitchId
import io.cortexkit.alfonso.bridge.catalog.Trouble
import io.cortexkit.alfonso.bridge.catalog.UpdateHow
import io.cortexkit.alfonso.bridge.catalog.Used
import io.cortexkit.alfonso.bridge.catalog.View
import io.cortexkit.alfonso.bridge.catalog.WhichComputer
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.OnCatalog
import io.cortexkit.alfonso.bridge.features.PackagePage
import io.cortexkit.alfonso.bridge.features.PackagePicture
import io.cortexkit.alfonso.ui.ListSheet
import io.cortexkit.alfonso.ui.PageStack
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.bridge.packagewords.Category
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.textsOf
import java.io.ByteArrayOutputStream
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/** The list of the catalog and the page of one package. */
class CatalogTest : ScreenTest() {
    private fun list(page: CatalogPage?, view: View = anew, heard: MutableList<Any> = ArrayList()): @Composable () -> Unit =
        { CatalogScreen(page, view, Pictures(), { heard += it }, { heard += it }) }

    private fun one(its: PackagePage, page: CatalogPage = page(one = its), heard: MutableList<Any> = ArrayList()): @Composable () -> Unit =
        { PackageScreen(page, Pictures(), fonsos, { heard += it }, { heard += it }) }

    @Test
    fun `a picture that cannot be read is not tried again`() = runBlocking {
        val files = listOf(file("one", Color.rgb(46, 110, 140)), PackagePicture("two", Bytes(byteArrayOf(1, 2, 3))))
        val pictures = Pictures()
        pictures.makes(pictures.takes(files))
        assertTrue(pictures.takes(files).isEmpty())
        assertNotNull(pictures.of("one")!!.value)
        assertNull(pictures.of("two")!!.value)
    }




    @Test
    fun `a picture isn't lost when another one comes while it's being made`() = runBlocking {
        val pictures = Pictures()
        val first = file("one", Color.RED)
        // Instead of another thread, which could be done before anybody stops it, this only remembers what it should do.
        val toDo = ArrayList<Runnable>()
        val away = object : CoroutineDispatcher() {
            override fun dispatch(context: CoroutineContext, block: Runnable) {
                toDo += block
            }
        }
        val making = launch(start = CoroutineStart.UNDISPATCHED) { pictures.makes(pictures.takes(listOf(first)), away) }
        making.cancel()
        toDo.single().run()
        making.join()
        assertNull(pictures.of("one")!!.value)
        pictures.makes(pictures.takes(listOf(first, file("two", Color.BLUE))))
        assertNotNull(pictures.of("one")!!.value)
        assertNotNull(pictures.of("two")!!.value)
    }

    /** As a publisher sends it: far larger than its place in the row. */
    private fun file(digest: String, color: Int): PackagePicture {
        val bitmap = Bitmap.createBitmap(512, 512, Bitmap.Config.ARGB_8888).apply { eraseColor(color) }
        return PackagePicture(digest, Bytes(ByteArrayOutputStream().also { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }.toByteArray()))
    }

    @Test
    fun `what a tap does in the list`() {
        val heard = ArrayList<Any>()
        screen(list(page(), heard = heard)) {
            assertTrue(heard.single() is OnCatalog.InSight)
            assertEquals(tidy.id, (heard.single() as OnCatalog.InSight).packages.first())
            heard.clear()
            onNodeWithText("Tidy the board", substring = true).performTouchInput { click() }
            onNodeWithText("Plugins").performTouchInput { click() }
            onNodeWithContentDescription("Automatic package updates").performTouchInput { click() }
            assertEquals(listOf(ToCatalog.Package(tidy.id), OnCatalog.Looks(View(Filter.Plugins, "", null)), OnCatalog.TapSwitch(SwitchId(1), false)), heard)
            heard.clear()
            onNode(hasSetTextAction()).performTextInput("mail")
            // The field waits a moment for the next letter.
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertEquals(OnCatalog.Looks(View(Filter.All, "mail", null)), heard.last())
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(ToCatalog.Back, heard.last())
        }
    }

    @Test
    fun `the page says which package is at the top when it has come to rest`() {
        val heard = ArrayList<Any>()
        screen(list(page(), heard = heard)) {
            onNode(hasScrollToKeyAction()).performScrollToNode(hasText("Calendar", substring = true))
            waitForIdle()
            assertTrue((heard.filterIsInstance<OnCatalog.Looks>().last().view.top ?: error("no top")) in rows.map { it.id })
        }
    }




    @Test
    fun `topic projection sorts headings, preserves the supplied rows and keeps only plugins`() {
        val mail = plugin("mail-z", "Mail", "communication", usedBy(projects = 2)).copy(picture = "z")
        val otherMail = plugin("mail-a", "Mail", "communication").copy(picture = "a")
        val alsoMail = row(Kind.Skill, otherMail.id.name, "Mail", null, usedBy(fonsos = 1)).copy(category = "communication")
        val atlas = plugin("atlas", "Atlas", "communication")
        val zulu = plugin("zulu", "Zulu", "communication").copy(picture = "zulu")
        val unknown = plugin("unknown", "Abacus", "never-a-label", Used.NotKnown)
        val absent = plugin("absent", "Other plugin", null, Used.ByNobody)
        val personal = plugin("personal", "Day View", "calendar", Used.By(0, 0, listOf(WhichComputer("m1", studio)), true))
        val texts = textsOf(RuntimeEnvironment.getApplication().resources)
        val said = listOf(mail, atlas, otherMail, unknown, today, absent, zulu, alsoMail, personal).map { SaidRow(it, sampleRow(it, true)) }
        val grouped = PluginTopics(said, sampleTopics(said.map { it.words }), texts)
        assertEquals(listOf(Category.Calendar, Category.Communication, Category.Tasks, Category.Other), grouped.groups.map { it.words.category })
        val communication = grouped.groups[1]
        assertEquals(listOf(mail.id, atlas.id, otherMail.id, zulu.id), communication.rows.map { it.fact.id })
        assertEquals(listOf(unknown.id, absent.id), grouped.groups.last().rows.map { it.fact.id })
        assertEquals(listOf(mail.id, today.id, personal.id), grouped.inUse.map { it.fact.id })
    }

    @Test
    fun `totals wait for the full reading and search stays flat across topics`() {
        var view by mutableStateOf(pluginsView)
        val mail = pluginRows.single { it.category == "communication" }
        var listed by mutableStateOf(pluginList(pluginRows + tidy, fresh.copy(isPartial = true), complete = false))
        val heard = ArrayList<OnCatalog>()
        screen({ CatalogScreen(page(listed), view, Pictures(), { if (it is OnCatalog.Looks) view = it.view; heard += it }, {}) }) {
            onNodeWithText("FIND A PLUGIN").assertExists()
            onNodeWithText("Tasks and projects").assertHasClickAction()
            onNodeWithText("3").assertDoesNotExist()
            assertEquals(listOf(today.id), heard.filterIsInstance<OnCatalog.InSight>().last().packages)
            onNodeWithText("Tidy the board").assertDoesNotExist()
            runOnIdle { listed = pluginList() }
            onNodeWithText("3").assertExists()
            opensTasks()
            onNodeWithContentDescription("Back").performClick()
            onNode(hasSetTextAction()).performTextInput("mail")
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertEquals("mail", view.search)
            onNodeWithText("FIND A PLUGIN").assertDoesNotExist()
            onNodeWithText("3").assertDoesNotExist()
            runOnIdle { listed = pluginList(listOf(mail), complete = false) }
            onNodeWithText("Plugin · Messages and email").assertExists()
            onNodeWithText("Today").assertDoesNotExist()
            onNode(hasSetTextAction()).performTextClearance()
            mainClock.advanceTimeBy(1_000)
            waitForIdle()
            assertEquals("", view.search)
            onNodeWithText("FIND A PLUGIN").assertExists()
            onNodeWithText("1").assertDoesNotExist()
            onNodeWithText("IN USE").assertDoesNotExist()
            runOnIdle { listed = pluginList(listOf(mail, pluginRows.last().copy(used = Used.ByNobody))) }
            onNodeWithText("IN USE").assertDoesNotExist()
            assertEquals(2, onAllNodesWithText("1").fetchSemanticsNodes().size)
            onNodeWithText("All").performClick()
            assertEquals(Filter.All, view.filter)
            onNodeWithText("FIND A PLUGIN").assertDoesNotExist()
            onNodeWithText("Plugin · Messages and email").assertExists()
        }
    }

    @Test
    fun `an incomplete refresh keeps its topic and a complete refresh can remove it`() {
        var listed by mutableStateOf(pluginList())
        val withoutTasks = pluginRows.filter { it.category != "tasks" }
        screen({ CatalogScreen(page(listed), pluginsView, Pictures(), {}, {}) }) {
            opensTasks()
            runOnIdle { listed = pluginList(withoutTasks + today.copy(title = today.title.copy(text = "New Today")), complete = false) }
            onNodeWithText("New Today").assertExists()
            onNodeWithText("Idea Board").assertDoesNotExist()
            runOnIdle { listed = pluginList(withoutTasks, fresh.copy(isPartial = true), complete = false) }
            onNodeWithText("Tasks and projects").assertExists()
            onNodeWithText("Catalog results are partial.").assertExists()
            runOnIdle { listed = pluginList(withoutTasks) }
            onNodeWithText("FIND A PLUGIN").assertExists()
            onNodeWithText("Tasks and projects").assertDoesNotExist()
        }
    }

    @Test
    fun `the last of 400 plugins opens by id and Back keeps both scroll positions`() {
        val tasks = List(400) { i -> plugin("task-$i", "Task ${i.toString().padStart(3, '0')}", "tasks") }
        val last = tasks.last()
        val otherTopics = Category.entries.filter { it != Category.Tasks }.map { plugin(it.name, "Example ${it.name}", it.name) }
        val listPage = page(pluginList(tasks + otherTopics))
        val details = flow.copy(id = last.id, its = flow.its!!.copy(row = last), review = null)
        var open by mutableStateOf<PackageId?>(null)
        val heard = ArrayList<OnCatalog>()
        val goes: (ToCatalog) -> Unit = {
            when (it) {
                is ToCatalog.Package -> open = it.id
                ToCatalog.Back -> open = null
                else -> error("unexpected destination: $it")
            }
        }
        restoringScreen({
            PageStack(listOf("catalog") + listOfNotNull(open?.name), { it }, { open = null }) { at ->
                if (at == "catalog") CatalogScreen(listPage, pluginsView, Pictures(), { heard += it }, goes, isOnTop = open == null)
                else PackageScreen(page(listPage.list, details), Pictures(), fonsos, { heard += it }, goes)
            }
        }, Display.Light) { restore ->
            scrollsTo("Tasks and projects")
            onNode(hasSetTextAction()).assertDoesNotExist()
            onNodeWithText("400").assertExists()
            opensTasks()
            heard.clear()
            onNode(hasScrollToKeyAction()).performScrollToKey("package ${last.id.kind} ${last.id.name}")
            onNodeWithText("Task 399").assertHasClickAction()
            val sight = heard.filterIsInstance<OnCatalog.InSight>().last().packages
            assertTrue(last.id in sight)
            assertTrue(sight.size < tasks.size && sight.all { it in tasks.map { row -> row.id } })
            assertFalse(heard.any { it is OnCatalog.Looks })
            restore()
            onNodeWithText("Task 399").performClick()
            waitForIdle()
            assertEquals(last.id, open)
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            onNodeWithText("Tasks and projects").assertExists()
            onNodeWithText("Task 399").assertExists()
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            onNodeWithText("Tasks and projects").assertHasClickAction()
            onNode(hasSetTextAction()).assertDoesNotExist()
        }
    }

    @Test
    fun `a restored category waits for the full plugin list before deciding it is gone`() {
        val heard = ArrayList<OnCatalog>()
        var catalog by mutableStateOf<CatalogPage?>(page(pluginList()))
        var number by mutableStateOf(1L)
        restoringScreen({
            CatalogArea(null, catalog, Around(true, number, Means.Fingerprint, fonsos, false), { heard += it }, {})
        }, Display.Light) { restore ->
            onNodeWithText("Plugins").performClick()
            opensTasks()
            onNodeWithText("Idea Board").assertExists()
            runOnIdle { catalog = null; number = 0 }
            waitForIdle()
            restore()
            heard.clear()
            // The restored catalog shows all packages until it receives the saved filter.
            runOnIdle { catalog = page(); number = 2 }
            waitForIdle()
            assertEquals(Filter.Plugins, heard.filterIsInstance<OnCatalog.Looks>().single().view.filter)
            runOnIdle { catalog = page(pluginList()) }
            onNodeWithText("Idea Board").assertExists()
            onNode(hasSetTextAction()).assertDoesNotExist()
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            onNodeWithText("Tasks and projects").assertHasClickAction()
        }
    }

    @Test
    fun `system Back closes a sheet before the category below it`() {
        var isCovered by mutableStateOf(false)
        screen({
            CatalogScreen(page(pluginList()), pluginsView, Pictures(), {}, {})
            if (isCovered) ListSheet({ isCovered = false }, own("Example sheet")) { note(own("Example message")) }
        }) {
            opensTasks()
            runOnIdle { isCovered = true }
            onNodeWithText("Example sheet").assertExists()
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            onNodeWithText("Example sheet").assertDoesNotExist()
            onNodeWithText("Idea Board").assertExists()
            runOnUiThread { activity!!.onBackPressedDispatcher.onBackPressed() }
            onNodeWithText("FIND A PLUGIN").assertExists()
        }
    }

    private fun AndroidComposeUiTest<ComponentActivity>.opensTasks() {
        scrollsTo("Tasks and projects")
        onNodeWithText("Tasks and projects").performClick()
        onNodeWithText("Tasks and projects").assertExists()
        onNode(hasSetTextAction()).assertDoesNotExist()
    }

    // ---- One package ----




    private fun AndroidComposeUiTest<ComponentActivity>.scrollsTo(words: String) {
        onNode(hasScrollToKeyAction()).performScrollToNode(hasText(words, substring = true))
    }




    @Test
    fun `a computer with more to say`() {
        val versions = listOf(
            version("5.0.0", State.NotReady(emptyList())),
            version("4.8.0", update = Newer.Available("5.0.0", UpdateHow.ByHand(Reason.Access), true)).copy(isChosen = false, isWantedItself = false, neededBy = listOf("@cortexkit/persona-cto")),
            version("1f3c9a2").copy(isChosen = null, github = GitHub("harbour/skills", "tides", "9d1b7c"), publisher = null),
        )
        val trouble = Blocker(Trouble.ServiceSilent, null)
        val more = listOf(on(studio, State.NotReady(emptyList()), versions, Seen.Earlier(AT - 3_600_000)).copy(trouble = trouble), on(homePc, State.NeedsApproval).copy(approve = "4.8.0"))
        val its = flow.copy(its = flow.its!!.copy(computers = more), approvals = listOf(homePc.key to flow.review!!))
        val heard = ArrayList<Any>()
        screen(one(its, heard = heard)) {
            scrollsTo("Review on home-pc")
            onNodeWithText("Review on home-pc…").performTouchInput { click() }
            assertEquals(listOf<Any>(OnCatalog.Review(flow.review!!)), heard)
        }
    }

    @Test
    fun `what a tap does on a package`() {
        val heard = ArrayList<Any>()
        screen(one(flow, heard = heard)) {
            onNodeWithText("Review update to 5.0.0…").performTouchInput { click() }
            onNodeWithText("Wren").performTouchInput { click() }
            onNodeWithContentDescription("Back").performTouchInput { click() }
            assertEquals(listOf(OnCatalog.Review(flow.review!!), ToCatalog.Fonso(FonsoId("agent_wren")), ToCatalog.Back), heard)
        }
    }

    @Test
    fun `turning on leads to what the Fonso is made of`() {
        val heard = ArrayList<Any>()
        screen(one(flow, heard = heard)) {
            opensTurnOn()
            mainClock.advanceTimeBy(1_000)
            onNodeWithText("Moss").performTouchInput { click() }
            assertEquals(listOf<Any>(ToCatalog.MadeOf(FonsoId("agent_moss"))), heard)
        }
    }

    @Test
    fun `the page on top tells the core what is looked at, and each keeps its own while it moves away`() {
        val heard = ArrayList<Any>()
        fun around(isOnTop: Boolean, core: Long = 1) = Around(isOnTop, core, Means.Fingerprint, fonsos, leadsToMadeOf = false)
        var page by mutableStateOf<CatalogPage?>(page())
        var now by mutableStateOf(around(isOnTop = true))
        screen({ CatalogArea(flow.id, page, now, { heard += it }, { heard += it }) }) {
            assertEquals(listOf<Any>(OnCatalog.OpenPackage(flow.id)), heard)
            page = page(one = flow)
            waitForIdle()
            onNodeWithText("Review update to 5.0.0…").assertExists()
            assertTrue("nothing says it when the page can't be opened", onAllNodesWithText("Turn on for a Fonso…").fetchSemanticsNodes().isEmpty())
            // The person has gone back, and the list has closed it already.
            now = around(isOnTop = false)
            page = page()
            waitForIdle()
            onNodeWithText("Review update to 5.0.0…").assertExists()
            assertEquals(1, heard.size)
        }
        heard.clear()
        screen({ CatalogArea(null, page(one = flow), around(isOnTop = true), { heard += it }, { heard += it }) }) {
            assertTrue(OnCatalog.ClosePackage in heard)
        }
    }

    @Test
    fun `a new core hears what the person is looking for`() {
        val heard = ArrayList<Any>()
        var core by mutableStateOf(1L)
        screen({ CatalogArea(null, page(), Around(true, core, Means.Fingerprint, fonsos, false), { heard += it }, { heard += it }) }) {
            onNodeWithText("Plugins").performTouchInput { click() }
            waitForIdle()
            heard.clear()
            core = 2
            waitForIdle()
            assertEquals(View(Filter.Plugins, "", null), heard.filterIsInstance<OnCatalog.Looks>().single().view)
        }
    }

    private fun AndroidComposeUiTest<ComponentActivity>.opensTurnOn() {
        scrollsTo("Turn on for a Fonso…")
        onNodeWithText("Turn on for a Fonso…").performTouchInput { click() }
        waitForIdle()
    }
}
