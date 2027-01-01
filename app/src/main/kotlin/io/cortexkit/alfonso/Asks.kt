package io.cortexkit.alfonso

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContract
import androidx.activity.result.contract.ActivityResultContracts.PickMultipleVisualMedia
import androidx.activity.result.contract.ActivityResultContracts.PickVisualMedia
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.asks.Bell
import io.cortexkit.alfonso.asks.BellPlace
import io.cortexkit.alfonso.asks.BellSheet
import io.cortexkit.alfonso.asks.Coming
import io.cortexkit.alfonso.asks.HistoryScreen
import io.cortexkit.alfonso.asks.OnBell
import io.cortexkit.alfonso.asks.QuestionScreen
import io.cortexkit.alfonso.asks.ToBell
import io.cortexkit.alfonso.asks.ToHistory
import io.cortexkit.alfonso.asks.ToQuestion
import io.cortexkit.alfonso.asks.seenOn
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.LinkIn
import io.cortexkit.alfonso.bridge.OnAccount
import io.cortexkit.alfonso.bridge.OnAdding
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenNotes
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.documents.Opens.Document
import io.cortexkit.alfonso.bridge.documents.Source
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OpenHiring
import io.cortexkit.alfonso.bridge.notes.Document as Notable
import io.cortexkit.alfonso.bridge.notices.Attachment
import io.cortexkit.alfonso.bridge.notices.LeadsTo
import io.cortexkit.alfonso.bridge.outbox.FileId
import io.cortexkit.alfonso.bridge.permissions.HolderKey
import io.cortexkit.alfonso.bridge.question.Field
import io.cortexkit.alfonso.bridge.question.Opens
import io.cortexkit.alfonso.bridge.question.PhotosOf
import io.cortexkit.alfonso.bridge.words.Target
import io.cortexkit.alfonso.exchange.Added
import io.cortexkit.alfonso.exchange.NotThere
import io.cortexkit.alfonso.navigation.AtNotices
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Where
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.Seen
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.TapWords

// Where the pages of asks/ meet the core, the navigator and Android.

/**
 * The bell. It's there for as long as this is called.
 *
 * @param at the alert that has led to its notices, if one has.
 */
@Composable
internal fun OpenBell(core: Core, navigator: Navigator, open: OpenPages, at: AtNotices?, place: BellPlace) = AtFeature(core, open, noticesOf(at), core.pages.notices) { notices, tells ->
    val activity = LocalActivity.current
    val page by core.pages.bell.collectAsStateWithLifecycle()
    val account by core.pages.account.collectAsStateWithLifecycle()
    val section = account?.facts?.section
    val deletion = account?.facts?.deletion
    val bell = remember(page, section, deletion, notices) { page?.let { Bell(it.rows, it.facts, section, deletion, notices?.page) } }
    if (at != null) SideEffect { place.leadsToNotices(at.visit) }
    BellSheet(
        bell, place,
        { does ->
            when (does) {
                is OnBell.Order -> core.command(Kind.BellOrder(does.order))
                OnBell.CheckAccount -> core.command(Kind.Account(OnAccount.LookAgain))
                is OnBell.CancelDeletion -> core.command(Kind.Account(OnAccount.CancelDeletion(does.deletion)))
                is OnBell.Notices -> tells(Input.Notices(does.what))
            }
        },
    ) { to ->
        when (to) {
            ToBell.Close -> navigator.closeSheet()
            is ToBell.Question -> navigator.open(Destination.Question(to.id, null))
            is ToBell.Approval -> navigator.open(Destination.Approval(to.key.computer, to.key.id))
            // The feature says itself which of its pages it wants, see Core.leads.
            is ToBell.Elsewhere -> core.command(Kind.Feature(OnFeature.Waits(to.waits)))
            is ToBell.Device -> navigator.open(Destination.Device(to.id))
            // Its card comes from the core and lies over the bell.
            is ToBell.Addition -> core.command(Kind.Adding(OnAdding.OpenPending(to.life)))
            is ToBell.Attachment -> when (val leads = to.attachment.leads) {
                is LeadsTo.Web -> if (activity != null) (activity.application as AlfonsoApplication).exchange.follow(activity, leads.address)
                else -> documentOf(to.attachment)?.let { navigator.open(Destination.Document(it)) }
            }
        }
    }
}

