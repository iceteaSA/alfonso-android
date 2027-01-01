// Made by rust/phone-mirror from rust/phone-core/src/app.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.changes.Owed
import io.cortexkit.alfonso.bridge.join.Address
import io.cortexkit.alfonso.bridge.join.OfferSheet
import io.cortexkit.alfonso.bridge.join.Page
import io.cortexkit.alfonso.bridge.join.Proof
import io.cortexkit.alfonso.bridge.join.Unfinished

/** The facts of [View.App]. */
data class AppFacts(
    /** Where the app stands. */
    val stage: Stage,
    /** The paired computers in the order of pairing, for the page "Computers". Empty until the store is open. */
    val computers: List<PairedRow>,
    /**
     * Only computers whose settled offers rule out at least one entry. No session or a list still starting rules out
     * nothing.
     */
    val lacks: List<Lacks>,
    /** The vault lists have instructions to show even if no paired computer offers a vault. */
    val hasVaultHold: Boolean,
    /** The phone's storage is full, and the last attempt to write something has failed. The next write tries again. */
    val storageFull: Boolean,
    /**
     * The last `sent.db` couldn't be used any more, so the phone isn't signed in and unsent words are lost. It stands
     * here until the person has read it.
     */
    val lost: Reason?,
    /**
     * The person signs in or pairs a computer. While it's there, Kotlin shows this page and nothing else. `null` when
     * nothing of it is open, and as long as nobody knows yet how the phone stands with its account.
     *
     * Its times are on `Time::steady`.
     */
    val joining: Page?,
    /**
     * The fingerprint by which the computers name this phone: 32 small hex digits. For the page of a computer that
     * hasn't confirmed this app, in the command `ck callosum pair --qr --attest <fingerprint>`. `null` before the first
     * sign-in, and until Android has opened the keys.
     */
    val ownDevice: String?,
    /**
     * What this phone is called in the account. The account's signed list takes precedence over the name used to join.
     */
    val ownName: String?,
    /**
     * "You're signed in as …". It's the address with which the account's service has accepted the sign-in, so it's
     * known only when the person has typed a code from a mail. `null` for every other way, and the page says "Signed
     * in". It doesn't belong into a log.
     */
    val accountAddress: Address?,
    /**
     * The computers of the account that aren't paired, for the page without a computer and for "Add a computer". `null`
     * as long as the account has sent no list since the start.
     */
    val accountComputers: AccountComputers?,
    /**
     * The computers that may have added this phone although their answer never came: "A pairing with home-pc didn't
     * finish", with "Check again", which is [OnJoining.LookAgain].
     */
    val unfinished: List<Unfinished>,
    /**
     * A computer offers to pair the phone with others, too. **It's a sheet over whatever is open and takes nothing
     * away,** and `joining` is never there at the same time.
     */
    val offer: OfferSheet?,
    /**
     * The page for signing in may offer to look around first, in a demo with invented computers. Only a phone without
     * an account offers it, and not while a way of signing in is under way: whoever comes back from the browser must
     * find the page that has sent them.
     */
    val offersDemo: Boolean,
    /** The phone signs out, or a computer is removed. It goes before every other page, also before `joining`. */
    val leaving: LeavingFacts?,
    /**
     * Removing a computer that the person has lost, sold or given away from their account, with the lists of the keys
     * that it had.
     */
    val removal: RemovalFacts,
    /** The offer and the sheet for adding a computer with one code. */
    val adding: AddingFacts,
    /**
     * Why the phone can't get a connection to its account although it still belongs to it. Nothing is thrown away for
     * it, and a computer at home still answers. "Sign in again" is [Kind.Leave].
     */
    val accountTrouble: AccountTrouble?,
    /**
     * Why the phone isn't signed in any more, for the sign-in page. It stands here until the person has read it, see
     * [Kind.ForgetLost].
     */
    val signedOut: SignedOut?,
    /**
     * The phone has lost the key for alerts with which it has joined, so none would ever open. For the settings:
     * "Alerts can't reach this phone. Sign in again to repair it." That's [Kind.Leave].
     */
    val alertsCantReach: Boolean,
    /**
     * Commands from before the start that may have run. Each stands here until the person has read it, see [Kind.Told].
     */
    val untold: List<MayHaveRun>,
    /**
     * Something still waits, and only a job of Android's can bring it on its way while the app is in the back, see
     * [Kind.SendWhatWaits]. `null` while the app is in front.
     *
     * **It stands here as soon as the app has left the front,** because Android can end the app at any moment from then
     * on. The core still brings it on its way by itself for half a minute, and until then nothing here has an earlier
     * time than the end of that.
     *
     * **While the [AppFacts.stage] is [Stage.Starting] or [Stage.CantOpen], `null` says nothing:** nobody could look
     * yet. Otherwise it's true, also in a core that was started in the back. While a job runs, it stays as it was
     * before.
     *
     * The same content doesn't come twice because time has passed. So a job that could do nothing leads to no news
     * here, and Android's own growing pauses go on: make a new job only for another content, and never in the place of
     * one that waits or runs already.
     */
    val waits: Waits?,
    /**
     * What the background scheduler knows about telling removed computers that this phone has left. It doesn't name a
     * computer and isn't something to show. Like [AppFacts.waits], it only calls for a job while the app is in the
     * back.
     */
    val departureWork: DepartureWork?,
    /** What was settled from here a moment ago. An alert about it goes away now, without waiting for the computer. */
    val settled: List<NeedsKey>,
    /**
     * Small things that the person has done and that the lists of the computers may not say yet. Every page that shows
     * such a thing shows it as done.
     */
    val done: List<Pair<ComputerKey, Owed>>,
    /**
     * What one feature knows and all pages need: how technical the person is, and which computers wait for them just
     * now.
     */
    val told: AllTold,
)

