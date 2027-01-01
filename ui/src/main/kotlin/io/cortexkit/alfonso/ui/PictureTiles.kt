package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.design.TextLook

/**
 * One of several pictures from which somebody chooses.
 *
 * @property key what the choice is. It stays the same when its picture becomes another one.
 * @property whose whom the picture shows, see [Face].
 */
@Immutable
data class PictureTile(val key: String, val whose: String, val face: FaceOf, val name: Words, val isChosen: Boolean)

/**
 * Pictures with their names, up to four in a row. The chosen one has a dark line around it.
 *
 * When a word of any name is wider than a tile, all tiles get wider and fewer stand in a row, so large letters cut off no name.
 */
@Composable
fun PictureTiles(tiles: List<PictureTile>, onPick: (key: String) -> Unit) = Layout(
    { for (tile in tiles) key(tile.key) { ATile(tile) { onPick(tile.key) } } },
    Modifier.padding(start = 16.dp, end = 16.dp, bottom = 16.dp).fillMaxWidth(),
) { measurables, constraints ->
    val gap = 8.dp.roundToPx()
    val whole = constraints.maxWidth
    val widest = measurables.maxOfOrNull { it.minIntrinsicWidth(Constraints.Infinity) } ?: 0
    fun width(inRow: Int) = (whole - (inRow - 1) * gap) / inRow
    val inRow = (MOST_IN_A_ROW downTo 2).firstOrNull { width(it) >= widest } ?: 1
    val width = width(inRow)
    // All are as high as the highest, so that the pictures of a row stand in one line.
    val height = measurables.maxOfOrNull { it.minIntrinsicHeight(width) } ?: 0
    val placed = measurables.map { it.measure(Constraints.fixed(width, height)) }
    val rows = (placed.size + inRow - 1) / inRow
    layout(whole, (rows * (height + gap) - gap).coerceAtLeast(0)) {
        placed.forEachIndexed { at, one -> one.placeRelative(at % inRow * (width + gap), at / inRow * (height + gap)) }
    }
}

@Composable
private fun ATile(tile: PictureTile, onPick: () -> Unit) {
    val look = LocalLook.current
    val line = if (tile.isChosen) Modifier.cardBack(look).box(look.colors.card, 18.dp, look.colors.ink, 2.dp) else Modifier.cardBack(look)
    Column(
        Modifier.semantics { selected = tile.isChosen }.then(line).pressed(Press.Yes, 18.dp, onPress = onPick).padding(horizontal = 5.dp, vertical = 9.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        // The tile itself is the ground until the picture is there.
        FaceIn(tile.face, Modifier.size(FaceSize.Large.size), tile.whose, isQuiet = false)
        Box(Modifier.weight(1f).padding(top = 4.dp), Alignment.Center) { NameOfTile(tile) }
    }
}

/** The name keeps the room that it needs in bold letters, so nothing moves when another one is chosen. */
@Composable
private fun NameOfTile(tile: PictureTile) = Layout({
    // Of another tile than the chosen one these letters only give their size. They aren't drawn, and nobody may hear the name twice.
    Text(tile.name, TextLook.label, colors.ink, if (tile.isChosen) Modifier else Modifier.clearAndSetSemantics {}, TextAlign.Center)
    if (!tile.isChosen) Text(tile.name, TextLook.toolDetail, colors.soft, align = TextAlign.Center)
}) { measurables, constraints ->
    val bold = measurables.first().measure(constraints)
    val shown = measurables.getOrNull(1)?.measure(constraints.copy(minWidth = 0, minHeight = 0)) ?: bold
    layout(bold.width, bold.height) { shown.placeRelative((bold.width - shown.width) / 2, (bold.height - shown.height) / 2) }
}

/** The chosen one of [PictureTiles], large at the top of their page. TalkBack says its [name]. */
@Composable
fun LargePicture(of: FaceOf, whose: String, name: Words) = Box(Modifier.fillMaxWidth().padding(bottom = 12.dp), Alignment.Center) {
    val says = Modifier.semantics {
        contentDescription = name.said
        role = Role.Image
    }
    FaceIn(of, says.size(FaceSize.Look.size), whose, isQuiet = false)
}

private const val MOST_IN_A_ROW = 4
