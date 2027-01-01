// Made by rust/phone-mirror from alfonso-rules/crates/phone-catalog/src/installed.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.catalog

/** Whether an update can come by itself. It says nothing about whether the switch is on. */
sealed interface UpdateHow {
    /** It can. */
    data object ByItself : UpdateHow

    /** It waits for a person, or for this moment. */
    data class ByHand(val reason: Reason) : UpdateHow

    /** The computer hasn't looked at it yet. */
    data object NotSaid : UpdateHow
}

/** Why an update doesn't come by itself. */
sealed interface Reason {
    /** It's another major version. */
    data object Major : Reason

    /** It was published a moment ago, and can come by itself after this one. `null` if the computer doesn't name it. */
    data class TooNew(
        /** When it can come. */
        val at: Long?,
    ) : Reason

    /** Its publisher has to be approved. */
    data object Publisher : Reason

    /** It wants more access. */
    data object Access : Reason

    /** The person has to choose something. */
    data object Choices : Reason

    /** It needs another connection. */
    data object Connection : Reason

    /** It takes another package away. */
    data object Removes : Reason

    /** It was tried already. */
    data object Tried : Reason

    /** The review of it isn't complete. */
    data object ReviewIncomplete : Reason

    /** Something that this version of the app doesn't know. A person has to look at it. */
    data object Other : Reason
}

/** What is in the way of a package on a computer. */
sealed interface Trouble {
    /** A service that uses the package didn't answer. */
    data object ServiceSilent : Trouble

    /** A service has refused the packages. */
    data object ServiceRefused : Trouble

    /** A service has answered with something that the computer can't use. */
    data object ServiceUnclear : Trouble

    /** The registry didn't answer in time. */
    data object RegistrySilent : Trouble

    /** The computer hasn't approved the publisher yet. */
    data object PublisherNotApproved : Trouble

    /** Other packages were chosen meanwhile, and the next try is about those. */
    data object ChosenAnew : Trouble

    /** A code that this version of the app doesn't know. */
    data class Other(val word: String) : Trouble
}

/** The last look for updates. */
data class UpdateCheck(
    /** When it was, by the clock of the computer. */
    val at: Long,
    /** Every package was looked at. Only then a package without an update has none. */
    val complete: Boolean,
    /** The registries that couldn't be asked. */
    val failed: kotlin.collections.List<FailedCheck>,
)

/** A registry that couldn't be asked for updates. */
data class FailedCheck(
    /** Why. */
    val why: CheckTrouble,
    /** The registry's address or the publisher's scope that has none. */
    val whom: String?,
)

/** Why a registry couldn't be asked for updates. */
enum class CheckTrouble {
    /** It didn't answer. */
    Unreachable,

    /** What it sent isn't signed rightly. */
    Invalid,

    /** It has more versions than the computer looks through. */
    TooMany,

    /** There's no registry for this publisher. */
    NoRegistry,

    /** A word that this version of the app doesn't know. */
    Other,
}