/** What a notice has brought along, as a document. Null for what isn't one. */
internal fun documentOf(attachment: Attachment): OpenDocument? {
    // A file belongs to the Fonso that has sent the notice, and its computer reads it with the rights of that one.
    val (from, source) = when (val leads = attachment.leads) {
        is LeadsTo.File -> (leads.fonso?.let(LinkIn::Board) ?: LinkIn.Elsewhere) to Source.File(leads.computer, leads.path)
        is LeadsTo.Artifact -> LinkIn.Elsewhere to Source.Artifact(leads.computer, leads.id)
        is LeadsTo.Web, LeadsTo.Nowhere -> return null
    }
    return OpenDocument.Linked(from, Document(source, line = null, size = null, name = attachment.title))
}

@Composable
internal fun OpenQuestion(core: Core, navigator: Navigator, question: Destination.Question, facts: AppFacts?) {
    val activity = LocalActivity.current ?: return
    val app = activity.application as AlfonsoApplication
    val now by core.pages.question.collectAsStateWithLifecycle()
    // While the bell lies over the page, the core has another one open, and this one keeps standing there.
    var kept by remember { mutableStateOf(now?.takeIf { it.page.question == question.id }) }
    now?.takeIf { it.page.question == question.id }?.let { kept = it }
    val shown = kept
    val added by app.exchange.intoFields.files.collectAsStateWithLifecycle()
    val mine = remember(added) { added.filter { (it.field as? FileField.Question)?.question == question.id } }
    val coming = remember(mine) { mine.mapNotNull(::coming) }
    // The page of the core shows these by itself.
    LaunchedEffect(mine) { for (one in mine) if (one.state is Added.State.There) app.exchange.intoFields.forget(one.number) }
    var picksFor by rememberSaveable { mutableStateOf(PhotosOf.Answer) }
    val picks = rememberLauncherForActivityResult(PicksPhotos) { picked ->
        if (picked.isNotEmpty()) app.exchange.intoFields.add(FileField.Question(question.id, picksFor), null, picked)
    }
    var isCopied by remember { mutableStateOf(false) }
    if (isCopied) Said(say(R.string.copied)) { isCopied = false }
    val name = shown?.page?.computer
    val speaks = rememberSpokenFields<Field>(core, app.screens.writings, navigator, name, facts?.computers?.keyOf(name)) { WritingField.Question(question.id, it) }
    Seen(shown) { seen ->
        QuestionScreen(
            shown?.page, shown?.number ?: 0, coming, app.screens.writings.previews,
            { does -> seen()?.let { core.command(Kind.OnPage(it.number, PageInput.Question(does.seenOn(it.page.number)))) } },
            speaks = speaks,
            goes = { to ->
                when (to) {
                    ToQuestion.Back -> navigator.back()
                    is ToQuestion.PickPhotos -> {
                        picksFor = to.of
                        picks.launch(to.most.coerceIn(1, 4).toInt())
                    }
                    is ToQuestion.RemovePhoto -> core.command(Kind.RemoveFile(FileField.Question(question.id, to.of), FileId(to.id)))
                    is ToQuestion.ForgetPhoto -> app.exchange.intoFields.takeOut(to.number)
                    is ToQuestion.Copy -> isCopied = activity.copies(to.text)
                    is ToQuestion.Opens -> when (val opens = to.attachment.opens) {
                        is Opens.Web -> app.exchange.follow(activity, opens.text)
                        // Notes go to whoever has asked, and only something that has an id of its own can have them.
                        is Opens.Artifact -> navigator.open(Destination.Document(OpenDocument.Attached(to.question, to.attachment), OpenNotes.On(Notable.Attachment(to.question, opens.text))))
                        is Opens.Inline -> navigator.open(Destination.Document(OpenDocument.Attached(to.question, to.attachment)))
                        null -> Unit
                    }
                    is ToQuestion.Link -> when (val target = to.target) {
                        is Target.Web -> app.linksInTexts.open(target)
                        is Target.Question -> navigator.open(Destination.Question(QuestionId(target.id), null))
                        is Target.File, is Target.Artifact, Target.Nothing -> Unit
                    }
                    is ToQuestion.Whole -> shown?.let { navigator.open(Destination.Document(OpenDocument.QuestionWhole(it.number, to.version, to.text, to.block, to.within))) }
                    is ToQuestion.ChangeFirst -> facts?.computers?.keyOf(shown?.page?.computer)?.let { navigator.open(Destination.Hiring(OpenHiring.ChangeFirst(it, to.question))) }
                    is ToQuestion.Fonso -> navigator.showIfThere(core, FonsoId(to.id))
                    is ToQuestion.Review -> navigator.open(Destination.Notes(to.id, facts?.computers?.keyOf(shown?.page?.computer)))
                    is ToQuestion.Artifact -> Notable.Attachment(question.id, to.id).let { navigator.open(Destination.Document(OpenDocument.Noted(it), OpenNotes.On(it))) }
                }
            },
        )
    }
}

