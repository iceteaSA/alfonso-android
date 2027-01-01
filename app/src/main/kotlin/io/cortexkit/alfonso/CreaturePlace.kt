package io.cortexkit.alfonso

import androidx.activity.compose.LocalActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.commands.OpensKind
import io.cortexkit.alfonso.bridge.documents.Opening
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.documents.Within
import io.cortexkit.alfonso.bridge.features.ContextShown
import io.cortexkit.alfonso.bridge.features.ContextView
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenContext
import io.cortexkit.alfonso.bridge.features.OpenPanel
import io.cortexkit.alfonso.bridge.features.OpenSetup
import io.cortexkit.alfonso.bridge.features.PanelPage
import io.cortexkit.alfonso.bridge.panel.Line
import io.cortexkit.alfonso.bridge.panel.OnPanel
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.ProgramPlace
import io.cortexkit.alfonso.navigation.Sheet
import io.cortexkit.alfonso.ui.Covered
import io.cortexkit.alfonso.writing.CreaturePage
import io.cortexkit.alfonso.writing.OnCreature
import io.cortexkit.alfonso.writing.ToWriting
import io.cortexkit.alfonso.writing.WithMessageBar
import io.cortexkit.alfonso.writing.Written

// The message bar below the chat with a Fonso, and the panel of its creature.

/** Says whether a plan waits. Only at [Place.Panel] does the core read that while another page of the panel, that of the model, is the one on top. */
private fun planOf(fonso: FonsoId) = Needs.OfFeature("plan of ${fonso.text} in its panel", Open.Setup(OpenSetup(fonso, Place.Panel, zoneNow())))
private fun fillsOf(fonso: FonsoId) = Needs.OfFeature("context of ${fonso.text} in its panel", Open.Context(OpenContext(fonso, ContextView.Panel)))
private fun modelOf(fonso: FonsoId) = Needs.OfFeature("model of ${fonso.text}", Open.Panel(OpenPanel(fonso)))

/** The panel is made of three pages of the core. That of the model is the one on top. */
internal fun panelOf(fonso: FonsoId): List<Needs> = listOf(planOf(fonso), fillsOf(fonso), modelOf(fonso))

/**
 * The chat with a Fonso above its message bar.
 *
 * @param written without the panel, which this adds.
 * @param page the chat.
 */
@Composable
internal fun WithBarOf(
    fonso: FonsoId, written: Written, core: Core, navigator: Navigator, open: OpenPages, note: (@Composable () -> Unit)? = null,
    onCursor: (Boolean) -> Unit = {}, page: @Composable (Covered) -> Unit,
) {
    val app = (LocalActivity.current ?: return).application as AlfonsoApplication
    val where by navigator.where.collectAsStateWithLifecycle()
    AtFeature(core, open, remember(fonso) { planOf(fonso) }, core.pages.setup) { plan, _ ->
        AtFeature(core, open, remember(fonso) { fillsOf(fonso) }, core.pages.context) { fills, _ ->
            AtFeature(core, open, remember(fonso) { modelOf(fonso) }, core.pages.panel) { model, tells ->
                val creature = CreaturePage(
                    where.sheet == Sheet.Creature, model?.page?.takeIf { it.fonso == fonso }, plan?.page?.its?.setup?.plan, (fills?.page?.shown as? ContextShown.Panel)?.panelFills,
                )
                OpensModels(app.screens.chats, fonso, isOpen = where.sheet == Sheet.Creature, creature.model) { tells(Input.Panel(OnPanel.OpensList)) }
                WithMessageBar(
                    core, app.screens.writings, app.exchange, written.copy(creature = creature),
                    goes = {
                        when (it) {
                            is ToWriting.Approval -> (it.computer ?: written.computer)?.let { computer -> navigator.open(Destination.Approval(computer, ApprovalId(it.id))) }
                            is ToWriting.Made -> when (it.what.kind) {
                                OpensKind.Question -> navigator.open(Destination.Question(QuestionId(it.what.id), written.computer))
                                OpensKind.Artifact -> written.computer?.let { computer ->
                                    val made = Opening(Source.Artifact(computer, it.what.id), name = null, mime = null, line = null, Within.Elsewhere, artifactIsPage = null)
                                    navigator.open(Destination.Document(OpenDocument.Named(made)))
                                }
                            }
                        }
                    },
                    onCreature = {
                        when (it) {
                            OnCreature.Opens -> navigator.open(Sheet.Creature)
                            OnCreature.Closes -> navigator.closeSheet()
                            is OnCreature.WithModel -> tells(Input.Panel(it.what))
                            OnCreature.GoesToPlan -> navigator.open(Destination.Behind(fonso, Place.Setup))
                            OnCreature.GoesToContext -> navigator.open(Destination.Behind(fonso, Place.Context))
                            is OnCreature.OpensProgram -> navigator.openProgram(ProgramPlace(it.computer, it.program))
                        }
                    },
                    note = note,
                    onCursor = onCursor,
                    troubleActions = rememberCauseActions(navigator),
                    page = page,
                )
            }
        }
    }
}

/** "Choose a model…" below a message leads into the list of the panel. The core takes the way there only once the panel knows a model that can be changed. */
@Composable
private fun OpensModels(chats: ChatPlaces, fonso: FonsoId, isOpen: Boolean, page: PanelPage?, opens: () -> Unit) {
    val isWanted = chats.wantsModels == fonso
    // The panel can open a moment after it was wanted, and only one that was open can have been closed.
    val hasOpened = remember(isWanted) { booleanArrayOf(false) }
    val line = page?.its?.line
    LaunchedEffect(isWanted, isOpen, line, page?.its?.list?.isOpen) {
        if (!isWanted) return@LaunchedEffect
        if (isOpen) hasOpened[0] = true
        when {
            // With a model that can't be changed, the panel itself says why.
            !isOpen && hasOpened[0] || line is Line.Fixed || page?.its?.list?.isOpen == true -> chats.hasShownModels()
            isOpen && line is Line.Chosen -> opens()
        }
    }
}
