package io.cortexkit.alfonso.permissions

import androidx.compose.runtime.Immutable
import io.cortexkit.alfonso.bridge.LinkedHeading
import io.cortexkit.alfonso.bridge.PermissionWords
import io.cortexkit.alfonso.bridge.permissions.RowKey
import io.cortexkit.alfonso.bridge.sentences.Sentence
import io.cortexkit.alfonso.bridge.permissions.Row as Permission

/**
 * What stands on one card: a permission, and those that end with it.
 *
 * @property heading what stands above [below]. The core says it.
 * @property words what the core says about each of them. One that isn't here has only the words of its computer.
 */
@Immutable
internal data class Together(val row: Permission, val below: List<Permission>, val heading: Sentence?, val words: List<PermissionWords>) {
    fun has(key: RowKey) = row.key == key || below.any { it.key == key }
    fun wordsOf(its: Permission) = words.find { it.row == its.key }
}

/**
 * The cards for these rows. The core puts a permission directly below the one that it ends with and names that one, and nothing else brings two
 * of them together: neither their words nor whose they are.
 */
internal fun together(rows: List<Permission>, words: List<PermissionWords>, headings: List<LinkedHeading>): List<Together> {
    val said = words.associateBy { it.row }
    val cards = ArrayList<Together>(rows.size)
    var at = 0
    while (at < rows.size) {
        val row = rows[at++]
        val from = at
        while (at < rows.size && rows[at].parent == row.key) at++
        val below = if (at == from) emptyList() else rows.subList(from, at).toList()
        cards += Together(row, below, if (below.isEmpty()) null else headings.find { it.parent == row.key }?.heading, (listOf(row) + below).mapNotNull { said[it.key] })
    }
    return cards
}
