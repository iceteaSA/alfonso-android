package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.chat.Admission
import io.cortexkit.alfonso.bridge.chat.AdmissionPage
import io.cortexkit.alfonso.ui.ChatFieldCard
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R

/** The whole chat is on hold, not just its last message. */
@Composable
fun AdmissionNote(note: Admission, open: (AdmissionPage) -> Unit) = when (note) {
    is Admission.Status -> {
        val label = if (note.temporary) R.string.standing_no_messages_yet else R.string.standing_no_messages
        ChatFieldCard(say(label), null, null) {}
    }
    is Admission.Explained -> {
        val title = when (note.opens) {
            is AdmissionPage.Folders -> say(R.string.chat_folder_approvals)
            AdmissionPage.Computers -> say(R.string.menu_computers)
            null -> null
        }
        ChatFieldCard(say(note.says), say(note.help), title) { note.opens?.let(open) }
    }
}
