package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.bytes.DownReader
import io.cortexkit.alfonso.bridge.bytes.PlatformUtf8
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerKeyPage
import io.cortexkit.alfonso.bridge.flat.InRemovecomputerPage
import io.cortexkit.alfonso.bridge.removecomputer.KeyPage
import io.cortexkit.alfonso.bridge.removecomputer.Page
import java.nio.ByteBuffer

/** Wording for the lost-computer pictures, using the same removal and checklist pages as the core. */
object RemovalInWords {
    fun question(language: String, lastApprover: Boolean): Page =
        page(if (lastApprover) "last-approver" else "question", language)

    fun removed(language: String): Page = page("removed", language)

    fun keys(language: String): KeyPage = reader().inRemovecomputerKeyPage(InRemovecomputerKeyPage.getRootAsInRemovecomputerKeyPage(bytes("keys", language)))

    private fun page(which: String, language: String): Page =
        reader().inRemovecomputerPage(InRemovecomputerPage.getRootAsInRemovecomputerPage(bytes(which, language)))

    private fun reader() = DownReader().also { PlatformUtf8.use() }.removecomputer

    private fun bytes(which: String, language: String) = ByteBuffer.wrap(TestHooks.removal(which.toByteArray(), language.toByteArray()))
}
