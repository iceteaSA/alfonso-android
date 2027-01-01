// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/refusal.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/** Why a computer has refused something. After each of these, nothing was installed by the request that got it. */
sealed interface Refusal {
    /** What would be installed is another thing than what was reviewed. */
    data object Changed : Refusal

    /** A newer review has taken its place. */
    data object Replaced : Refusal

    /** The review has run out. */
    data object Expired : Refusal

    /** The computer doesn't have the review. */
    data object NotThere : Refusal

    /** Not every package could be checked. */
    data class Incomplete(
        /** Each with its reason. */
        val packages: List<NotChecked>,
    ) : Refusal

    /** The review belongs to a proposal, and only that page can answer it. */
    data object ForAProposal : Refusal

    /** The person said no when they were asked who they are, or didn't answer in time. */
    data object Declined : Refusal

    /** The computer had nobody to ask who is there. */
    data class NobodyToAsk(
        /** The computer's word for why, such as `no_key`. */
        val reason: String?,
    ) : Refusal

    /** It's approved already, or nothing of that name and version is chosen there. */
    data object NotNeeded : Refusal

    /** What was chosen isn't what the computer offers. */
    data class WrongChoice(
        /** The key of the list. */
        val list: String?,
    ) : Refusal

    /** The signed permissions aren't those that the computer has behind the ticks any more. */
    data object OtherPermissions : Refusal

    /** Another request for this review is under way. */
    data object Applying : Refusal

    /** The same name was used for another request. */
    data object KeyWasUsed : Refusal

    /** The review is too large to be made. */
    data class TooLarge(
        /** The packages that make it so, by name and version. */
        val packages: List<Pair<String, String>>,
    ) : Refusal

    /** A module that has to check a package didn't answer, or can't do it. */
    data class ModuleSilent(
        /** The module. */
        val module: String?,
    ) : Refusal

    /** A module doesn't take the packages. */
    data class ModuleRefused(
        /** The module. */
        val module: String?,
        /** The packages that it refuses. */
        val packages: List<String>,
    ) : Refusal

    /** A module has said something that can't be right. */
    data class ModuleBroken(
        /** The module. */
        val module: String?,
        /** The package. */
        val `package`: String?,
    ) : Refusal

    /** Another package that is installed holds this one at its version. */
    data class HeldByAnother(
        /** The package that is held. */
        val `package`: String?,
        /** The packages that hold it. */
        val by: List<String>,
    ) : Refusal

    /** The review has something in it that needs a newer version of this app. "Update Alfonso to install this here." */
    data class NeedsNewerApp(
        /** The computer's word for it. */
        val feature: String?,
    ) : Refusal

    /** This phone may not do that on this computer. */
    data object NotAllowed : Refusal

    /** Something else. The code is for the record, and the screen has a general sentence. */
    data class Other(val word: String) : Refusal
}
