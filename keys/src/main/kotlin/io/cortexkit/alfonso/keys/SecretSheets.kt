package io.cortexkit.alfonso.keys

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.TypedSecret
import io.cortexkit.alfonso.bridge.features.OnSecrets
import io.cortexkit.alfonso.bridge.features.SecretsPage
import io.cortexkit.alfonso.bridge.programs.Line
import io.cortexkit.alfonso.bridge.programs.Program
import io.cortexkit.alfonso.bridge.secrets.AddressField
import io.cortexkit.alfonso.bridge.secrets.ChoiceState
import io.cortexkit.alfonso.bridge.secrets.DeleteQuestion
import io.cortexkit.alfonso.bridge.secrets.Edit
import io.cortexkit.alfonso.bridge.secrets.Field
import io.cortexkit.alfonso.bridge.secrets.FormPage
import io.cortexkit.alfonso.bridge.secrets.KeepQuestion
import io.cortexkit.alfonso.bridge.secrets.Kept
import io.cortexkit.alfonso.bridge.secrets.PlaceKind
import io.cortexkit.alfonso.bridge.secrets.ReportQuestion
import io.cortexkit.alfonso.bridge.secrets.RevokeQuestion
import io.cortexkit.alfonso.bridge.secrets.Saving
import io.cortexkit.alfonso.bridge.secrets.SavingId
import io.cortexkit.alfonso.bridge.secrets.SealedField
import io.cortexkit.alfonso.bridge.secrets.SecretKind
import io.cortexkit.alfonso.bridge.secrets.ServicePage
import io.cortexkit.alfonso.bridge.secrets.Sheet
import io.cortexkit.alfonso.bridge.secrets.SheetId
import io.cortexkit.alfonso.bridge.secrets.TextField
import io.cortexkit.alfonso.bridge.secrets.Why
import io.cortexkit.alfonso.ui.Button44
import io.cortexkit.alfonso.ui.ButtonLook
import io.cortexkit.alfonso.ui.Card
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.Field
import io.cortexkit.alfonso.ui.FieldBox
import io.cortexkit.alfonso.ui.FieldLine
import io.cortexkit.alfonso.ui.FileField
import io.cortexkit.alfonso.ui.FullSheet
import io.cortexkit.alfonso.ui.Label
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.MainButton
import io.cortexkit.alfonso.ui.NoScreenshots
import io.cortexkit.alfonso.ui.Note
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.SecretField
import io.cortexkit.alfonso.ui.SectionAction
import io.cortexkit.alfonso.ui.Sheet
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.SignOf
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.TextLink
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Typed
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.ui.together
import io.cortexkit.alfonso.words.Heading
import io.cortexkit.alfonso.words.Filling
import io.cortexkit.alfonso.words.Means
import io.cortexkit.alfonso.words.ProgramWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.SecretWords
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.size

/** What lies over the secrets. Each sheet belongs to the vault from whose list it was opened: the core ends it when the list is another one's. */
@Composable
internal fun SecretSheet(sheet: Sheet, page: SecretsPage, means: Means?, does: (OnSecrets) -> Unit) {
    val words = secretWords(page)
    when (sheet) {
        is Sheet.Revoke -> RevokeSheet(sheet.revokeQuestion, words, does)
        is Sheet.RevokeReported -> RevokeReportedSheet(sheet.reportQuestion, words, does)
        is Sheet.Delete -> DeleteSheet(sheet.deleteQuestion, page, means, words, does)
        is Sheet.Keep -> KeepSheet(sheet.keepQuestion, words, does)
        is Sheet.Add -> key(sheet.formPage.id.number) { AddSheet(sheet.formPage, page, words, does) }
        // It's a page over the list and no sheet.
        is Sheet.Edit -> Unit
        is Sheet.Service -> key(sheet.servicePage.id.number) { ServiceSheet(sheet.servicePage, words, does) }
    }
}

