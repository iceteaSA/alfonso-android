package io.cortexkit.alfonso.calls

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.CallPage
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OnCall
import io.cortexkit.alfonso.bridge.call.State
import io.cortexkit.alfonso.ui.BarOfCall
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.things.say as sayShared
import io.cortexkit.alfonso.words.CallWords

/**
 * A call in one line above every other page: with whom, for how long, whether the microphone is on, and the button that ends it.
 *
 * A call that is over keeps the line when its page wants something from the person, and then the button takes it away.
 *
 * @param onTap leads to the page of the call.
 */
@Composable
fun SmallCall(page: CallPage, face: FaceOf, computer: ComputerName?, does: (OnCall) -> Unit, onTap: () -> Unit) {
    val state = page.state
    val isOver = state is State.Over
    val words = timed(isSteady = true) { now -> CallWords.bar(page, now) } ?: return
    // Whoever is on another page looks for what concerns the microphone, and not for what the Fonso does.
    val second = when {
        state == State.Connecting -> null
        isOver -> CallWords.cause(page)?.let { sayShared(it.says) } ?: CallWords.why(page, computer)?.let { say(it) }
        page.isOnHold || page.isConnectingAgain -> CallWords.status(page)?.let { say(it) }
        else -> CallWords.mutedNote(page.isMuted)?.let { say(it) }
    }
    // While it connects and on hold nothing goes out, also when the person hasn't muted it.
    val isHeard = state is State.Running && !page.isOnHold && !page.isConnectingAgain && !page.isMuted
    BarOfCall(
        face, page.fonso.text, words, second, isHeard, isOver, onTap,
        say(if (isOver) CallWords.closeLabel() else CallWords.endLabel()), { does(if (isOver) OnCall.Close else OnCall.HangUp) },
    )
}
