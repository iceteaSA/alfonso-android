// Made by rust/phone-mirror from alfonso-rules/crates/outbox-words/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.outboxwords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/** A place in the app that can help. The calling app knows the chat, Fonso or room that the reason is about. */
sealed interface Help {
    /** An existing destination, such as sign-ins, approvals or unlocking the vault. */
    data class Step(val step: io.cortexkit.alfonso.bridge.outboxwords.Step) : Help

    /** The list of models for the chat or Fonso. */
    data object Models : Help

    /** Where to install the named program, by its id. */
    data class InstallProgram(val program: String) : Help

    /** Where to switch on the named program, by its id. */
    data class SwitchProgramOn(val program: String) : Help

    /** Choose a folder on the chat's computer, with the old path if the computer supplied one. */
    data class ChooseFolder(val path: String?) : Help

    /** Let the chat's computer save files in the project's folder. */
    data object AllowProjectFiles : Help
}

/** What an outbox message says, above its available actions. */
data class Says(
    /** The short line that can stand on its own. */
    val title: Sentence,
    /** More about what happened or what can change it. */
    val text: Sentence?,
    /** Where the person can do something about it, if known. */
    val helps: Help?,
    /**
     * What the computer has said about a reason that these words don't know, or in somebody else's words. It's English,
     * for whoever looks into it: show it small, below the code of a `State::Stopped`, where it can be copied.
     */
    val details: String?,
)

/** What the person can do about a cause, if the app can open that page. */
enum class Step {
    SignInAgain,
    OpenSignIns,
    UnlockVault,
    ReplaceKey,
    RemoveOneKey,
    OpenSettings,
    OpenPermissions,
    OpenApprovals,
    SignInToCortexkit,
    OpenUpdates,
    UpdateApp,
    RestartModule,
    InstallProgram,
    ChooseModel,
    DownloadModel,
    RaiseLimit,
    OpenProvider,
    OpenFonsos,
    OpenAutomations,
    RepairRoom,
    OpenComputers,
}
