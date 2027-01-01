// Made by rust/phone-mirror from rust/phone-devices/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.devices

/** A tap on one of the two answers. */
data class Tap(
    /** The version of the page that was on the screen. */
    val version: Version,
    /** Which one. */
    val button: Button,
)

/** The two answers. */
enum class Button {
    /**
     * Refuses the new device, keeps the one that is to be removed, or stops the linking of two accounts. It answers
     * with this one tap.
     */
    No,

    /** Opens the field for the code. It never answers by itself. */
    Yes,
}

/**
 * What Android's prompt is for. The screen has a fixed sentence for each, and **nothing that came from outside may
 * stand in the prompt,** least of all the name that a device has given itself.
 */
enum class PromptFor {
    /** "Set up approvals on this phone" */
    SetUp,

    /** "Approve the new device" */
    ApproveDevice,

    /** "Cancel the device request" */
    CancelDevice,

    /** "Remove the device now" */
    RemoveDevice,

    /** "Replace the device's access token" */
    ReplaceToken,

    /** "Cancel the device removal" */
    CancelRemoval,

    /** "Stop the account merge" */
    StopLink,

    /**
     * The person signs out. A phone that has registered an approval key leaves its account only with a signature of
     * that key. These rules never ask for it, but the one who shows Android's prompt needs all reasons in one place.
     *
     * Title: "Verify it's you to sign out". Text: "This phone leaves your CortexKit account."
     */
    Leave,

    /**
     * The person removes another computer from the account. As with `Leave`, these rules never ask for it.
     *
     * Title: "Verify it's you to remove this computer". Text: "It loses its place in your CortexKit account."
     */
    RemoveComputer,

    /**
     * The same for a single entry of the account, of which nobody can say that it's a whole computer.
     *
     * Title: "Verify it's you to remove this entry", with the same text.
     */
    RemoveEntry,
}

/** Where to go. */
sealed interface Place {
    /** The page of this card. It's open already. */
    data class Page(val card: CardId) : Place

    /** The bell, at the section of the account. */
    data object Bell : Place

    /** The new-device page reached from the alert over setup, in place of its checking page. */
    data class SetupRequest(val card: CardId) : Place
}