@Composable
private fun RevokeSheet(question: RevokeQuestion, words: SecretWords, does: (OnSecrets) -> Unit) {
    val closes = { does(OnSecrets.Dismiss(question.id)) }
    Sheet(
        closes, say(words.title(question)),
        foot = {
            MainButton(say(R.string.perm_revoke), { does(OnSecrets.Confirm(question.id)) }, look = ButtonLook.Danger)
            MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) { Below(words.afterwards(question)) }
}

/** Show the scope when another report names the same key and holder on this computer. */
@Composable
private fun RevokeReportedSheet(question: ReportQuestion, words: SecretWords, does: (OnSecrets) -> Unit) {
    val closes = { does(OnSecrets.Dismiss(question.id)) }
    Sheet(
        closes, say(words.title(question)), together(words.afterwards(question).map { say(it) }),
        foot = {
            MainButton(say(R.string.perm_revoke), { does(OnSecrets.Confirm(question.id)) }, look = ButtonLook.Danger)
            MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) {
        question.scope?.let { scope ->
            timed { now -> words.details(scope, question.holder, now) }?.let { Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 16.dp)) { Paragraph(it) } }
        }
    }
}

@Composable
private fun DeleteSheet(question: DeleteQuestion, page: SecretsPage, means: Means?, words: SecretWords, does: (OnSecrets) -> Unit) {
    val closes = { does(OnSecrets.Dismiss(question.id)) }
    val heading = words.question(question)
    // The card can come from another computer than the page's.
    val at = question.computer
    val isOfPage = (page.list?.kept as? Kept.At)?.computer?.key == at.key
    val why = (if (isOfPage) page.cantSign else page.cantSignBeside.find { it.first == at.key }?.second)?.let { words.cantSign(it, at) }
    Sheet(
        closes, say(heading.title), heading.text?.let { say(it) }, isHeld = question.isSigning,
        foot = {
            val press = if (question.isSigning) Press.UnderWay else if (why != null) Press.Not(say(why)) else Press.Yes
            MainButton(say(words.yes(question)), { does(OnSecrets.Confirm(question.id)) }, press, ButtonLook.Danger, check = means)
            // Android asks just now, over this sheet, and has a "Cancel" of its own.
            if (!question.isSigning) MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain)
        },
    )
}

/** Which computer keeps a secret. Nobody chooses for the person, because all others delete theirs. */
@Composable
private fun KeepSheet(question: KeepQuestion, words: SecretWords, does: (OnSecrets) -> Unit) {
    val closes = { does(OnSecrets.Dismiss(question.id)) }
    val heading = words.question(question)
    Sheet(
        closes, say(heading.title), heading.text?.let { say(it) },
        foot = {
            question.computers.find { it.isPicked }?.let { picked ->
                val why = words.state(picked, question)
                val press = if (question.canKeep) Press.Yes else if (picked.state == ChoiceState.Checking || why == null) Press.UnderWay else Press.Not(say(why))
                MainButton(say(words.yes(picked)), { does(OnSecrets.KeepPicked(question.id, picked.computer.key)) }, press)
            }
            MainButton(say(R.string.cancel), closes, look = ButtonLook.Plain)
        },
    ) {
        RowsCard {
            for (choice in question.computers) {
                // What was found out about the picked one stands below the button that it's about.
                val why = if (choice.isPicked) null else words.state(choice, question)
                Row(
                    say(words.name(choice)), start = Start.AChoice(choice.isPicked), onTap = { does(OnSecrets.Pick(question.id, choice.computer.key)) },
                    press = if (why == null) Press.Yes else Press.Not(say(why)),
                )
            }
        }
    }
}

/** Paragraphs of a sheet, below its title. */
@Composable
private fun Below(all: List<Sentence>) = Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 16.dp), Arrangement.spacedBy(6.dp)) { for (one in all) Paragraph(say(one)) }

// ---- Adding one ----

/** The kinds that somebody can add here, in the order of the pictures. */
private val KINDS = listOf(SecretKind.Key, SecretKind.Login, SecretKind.Sudo)

/**
 * The form for a new secret. The core has every letter of the ordinary fields and says what is wrong with them. A sealed field gives its text out as
 * bytes that are overwritten at once, and the page only says that something stands in it.
 */
