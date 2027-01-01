package io.cortexkit.alfonso.catalog

import io.cortexkit.alfonso.bridge.catalog.Filter
import io.cortexkit.alfonso.bridge.catalog.View
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.pageOfRecordedCatalog
import io.cortexkit.alfonso.bridge.pageOfRecordedProject
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.words.Means
import androidx.compose.ui.test.hasScrollToKeyAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import java.io.File
import org.junit.Test

class RecordedPackagesTest : ScreenTest() {
    private val displays = Display.all

    private fun recorded(name: String): CatalogPage {
        val source = File(checkNotNull(System.getProperty("alfonso.catalog.records")))
        val plugins = source.resolve("catalog-browse-icon-v1/browse-plugin-tools.json").readBytes()
        val noPackages = source.resolve("catalog-installed-v1.11/empty.json").readBytes()
        val install = File(checkNotNull(System.getProperty("alfonso.install.records")))
        val notes = install.resolve("catalog-review-v2.20/review-changelog.json").readBytes()
        return checkNotNull(pageOfRecordedCatalog(name, plugins, noPackages, notes)) { "Missing recorded page: $name" }
    }

    @Test
    fun `recorded lists`() {
        for (name in listOf("categories", "search", "empty", "partial")) {
            val page = recorded(name)
            val view = View(Filter.Plugins, if (name == "search") "counted" else "", null)
            if (name == "categories") check(page.words.topics.size > 1)
            val intoView = when (name) {
                "categories" -> "plugin-browse-bundle"
                "empty" -> "No packages to show."
                "partial" -> "doesn’t answer."
                else -> null
            }
            for (display in displays) looks("shared-$name", listOf(display), before = {
                if (display == Display.Large && intoView != null) onAllNodes(hasScrollToKeyAction()).onLast().performScrollToNode(hasText(intoView, substring = true))
            }) { CatalogScreen(page, view, Pictures(), {}, {}) }
        }
    }

    @Test
    fun `recorded package pages`() {
        for (name in listOf("own", "outside", "not-usable")) {
            val page = recorded(name)
            checkNotNull(page.words.`package`)
            for (display in displays) looks("shared-$name", listOf(display), before = {
                if (display == Display.Large && name == "not-usable") onAllNodes(hasScrollToKeyAction()).onLast().performScrollToNode(hasText("No computer answers right now."))
            }) { PackageScreen(page, Pictures(), emptyList(), {}, {}) }
        }
    }

    private fun review(name: String) {
        val page = recorded(name)
        checkNotNull(page.words.review)
        if (name == "second-check") checkNotNull(page.words.install?.yes?.asksOnceMore)
        if (name == "saved") check(page.words.install?.computers?.size == 2)
        for (display in displays) looks("shared-$name", listOf(display), before = {
            val intoView = when {
                name == "notes" -> "Written by"
                display == Display.Large && name == "no-new-access" -> "No additional access."
                display == Display.Large && name == "new-access" -> "Allow more access for"
                else -> null
            }
            if (intoView != null) onAllNodes(hasScrollToKeyAction()).onLast().performScrollToNode(hasText(intoView, substring = true))
        }) {
            InstallSheet(page, Pictures(), emptyList(), Means.Fingerprint, {}, {})
        }
    }

    @Test fun `recorded installation`() = review("install")
    @Test fun `recorded update adds access`() = review("new-access")
    @Test fun `recorded update keeps access`() = review("no-new-access")
    @Test fun `recorded review tells of a second check`() = review("second-check")
    @Test fun `recorded review tells what will be erased`() = review("erased")
    @Test fun `recorded request did not answer`() = review("no-reply")
    @Test fun `recorded request was refused`() = review("refused")
    @Test fun `recorded request saved on computers with the same name`() = review("saved")
    @Test fun `recorded publisher notes`() = review("notes")

    @Test
    fun `recorded sign-in disclosure`() {
        val install = recorded("install")
        checkNotNull(install.words.review?.signIns)
        looks("shared-install-sign-in", displays, before = {
            onNodeWithText("Details").performClick()
            onAllNodes(hasScrollToKeyAction()).onLast().performScrollToNode(hasText("You can approve before connecting", substring = true))
        }) { InstallSheet(install, Pictures(), emptyList(), Means.Fingerprint, {}, {}) }

    }

    @Test
    fun `recorded exact automation right`() {
        val access = recorded("new-access")
        check(access.words.install?.access.orEmpty().any { box -> box.rights.any { it.exact.isNotEmpty() } })
        looks("shared-automation-right", displays, before = {
            onAllNodes(hasScrollToKeyAction()).onLast().performScrollToNode(hasText("Allow more access for", substring = true))
        }) { InstallSheet(access, Pictures(), emptyList(), Means.Fingerprint, {}, {}) }
    }

    @Test
    fun `recorded project`() {
        for (name in listOf("project", "project-sheet")) {
            val page = checkNotNull(pageOfRecordedProject(name)) { "Missing recorded page: $name" }
            if (name == "project-sheet") checkNotNull(page.words.sheet)
            looks("shared-$name", displays) { ProjectScreen(page, Means.Fingerprint, {}, {}, {}) }
        }
    }
}
