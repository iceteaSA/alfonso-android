// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/folders.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** Words and parts to draw in place of the ordinary folder buttons. */
data class FolderWords(
    /** The title above the path. */
    val title: Sentence,
    /** From the start of the path down to the narrowest folder. */
    val parts: List<FolderPart>,
    /** What a yes for the chosen folder covers. */
    val covers: Sentence,
    /** The confirmation button's label. */
    val button: Sentence,
    /** The ordinary option id for the confirmation button. Take readiness and hints from that option. */
    val option: String,
)

/** One part of the path shown in the folder group. */
data class FolderPart(
    /** The name to draw, whole, with all its spaces. */
    val name: String,
    /** The absolute folder as filed, including any characters that are not drawn in `name`. */
    val folder: String,
    /** The option id, if this folder can be selected. */
    val option: String?,
    /** This is the chosen folder. */
    val isChosen: Boolean,
    /** This part lies on the path through the chosen folder, including that folder itself. */
    val isOnPath: Boolean,
)
