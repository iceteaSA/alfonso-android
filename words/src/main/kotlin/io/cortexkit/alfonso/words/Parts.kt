package io.cortexkit.alfonso.words

/** A label with things below it that stand there as they are: addresses, folders, programs. They are never shortened. */
data class Labelled(val label: Sentence, val things: List<String>)

/** The name of a part of CortexKit, by the id that the computers use for it. Null for an id that this version doesn't know. */
private fun partOf(id: String): Int? = when (id) {
    "aft" -> R.string.part_of_aft
    "astrocyte" -> R.string.part_of_astrocyte
    "basal" -> R.string.part_of_basal
    "broca" -> R.string.part_of_broca
    "callosum" -> R.string.part_of_callosum
    "cerebellum" -> R.string.part_of_cerebellum
    "cingulate" -> R.string.part_of_cingulate
    "ckbus" -> R.string.part_of_ckbus
    "claustrum" -> R.string.part_of_claustrum
    "colliculus" -> R.string.part_of_colliculus
    "daemon", "subc" -> R.string.part_of_core
    "engram" -> R.string.part_of_engram
    "entorhinal" -> R.string.part_of_entorhinal
    "fusiform" -> R.string.part_of_fusiform
    "inspect" -> R.string.part_of_inspect
    "insula" -> R.string.part_of_insula
    "magic-context" -> R.string.part_of_magic_context
    "motor" -> R.string.part_of_motor
    "nats-hub" -> R.string.part_of_nats_hub
    "nats-server" -> R.string.part_of_nats_server
    "occipital" -> R.string.part_of_occipital
    "plexus" -> R.string.part_of_plexus
    // Older computers call the same part by the other two.
    "prefrontal", "prefrontal-core", "reserved:prefrontal-core" -> R.string.part_of_prefrontal
    "striatum" -> R.string.part_of_striatum
    "subc-mcp" -> R.string.part_of_mcp
    "synapse" -> R.string.part_of_synapse
    "thalamus" -> R.string.part_of_thalamus
    "wernicke" -> R.string.part_of_wernicke
    else -> null
}

internal fun knownPart(id: String): Filling? = partOf(id)?.let { words(it) }

/**
 * A part of CortexKit in a sentence. One that this version doesn't know has a name, too: "Unnamed service".
 *
 * @param name what its computer calls it. An id in its place isn't a name.
 */
internal fun part(id: String, name: String? = null): Filling = knownPart(id) ?: calledService(name.takeIf { it != id })

/** The name of a part of CortexKit as it stands by itself, as above the settings that belong to it. */
fun partName(id: String): Sentence = say(R.string.name_alone, part(id))

/**
 * "0:14" on the steady clock and the moment its seconds digit changes next. `changesAt` is only given when it is after
 * `steady` and the text really changes there, so a clock far outside anything showable simply has no `changesAt`.
 */
internal fun mmssTimer(since: Long, steady: Long): Pair<String, Long?> {
    fun clockText(at: Long): String {
        val seconds = between(since, at) / SECOND
        return "${seconds / 60}:${(seconds % 60).toString().padStart(2, '0')}"
    }
    val text = clockText(steady)
    val candidate = plus(since, (between(since, steady) / SECOND) * SECOND)?.let { plus(it, SECOND) }
    val changes = candidate != null && candidate > steady &&
        clockText(candidate - 1) == text && clockText(candidate) != text
    return text to (if (changes) candidate else null)
}
