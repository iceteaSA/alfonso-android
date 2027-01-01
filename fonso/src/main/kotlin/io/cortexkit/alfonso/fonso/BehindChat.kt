package io.cortexkit.alfonso.fonso

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.features.ContextPage
import io.cortexkit.alfonso.bridge.features.JourneyPage
import io.cortexkit.alfonso.bridge.features.OnContext
import io.cortexkit.alfonso.bridge.features.OnJourney
import io.cortexkit.alfonso.bridge.features.OnSetup
import io.cortexkit.alfonso.bridge.features.SetupPage
import io.cortexkit.alfonso.bridge.mail.MailContent
import io.cortexkit.alfonso.bridge.makeup.Summary
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.bridge.setup.QuietKind
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Pull
import io.cortexkit.alfonso.ui.Tabs
import io.cortexkit.alfonso.ui.colors
import io.cortexkit.alfonso.ui.rememberPage
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.TroubleActions
import io.cortexkit.alfonso.ui.things.rememberOffers
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SetupWords
import io.cortexkit.alfonso.words.fonsoName

/** Where the page behind a chat leads. */
sealed interface ToBehind {
    data object Back : ToBehind

    /** The page of another Fonso of the team. */
    data class Fonso(val fonso: FonsoId) : ToBehind

    /** The page of its project, by the id that [computer] has for it. */
    data class Project(val computer: ComputerKey, val project: String) : ToBehind

    /** What the Fonso is made of. */
    data object MadeOf : ToBehind

    /** The addresses whose mail it hears of. */
    data object Mail : ToBehind

    /** The form for one more Fonso, begun at this one. Where the new one belongs, the core says there. */
    data object Hire : ToBehind

    /** Where this phone is paired with one more computer, such as the one to which the Fonso has moved. */
    data object AddComputer : ToBehind
}

/** The tabs, in their order. The core has one more place, for the chat itself, and that one never shows this page. */
private val tabs = listOf(Place.Team, Place.Setup, Place.Context)

/**
 * The page behind a Fonso's chat: whom it works with, what it runs on, and what is in its head right now.
 *
 * It shows several pages of the core at once, because the core reads each of them by itself and only while somebody looks at it.
 *
 * @param page team and setup, and which of the three tabs is in front. Null before the core has said anything.
 * @param madeOf the numbers in the row that leads to what the Fonso is made of. Null until they are read.
 * @param context the third tab. It's only needed while that one is in front.
 * @param journey the move to another computer, for the tab "Setup".
 *   Otherwise it only says that the summary is paused.
 * @param mail the row that leads to its addresses. The core says whether it's there at all. Null until it has.
 * @param computer the one that the Fonso is on, for what is offered there. Null when nobody knows it.
 */
@Composable
fun BehindChatScreen(
    page: SetupPage?, madeOf: Summary?, context: ContextPage?, journey: JourneyPage?, does: (OnSetup) -> Unit, doesContext: (OnContext) -> Unit,
    doesJourney: (OnJourney) -> Unit, goes: (ToBehind) -> Unit, computer: ComputerKey? = null,
    troubleActions: TroubleActions? = null,
    opensProgram: (ComputerKey, Program) -> Unit = { _, _ -> },
    mail: MailContent? = null,
) {
    // Each tab keeps its place while another one is in front.
    val states = tabs.map { key(it) { rememberPage() } }
    var quiet by rememberSaveable { mutableStateOf<QuietKind?>(null) }
    val on = page?.let { tabs.indexOf(it.place) } ?: -1
    val offers = rememberOffers()
    val has: (AppPart) -> Boolean = { offers.has(it, computer) }
    // Somebody can come to a tab that isn't offered, such as from the panel over the chat. It stays then, also behind the next one.
    val wereInFront = remember { HashSet<Place>() }
    if (page != null) wereInFront += page.place
    val shown = tabs.filter { it != Place.Context || it in wereInFront || has(AppPart.Context) }
    val isContext = page?.place == Place.Context
    val its = page?.its
    val head: @Composable ColumnScope.() -> Unit = {
        if (page != null) {
            Column(Modifier.padding(start = 22.dp, end = 22.dp, top = 4.dp, bottom = 10.dp)) {
                Paragraph(say(fonsoName(page.name)), Letters.Name)
                SetupWords.modelLine(its?.setup?.model, page.models)?.let { line -> Paragraph(say(line)) }
            }
            Tabs(shown.mapNotNull(SetupWords::tab).map { name -> say(name) }, shown.indexOf(page.place), { at -> does(OnSetup.Turn(shown[at])) }, quietly(page.face))
        }
    }
    Page(
        say(R.string.details), { goes(ToBehind.Back) }, say(R.string.page_back),
        state = states[on.coerceAtLeast(0)],
        hasCome = if (isContext) context != null else its != null,
        pull = Pull(say(R.string.quotas_refresh), isUnderWay = false) { if (isContext) doesContext(OnContext.Pulled) else does(OnSetup.ReadAnew) },
        above = head,
    ) {
        if (page == null) return@Page
        when (page.place) {
            Place.Team -> if (its != null) team(page, its, hasProject = has(AppPart.Project), hires = has(AppPart.Hiring), goes)
            Place.Setup -> if (its != null) setup(page, its, madeOf, mail, journey, has, does, doesJourney, troubleActions, { quiet = it }, goes)
            Place.Context -> if (context != null) context(context, doesContext, troubleActions)
            Place.Chat, Place.Panel -> Unit
        }
    }
    if (page == null || its == null || page.place != Place.Setup) return
    its.setup.planSheet?.let { PlanSheet(it, page, does) }
    its.setup.moveSheet?.let { MoveSheet(it, page, its, does, opensProgram) }
    if (journey != null) JourneySheet(journey, doesJourney)
    its.setup.quiet.find { it.kind == quiet }?.let { QuietSheet(it, page, does) { quiet = null } }
}

/** A little of a Fonso's own color, behind the tab that is chosen on its pages. */
@Composable
@ReadOnlyComposable
internal fun quietly(face: Face): Color = face.shown().color?.let { Color(it).copy(alpha = 0.16f) } ?: colors.chosen
