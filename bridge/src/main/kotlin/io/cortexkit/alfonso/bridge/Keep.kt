package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.words.Target

/** What becomes of a command that has no reply yet when its core ends. */
internal sealed interface Keep {
    /** The next core gets it. */
    data object Always : Keep

    /**
     * The next core gets it, but only the newest of those with the same [name]. That one says all that the others said, so
     * they end as done when it comes.
     */
    data class Newest(val name: Any) : Keep

    /** The next core gets another command that says the same, so this one is done as soon as that core is open. */
    data object ToldAnew : Keep

    /** It has a meaning only for the core that it was made for. When that one ends, it ends as [Refused.Gone]. */
    data object WithItsCore : Keep

    /** Like [WithItsCore], but nobody waits for an end of it, because the page is the answer. */
    data object Never : Keep
}

/** A new kind of command needs its line here: nobody else can know what the end of a core means for it. */
internal val Kind.keep: Keep
    get() = when (this) {
        is Kind.Show -> Keep.Newest("the shown page")
        is Kind.Open -> if (page is OpenPage.SetupRequest) Keep.WithItsCore else Keep.Newest("the shown page")
        is Kind.Draft -> Keep.Newest(field)
        // The last one that came into the middle is the shown page, and those before it are of no interest.
        is Kind.Dock -> if (command is DockCommand.Passes) Keep.Newest("the shown page") else Keep.Always
        is Kind.Tap, is Kind.Owe, is Kind.Told, is Kind.Post, is Kind.Send, is Kind.OnMessage, is Kind.AddFile,
        is Kind.RemoveFile, is Kind.ReadDraft, is Kind.BellOrder, Kind.ForgetLost, is Kind.Joining,
        is Kind.OnDetails, is Kind.OnRoom, is Kind.Stage, is Kind.Unstage, is Kind.ReadStaged, is Kind.Share, is Kind.Leave,
        // A core begins no call that an earlier one may have begun.
        is Kind.Unpair, Kind.KeysAgain, is Kind.Voice, is Kind.Call,
        // Mostly there is no core yet when Android gives time for it.
        Kind.SendWhatWaits,
        // Both can be done twice.
        is Kind.AlertsOf, is Kind.Clear,
        -> Keep.Always
        // A hold of the button means something only to the core whose button it was, and a proof stays nowhere.
        is Kind.Account -> if (what is OnAccount.Delete || what == OnAccount.SetupAlertTapped) Keep.WithItsCore else Keep.Always
        // A later core can assign the same number to a different phone removal.
        is Kind.RemovePhone -> Keep.WithItsCore
        // Each tap names what this core has shown, and the next one asks the person anew.
        is Kind.Removing, is Kind.Adding -> Keep.WithItsCore
        // It names the page of the record by the number that it has in this core. Its end has what was asked for.
        is Kind.OnRecord, Kind.CheckComputer -> Keep.WithItsCore
        is Kind.ReportContent -> Keep.WithItsCore
        is Kind.Feature -> when (what) {
            is OnFeature.Input -> Keep.Never
            // A tap in the bell.
            is OnFeature.Waits -> Keep.Always
            // [OpenFeatures] knows it.
            is OnFeature.Open, is OnFeature.Close, is OnFeature.OnTop, OnFeature.Restored -> Keep.ToldAnew
        }
        // The page is the answer to an input, and the core saves it by itself. A question dies with its core.
        is Kind.OnPage, is Kind.Answer, Kind.Malformed -> Keep.Never
        // [Core] remembers the last one and tells each new core.
        is Kind.Layout, is Kind.PhoneSpeech -> Keep.Never
    }

/**
 * Whether it holds something that must never be on the storage, not even in the note of a restart. It stays in memory for the next
 * core of this process.
 */
internal val Kind.isSecret: Boolean
    get() = when (this) {
        // A token, a code, or the text of a scanned code.
        is Kind.Joining, is Kind.Adding -> true
        is Kind.Answer, is Kind.ReportContent -> true
        // The same, for a sign-in to delete the account.
        is Kind.Account -> what is OnAccount.Delete
        // Never put a work title, an artifact link's label, or a path and a line of a call in the restart note, even before the core answers the opening command.
        is Kind.Open -> when (val page = page) {
            is OpenPage.Transcript -> true
            is OpenPage.Document -> page.document is OpenDocument.InCall || ((page.document as? OpenDocument.OnBoard)?.target as? Target.Artifact)?.words != null
            else -> false
        }
        is Kind.OnPage -> (input as? PageInput.Approval)?.what is OnApproval.Send
        // A new process won't replay a tap to call, so the raw locale doesn't need to be written to disk.
        is Kind.Call -> (what as? OnCall.Begin)?.language != null
        is Kind.Show, is Kind.Draft, is Kind.Tap, is Kind.Owe, is Kind.Told, is Kind.Post, is Kind.Send,
        is Kind.OnMessage, is Kind.AddFile, is Kind.RemoveFile, is Kind.ReadDraft, is Kind.Dock, is Kind.BellOrder,
        is Kind.OnDetails, is Kind.OnRoom, is Kind.Stage, is Kind.Unstage, is Kind.ReadStaged, is Kind.Share,
        Kind.ForgetLost, is Kind.Leave, is Kind.Unpair, Kind.KeysAgain, is Kind.Feature, is Kind.Voice, Kind.SendWhatWaits, is Kind.AlertsOf, is Kind.Clear,
        is Kind.OnRecord, Kind.CheckComputer, is Kind.RemovePhone, is Kind.Removing, Kind.Malformed, is Kind.Layout, is Kind.PhoneSpeech,
        -> false
    }

/** The page that belongs to what is opened. */
internal val OpenPage.view: View
    get() = when (this) {
        is OpenPage.Question -> View.Question
        is OpenPage.Approval -> View.Approval
        is OpenPage.Notes -> View.Notes
        is OpenPage.Document -> View.Document
        is OpenPage.Card, is OpenPage.SetupRequest -> View.Account
        is OpenPage.Chat, is OpenPage.Transcript -> View.Chat
        is OpenPage.Step -> View.Step
        is OpenPage.Search -> View.Search
        is OpenPage.Permissions -> View.Permissions
    }