@Composable
private fun AddSheet(form: FormPage, page: SecretsPage, words: SecretWords, does: (OnSecrets) -> Unit) {
    val saving = form.saving
    // What was sealed can't be changed any more, so the fields are pale until it's saved or thrown away.
    val press = if (saving is Saving.Editing) Press.Yes else Press.UnderWay
    fun edits(edit: Edit) = does(OnSecrets.Edits(form.id, edit))
    FullSheet(
        { does(OnSecrets.Dismiss(form.id)) }, say(R.string.secret_add), say(R.string.cancel), { Save(saving, form.savingId, form.canSave, say(words.cantSave(form)), form.id, does) },
        foot = { HowFar(words.saving(saving, form.computer, form.kind), saving, form.savingId, does) },
        isUnkept = { saving is Saving.Editing && form.hasChanges },
    ) {
        Chips(KINDS.map { say(words.kind(it)) }, setOf(KINDS.indexOf(form.kind)), { edits(Edit.Kind(KINDS[it])) }, press = press)
        Plain(R.string.secret_name, form.name, form, words, say(R.string.secret_name_hint), say(words.nameExample()), Typed.Exact, press) { edits(Edit.Name(it)) }
        when (form.kind) {
            SecretKind.Key -> OfKey(form, words, press, ::edits)
            SecretKind.Login -> Sites(form, words, press, ::edits)
            SecretKind.Sudo -> Label(say(words.sudo(form)), press)
            SecretKind.Other -> Unit
        }
        Sealed(form.sealed, form.id, say(words.sealed(form, page.list)), words, press, saving !is Saving.Editing, does)
    }
}

/** A new secret starts with one empty address and website. Check both lists because changing the kind can hide them without clearing them. */
private val FormPage.hasChanges get() =
    kind != SecretKind.Key || name.text.isNotEmpty() || place != PlaceKind.Bearer || placeName.text.isNotEmpty() ||
        addresses.size > 1 || addresses.any { it.address.text.isNotEmpty() || it.path.text.isNotEmpty() } ||
        sites.size > 1 || sites.any { it.text.isNotEmpty() }

/** The button at the end of the bar. After a lost answer it sends the same bytes once more. */
@Composable
private fun Save(saving: Saving, id: SavingId?, canSave: Boolean, why: Words, sheet: SheetId, does: (OnSecrets) -> Unit) {
    val press = if (saving == Saving.Under) Press.UnderWay else null
    if (saving is Saving.Waits && id != null && saving.why !is Why.SyncDisabled) Button44(say(R.string.try_again), { does(OnSecrets.TryAgain(id)) }, look = ButtonLook.Dark, isAtEnd = true)
    else Button44(say(R.string.secret_save), { does(OnSecrets.Save(sheet)) }, press ?: if (canSave) Press.Yes else Press.Not(why), ButtonLook.Dark, isAtEnd = true)
}

/** How far the saving is, below the form, where it's seen however far the form is scrolled. */
@Composable
private fun HowFar(heading: Heading?, saving: Saving, id: SavingId?, does: (OnSecrets) -> Unit) {
    if (heading == null) return
    Box(Modifier.padding(top = 8.dp)) {
        if (saving == Saving.Under) RowsCard { Row(say(heading.title), start = Start.AWheel) }
        else Card(Tone.Brick) {
            androidx.compose.foundation.layout.Row(horizontalArrangement = Arrangement.spacedBy(9.dp), verticalAlignment = Alignment.CenterVertically) {
                SignOf(Sign.Warning, 19.dp, Tone.Brick)
                Paragraph(say(heading.title), Letters.Title)
            }
            if (saving is Saving.Waits && id != null && saving.why !is Why.SyncDisabled) AgainOrOver({ does(OnSecrets.TryAgain(id)) }, { does(OnSecrets.StartOver(id)) })
            heading.text?.let { Paragraph(say(it), Letters.Small) }
        }
    }
}

@Composable
private fun Plain(
    label: Int, field: TextField, form: FormPage, words: SecretWords, note: Words?, hint: Words?, typed: Typed, press: Press, onType: (String) -> Unit,
) = Field(say(label), field.text, onType, note, field.trouble?.let { say(words.trouble(it, form)) }, hint, typed, press = press, isKept = true)

