// Made by rust/phone-mirror from alfonso-rules/crates/package-words/src/project.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.packagewords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The page of one project on one computer. */
data class ProjectSays(
    /** The project's name. */
    val title: Line,
    /** That the computer doesn't have it any more. Then nothing else counts. */
    val gone: Sentence?,
    /** Its kind. */
    val kind: KindSays,
    /** Its memory pack. */
    val pack: PackSays,
    /** The words of the link beside something that can be changed. */
    val change: Sentence,
    /** That it can only be changed at the computer. */
    val onlyThere: Sentence?,
    /** The button that undoes the last change. It asks first. */
    val back: Sentence?,
    /** What a change whose sheet is closed needs, and the button that opens it. */
    val status: Pair<Sentence, Sentence>?,
    /** The heading over the folders, and what has to be said about them. */
    val folders: Pair<Sentence, Sentence?>,
    /** The heading over the Fonsos, and what has to be said about them. */
    val fonsos: Pair<Sentence, Sentence?>,
)

/** The kind of a project. */
data class KindSays(
    /** The label. */
    val label: Sentence,
    /** What it is, or what stands in its place. */
    val value: Line,
    /** That it may be another one by now. */
    val note: Sentence?,
)

/** The memory pack of a project. */
data class PackSays(
    /** The label. */
    val label: Sentence,
    /** What it's called, or what stands in its place. */
    val value: Line,
    /** Who has published it. */
    val by: By?,
    /** Its version, why it's this one, and what is wrong with it. */
    val notes: List<Sentence>,
)

/** The list of the kinds or of the memory packs. */
data class ListSays(
    /** The heading. */
    val title: Sentence,
    /** That a tap changes nothing yet. */
    val note: Sentence,
    /** Each line of the list, in its order. */
    val choices: List<ChoiceSays>,
    /** The button that closes it. */
    val cancel: Sentence,
)

/** One line of a list to choose from. */
data class ChoiceSays(
    /** What it's called. */
    val title: Line,
    /** The exact name of a memory pack. */
    val name: Line?,
    /** Who has published a memory pack. */
    val by: By?,
    /** What a kind is about. */
    val summary: Line?,
    /** Its version, what it means, and that it's the one in use. */
    val notes: List<Sentence>,
)

/** The sheet of a change: what it means, the yes, and what became of it. */
data class SheetSays(
    /** What the person has chosen. */
    val title: Sentence,
    /** The memory pack that looks after the project afterwards. */
    val pack: PackSays?,
    /** Its exact name. */
    val name: Line?,
    /** What the change means for the memories, one sentence for each thing. */
    val meaning: List<Sentence>,
    /** How far it is, or how it has ended. */
    val state: Sentence?,
    /** Something is under way. */
    val isBusy: Boolean,
    /** The yes. The computer asks afterwards who is there, so the button doesn't name a way of this device. */
    val yes: Sentence?,
    /** The button that asks the computer once more. */
    val check: Sentence?,
    /** The button that closes the sheet. */
    val close: Sentence,
)
