package io.cortexkit.alfonso.keys

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.keyedit.Blocked
import io.cortexkit.alfonso.bridge.keyedit.Button
import io.cortexkit.alfonso.bridge.keyedit.Kind
import io.cortexkit.alfonso.bridge.keyedit.Labels
import io.cortexkit.alfonso.bridge.keyedit.Page
import io.cortexkit.alfonso.bridge.keyedit.Said
import io.cortexkit.alfonso.bridge.secrets.At
import io.cortexkit.alfonso.bridge.secrets.Card
import io.cortexkit.alfonso.bridge.secrets.Delete
import io.cortexkit.alfonso.bridge.secrets.Destination
import io.cortexkit.alfonso.bridge.secrets.EditButton
import io.cortexkit.alfonso.bridge.secrets.EditPage
import io.cortexkit.alfonso.bridge.secrets.KeepOffer
import io.cortexkit.alfonso.bridge.secrets.Keeping
import io.cortexkit.alfonso.bridge.secrets.Place
import io.cortexkit.alfonso.bridge.secrets.Row
import io.cortexkit.alfonso.bridge.secrets.SecretKind
import io.cortexkit.alfonso.bridge.secrets.Used
import io.cortexkit.alfonso.bridge.secrets.WebsiteField
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Of
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence

// The page of a saved key as the core gives it, with invented names. The sentences are copied from the crate `key-edit`, which has them for all apps.

/** A finished sentence, as the core sends them. What stands between two bars in [text] is somebody's name. */
internal fun shared(text: String) = Sentence(Language.English, text.split('|').mapIndexedNotNull { at, part ->
    if (part.isEmpty()) null else if (at % 2 == 0) Piece.Words(part) else Piece.Name(part, Of.Other, null)
})

private val labels = Labels(
    shared("Edit…"), shared("Websites"), shared("Key"), shared("Add a website…"), shared("Remove"), shared("Cancel"), shared("Save websites"), shared("Replace…"),
    shared("Replace key"), shared("Saved"), shared("It’s never shown."), shared("Saved websites now"),
)

internal fun button(blocked: Blocked? = null, lastTry: Said = Said.None, vararg lines: String, why: String? = null) =
    Button(blocked, blocked == Blocked.UnderWay, lastTry, why?.let(::shared), lines.map(::shared))

internal val ASKS = shared("Fonsos ask before they use the key on a new website.")
internal val STOPS = shared("Fonsos can’t use the key there any more. Other computers stop when they receive this change.")
internal const val UNCLEAR = "It isn’t clear whether this was saved. Check it before you try again."
internal const val CHANGED = "This key was changed. Check it before you save."

/** The page of a key with these websites, on which nothing was typed. */
internal fun editing(vararg websites: String, name: String = "deploy-key", kind: Kind = Kind.ApiKey): EditPage {
    val isLogin = kind == Kind.Login
    val page = Page(
        kind = kind, title = shared("Edit |$name|"), labels = labels, offerEdit = true, offerReplace = true, websites = emptyList(), canAdd = true, canRemove = websites.size > 1,
        canType = true, currentWebsites = null, websiteHints = emptyList(), saveWebsites = button(Blocked.NothingChanged), replaceOpen = false,
        newValue = shared(if (isLogin) "New password" else "New key"), replaceTitle = shared((if (isLogin) "New password for |" else "New key for |") + "$name|"),
        replacementGoes = shared("It takes the place of the old one on all your computers."), replacementKeeps = shared("3 permissions and 1 automation stay and use the new key."),
        keyProblem = null, replaceKey = button(Blocked.NotOpen), awaits = null, behind = null, coverage = emptyList(), missing = null, closed = false,
    )
    return EditPage(seenEdit(), atHome, websites.mapIndexed { at, website -> field(at + 1L, website) }, isFilled = false, hasTyped = false, page = page)
}

internal fun field(id: Long, text: String, problem: String? = null) = WebsiteField(fieldId(id), text, problem?.let(::shared))

/** Two websites were changed: one is new, and one is gone. */
internal val changed = editing("api.example.com", "reports.example.com/v2").let {
    it.copy(hasTyped = true, page = it.page.copy(websiteHints = listOf(ASKS, STOPS), saveWebsites = button()))
}

/** The same page with the sheet for a new key. */
internal fun EditPage.replacing(isFilled: Boolean = true, replace: Button = if (isFilled) button() else button(Blocked.NothingChanged)) =
    copy(isFilled = isFilled, hasTyped = hasTyped || isFilled, page = page.copy(replaceOpen = true, offerReplace = false, saveWebsites = button(Blocked.NotOpen), replaceKey = replace))

internal val edit = EditButton(shared("Edit…"), true, null)

private fun key(name: String, vararg to: Destination, here: List<Row>, delete: Delete = Delete.Offered) = Card(
    cardKey(name), SecretKind.Key, Used.Key(to.asList(), Place.Bearer), null, null, false, false, emptyList(), here, emptyList(), 0, emptyList(), edit,
    Keeping(KeepOffer.KeepOn(At(studio.key, "Studio")), Allowed.Yes, null), delete,
)

internal val deployKey = key("deploy-key", Destination("api.example.com", null, null), Destination("old.example.com", null, null), here = listOf(may("moss")))
internal val buildKey = key("build-key", Destination("ci.example.com", null, null), here = listOf(may("tally")))
internal val studioLogin = townLogin.copy(key = cardKey("studio-login"), used = Used.Login(listOf("https://shop.example.com")), edit = edit, here = listOf(may("juniper")))