/** Where a key is used, and where in a request it goes. */
@Composable
private fun OfKey(form: FormPage, words: SecretWords, press: Press, edits: (Edit) -> Unit) {
    form.addresses.forEachIndexed { at, address ->
        val number = at.toLong()
        val remove = if (form.addresses.size == 1) null else SectionAction(say(R.string.secret_remove)) { edits(Edit.RemoveAddress(number)) }
        Address(address, if (at == 0) say(R.string.secret_used_heading) else null, number, form, words, press, remove, edits)
    }
    words.certificate(form)?.let { Note(say(it)) }
    if (form.canAddAddress) More(R.string.secret_add_host, press) { edits(Edit.AddAddress) }
    Label(say(R.string.secret_place_heading), press)
    val places = PlaceKind.entries
    Chips(places.map { say(words.place(it)) }, setOf(places.indexOf(form.place)), { edits(Edit.Place(places[it])) }, press = press)
    val example = words.placeExample(form.place)?.let { say(it) } ?: return
    val name = form.placeName
    Box(Modifier.padding(top = 8.dp)) {
        FieldBox(
            null, listOf(FieldLine(example, name.text, { edits(Edit.PlaceName(it)) }, example, Typed.Exact)), wrong = listOfNotNull(name.trouble?.let { say(words.trouble(it, form)) }),
            press = press, isKept = true,
        )
    }
}

@Composable
private fun Address(
    address: AddressField, label: Words?, number: Long, form: FormPage, words: SecretWords, press: Press, remove: SectionAction?, edits: (Edit) -> Unit,
) {
    val left = { edits(Edit.LeftAddress(number)) }
    val path = say(words.pathExample())
    FieldBox(
        label,
        listOf(
            FieldLine(say(R.string.secret_used_heading), address.address.text, { edits(Edit.Address(number, it)) }, say(words.hostExample()), Typed.Address, left),
            FieldLine(path, address.path.text, { edits(Edit.Path(number, it)) }, path, Typed.Address, left),
        ),
        words.anyBelow(address.anyBelow)?.let { say(it) }, listOfNotNull(address.address.trouble, address.path.trouble).map { say(words.trouble(it, form)) },
        remove, press, isKept = true,
    )
}

/** The websites on which a login is used. */
@Composable
private fun Sites(form: FormPage, words: SecretWords, press: Press, edits: (Edit) -> Unit) {
    form.sites.forEachIndexed { at, site ->
        val number = at.toLong()
        FieldBox(
            if (at == 0) say(R.string.secret_sites) else null,
            listOf(FieldLine(say(R.string.secret_sites), site.text, { edits(Edit.Site(number, it)) }, say(words.siteExample()), Typed.Address) { edits(Edit.LeftSite(number)) }),
            if (at == form.sites.lastIndex) say(words.sites(form)) else null, listOfNotNull(site.trouble?.let { say(words.trouble(it, form)) }),
            if (form.sites.size == 1) null else SectionAction(say(R.string.secret_remove)) { edits(Edit.RemoveSite(number)) }, press, isKept = true,
        )
    }
    if (form.canAddSite) More(R.string.secret_add_site, press) { edits(Edit.AddSite) }
}

@Composable
private fun More(words: Int, press: Press, onPress: () -> Unit) =
    Box(Modifier.padding(horizontal = 22.dp).alpha(if (press == Press.Yes) 1f else 0.42f)) { TextLink(say(words), onPress, press) }

/** The fields whose text the phone seals. Only this function has what stands in them, and only for as long as it takes to give it to the core. */
@Composable
private fun Sealed(
    fields: List<SealedField>, sheet: SheetId, sealed: Words, words: SecretWords, press: Press, isKept: Boolean, does: (OnSecrets) -> Unit,
    files: KeyFiles? = null, picker: PickKeyFile? = null, takesFile: (OnSecrets.Types) -> Unit = does,
) {
    fields.forEachIndexed { at, one ->
        // With another kind of secret the fields are others, and nothing typed for one may stay in the next.
        key(one.field) {
            val part = one.field as? Field.Part
            if (one.isAFile && part != null) {
                val wrong = if (files?.failed(sheet, part) == true) say(Sentence(R.string.secret_file_not_read, null, listOf(Filling.Words(size(part.fieldName.most))))) else null
                val filePress = when {
                    files?.isReading(sheet, part) == true -> Press.UnderWay
                    files == null || picker == null || press != Press.Yes || files.isBusy(sheet) -> Press.Not(null)
                    else -> Press.Yes
                }
                FileField(say(words.field(one)), files?.name(sheet, part)?.let(::own), say(R.string.secret_file_choose), say(R.string.secret_file_change), wrong, filePress) {
                    if (files != null && picker != null) files.choose(sheet, part, picker, takesFile)
                }
            } else {
                val hint = if (one.field == Field.Link) say(words.linkHint()) else null
                SecretField(
                    say(words.field(one)), { does(OnSecrets.Types(sheet, one.field, TypedSecret(Bytes(it)))) }, hint, one.trouble?.let { say(words.trouble(it)) }, press,
                    one.isFilled, isShown = one.field == Field.User || one.isPlain, isKept = isKept,
                )
            }
        }
        if (at == fields.lastIndex) Note(sealed)
    }
}

