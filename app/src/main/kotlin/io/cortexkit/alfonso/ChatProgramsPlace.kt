package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.ChatPage
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.chat.Row
import io.cortexkit.alfonso.bridge.chat.Says
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnPrograms
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.RefusedMessage
import io.cortexkit.alfonso.bridge.programs.CardId
import io.cortexkit.alfonso.bridge.programs.Shown
import io.cortexkit.alfonso.chat.ChatPrograms
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

internal data class ProgramRefusal(val message: RefusedMessage, val since: Long?)

internal fun List<Row>.programRefusals(): List<ProgramRefusal> = mapNotNull { row ->
    val message = (row.says as? Says.Own)?.own ?: return@mapNotNull null
    val card = message.programCard ?: return@mapNotNull null
    ProgramRefusal(RefusedMessage(CardId(message.id.text), card.computer, card.program, card.harness, card.isBroken), card.since)
}

/** Remembers which refusal belongs to this Programs opening, even while the chat is covered. */
internal class ProgramRefusals(seed: List<RefusedMessage>) {
    private var sent = seed.associate { it.card to ProgramRefusal(it, null) }

    fun updates(refused: List<ProgramRefusal>): List<OnPrograms> {
        val next = refused.associateBy { it.message.card }
        return buildList {
            for (id in sent.keys) if (id !in next) add(OnPrograms.CardGone(id))
            for ((id, item) in next) {
                val last = sent[id]
                if (last == null || last.message != item.message || last.since != null && last.since != item.since) add(OnPrograms.Refused(item.message))
            }
            sent = next
        }
    }
}

internal class ProgramCardSight {
    private var cards by mutableStateOf(emptySet<CardId>())

    fun sees(card: CardId, seen: Boolean) { cards = if (seen) cards + card else cards - card }

    fun list(isCovered: Boolean): List<Shown> = if (isCovered) emptyList() else cards.map { Shown.Card(it) }
}

@Composable
internal fun ChatProgramsPlace(
    fonso: FonsoId, chat: ChatPage?, core: Core, open: OpenPages, navigator: Navigator, at: Destination.FoundInChat? = null,
    content: @Composable (ChatPrograms?) -> Unit,
) {
    val its = remember(fonso) { programsOfChat(fonso) }
    val opening = open.openingOf(its)
    val where by navigator.where.collectAsStateWithLifecycle()
    val top = where.above.lastOrNull()
    AtFeature(core, open, its, core.pages.programs) { page, does ->
        val programs = if (page == null || page.opening != opening || page.isOver) null else {
            val refused = remember(opening) { open.keptWith(its) {
                ProgramRefusals((open.formOf(its) as? Open.Programs)?.openPrograms?.refused.orEmpty())
            } as? ProgramRefusals }
            val rows = chat?.rows
            LaunchedEffect(page.number, rows, refused) {
                if (refused == null || rows == null) return@LaunchedEffect
                val now = withContext(Dispatchers.Default) { rows.programRefusals() }
                refused.updates(now).forEach { core.tellsPrograms(page.opening, it) }
            }
            val sight = remember(opening) { ProgramCardSight() }
            // Only one of the chat and its search result owns visibility, including during their transitions.
            val ownsSight = if (at == null) top !is Destination.FoundInChat else top == at
            if (ownsSight) {
                val visible = sight.list((at == null && top != null) || where.sheet != null || where.program != null)
                LaunchedEffect(page.number, visible) { core.tellsPrograms(page.opening, OnPrograms.InSight(visible)) }
                DisposableEffect(opening) { onDispose { core.tellsPrograms(page.opening, OnPrograms.InSight(emptyList())) } }
            }
            val cards = remember(sight, does, navigator) {
                ChatPrograms(page.page, sight::sees, { does(Input.Programs(OnPrograms.LookAgain)) }, { computer, program ->
                    navigator.openProgram(ProgramPlace(computer, program))
                })
            }
            SideEffect { cards.shows(page.page) }
            cards
        }
        content(programs)
    }
}
