package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.AddingPrompt
import io.cortexkit.alfonso.bridge.CheckFor
import io.cortexkit.alfonso.bridge.Prompt
import io.cortexkit.alfonso.bridge.PromptSheet
import io.cortexkit.alfonso.bridge.Sheet
import io.cortexkit.alfonso.bridge.devices.PromptFor
import io.cortexkit.alfonso.bridge.Sentence as PromptSentence

/**
 * What stands on Android's own page for a finger, a face or the screen lock. The three have places of their own there.
 *
 * Android takes no page without a title, so nobody may leave it empty.
 */
data class PromptPage(val title: Line, val second: Line? = null, val text: Sentence? = null, val titleLanguage: String? = null)

/** The words on Android's own page when it checks the person. */
object PromptWords {
    fun page(sheet: PromptSheet): PromptPage = when (sheet) {
        is Sheet.CheckPerson -> shared(sheet.words)
        is Sheet.CheckAdding -> adding(sheet.words).let { PromptPage(Line.Ours(it.title), text = it.text) }
        is Sheet.CheckFor -> checkFor(sheet.what)
        is Sheet.CheckToRun -> checkToRun(sheet.title)
        is Sheet.SignApproval -> sheet.words?.let(::shared) ?: prompt(sheet.what).let { PromptPage(Line.Ours(it.title), text = it.text) }
    }

    private fun shared(check: io.cortexkit.alfonso.bridge.approvalwords.CheckWords): PromptPage {
        val title = when (val title = check.title) {
            is io.cortexkit.alfonso.bridge.approvalwords.CheckTitle.Card -> Line.Own(title.title.text)
            is io.cortexkit.alfonso.bridge.approvalwords.CheckTitle.App -> Line.Ours(title.sentence.applicationSentence())
        }
        val original = check.title as? io.cortexkit.alfonso.bridge.approvalwords.CheckTitle.Card
        val language = original?.title?.at?.takeUnless { it is io.cortexkit.alfonso.bridge.approval.At.AsWritten }?.let { "en" }
        return PromptPage(title, Line.Ours(check.line.applicationSentence()), titleLanguage = language)
    }

    /** The question that the person has just answered on the sheet. It names the new computer, and the core has put that name between quotation marks. */
    private fun adding(words: AddingPrompt) = Heading(words.title.applicationSentence(), words.line?.applicationSentence())

    /** Its own sentence isn't written yet. The page behind it says what it's for. */
    @Suppress("UNUSED_PARAMETER")
    fun checkFor(what: CheckFor) = PromptPage(Line.Ours(say(R.string.prompt_its_you)))

    /** Its own sentence isn't written yet. Until then the command's [title] stands below, in the words of its service. */
    fun checkToRun(title: String) =
        PromptPage(Line.Ours(say(R.string.prompt_its_you)), title.ifBlank { null }?.let(Line::Own))

    /**
     * The words when this phone signs something.
     *
     * **They are always the same for each kind,** and nothing that came from outside can get into them: the function has no place for a
     * name. A device could call itself something that changes what a person believes to allow. The one exception is a computer that is added:
     * the question is whether it's this very one, so the core gives a finished sentence with its name in quotation marks.
     */
    fun prompt(prompt: Prompt): Heading = when (prompt) {
        is Prompt.Account -> account(prompt.what)
        is Prompt.Adding -> adding(prompt.addingPrompt)
        // A signature from a standalone permission screen does not have approval words.
        is Prompt.Card -> Heading(say(R.string.prompt_permission), say(R.string.prompt_card_text))
        is Prompt.Feature -> Heading(
            when (prompt.sentence) {
                PromptSentence.ItsYou -> say(R.string.prompt_its_you)
                // The page behind it says which ones they are, as on the page of the permissions.
                PromptSentence.ConfirmsPermission -> say(R.string.prompt_permission)
                PromptSentence.InstallsWithPermissions -> say(R.string.permission_install_use)
                PromptSentence.MakesRecoveryFile -> say(R.string.prompt_recovery_file)
                PromptSentence.DeletesSavedKey -> say(R.string.prompt_delete_saved_key)
            },
        )
    }

    private fun account(what: PromptFor): Heading = when (what) {
        PromptFor.SetUp -> Heading(say(R.string.prompt_set_up))
        PromptFor.ApproveDevice -> Heading(say(R.string.prompt_approve_device))
        PromptFor.CancelDevice -> Heading(say(R.string.prompt_cancel_device))
        PromptFor.RemoveDevice -> Heading(say(R.string.prompt_remove_device))
        PromptFor.ReplaceToken -> Heading(say(R.string.prompt_replace_token))
        PromptFor.CancelRemoval -> Heading(say(R.string.prompt_cancel_removal))
        PromptFor.StopLink -> Heading(say(R.string.prompt_stop_link))
        PromptFor.Leave -> Heading(say(R.string.prompt_leave), say(R.string.prompt_leave_text))
        PromptFor.RemoveComputer -> Heading(say(R.string.prompt_remove_computer), say(R.string.prompt_remove_computer_text))
        PromptFor.RemoveEntry -> Heading(say(R.string.prompt_remove_entry), say(R.string.prompt_remove_computer_text))
    }
}
