package io.cortexkit.alfonso

import android.os.Bundle
import android.os.Parcel
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.features.MembersPage
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.members.Draft
import io.cortexkit.alfonso.bridge.members.Joins
import io.cortexkit.alfonso.bridge.members.NewRoomPage
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import io.cortexkit.alfonso.bridge.members.Open as OpenMembers
import io.cortexkit.alfonso.bridge.members.Page as MembersAt

@RunWith(AndroidJUnit4::class)
class NewRoomDraftOnPhoneTest {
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
            form.keeps(MembersPage(MembersAt.NewRoom(edited), emptyList(), emptyList(), trouble = null, refused = null, repairRefused = null))?.let { saved.putBundle(form.name, it) }
            val commands = mutableListOf<Kind>()
            val pages = OpenPages({ commands += it; commands.size.toLong() }, { error("no chat") }, ::needsAtHome, ::needs)
            val room = Navigator {}.apply { open(Destination.NewRoom) }
            val restored = Navigator {}.apply { goesOn(room.note(1000L), 1001L, endedItself = false) }

            form.goesOn(saved.roundTrip(), pages)
            pages.follows(restored.where.value, null)

            val opened = commands.mapNotNull { ((it as? Kind.Feature)?.what as? OnFeature.Open)?.page as? Open.Members }.single()
            assertEquals("the only choice is still there", draft, (opened.open as OpenMembers.NewRoom).draft)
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
