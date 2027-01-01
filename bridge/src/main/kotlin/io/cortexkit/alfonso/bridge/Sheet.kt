package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.approvalwords.CheckWords
import io.cortexkit.alfonso.bridge.join.AndroidAnswer

/**
 * Something that Android shows over the app, and that needs a screen of ours for it. The core wants it, a screen opens it and answers.
 *
 * It stands in [Core.sheets] as long as it's open. A screen that Android has made anew finds it there again and opens it once more,
 * if Android has closed it with the old screen. When it isn't in the list any more, the core doesn't need it, and the screen closes
 * it without an answer.
 */
sealed class Sheet {
    /** They stand in the order in which the core has asked. The next core begins to count anew, so another sheet can have the same one. */
    abstract val number: Long

    /** Find out whether it's the person, before a yes. The words are those that the person has just read. */
    class CheckPerson internal constructor(override val number: Long, val words: CheckWords, override val key: PromptKey) : PersonSheet()

    /** Check the person for an addition without asking the account key for a signature. */
    class CheckAdding internal constructor(override val number: Long, val words: AddingPrompt, override val key: PromptKey) : PersonSheet()

    /** The same check as [CheckPerson], for something that isn't a card. [what] says for what. */
    class CheckFor internal constructor(
        override val number: Long,
        val what: io.cortexkit.alfonso.bridge.CheckFor,
        override val key: PromptKey,
    ) : PersonSheet()

    /**
     * The same check as [CheckPerson], before a command runs in a chat that costs something or can't be undone. [title] is the
     * command's, in the words of its service.
     */
    class CheckToRun internal constructor(override val number: Long, val title: String, override val key: PromptKey) : PersonSheet()

    /**
     * Have the person confirm a signature of the approval key. An approval page supplies [words]; other uses have fixed wording for [what].
     */
    class SignApproval internal constructor(override val number: Long, val what: Prompt, val words: CheckWords?, override val key: PromptKey) : PromptSheet() {
        override fun cancelled() = key.answered(Answer.Cancelled)
    }

    /**
     * One of Android's own pages for the page of a feature: a passkey, a new file, or a file that the person chooses.
     *
     * **It's the one sheet that always wants its answer.** When it isn't in [Core.sheets] any more, close Android's page as with every
     * other one, and still say how it has really ended: the person may have made a passkey or saved the file a moment before.
     *
     * The bytes in [what] are wiped after the answer, and those in the answer, too. So nobody may use them behind it.
     */
    class ForAFeature internal constructor(
        override val number: Long,
        val what: AskAndroid,
        private val answered: (AndroidEnd) -> Unit,
    ) : Sheet() {
        /** How it has ended. Only the first answer counts. */
        fun answer(end: AndroidEnd) = answered(end)
    }

    /**
     * Sign in with a passkey or with Google, or open the browser.
     *
     * The browser's own way back isn't an answer: give the address to the core with [OnJoining.Returned]. [answer] is only for a
     * browser that can't be opened, and for a person who has come back without the address.
     */
    class SignIn internal constructor(
        override val number: Long,
        val ask: io.cortexkit.alfonso.bridge.join.Ask,
        internal val answered: (Answer) -> Unit,
    ) : Sheet() {
        /** How it has ended. Only the first answer counts. */
        fun answer(answer: AndroidAnswer) = answered(Answer.SignIn(answer))
    }
}
