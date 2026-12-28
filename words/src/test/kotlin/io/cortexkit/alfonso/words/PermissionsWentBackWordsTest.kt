package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.permissions.ComputerName
import io.cortexkit.alfonso.bridge.permissions.WentBackNotice
import java.time.Instant
import java.time.ZoneId
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Test

class PermissionsWentBackWordsTest {
    @Test
    fun `the restored day and whether to name the year use the phone's time zone`() {
        val now = Instant.parse("2025-12-24T12:00:00Z").toEpochMilli()
        val restored = Instant.parse("2025-01-01T00:30:00Z").toEpochMilli()
        val notice = WentBackNotice(ComputerName(ComputerKey("home"), "home-pc", null), restored, now, true)
        val west = Clock(ZoneId.of("America/Los_Angeles"), Locale.UK) { if (it == "dMMMMyyyy") "d MMMM yyyy" else "d MMMM" }
        fun sentence(clock: Clock) = Finished.text(PermissionWords.wentBack(notice, clock, now).words)
        assertEquals("The permissions on home-pc were restored from 1 January. Some that you revoked since then may be back.", sentence(utc))
        assertEquals("The permissions on home-pc were restored from 31 December 2024. Some that you revoked since then may be back.", sentence(west))
    }
}
