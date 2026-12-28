package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.outbox.Awaits
import io.cortexkit.alfonso.bridge.outbox.ForNow
import io.cortexkit.alfonso.bridge.outbox.ModelEnd
import io.cortexkit.alfonso.bridge.outbox.NotBack
import io.cortexkit.alfonso.bridge.outbox.PausedBy
import io.cortexkit.alfonso.bridge.outbox.State
import io.cortexkit.alfonso.bridge.outbox.To
import io.cortexkit.alfonso.bridge.outbox.WaitsFor
import io.cortexkit.alfonso.bridge.outbox.Why
import io.cortexkit.alfonso.bridge.outbox.WithoutEnd
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ChatWaitingWordsTest {
    private val studio = ComputerName("Studio", null)
    private val words = PostWords({ studio }, { "Cedar" }, false, utc, studio) { provider, model ->
        if (provider == "anthropic" && model == "claude-opus-5-6") "Claude Opus 5.6" else null
    }
    private val to = To.Fonso(FonsoId("cedar"), null)
    private fun waiting(by: ForNow, inDoubt: Boolean = false) = State.Waiting(WaitsFor.Refusal(by, null, null), 0, inDoubt)
    private fun atComputer(by: WithoutEnd) = State.Taken(Awaits("runner", "waiting", null, null, null, by))
    private fun says(state: State): String {
        val line = checkNotNull(words.state(state, to, 0))
        assertNull(line.changesAt)
        return Finished.text(line.text ?: line.title)
    }

    @Test
    fun `only an actual risk of delivery makes a wait ambiguous`() {
        assertEquals("Waiting for the Credential Vault. It’s locked or still starting on Studio. This message goes out after that, at once if Alfonso is open.", says(waiting(ForNow.VaultNotOpen)))
        assertEquals("The connection dropped while this message was sending. Your phone keeps trying, and the Fonso won’t get it twice.", says(waiting(ForNow.VaultNotOpen, inDoubt = true)))
        assertEquals("Waiting for the Credential Vault. It’s locked or still starting on Studio. Your message goes out when the vault is ready.", says(atComputer(WithoutEnd.Refusal(ForNow.VaultNotOpen))))
        assertEquals("This waits until Cedar wakes up.", says(atComputer(WithoutEnd.Asleep)))
    }

    @Test
    fun `restoration explains where a message waits and names a folder only when there is one`() {
        val folder = ForNow.Restoring(NotBack.NeedsFolder, "/home/mila/meadow")
        assertEquals("This chat comes back once its folder is chosen on Studio. It was /home/mila/meadow. Your message goes out when the chat is back, at once if Alfonso is open.", says(waiting(folder)))
        assertEquals("This chat comes back once its folder is chosen on Studio. Your message goes out when the chat is back.", says(atComputer(WithoutEnd.Refusal(folder.copy(path = null)))))
        for ((reason, explanation) in listOf(
            NotBack.Underway to "This chat is being brought back from the backup.",
            NotBack.StillUsed to "The computer that the backup is from still uses this chat. It comes back here a few minutes after CortexKit stops there.",
            NotBack.Failing to "This chat couldn’t be brought back from the backup yet. CortexKit keeps trying.",
        )) assertEquals("$explanation Your message goes out when the chat is back.", says(atComputer(WithoutEnd.Refusal(ForNow.Restoring(reason, null)))))
    }

    @Test
    fun `a paused reply says its reason without inventing a time`() {
        val cases = listOf(
            PausedBy.SignIn to "Cedar’s last reply is paused until its sign-in or key works again.",
            PausedBy.AccountLimit to "Cedar’s last reply is paused until a model account has room.",
            PausedBy.SpendLimit to "A spending limit pauses Cedar’s last reply.",
            PausedBy.SpendCheck to "This Fonso’s last reply waits until your spending can be checked.",
            PausedBy.HeldTool to "Cedar’s last reply waits for an approval.",
            PausedBy.Restart to "Cedar’s last reply goes on after a restart.",
            PausedBy.Other("a new code") to "Cedar’s last reply is paused.",
        )
        for ((by, explanation) in cases) {
            val reason = ForNow.ReplyPaused(by)
            assertEquals("$explanation Your message goes out when the reply goes on, at once if Alfonso is open.", says(waiting(reason)))
            assertEquals("$explanation Your message goes out when the reply goes on.", says(atComputer(WithoutEnd.Refusal(reason))))
        }
    }

    @Test
    fun `a spending check waits without saying a limit was reached`() {
        assertEquals("Waiting: your spending can’t be checked right now. This message sends by itself as soon as it can.", says(waiting(ForNow.SpendCheck)))
        assertEquals("Your spending couldn’t be checked, so this wasn’t sent.", says(State.Stopped(Why.SpendCheckUnavailable, null, 0)))
    }

    @Test
    fun `stopped messages name only known models and providers`() {
        fun stopped(why: Why) = says(State.Stopped(why, null, 0))
        assertEquals("This chat can be read here, but nobody on Studio answers for its account yet.", stopped(Why.NotRestored(NotBack.NeedsOwner, null)))
        assertEquals("This chat’s messages are missing on Studio, and the backup doesn’t hold them.", stopped(Why.NotBackedUp))
        assertEquals("The Fonso was moving, so this wasn’t sent.", stopped(Why.WasMoving))
        assertEquals("No key or sign-in for Anthropic is left on Studio. Add one there or choose another model, then send again.", stopped(Why.ModelGone(ModelEnd.NotSignedIn, "anthropic", "claude-opus-5-6")))
        assertEquals("No key or sign-in is left for this Fonso’s model. Add one on Studio or choose another model, then send again.", stopped(Why.ModelGone(ModelEnd.NotSignedIn, "unknown-provider", "raw-id")))
        assertEquals("Claude Opus 5.6 isn’t available on Studio any more. Choose another model, then send again.", stopped(Why.ModelGone(ModelEnd.Unknown, "anthropic", "claude-opus-5-6")))
        assertEquals("This Fonso’s model isn’t available any more. Choose another model, then send again.", stopped(Why.ModelGone(ModelEnd.Unknown, "anthropic", "raw-id")))
    }

    @Test
    fun `a changed spending check asks to send again`() {
        assertEquals(
            "The spending check was for a different key or cost. Send it again to check the current cost.",
            says(State.Stopped(Why.SpendingPlacementChanged, null, 0)),
        )
    }
}