// ---- The key that a flow waits for ----

/**
 * The key for one service, for a flow that waits for it. It's a page of its own over the flow's, without the list.
 *
 * @param page null while the core has said nothing.
 * @param readyPrograms were installed meanwhile, although [page] can still say that they're missing.
 */
@Composable
fun ServiceKeySheet(
    page: SecretsPage?, does: (OnSecrets) -> Unit, onClose: () -> Unit, opensProgram: (ComputerKey, Program) -> Unit = { _, _ -> },
    files: KeyFiles? = null, picker: PickKeyFile? = null, takesFile: (OnSecrets.Types) -> Unit = does,
    readyPrograms: Set<Pair<ComputerKey, Program>> = emptySet(),
) {
    val sheet = (page ?: return).sheet
    val words = secretWords(page)
    if (sheet is Sheet.Service) return key(sheet.servicePage.id.number) {
        val computer = page.computers.firstOrNull { it.first == sheet.servicePage.computer.key }?.second
        val needed = page.savedPrograms.filterNot { (it.computer to it.program) in readyPrograms }
        ServiceSheet(sheet.servicePage, words, does, onClose, needed, ProgramWords(computer), opensProgram, files ?: remember { KeyFiles() }, picker, takesFile)
    }
    Sheet(onClose, say(R.string.refused_not_paired), foot = { MainButton(say(R.string.done), onClose) })
}

@Composable
private fun ServiceSheet(
    page: ServicePage, words: SecretWords, does: (OnSecrets) -> Unit, onClose: () -> Unit = {},
    programs: List<Line> = emptyList(), programWords: ProgramWords = ProgramWords(null), opensProgram: (ComputerKey, Program) -> Unit = { _, _ -> },
    files: KeyFiles? = null, picker: PickKeyFile? = null, takesFile: (OnSecrets.Types) -> Unit = does,
) {
    NoScreenshots()
    LaunchedEffect(files, page.id, page.sealed) { files?.shows(page.id, page.sealed) }
    val saving = page.saving
    val heading = words.service(page)
    val text = heading.text?.let { say(it) }
    val press = if (saving is Saving.Editing) Press.Yes else Press.UnderWay
    val closes = {
        does(OnSecrets.Dismiss(page.id))
        onClose()
    }
    val about = page.about
    if (page.isSaved || about == null) return Sheet(
        closes, say(heading.title), text,
        foot = {
            if (page.trouble != null && page.trouble !is Why.SyncDisabled) MainButton(say(R.string.try_again), { does(OnSecrets.AskAgain(page.id)) })
            MainButton(say(if (page.isSaved) R.string.done else R.string.cancel), closes, look = if (page.isSaved) ButtonLook.Dark else ButtonLook.Plain)
        },
    ) {
        if (page.isSaved) for (line in programs) ProgramNeeded(line, programWords, opensProgram, saved = true)
    }
    val canSave = page.canSave && files?.isBusy(page.id) != true && files?.hasFailure(page.id) != true
    FullSheet(
        closes, say(heading.title), say(R.string.cancel), { Save(saving, page.savingId, canSave, say(words.cantSave(page)), page.id, does) },
        foot = { HowFar(words.saving(saving, page.computer, null), saving, page.savingId, does) },
        isUnkept = { saving is Saving.Editing && files?.hasChange(page.id) == true },
    ) {
        // The vault's own sentence, whole and word for word, before anything is typed.
        about.note?.let { Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { Paragraph(own(it), tone = Tone.Ink) } }
        // Below the vault's note and above the field: voice and media can't use this key yet, in the approved sentence.
        if (about.mediaChoice) Column(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 12.dp)) { Paragraph(say(R.string.secret_service_media_choice), tone = Tone.Ink) }
        if (about.keyPage != null) More(R.string.secret_service_get, Press.Yes) { does(OnSecrets.GetKey(page.id)) }
        Sealed(page.sealed, page.id, say(words.sealed(page.computer)), words, press, saving !is Saving.Editing, does, files, picker, takesFile)
    }
}
