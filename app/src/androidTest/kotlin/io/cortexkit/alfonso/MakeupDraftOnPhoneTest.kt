package io.cortexkit.alfonso

import android.os.Bundle
import android.os.Parcel
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.features.MakeupPage
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.Whom
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class MakeupDraftOnPhoneTest {
    @Test
    fun makeupDraftFollowsTheRestoredVisitAfterOpeningOnAnotherComputer() {
        checkRestore(savedVisit = 1, restoredVisit = 1)
    }

    @Test
    fun makeupDraftFromAnOldVersionStillOpens() {
        checkRestore(savedVisit = 0, restoredVisit = 0, oldState = true)
    }

    @Test
    fun makeupDraftStaysWithItsVisit() {
        checkRestore(savedVisit = 1, restoredVisit = 2)
    }

    private fun checkRestore(savedVisit: Int, restoredVisit: Int, oldState: Boolean = false) {
        val fonso = FonsoId("juniper")
        val destination = Destination.MadeOf(fonso, Tab.Tools, visit = savedVisit)
        val navigator = Navigator {}.apply { open(destination) }
        var sent = 0L
        val before = OpenPages({ ++sent }, { error("no chat") }, ::needsAtHome, ::needs)
        before.follows(navigator.where.value, null)
        val opening = checkNotNull(before.openingOf(madeOf(destination)))
        val about = checkNotNull(before.aboutOf(opening))

        navigator.open(destination.copy(visit = restoredVisit))
        val note = navigator.note(1000L)
        val restored = Navigator {}.apply { goesOn(note, 1001L, endedItself = false) }
        assertEquals(destination.copy(visit = restoredVisit), restored.where.value.above.lastOrNull())

        val draft = byteArrayOf(1, 2, 3)
        val edited = MakeupPage(
            fonso = Whom(fonso, "Juniper", Face(null, null)), persona = null, personaChange = null, computer = null,
            summary = null, frame = null, rows = null, tool = null, bar = null, sheet = null, cannotSign = null,
            running = emptyList(), owners = emptyList(), draft = Bytes(draft),
        )
        @Suppress("UNCHECKED_CAST")
        val form = forms.single { it.name == "made-of" } as Form<MakeupPage>
        val packed = checkNotNull(form.keeps(edited, about))
        if (oldState) packed.remove("visit")
        val saved = Bundle().apply { putBundle(form.name, packed) }
        val commands = mutableListOf<Kind>()
        val pages = OpenPages({ commands += it; commands.size.toLong() }, { error("no chat") }, ::needsAtHome, ::needs)

        form.goesOn(saved.roundTrip(), pages)
        pages.follows(restored.where.value, null)

        val opened = commands.mapNotNull { ((it as? Kind.Feature)?.what as? OnFeature.Open)?.page as? Open.Makeup }.single()
        if (savedVisit != restoredVisit) {
            assertNull("A different visit must not receive the edit", opened.openMakeup.draft)
        } else {
            assertNotNull("The configuration edit is missing from the reopened visit", opened.openMakeup.draft)
            assertArrayEquals(draft, opened.openMakeup.draft?.array)
        }
    }

    private fun Bundle.roundTrip(): Bundle {
        val parcel = Parcel.obtain()
        return try {
            parcel.writeBundle(this)
            parcel.setDataPosition(0)
            checkNotNull(parcel.readBundle(javaClass.classLoader))
        } finally {
            parcel.recycle()
        }
    }
}
