package io.cortexkit.alfonso

import io.cortexkit.alfonso.bridge.AddingFacts
import io.cortexkit.alfonso.bridge.AllTold
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Lacks
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.Stage
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.home.Around
import io.cortexkit.alfonso.home.Way
import io.cortexkit.alfonso.home.shown
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** From the facts of the core to the ways that the screens show. */
class OfferedTest {
    private val studio = ComputerKey("studio")
    private val homePc = ComputerKey("home-pc")

    private fun facts(paired: List<ComputerKey>, lacks: List<Lacks> = emptyList()) = AppFacts(
        Stage.Ready, computers = paired.map { PairedRow(it, ComputerName(it.text, null), Reach.Answering, 1, Proof.NotKnownYet, alerts = true) }, storageFull = false, lost = null, joining = null,
        offersDemo = false, leaving = null, removal = noRemoval, adding = AddingFacts(false, null, null, emptyList(), emptyList(), null, before = null), accountTrouble = null, signedOut = null, alertsCantReach = false, untold = emptyList(), waits = null, departureWork = null, settled = emptyList(), done = emptyList(),
        told = AllTold(technical = null, asks = emptyList(), personas = emptyList()), ownDevice = null, ownName = null, accountAddress = null, accountComputers = null, unfinished = emptyList(), offer = null, lacks = lacks, hasVaultHold = false,
    )

    private fun menu(facts: AppFacts?) = Around(Way.entries.toSet(), facts?.hasVaultHold == true).shown(offersOf(facts))

    @Test
    fun `the menu has no entry that no computer offers, and has it again with one that does`() {
        val old = listOf(Lacks(studio, listOf(AppPart.Flows, AppPart.Catalog)))
        assertEquals(Way.entries - Way.Flows - Way.Catalog, menu(facts(listOf(studio), lacks = old)))
        assertEquals("the second one has them", Way.entries, menu(facts(listOf(studio, homePc), lacks = old)))
        assertEquals("without a computer the pages say themselves that there's none", Way.entries, menu(facts(emptyList())))
        assertEquals("the core has said nothing", Way.entries, menu(null))
    }

    @Test
    fun `what is about one computer asks only that one`() {
        val offers = offersOf(facts(listOf(studio, homePc), lacks = listOf(Lacks(studio, listOf(AppPart.Shells)))))
        assertEquals(listOf(false, true, true), listOf(studio, homePc, null).map { offers.has(AppPart.Shells, it) })
    }

    @Test
    fun `a vault hold keeps sign-ins reachable without changing the offered parts`() {
        val withoutVault = facts(listOf(studio), lacks = listOf(Lacks(studio, listOf(AppPart.SignIns, AppPart.Secrets, AppPart.Flows))))
        val held = withoutVault.copy(hasVaultHold = true)
        assertEquals(Way.entries - Way.SignIns - Way.Flows, menu(withoutVault))
        assertEquals(Way.entries - Way.Flows, menu(held))
        assertEquals(offersOf(withoutVault), offersOf(held))
    }

    /** The screens are made anew for another object only, and the facts come many times a minute. */
    @Test
    fun `other news of the app makes no other offers`() {
        val before = facts(listOf(studio), lacks = listOf(Lacks(studio, listOf(AppPart.Flows))))
        val after = before.copy(storageFull = true, computers = before.computers.map { it.copy(reach = Reach.Silent(5, SilentReason.NoAnswer), fonsos = 9) }, lacks = before.lacks.map { it.copy() })
        assertTrue(offersOf(before) == offersOf(after))
    }
}