/** A separate reason for the same Android job that sends waiting messages. */
enum class DepartureWork {
    /** The account's store hasn't been read. Keep any existing job and its retry delay until the answer is known. */
    Reading,

    /** There is a departure that can be tried now. */
    Ready,
}

/** Entries this computer cannot provide. */
data class Lacks(
    /** The paired computer whose settled offers were checked. */
    val computer: ComputerKey,
    /** The entries whose required operations aren't offered. */
    val parts: List<AppPart>,
)

/** A paired computer. */
data class PairedRow(
    /** Its key, by which every command names it. */
    val key: ComputerKey,
    /** What the person calls it. */
    val name: ComputerName,
    /** Whether it answers. */
    val reach: Reach,
    /** How many Fonsos are there, as far as the phone knows. */
    val fonsos: Long,
    /**
     * Whether it trusts that this is the genuine app. A computer says it once in each session, so it isn't known for
     * the first moment after a start.
     */
    val proof: Proof,
    /**
     * "Alert me when it isn't answering". While it's `false`, the bell never lists this computer, whatever is wrong
     * with it. The switch is [Kind.AlertsOf]. Nothing about it goes to the computer, and what waits there is shown as
     * always.
     */
    val alerts: Boolean,
)

/**
 * The computers of the account that aren't paired. **The list is the service's word:** a row allows nothing, and
 * nothing is ever paired by itself.
 */
data class AccountComputers(
    /** By their names. */
    val rows: List<AccountRow>,
    /**
     * The account has at least two computers, paired or not, so one can confirm another: the rows stand under "Or
     * confirm on another computer" and can be tapped. Otherwise a row says "Not paired" and can't.
     */
    val canConfirm: Boolean,
)

/** One of them. */
data class AccountRow(
    /** Its key, for [OnJoining.Confirm]. */
    val key: ComputerKey,
    /** Its name. With a mark when another computer of the account or on this phone has the same one. */
    val name: ComputerName,
    /** "Online" or "Not online now". */
    val isOnline: Boolean,
    /**
     * What the person can run on a computer that is paired with this one, before they tap "Continue". Finished, and
     * without any name in it, so the sentence above it has to say which computer it's about. `null` as long as the
     * phone's own fingerprint isn't known.
     */
    val command: String?,
)

/** Where the app stands. */
sealed interface Stage {
    /** The store isn't open yet, so no page can say anything. After an update of the app this can take a minute. */
    data object Starting : Stage

    /** What the phone has kept can't be opened. "Try again" is [Kind.KeysAgain]. */
    data class CantOpen(
        /** Why the store can't be opened or replaced. */
        val why: Closed,
        /** Why the phone is signing out, if it was trying to replace the store. */
        val leaves: WhySignedOut?,
    ) : Stage

    /** The phone belongs to no account. */
    data object SignedOut : Stage

    /** It belongs to an account and is paired with no computer. */
    data object NoComputer : Stage

    /** The pages can be shown. They may be those from the last time, while nothing is connected yet. */
    data object Ready : Stage
}

/** What can't be opened. */
enum class Closed {
    /** Android doesn't open the keys. It often does a moment later. */
    Keys,

    /** Another core still has the store. */
    InUse,

    /** The storage is full. */
    Full,

    /** The store was written by a newer version of the app. */
    NewerApp,

    /** The system has refused. */
    System,
}
