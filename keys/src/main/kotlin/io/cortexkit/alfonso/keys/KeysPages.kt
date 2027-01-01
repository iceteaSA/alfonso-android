package io.cortexkit.alfonso.keys

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.KeysReminder
import io.cortexkit.alfonso.bridge.features.OnSecrets
import io.cortexkit.alfonso.bridge.features.OnSignIns
import io.cortexkit.alfonso.bridge.features.SecretsPage
import io.cortexkit.alfonso.bridge.features.SignInsAt
import io.cortexkit.alfonso.bridge.features.SignInsPage
import io.cortexkit.alfonso.ui.PageStack
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.words.Means

/** Where the pages of the sign-ins and keys lead. */
sealed interface ToKeys {
    data object Back : ToKeys

    /** The other one of the two lists. */
    data class List(val isSecrets: Boolean) : ToKeys

    /** One step further into the sign-ins: one of them, or a permission to use it. */
    data class Further(val at: SignInsAt) : ToKeys

    /** The services that the Fonsos can use. */
    data object Connections : ToKeys

    /** A page of the provider, in the browser. */
    data class Web(val address: String) : ToKeys

    /** The command to allow this phone to use a vault. */
    data class Copy(val text: String) : ToKeys

    /** @property id the flow that may use a secret. */
    data class Flow(val id: String) : ToKeys
}

/**
 * The sign-ins and keys with everything that lies over their list, and the secrets beside them.
 *
 * The core makes one page of the sign-ins, for the place where the person is. Which places lie below it is only known here, because the way back
 * from a sign-in leads through the page of its computers when the person has come that way.
 *
 * @param number the page's number. With another one the core has begun anew, at the list.
 * @param seeks the page was opened for this one, which the core has to find first. Null when it was opened at the list.
 * @param reminders and [opensToChange] see [SignInsScreen].
 * @param secrets null until the core has said something about them. It's asked for with [ToKeys.List].
 */
@Composable
fun KeysPages(
    signIns: SignInsPage?, number: Long?, secrets: SecretsPage?, isSecrets: Boolean, means: Means?, does: (OnSignIns) -> Unit, doesSecrets: (OnSecrets) -> Unit,
    seeks: SignInsAt.Credential?, programs: SignInPrograms? = null, reminders: List<KeysReminder> = emptyList(), opensToChange: (Long) -> Unit = {}, goes: (ToKeys) -> Unit,
) {
    val way = remember(seeks) { Way(signIns?.at, seeks) }
    way.shows(signIns)
    val top = way.places.last()
    // Whoever has the secrets in front keeps the way back to them until the page is closed.
    val offersSecrets = rememberOffers().has(AppPart.Secrets)
    val wasAtSecrets = remember { booleanArrayOf(false) }
    if (isSecrets) wasAtSecrets[0] = true
    val place = way.standsFor(top)
    // While the core still looks, it says itself where it goes, and must not be asked again.
    LaunchedEffect(number, place) { if (signIns != null && place != null && signIns.at != place) does(OnSignIns.Goes(place)) }
    val leads = remember(way, goes) {
        { to: ToKeys ->
            when (to) {
                ToKeys.Back -> if (!way.goesBack()) goes(to)
                is ToKeys.Further -> way.goes(to.at)
                is ToKeys.List, ToKeys.Connections, is ToKeys.Web, is ToKeys.Flow, is ToKeys.Copy -> goes(to)
            }
        }
    }
    PageStack(way.places, SignInsAt::toString, { way.goesBack() }) { which ->
        val at = way.standsFor(which)
        val page = at?.let(way::on)
        when (at) {
            // It's being looked for.
            null -> SignInScreen(null, does, leads)
            SignInsAt.List -> if (isSecrets) SecretsScreen(secrets, means, doesSecrets, leads) else SignInsScreen(
                page, does, leads, hasSecrets = offersSecrets || wasAtSecrets[0] || !page?.vaultHolds.isNullOrEmpty(),
                programs = programs.takeIf { which == top }, reminders = reminders, opensToChange = opensToChange,
            )
            is SignInsAt.Computers -> ComputersScreen(page, leads)
            is SignInsAt.One -> SignInScreen(page, does, leads)
            is SignInsAt.Access -> AccessScreen(page, does, leads)
            // The core never says that it's here: it goes to what it has found, or to the list.
            is SignInsAt.Credential, is SignInsAt.Provider -> Unit
        }
        if (which == top && page != null && page.at == at) page.sheet?.let { ChoosingSheet(it, page.one, does) }
    }
}

/**
 * The places that lie over each other, and what stood on each while another one covers it or it moves away.
 *
 * @param at where the person is already: Android has made the activity anew, and the core has gone on.
 * @param seeks the lowest place in the way, when the page was opened for one sign-in. What the core finds for it stands in its place.
 */
@Stable
private class Way(at: SignInsAt?, private val seeks: SignInsAt.Credential?) {
    var places by mutableStateOf(
        if (seeks != null) listOf(seeks) else listOfNotNull(SignInsAt.List, (at as? SignInsAt.Access)?.let { SignInsAt.One(it.place) }, at?.takeIf { it != SignInsAt.List }),
    )
        private set

    /** Null while the core is looking. */
    private var found by mutableStateOf<SignInsAt?>(null)
    private var now: SignInsPage? = null
    private val last = HashMap<SignInsAt, SignInsPage>()

    fun shows(page: SignInsPage?) {
        now = page
        if (page == null) return
        last[page.at] = page
        // It stays at its list as long as it reads those of the computers. When it's still there afterwards, there's no such sign-in.
        if (seeks != null && found == null && (page.at != SignInsAt.List || !page.list.isReading)) found = page.at
    }

    /** Where this place really is. Null for one that isn't found yet. */
    fun standsFor(at: SignInsAt): SignInsAt? = if (at == seeks) found else at

    fun on(at: SignInsAt): SignInsPage? {
        val newest = now
        // The list is on every page, and that of a sign-in on those of its permissions.
        val isOn = newest != null && (at == SignInsAt.List || at is SignInsAt.One && (newest.at as? SignInsAt.Access)?.place == at.place)
        return if (isOn) newest else last[at]
    }

    fun goes(at: SignInsAt) {
        // Another visit, so what stood there before is too old to be seen again.
        last -= at
        val place = places.indexOfFirst { standsFor(it) == at }
        places = if (place >= 0) places.take(place + 1) else places + at
    }

    fun goesBack(): Boolean {
        if (places.size == 1) return false
        places = places.dropLast(1)
        return true
    }
}
