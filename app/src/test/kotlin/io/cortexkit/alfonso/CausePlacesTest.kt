package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.causes.Leads
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.flows.allFlows
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.navigation.Sheet
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class CausePlacesTest {
    private val computer = ComputerKey("studio")
    private val address = "https://example.test/account"

    @Test fun `each cause leads to its place only once on a double tap`() {
        for (step in listOf(Leads.SignIns("claude"), Leads.SignIns(null), Leads.Permissions, Leads.Automations, Leads.UnlockVault,
            Leads.Provider("Sample company", address), Leads.InstallProgram("opencode2"), Leads.ChooseModel("juniper"))) {
            val navigator = Navigator(choose = {})
            val models = ArrayList<FonsoId>()
            val web = ArrayList<String>()
            var now = 0L
            val presses = CausePresses({ now }, 300L)
            var opened = 0
            repeat(2) {
                presses.once(step) {
                    opened++
                    navigator.openCause(step, computer, { models += it }, { web += it })
                }
                now += 80L
            }
            assertEquals(step.toString(), 1, opened)
            val where = navigator.where.value
            when (step) {
                is Leads.SignIns -> assertEquals(listOf(Destination.SignIns(provider = step.provider?.let { SignInsAt.Provider(it, computer) })), where.above)
                Leads.Permissions -> assertEquals(listOf(Destination.Permissions()), where.above)
                Leads.Automations -> assertEquals(listOf(Destination.Flows(allFlows)), where.above)
                Leads.UnlockVault -> {
                    assertEquals(emptyList<Destination>(), where.above)
                    assertNull(where.sheet)
                    assertNull(where.program)
                }
                is Leads.Provider -> assertEquals(listOf(address), web)
                is Leads.InstallProgram -> assertEquals(ProgramPlace(computer, Program.OpenCode), where.program)
                is Leads.ChooseModel -> {
                    assertEquals(listOf(FonsoId("juniper")), models)
                    assertEquals(Pane.Chat, where.pane)
                    assertEquals(Sheet.Creature, where.sheet)
                }
            }
        }
    }
}
