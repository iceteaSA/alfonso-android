// Made by rust/phone-mirror from rust/phone-all/src/panel.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.causes.Trouble

/** Opens the panel beside the message field. */
data class OpenPanel(
    /** The Fonso whose chat it is. */
    val fonso: FonsoId,
)

/** The panel, as far as it's about the model. */
data class PanelPage(
    /** Whose it is. */
    val fonso: FonsoId,
    /** Its name, for the sentences that name it. */
    val name: String?,
    /** Its picture. */
    val face: Face,
    /** What the person calls its computer, for the same. */
    val on: ComputerName?,
    /** The line of the model and the list. */
    val its: io.cortexkit.alfonso.bridge.panel.Page,
    /** Why the list is empty or couldn't be read, if the computer has said why. */
    val trouble: Trouble?,
)
