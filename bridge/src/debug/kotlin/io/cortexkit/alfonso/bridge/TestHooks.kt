package io.cortexkit.alfonso.bridge

/**
 * What the test build of the Rust library can do beside the functions of the app. Its side is `rust/phone-jni/src/hooks.rs`.
 * All texts are UTF-8.
 *
 * It's in the debug build and not among the tests, because a script makes the installed app hang with it. A library that
 * was built without -Palfonso.hooks=true has none of these functions.
 */
internal object TestHooks {
    init {
        System.loadLibrary("phone_jni")
    }

    const val WORKS = 0
    const val PANICS = 1

    /** Until it's told to work again. */
    const val HANGS = 2

    /** Stands for the core that was opened last. */
    const val NEWEST = 0L

    /** What the work loop of this core does in its next turn. */
    external fun plant(handle: Long, what: Int)

    /** Every file of every page of the web lies at this place from now on. An empty one takes that back. */
    external fun plantPageFile(path: ByteArray)

    /**
     * A video of these bytes, for [Library.fillVideo]. The first time somebody asks for bytes at a place they aren't there yet, and from
     * [breaksAt] on they never come.
     */
    external fun plantVideo(video: ByteArray, breaksAt: Long): Long

    /** From now on this function for alerts panics each time: `alertKey`, `alert`, `alertDone` or `tap`. An empty name takes that back. */
    external fun plantInAlerts(function: ByteArray)

    /**
     * Makes the file of the alerts whole, as a core and a paired computer would. So whatever [seal] has made opens.
     *
     * @param computer the key of that computer, as the core has it.
     * @param key 32 new bytes.
     * @param wrapped what Android has made of them.
     */
    external fun prepareAlerts(folder: String, appVersion: String, computer: String, key: ByteArray, wrapped: ByteArray)

    /** Seals a text as that computer would. The member `cks` of a message has it in base64. */
    external fun seal(text: ByteArray): ByteArray

    /** What to do about an alert, as bytes. */
    external fun alertSays(): ByteArray

    /** What a tapped alert opens, as bytes. */
    external fun target(): ByteArray

    /** The same number gives the same examples. */
    external fun begin(seed: Long)

    /** Anything that Rust can say, as bytes. */
    external fun example(): ByteArray

    /** A batch that leads on from the last one of its page. Its text is that of all lists after it, one below the other. */
    external fun change(): ByteArray

    /**
     * The next page of a feature. Some of it is the same as in the last one and isn't in the bytes. Its text is that of the whole page.
     */
    external fun featurePage(): ByteArray

    /** One of the things that Kotlin sends, as Rust writes it: 0 a command, 1 a signal, 2 the opening of a core, 3 a view, 4 what Google has brought. */
    external fun up(which: Int): ByteArray

    /** The text of the example that was made last, as Kotlin's `toString` has to give it. */
    external fun exampleText(): ByteArray

    /** The page of a recorded card, read at this moment on a phone that may sign, as bytes. Empty when it isn't a card. */
    external fun card(card: ByteArray, vault: ByteArray, real: Long, steady: Long, picks: ByteArray, language: ByteArray): ByteArray

    /** A Catalog or project page prepared by the Rust features from recorded replies. */
    external fun packagePage(which: ByteArray, plugins: ByteArray, noPackages: ByteArray, notes: ByteArray): ByteArray

    /** The page that a test has made, as JSON, with the words that the app has for it. See `PagesInWords.kt`. */
    external fun worded(page: ByteArray): ByteArray

    /** One view of the shared lost-computer removal example, in the requested language. */
    external fun removal(which: ByteArray, language: ByteArray): ByteArray

    /** Reads what Kotlin has written, as the app does, and gives it as Rust writes it. Empty when it can't be read. */
    external fun again(which: Int, written: ByteArray): ByteArray
}
