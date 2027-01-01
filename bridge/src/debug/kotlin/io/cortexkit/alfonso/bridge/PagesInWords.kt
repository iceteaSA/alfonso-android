package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.approval.NotHere
import io.cortexkit.alfonso.bridge.bytes.Reader
import io.cortexkit.alfonso.bridge.features.FoldersPage
import io.cortexkit.alfonso.bridge.features.HistoryPage
import io.cortexkit.alfonso.bridge.features.Page
import io.cortexkit.alfonso.bridge.verify.Asks
import io.cortexkit.alfonso.bridge.permissions.Asking
import java.lang.reflect.Modifier
import org.json.JSONArray
import org.json.JSONObject

/**
 * The words that the app really has for pages that a test has made by hand. They need a library with the test hooks, see
 * `rust/phone-bytes/src/examples/worded.rs`.
 *
 * @property language the code of the language, such as `de`.
 * @property check how this phone checks the person, as [ApprovalCheck] calls it. Null as long as Android hasn't said it.
 */
class PagesInWords(private val language: String = "en", private val check: ApprovalCheck? = ApprovalCheck.Fingerprint) {
    /** @param fonsos the names that this phone knows, by their ids. */
    fun permissions(
        shown: PermissionsShown, real: Long, steady: Long, asking: Asking? = null, cannotSign: NotHere? = null, fonsos: Map<FonsoId, String> = emptyMap(),
    ): PermissionsFacts {
        val next = made(
            "permissions", "shown" to shown, "real" to real, "steady" to steady, "asking" to asking, "cannotSign" to cannotSign,
            "fonsos" to fonsos.map { (id, name) -> id.text to name },
        )
        return ((next.given as Given.Batch).batch.content as Content.Permissions).facts
    }

    /** Without faces and without reasons. */
    fun history(
        its: io.cortexkit.alfonso.bridge.history.Page, answer: io.cortexkit.alfonso.bridge.history.Answer? = null,
        question: io.cortexkit.alfonso.bridge.history.Question? = null,
    ): HistoryPage = (feature("history", "its" to its, "answer" to answer, "question" to question) as Page.History).historyPage

    /** @param isExplained the test puts the reason for a refused list into the page. */
    fun folders(its: io.cortexkit.alfonso.bridge.folders.Page, on: ComputerName, isStarting: Boolean, isExplained: Boolean = false): FoldersPage =
        (feature("folders", "its" to its, "on" to on, "isStarting" to isStarting, "isExplained" to isExplained) as Page.Folders).foldersPage

    /** Reads the display words beside a recorded verification question, without changing its original summary. */
    fun verify(question: JSONObject, askedBy: String, computer: String, key: String): Asks.Words {
        val down = read(JSONObject(question.toString()).put("page", "verify").put("language", language)
            .put("askedBy", askedBy).put("computer", computer).put("key", key))
        return (down.feature as OfFeature.Page).page.let { (it as Page.Verify).verifyPage.sheet?.asks as Asks.Words }
    }

    private fun feature(page: String, vararg members: Pair<String, Any?>): Page = (read(page, members).feature as OfFeature.Page).page

    private fun made(page: String, vararg members: Pair<String, Any?>): Next = read(page, members).next

    private fun read(page: String, members: Array<out Pair<String, Any?>>): Down {
        val all = JSONObject().put("page", page).put("language", language).put("check", check?.name)
        for ((name, value) in members) all.put(name, written(value))
        return read(all)
    }

    private fun read(all: JSONObject): Down = Reader().next(TestHooks.worded(all.toString().toByteArray()))

    /** The name of its class first, and behind it its members in the order in which they stand there. A word alone is its name. */
    private fun written(value: Any?): Any = when (value) {
        null -> JSONObject.NULL
        is String, is Boolean, is Number -> value
        is Enum<*> -> value.name
        is List<*> -> JSONArray().apply { value.forEach { put(written(it)) } }
        else -> JSONArray().apply {
            put(value.javaClass.simpleName)
            for (field in value.javaClass.declaredFields) {
                if (Modifier.isStatic(field.modifiers) || field.isSynthetic) continue
                field.isAccessible = true
                put(written(field.get(value)))
            }
        }
    }
}