/**
 * The key of the computer that a question's page names. The page has only the name, and none when a single computer is paired. A name belongs to one
 * computer only, because the core adds a mark to it when two have the same.
 */
internal fun List<PairedRow>.keyOf(name: ComputerName?): ComputerKey? = (if (name == null) singleOrNull() else singleOrNull { it.name == name })?.key

private fun coming(one: Added): Coming? {
    val of = (one.field as FileField.Question).of
    return when (val state = one.state) {
        Added.State.Coming -> Coming(one.number, of, null)
        is Added.State.There -> null
        is Added.State.Not -> Coming(one.number, of, wordsFor(state.why))
    }
}

private fun wordsFor(why: NotThere): Sentence =
    (why as? NotThere.Core)?.let { TapWords.end(End.Refused(it.why), null, null) } ?: Sentence(R.string.photo_not_added, null, emptyList())

/** Android's own picker, which needs no permission: the app only gets what was picked. It takes how many more can be picked. */
private object PicksPhotos : ActivityResultContract<Int, List<Uri>>() {
    private val onlyPhotos = PickVisualMediaRequest(PickVisualMedia.ImageOnly)

    // Android refuses to let somebody pick "several" of at most one.
    override fun createIntent(context: Context, input: Int): Intent =
        if (input < 2) PickVisualMedia().createIntent(context, onlyPhotos) else PickMultipleVisualMedia(input).createIntent(context, onlyPhotos)

    override fun parseResult(resultCode: Int, intent: Intent?): List<Uri> = PickMultipleVisualMedia(2).parseResult(resultCode, intent)
}

@Composable
internal fun OpenHistoryPage(core: Core, navigator: Navigator, open: OpenPages, history: Destination.History, isTop: Boolean, says: AndroidSays) =
    AtFeature(core, open, historyOf(history), core.pages.history) { shown, does ->
        // Below another page it waits: "back" would close the one on top.
        val isOver = shown?.isOver == true && isTop
        LaunchedEffect(isOver) { if (isOver) navigator.back() }
        val goes: (ToHistory) -> Unit = { to ->
            when (to) {
                ToHistory.Back -> navigator.back()
                ToHistory.AllowedNow -> if (history.fonso == null) navigator.turnsInto(Destination.Permissions()) else navigator.open(Destination.Permissions())
                is ToHistory.Permissions -> navigator.open(Destination.Permissions(HolderKey.Fonso(to.fonso)))
            }
        }
        HistoryScreen(shown?.page, says.means, { does(Input.History(it)) }, goes, rememberCauseActions(navigator))
    }
