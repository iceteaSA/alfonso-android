// Made by rust/phone-mirror from rust/phone-join/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.join

import io.cortexkit.alfonso.bridge.ComputerKey

/**
 * An offer of a computer to pair this phone with others, too, from `Event::Offered` to `Event::OfferEnded`. Whoever
 * hears the computer gives the number out, and never twice.
 */
@JvmInline
value class OfferId(val number: Long)

/** A way to sign in, with what it needs. */
sealed interface SignInWith {
    /** A code by mail to this address. */
    data class Email(val address: Address) : SignInWith

    /** A passkey that the person already has. */
    data object Passkey : SignInWith

    /** GitHub's page in the browser. New random bytes each time. */
    data object GitHub : SignInWith

    /** Android's button for Google. */
    data object Google : SignInWith

    /** Apple's page in the browser. New random bytes each time. */
    data object Apple : SignInWith
}

/** What Android answers. */
sealed interface AndroidAnswer {
    /** The passkey's answer, as the JSON that Credential Manager gives. */
    data class Passkey(val json: Secret) : AndroidAnswer

    /** The ID token of the Google account. */
    data class Google(val token: Secret) : AndroidAnswer

    /** The person has closed Android's sheet or the browser. */
    data object Cancelled : AndroidAnswer

    /**
     * The phone can't do it. For a passkey it means that Android found none, and otherwise that there are no Google
     * services, no Google account, or no browser.
     */
    data object NotAvailable : AndroidAnswer
}

/** A computer whose answer is missing. It may have added this phone. */
data class Unfinished(
    /** Its key. */
    val computer: ComputerKey,
    /** Its name in the account's list. */
    val name: String,
)

/**
 * A computer that was offered and that the account's list doesn't have: "studio offered “attic” (key 1a2b3c4d), but
 * your account's list doesn't show that key, so it was left out."
 */
data class LeftOut(
    /**
     * What the computer that offers calls it. **That's only its claim.** `null` when the name could deceive somebody.
     */
    val claimed: String?,
    /** The first eight characters of the fingerprint that this phone has computed from the key. */
    val fingerprint: String,
)

/** How far one computer of an offer is. */
sealed interface OfferState {
    /** "Waiting". */
    data object Waiting : OfferState

    /** "Pairing…". */
    data object Pairing : OfferState

    /** "Paired". */
    data object Paired : OfferState

    /** "Not paired", with the reason below it. */
    data class NotPaired(val why: WhyNotPaired) : OfferState

    /** Its answer didn't arrive, so it may have added this phone. It's among what isn't finished. */
    data object NoAnswer : OfferState
}

/** Why a computer of an offer wasn't paired. In the sentences "studio" is the computer that offers. */
sealed interface WhyNotPaired {
    /**
     * **The two sides saw different codes, so somebody may be in between.** It stands above everything as a warning:
     * "The connection to attic may have been intercepted. It wasn't paired. Don't pair with it until you know why."
     */
    data object Intercepted : WhyNotPaired

    /**
     * "home-pc doesn't let studio add phones for it. On home-pc, turn on “Add phones” for studio in Computers, then try
     * again."
     */
    data object NotAllowed : WhyNotPaired

    /** "home-pc doesn't accept phones." */
    data object PhonesNotAccepted : WhyNotPaired

    /** "studio couldn't reach home-pc." */
    data object NotReached : WhyNotPaired

    /** "home-pc ran out of time. Start again on studio." */
    data object RanOutOfTime : WhyNotPaired

    /** The account's list doesn't have it any more. */
    data object NotInAccount : WhyNotPaired

    /** The phone had it already, since a moment ago, or its answer to an earlier pairing is missing. */
    data object PairedAlready : WhyNotPaired

    /**
     * "Pairing with home-pc failed. Nothing was saved." With what the library knows about it, which the row has in
     * words as its [OfferRow.trouble].
     */
    data object Failed : WhyNotPaired
}

/** What Android is asked for. Each of them is a page over the app, at the person's pace. */
sealed interface Ask {
    /** Sign in with a passkey. */
    data class Passkey(
        /** The options as JSON, exactly as the service wrote them. */
        val options: Secret,
    ) : Ask

    /** Sign in with Google. */
    data class Google(
        /** It has to be in the ID token unchanged. */
        val nonce: Secret,
    ) : Ask

    /** Open this address in the browser. The answer is `Event::Returned`. */
    data class OpenBrowser(
        /** The address. */
        val url: Secret,
    ) : Ask
}
