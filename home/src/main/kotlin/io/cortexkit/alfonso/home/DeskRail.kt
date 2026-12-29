package io.cortexkit.alfonso.home

import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.hoverable
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsHoveredAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.union
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.Quiet
import io.cortexkit.alfonso.bridge.Standing
import io.cortexkit.alfonso.bridge.Unsent
import io.cortexkit.alfonso.ui.Dot
import io.cortexkit.alfonso.ui.Face
import io.cortexkit.alfonso.ui.Number
import io.cortexkit.alfonso.ui.RoundButton
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Stands
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.saidAs
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.HomeWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.fonsoName
import io.cortexkit.alfonso.words.then

/** The dock's rows in the same order, without the dock's swipe-to-select behavior. */
@Composable
fun DeskRail(
    home: Home?, around: Around, showsAll: Boolean, waiting: Long, picks: (FonsoId) -> Unit,
    showsEveryone: () -> Unit, opensBell: () -> Unit, opensWay: (Way) -> Unit,
) {
    val menuButton = menu(home, around, { if (it is ToHome.Menu) opensWay(it.way) }, null, showsAll)
    val rail = lerp(colors.paper, colors.chosen, 0.60f)
    val edges = WindowInsets.systemBars.union(WindowInsets.displayCutout).only(WindowInsetsSides.Vertical)
    Column(
        Modifier.fillMaxSize().background(rail).windowInsetsPadding(edges)
            .padding(top = 4.dp, bottom = 8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        menuButton()
        RoundButton(Sign.Grid, say(R.string.history_all_fonsos), showsEveryone, isSelected = showsAll, isHeading = true)
        val scroll = rememberLazyListState()
        LazyColumn(
            Modifier.weight(1f), scroll, horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(7.dp), contentPadding = PaddingValues(vertical = 6.dp, horizontal = 5.dp),
        ) {
            items(home?.rows.orEmpty(), key = { it.fonso.text }) { row ->
                RailFonso(row, scroll, !showsAll && home?.facts?.chosen == row.fonso) { picks(row.fonso) }
            }
        }
        RoundButton(Sign.Bell, say(R.string.bell_title), opensBell, count = waiting)
        RoundButton(Sign.Gear, say(R.string.menu_settings), { opensWay(Way.Settings) })
    }
}

@Composable
private fun RailFonso(row: HomeRow, scroll: LazyListState, isChosen: Boolean, pick: () -> Unit) {
    val name = say(fonsoName(row.name))
    val stands = timed { now -> HomeWords.standing(row, now).let { it.copy(words = it.words.then(HomeWords.badge(row.badge))) } }
    val interaction = remember { MutableInteractionSource() }
    val isHovered by interaction.collectIsHoveredAsState()
    val ground = when {
        isChosen -> Modifier.background(colors.card, CircleShape).border(2.dp, colors.ink, CircleShape)
        isHovered -> Modifier.background(colors.card, CircleShape)
        else -> Modifier
    }
    Box(
        Modifier.size(52.dp).hoverable(interaction).saidAs(name, stands).semantics { selected = isChosen }
            .clickable(interactionSource = interaction, indication = null, role = Role.Button, onClick = pick),
        contentAlignment = Alignment.Center,
    ) {
        // A border is drawn over what is inside of it, so the ring is a piece of its own, below the number.
        // It also shows the finger and the focus of a keyboard. A round clip around everything would cut the number off.
        Box(Modifier.matchParentSize().then(ground).clip(CircleShape).indication(interaction, LocalIndication.current))
        Box(Modifier.alpha(if (row.quiet == Quiet.Asleep || row.quiet == Quiet.AsleepForRestart) 0.5f else 1f)) { Face(row.face.shown(), whose = row.fonso.text) }
        Box(Modifier.align(Alignment.TopEnd).goesWithFace(scroll, row.fonso.text).clearAndSetSemantics {}) {
            when {
                row.badge.waiting > 0L -> Number(row.badge.waiting, if (row.badge.stopping > 0L) Tone.Brick else Tone.Amber)
                row.standing is Standing.Failed -> Dot(Stands.Wrong)
                row.unsent == Unsent.Stopped -> Dot(Stands.Waits)
            }
        }
    }
}

/** A [Face] in a row. */
private val FACE = 38.dp

/**
 * For the small number that says how much waits at a Fonso, above the middle of its face. At the lower end of the rail it would stay in sight when
 * the face has left. It fades while the second quarter of the face goes, and with less of the face than that it's gone. How far the rail is scrolled
 * is read while drawing, so that scrolling composes nothing.
 */
private fun Modifier.goesWithFace(scroll: LazyListState, key: String) = graphicsLayer {
    val item = scroll.layoutInfo.visibleItemsInfo.find { it.key == key } ?: return@graphicsLayer
    val face = FACE.toPx()
    val seen = scroll.layoutInfo.viewportEndOffset - (item.offset + (item.size - face) / 2)
    alpha = (seen / (face / 4) - 1f).coerceIn(0f, 1f)
}
