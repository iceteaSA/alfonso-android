package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.bytes.Reader
import org.json.JSONArray
import org.json.JSONObject

/**
 * The page that the real rules make of a recorded card, for the tests of the screens. It needs a library with the test hooks.
 *
 * @param card the card as JSON.
 * @param vault the vault of the computer that it comes from.
 * @param real the time of day at which it's read, and [steady] the same moment on the clock that nobody can set.
 * @param length the duration choice id to replay after the switches, without answering the card.
 * @param folderChoice whether this reading is for a client that declares folder choice.
 * @param folder the folder option id to select before drawing, without answering the card.
 * @param language the language of the picture run, unless the caller is drawing for a particular phone locale.
 * @param keyWaiting whether the computer still needs to accept approvals from this phone.
 * @return null when it isn't a card.
 */
fun pageOfRecordedCard(
    card: String, vault: String, real: Long, steady: Long, picks: List<Triple<String, String, Boolean>> = emptyList(), length: String? = null,
    folderChoice: Boolean = false, folder: String? = null, language: String = System.getProperty("alfonso.language").orEmpty(), keyWaiting: Boolean = false,
): ApprovalPage? {
    val replay = JSONArray()
    for ((section, thing, on) in picks) replay.put(JSONArray().put(section).put(thing).put(on))
    val actions = JSONArray().put(replay).put(length ?: JSONObject.NULL).put(folderChoice).put(folder ?: JSONObject.NULL).put(keyWaiting)
    val bytes = TestHooks.card(card.toByteArray(), vault.toByteArray(), real, steady, actions.toString().toByteArray(), language.toByteArray())
    if (bytes.isEmpty()) return null
    val batch = (Reader().next(bytes).next.given as Given.Batch).batch
    return approvalPageAfter(null, Made(0, batch, null), batch.content as Content.Approval)
}
