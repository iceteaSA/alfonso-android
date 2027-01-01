package io.cortexkit.alfonso.approvals

import android.icu.lang.UCharacter
import android.icu.lang.UProperty
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.approvalwords.LeftOut
import io.cortexkit.alfonso.ui.CodeBox
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.applicationSentence

/** What an answer covers although no text of the card says it. Its heading comes with it, and without one there would only be bare paths. */
internal fun PageScope.leftOut(left: LeftOut) {
    if (left.command == null && left.paths.isEmpty() && left.pattern == null) return
    left.heading?.let { section(say(it.applicationSentence())) }
    item("what a yes allows") {
        RowsCard {
            left.command?.let { command ->
                val shown = remember(command) { cardRaw(command, multiline = true) }
                Box(Modifier.padding(horizontal = 16.dp, vertical = 10.dp)) { CodeBox(shown, isWhole = true) }
            }
            val paths = remember(left) { (left.paths + listOfNotNull(left.pattern)).map { exact(cardRaw(it)) } }
            if (paths.isNotEmpty()) Column(Modifier.padding(horizontal = 16.dp, vertical = 8.dp)) {
                for (path in paths) Fact(Sign.Folder, path)
            }
        }
    }
}

/** These values are not sentences: keep their spelling and mark invisible characters rather than silently dropping them. */
internal fun cardRaw(value: String, multiline: Boolean = false): String = buildString(value.length) {
    value.codePoints().forEach { sign ->
        when {
            multiline && (sign == '\n'.code || sign == '\t'.code) -> appendCodePoint(sign)
            Character.isISOControl(sign) || sign == 0x2028 || sign == 0x2029 || Character.getType(sign) == Character.FORMAT.toInt() ||
                UCharacter.hasBinaryProperty(sign, UProperty.DEFAULT_IGNORABLE_CODE_POINT) -> append('�')
            else -> appendCodePoint(sign)
        }
    }
}
