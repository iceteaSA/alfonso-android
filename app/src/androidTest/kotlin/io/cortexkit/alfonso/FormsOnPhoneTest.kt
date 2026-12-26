package io.cortexkit.alfonso

import android.os.Bundle
import android.os.Parcel
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.features.MakeupPage
import io.cortexkit.alfonso.bridge.features.MembersPage
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.Whom
import io.cortexkit.alfonso.bridge.makeup.Tab
import io.cortexkit.alfonso.bridge.members.Draft
import io.cortexkit.alfonso.bridge.members.Joins
import io.cortexkit.alfonso.bridge.members.NewRoomPage
import io.cortexkit.alfonso.bridge.members.Open as OpenMembers
import io.cortexkit.alfonso.bridge.members.Page as MembersAt
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class FormsOnPhoneTest {
    @Test
    fun makeupDraftFollowsTheRestoredVisitAfterOpeningOnAnotherComputer() {
        val fonso = FonsoId("juniper")
        val destination = Destination.MadeOf(fonso, Tab.Tools, visit = 1)
        val note = Navigator {}.apply { open(destination) }.note(1000L)
        val restored = Navigator {}.apply { goesOn(note, 1001L, endedItself = false) }
        assertEquals(destination, restored.where.value.above.last())

        val draft = byteArrayOf(1, 2, 3)
        val edited = MakeupPage(
            fonso = Whom(fonso, "Juniper", Face(null, null)), persona = null, personaChange = null, computer = null,
            summary = null, frame = null, rows = null, tool = null, bar = null, sheet = null, cannotSign = null,
            running = emptyList(), owners = emptyList(), draft = Bytes(draft),
        )
        @Suppress("UNCHECKED_CAST")
        val form = forms.single { it.name == "made-of" } as Form<MakeupPage>
        val saved = Bundle().apply { putBundle(form.name, checkNotNull(form.keeps(edited))) }
        val commands = mutableListOf<Kind>()
        val pages = OpenPages({ commands += it; commands.size.toLong() }, { error("no chat") }, ::needsAtHome, ::needs)

        form.goesOn(saved.roundTrip(), pages)
        pages.follows(restored.where.value, fonso)

        val opened = commands.mapNotNull { ((it as? Kind.Feature)?.what as? OnFeature.Open)?.page as? Open.Makeup }.single()
        assertNotNull("The configuration edit is missing from the reopened visit", opened.openMakeup.draft)
        assertArrayEquals(draft, opened.openMakeup.draft?.array)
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

    @Test
    fun newRoomKeepsAChangeToAccessOrComputerWithoutATitle() {
        @Suppress("UNCHECKED_CAST")
        val form = forms.single { it.name == "new-room" } as Form<MembersPage>
        val changes = listOf(
            Draft(null, Joins.Open, emptyList(), null),
            Draft(null, Joins.InviteOnly, emptyList(), ComputerKey("studio")),
        )
        for (draft in changes) {
            val edited = NewRoomPage(draft, null, draft.computer, emptyList(), emptyList(), true, false, true, null)
            val saved = Bundle()
            form.keeps(MembersPage(MembersAt.NewRoom(edited), emptyList(), emptyList()))?.let { saved.putBundle(form.name, it) }
            val commands = mutableListOf<Kind>()
            val pages = OpenPages({ commands += it; commands.size.toLong() }, { error("no chat") }, ::needsAtHome, ::needs)
            val room = Navigator {}.apply { open(Destination.NewRoom) }
            val restored = Navigator {}.apply { goesOn(room.note(1000L), 1001L, endedItself = false) }

            form.goesOn(saved.roundTrip(), pages)
            pages.follows(restored.where.value, null)

            val opened = commands.mapNotNull { ((it as? Kind.Feature)?.what as? OnFeature.Open)?.page as? Open.Members }.single()
            assertEquals("New room lost the only changed choice", draft, (opened.openMembers as OpenMembers.NewRoom).draft)
        }
    }
}
