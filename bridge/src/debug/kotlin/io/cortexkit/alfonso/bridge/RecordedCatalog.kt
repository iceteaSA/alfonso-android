package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.bytes.Reader
import io.cortexkit.alfonso.bridge.features.CatalogPage
import io.cortexkit.alfonso.bridge.features.Page
import io.cortexkit.alfonso.bridge.features.ProjectPage

/** Reads the page emitted by a Rust feature during a replay of recorded replies. */
fun pageOfRecordedCatalog(which: String, plugins: ByteArray, noPackages: ByteArray, notes: ByteArray): CatalogPage? =
    (recordedPage(which, plugins, noPackages, notes) as? Page.Catalog)?.catalogPage

/** Reads the page or sheet of a recorded project. */
fun pageOfRecordedProject(which: String): ProjectPage? =
    (recordedPage(which, byteArrayOf(), byteArrayOf(), byteArrayOf()) as? Page.Project)?.projectPage

private fun recordedPage(which: String, plugins: ByteArray, noPackages: ByteArray, notes: ByteArray): Page? {
    val bytes = TestHooks.packagePage(which.toByteArray(), plugins, noPackages, notes)
    if (bytes.isEmpty()) return null
    return (Reader().next(bytes).feature as? OfFeature.Page)?.page
}
