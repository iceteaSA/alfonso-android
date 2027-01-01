package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.OnRemoval
import io.cortexkit.alfonso.bridge.features.ConnectionsAt
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnPrograms
import io.cortexkit.alfonso.flows.allFlows
import io.cortexkit.alfonso.keys.KeysPages
import io.cortexkit.alfonso.keys.SignInPrograms
import io.cortexkit.alfonso.keys.ToKeys
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R

/** The sign-ins, the keys and the secrets. */
@Composable
internal fun KeysPlace(page: Destination.SignIns, core: Core, navigator: Navigator, open: OpenPages, says: AndroidSays, facts: AppFacts?, isTop: Boolean) {
    val activity = LocalActivity.current
    var isCopied by remember { mutableStateOf(false) }
    AtFeature(core, open, signInsOf(page), core.pages.signIns) { its, does ->
        AtFeature(core, open, secrets, core.pages.secrets) { theirs, doesSecrets ->
            AtFeature(core, open, programsOfSignIns, core.pages.programs) { state, _ ->
                val opening = open.openingOf(programsOfSignIns)
                val programs = remember(state, core, navigator, isTop, opening) { state?.takeIf { isTop && it.opening == opening && !it.isOver }?.let {
                    SignInPrograms(it.page, { list -> core.tellsPrograms(it.opening, OnPrograms.InSight(list)) }, { computer, program ->
                        navigator.openProgram(ProgramPlace(computer, program))
                    })
                } }
                KeysPages(
                    its?.page, its?.number, theirs?.page, page.isSecrets, says.means, { does(Input.SignIns(it)) }, { doesSecrets(Input.Secrets(it)) }, page.seeks, programs,
                    facts?.removal?.reminders.orEmpty(), { core.removing(OnRemoval.List(it)) },
                ) { to ->
                    when (to) {
                        ToKeys.Back -> navigator.back()
                        is ToKeys.List -> navigator.turnsInto(page.copy(isSecrets = to.isSecrets, hasLooked = page.hasLooked || to.isSecrets))
                        is ToKeys.Web -> (activity?.application as? AlfonsoApplication)?.let { it.exchange.follow(it, to.address) }
                        is ToKeys.Copy -> isCopied = activity?.copies(to.text) == true
                        // To all of them: the core opens a single flow only from its list, and a secret names nothing but the flow's id.
                        is ToKeys.Flow -> navigator.open(Destination.Flows(allFlows))
                        ToKeys.Connections -> navigator.open(Destination.Connections(ConnectionsAt.List))
                        // KeysPages goes there itself.
                        is ToKeys.Further -> Unit
                    }
                }
            }
        }
    }
    if (isCopied) Said(say(R.string.copied)) { isCopied = false }
}
