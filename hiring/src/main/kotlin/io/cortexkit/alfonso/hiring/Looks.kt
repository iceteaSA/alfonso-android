package io.cortexkit.alfonso.hiring

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.features.LooksPage
import io.cortexkit.alfonso.bridge.features.OnHiring
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.LargePicture
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.PictureTile
import io.cortexkit.alfonso.ui.PictureTiles
import io.cortexkit.alfonso.ui.WholePageOver
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.HiringWords
import io.cortexkit.alfonso.words.R

/**
 * How the new Fonso looks, over the form. A tap counts at once, so there's nothing to save, and the way back is only a way back.
 *
 * Which kinds there are comes from the library that draws them, through the core.
 *
 * @param whose whom the form shows, so that the picture of the creature before is never seen beside the new ones.
 */
@Composable
internal fun Looks(page: LooksPage, whose: String, does: (OnHiring) -> Unit) = WholePageOver {
    val back = { does(OnHiring.Looks(false)) }
    BackHandler(onBack = back)
    Page(say(R.string.hire_look), back, say(R.string.page_back)) {
        item("creature") {
            val name = page.kinds.find { it.isChosen }?.let { say(HiringWords.look(it.kind)) } ?: say(R.string.hire_look)
            LargePicture(page.creature.shown(), whose, name)
        }
        item("kinds") {
            PictureTiles(page.kinds.map { PictureTile(it.kind, it.of, it.creature.shown(), say(HiringWords.look(it.kind)), it.isChosen) }) { does(OnHiring.Kind(it)) }
        }
        item("another") { MainButton(say(R.string.hire_another_look), { does(OnHiring.Another) }, look = ButtonLook.Plain) }
    }
}
