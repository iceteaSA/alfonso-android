// Made by rust/phone-mirror from alfonso-rules/crates/key-edit/src/lib.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.keyedit

/** A kind of saved key that a phone can edit. */
enum class Kind {
    /** An API key. */
    ApiKey,

    /** A website login; only its password can be replaced here. */
    Login,
}

/** Why the vault cannot accept a change from this phone. */
enum class NoChanges {
    /** It does not offer `secret-edit/v1`. */
    Unsupported,

    /** The vault is read-only or this route may not change keys. */
    ReadOnly,

    /** Another vault holds the keys. */
    Elsewhere,

    /** The vault that holds the keys is not set up here. */
    MissingSetup,
}

/** Why a button is disabled. */
sealed interface Blocked {
    /** The fields mean what is already saved. */
    data object NothingChanged : Blocked

    /** A field needs attention. */
    data object SomethingWrong : Blocked

    /** The other part is under way. */
    data object TheOtherIsUnderWay : Blocked

    /** This part is already under way. */
    data object UnderWay : Blocked

    /** The phone is disconnected. */
    data object NoConnection : Blocked

    /** This vault cannot take edits from this phone. */
    data class NoChangesHere(val noChanges: NoChanges) : Blocked

    /** This computer has not received a replacement yet. */
    data object WaitsForAnotherComputer : Blocked

    /** The computers have different values. */
    data object DifferentVersions : Blocked

    /** This is not an editable key, or the app cannot identify the vault. */
    data object NotEditable : Blocked

    /** The key is gone from the list. */
    data object Gone : Blocked

    /** A fresh list is needed before another edit can start. */
    data object Reading : Blocked

    /** This part is not open for saving. */
    data object NotOpen : Blocked

    /** The edit page has ended. */
    data object Ended : Blocked
}
