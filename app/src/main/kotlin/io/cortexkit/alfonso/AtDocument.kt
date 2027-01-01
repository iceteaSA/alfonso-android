package io.cortexkit.alfonso

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.OpenDocument
import io.cortexkit.alfonso.bridge.OpenedNotes
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.notes.Field
import io.cortexkit.alfonso.documents.AroundPaper
import io.cortexkit.alfonso.documents.DocumentScreen
import io.cortexkit.alfonso.documents.ToPaper
import io.cortexkit.alfonso.documents.shown
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.ui.Said
import io.cortexkit.alfonso.ui.WaysOut
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.nameOf
import java.io.File

/**
 * A document in its place, with the notes on it.
 *
 * @param isGone the core couldn't open it.
 */
@Composable
internal fun AtDocument(page: Destination, core: Core, navigator: Navigator, facts: AppFacts?, home: HomePage?, isGone: Boolean) {
    val app = LocalContext.current.applicationContext as AlfonsoApplication
    val documents = app.screens.documents
    ChoosesPlace(documents)
    val document by core.pages.document.collectAsStateWithLifecycle()
    val noted by core.pages.notes.collectAsStateWithLifecycle()
    val version by core.pages.version.collectAsStateWithLifecycle()
    val isLastCopy = (page as? Destination.Document)?.isLastCopy == true
    val isOfCall = (page as? Destination.Document)?.file is OpenDocument.InCall
    val paper = document?.takeIf { documents.isOf(it, it.number, page) }
    val notes = noted?.takeIf { documents.isOf(it, it.number, page) }
    val fonso = ((notes?.news?.opened as? OpenedNotes.On)?.fonso)?.let { nameOf(it, home) }
    val computer = (paper?.news?.page?.computer ?: (page as? Destination.Notes)?.computer)?.let { facts?.computers?.nameOf(it) }
    val from = paper?.news?.page?.computer
    val on = (notes?.news?.opened as? OpenedNotes.On)?.document
    val speaks = rememberSpokenFields<Field>(core, app.screens.writings, navigator, computer, from) { field -> on?.let { WritingField.Note(it, field) } }
    val canShowPages = remember(documents) { documents.canShowPages() }
    DocumentScreen(
        remember(paper, WaysOut.areOpen) { paper?.shown(canGiveOut = WaysOut.areOpen) }, remember(notes, version) { notes?.shown(version) }, remember(computer, fonso, isLastCopy, canShowPages, isGone, isOfCall) { AroundPaper(computer, fonso, isLastCopy, canShowPages, isGone, isOfCall) },
        documents.files, remember(documents) { documents::does },
        remember(documents) {
            {
                when (it) {
                    ToPaper.Close -> navigator.back()
                    is ToPaper.Share -> documents.share(it.path, it.offers)
                    is ToPaper.OpenWith -> documents.openWith(it.path, it.offers)
                    is ToPaper.Save -> documents.save(it.file, it.offers)
                    is ToPaper.Web -> app.linksInTexts.open(it.target)
                    ToPaper.AsPage -> documents.showsAsPage()
                }
            }
        },
        speaks,
    )
    val said by documents.said.collectAsStateWithLifecycle()
    said?.let { Said(say(it)) { documents.hasRead() } }
}

private fun nameOf(fonso: FonsoId, home: HomePage?): String? = home?.rows?.find { it.fonso == fonso }?.name

/** Android's page for a place and a name. The file that it's for is written down, because Android may end the app meanwhile. */
@Composable
private fun ChoosesPlace(documents: Documents) {
    val context = LocalContext.current
    var saves by rememberSaveable { mutableStateOf<String?>(null) }
    val dialog = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        val place: Uri = result.data?.data ?: return@rememberLauncherForActivityResult
        val file = saves
        saves = null
        documents.saves(place, file?.let(::File))
    }
    DisposableEffect(documents, context) {
        documents.chooses = { page, file ->
            saves = file.path
            dialog.launch(page)
        }
        onDispose { documents.chooses = null }
    }
}
