package io.cortexkit.alfonso.ui.things

import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.permissions.HolderRow
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Named
import io.cortexkit.alfonso.words.applicationSentence

/**
 * The Fonso that may do something without asking, alone or with its workers. Null for every other holder: those have no face.
 *
 * @param name how the core calls it.
 * @param face null for one whose picture this phone doesn't have.
 */
fun HolderRow.named(name: Sentence, face: Face?): Named.Fonso? = when (key) {
    is HolderKey.Fonso, is HolderKey.FonsoAndWorkers -> Named.Fonso(name.applicationSentence(), face?.shown() ?: FaceOf(null), if (needsId) key.id else null)
    HolderKey.AnyFonso, is HolderKey.Project, HolderKey.Modules, is HolderKey.Installed, HolderKey.Programs, HolderKey.Flows, HolderKey.Yours, HolderKey.Others -> null
}

/** What tells a holder from another one of the same name: its id, or the folder of a project. Null for a group. Shown where the core says `needsId`. */
val HolderKey.id: String? get() = when (this) {
    is HolderKey.Fonso -> fonso.text
    is HolderKey.FonsoAndWorkers -> fonso.text
    is HolderKey.Project -> folder
    is HolderKey.Installed -> text
    HolderKey.AnyFonso, HolderKey.Modules, HolderKey.Programs, HolderKey.Flows, HolderKey.Yours, HolderKey.Others -> null
}
