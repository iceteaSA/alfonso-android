package io.cortexkit.alfonso.sheets

import io.cortexkit.alfonso.bridge.join.AndroidAnswer
import io.cortexkit.alfonso.bridge.join.Secret
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.security.Signature

/** Each rule of the desk by itself, with the real errands. [RandomWalkTest] tries them all together. */
class DeskTest {
    private val time = PlayedTime()
    private val record = ArrayList<String>()
    private val desk = Desk<String>(time, record::add)

    /** What the core has heard, in order. */
    private val heard = ArrayList<String>()
    private var errands: List<Errand<String>> = emptyList()

    // ---- Android's side ----

    private inner class OpenPage(val name: String, val says: (Any) -> Unit) {
        var isClosed = false
    }

    private val pages = ArrayList<OpenPage>()
    private val last get() = pages.last()

    private val finger = object : FingerPage<String> {
        override fun open(screen: String, words: FingerWords, signature: Signature, says: (FingerSays) -> Unit): () -> Unit {
            val page = OpenPage("finger on $screen") { says(it as FingerSays) }
            pages += page
            return { page.isClosed = true }
        }
    }
    private val accounts = object : AccountPage<String> {
        override fun open(screen: String, ask: AccountAsk, says: (AccountSays) -> Unit): () -> Unit {
            val page = OpenPage("account on $screen") { says(it as AccountSays) }
            pages += page
            return { page.isClosed = true }
        }
    }
    private var browser: Browser? = Browser("some.browser", isTab = true)
    private val browsers = object : Browsers<String> {
        override fun find(then: (Browser) -> Unit) = time.after(20) { then(browser ?: Browser(null, isTab = false)) }
        override fun open(screen: String, address: Secret, browser: Browser): Boolean {
            if (this@DeskTest.browser == null) return false
            pages += OpenPage("browser on $screen") {}
            return true
        }
    }

    // ---- The core's side ----

    private var signature: Signature? = Signature.getInstance("SHA256withECDSA")
    private var beginsAfter = 0L

    private fun hears(errand: () -> Errand<String>, what: String) {
        heard += what
        // As in the core: the first answer closes the sheet.
        errands = errands.filterNot { it === errand() }
        desk.wanted(errands)
    }

    private fun check(number: Long, retryInterruptions: Boolean = true): Errand<String> {
        lateinit var errand: Errand<String>
        val sheet = object : FingerSheet {
            override fun begin(then: (Signature?) -> Unit) = time.after(beginsAfter) { then(signature) }
            override fun confirmed(signature: Signature) = hears({ errand }, "$number confirmed ${signature === this@DeskTest.signature}")
            override fun cancelled() = hears({ errand }, "$number cancelled")
            override fun failed() = hears({ errand }, "$number failed")
            override fun noScreenLock() = hears({ errand }, "$number no screen lock")
            override fun notNow() = hears({ errand }, "$number not now")
        }
        errand = FingerErrand(number, "check", sheet, finger, retryInterruptions) { FingerWords("Verify it’s you", null, null, "Cancel") }
        return errand
    }

    private fun account(number: Long, ask: AccountAsk): Errand<String> {
        lateinit var errand: Errand<String>
        errand = AccountErrand(number, ask, accounts) { hears({ errand }, "$number ${word(it)}") }
        return errand
    }

    private fun google(number: Long) = account(number, AccountAsk.Google(Secret("nonce")))
    private fun passkey(number: Long) = account(number, AccountAsk.Passkey(Secret("{}")))

    private fun web(number: Long, address: String = "https://github.com/login/oauth/authorize?state=1"): Errand<String> {
        lateinit var errand: Errand<String>
        errand = BrowserErrand(number, Secret(address), browsers) { hears({ errand }, "$number ${word(it)}") }
        return errand
    }

    private fun word(answer: AndroidAnswer) = when (answer) {
        is AndroidAnswer.Passkey -> "passkey ${answer.json.text}"
        is AndroidAnswer.Google -> "google ${answer.token.text}"
        AndroidAnswer.Cancelled -> "cancelled"
        AndroidAnswer.NotAvailable -> "not available"
    }

    private fun asks(vararg errands: Errand<String>) {
        this.errands = errands.toList()
        desk.wanted(this.errands)
        time.live(50)
    }

    /** Something lies over our screen for a while, or the person is in another app. */
    private fun awayFor(span: Long, screen: String = "one") {
        desk.paused(screen)
        time.live(span)
        desk.resumed(screen)
    }

    private fun says(what: Any) = last.says(what)
    private fun ends(number: Int) = says(FingerSays.Ended(number))

    // ---- One at a time, and only in front ----

    @Test
    fun `Android dismissing a removal check answers without retrying the old prompt`() {
        desk.resumed("one")
        asks(check(1, retryInterruptions = false))
        ends(FingerNumber.CANCELED)
        assertEquals(listOf("1 failed"), heard)
        awayFor(500)
        time.live(500)
        assertEquals(1, pages.size)
    }

    @Test
    fun `a removal check that runs out of time isn't the person's no`() {
        desk.resumed("one")
        asks(check(1, retryInterruptions = false))
        ends(FingerNumber.TIMEOUT)
        assertEquals(listOf("1 failed"), heard)
    }

    @Test
    fun `nothing opens before one of our screens is in front`() {
        asks(check(1))
        assertEquals(0, pages.size)
        desk.resumed("one")
        time.live(50)
        assertEquals(listOf("finger on one"), pages.map { it.name })
    }

    @Test
    fun `the lowest number is first, and the next page waits for the end of the one before`() {
        desk.resumed("one")
        asks(google(5), check(3))
        assertEquals("finger on one", last.name)
        time.live(600_000)
        assertEquals("a person may take as long as they like", 1, pages.size)
        ends(10)
        time.live(50)
        assertEquals(listOf("finger on one", "account on one"), pages.map { it.name })
        says(AccountSays.Google(Secret("token")))
        assertEquals(listOf("3 cancelled", "5 google token"), heard)
    }

    @Test
    fun `a page that isn't ready before our screen goes opens on the next screen`() {
        beginsAfter = 200
        desk.resumed("one")
        asks(check(1))
        desk.paused("one")
        time.live(500)
        assertEquals(0, pages.size)
        desk.resumed("two")
        time.live(500)
        assertEquals(listOf("finger on two"), pages.map { it.name })
    }

    // ---- A sheet that the core takes back ----

    @Test
    fun `a sheet that the core takes back closes and is never answered`() {
        desk.resumed("one")
        asks(check(1))
        asks(check(2))
        assertTrue(pages[0].isClosed)
        assertEquals("Android hasn't said yet that it's gone", 1, pages.size)
        pages[0].says(FingerSays.Passed(signature))
        time.live(50)
        assertEquals(2, pages.size)
        pages[0].says(FingerSays.Passed(signature))
        assertEquals(emptyList<String>(), heard)
    }

    @Test
    fun `a closed page of which Android says nothing holds the next one up for a second`() {
        desk.resumed("one")
        asks(check(1))
        asks(check(2))
        time.live(SETTLES - 51)
        assertEquals(1, pages.size)
        time.live(51)
        assertEquals(2, pages.size)
    }

    @Test
    fun `google's page that nobody needs any more keeps its place until it's gone`() {
        desk.resumed("one")
        asks(google(1))
        desk.paused("one")
        asks(check(2))
        time.live(60_000)
        assertEquals(1, pages.size)
        desk.resumed("one")
        // One page of Google's ends and the next one comes.
        time.live(500)
        desk.paused("one")
        time.live(5_000)
        assertEquals(1, pages.size)
        desk.resumed("one")
        time.live(SETTLES + 50)
        assertEquals(listOf("account on one", "finger on one"), pages.map { it.name })
        pages[0].says(AccountSays.Google(Secret("late")))
        assertEquals(emptyList<String>(), heard)
    }

    @Test
    fun `a sheet that is taken back while its page is prepared never opens`() {
        beginsAfter = 200
        desk.resumed("one")
        asks(check(1))
        asks()
        time.live(1_000)
        assertEquals(0, pages.size)
    }

    // ---- Our screen goes, or is made anew ----

    @Test
    fun `a finger's page opens once more on each new screen, and google's only once`() {
        val screens = List(7) { "screen $it" }
        desk.resumed(screens[0])
        asks(check(1))
        for (turn in 1..5) {
            desk.paused(screens[turn - 1])
            desk.destroyed(screens[turn - 1])
            // What Android says of it can come in between.
            if (turn % 2 == 0) ends(5)
            desk.resumed(screens[turn])
            time.live(50)
            assertEquals("finger on ${screens[turn]}", last.name)
            assertEquals(turn + 1, pages.size)
        }
        ends(10)
        assertEquals("the turns don't count", listOf("1 cancelled"), heard)

        asks(google(2))
        val google = last
        desk.paused(screens[5])
        desk.destroyed(screens[5])
        desk.resumed(screens[6])
        time.live(5_000)
        assertTrue("another page has opened", last === google)
        google.says(AccountSays.Google(Secret("token")))
        assertEquals("2 google token", heard.last())
    }

    @Test
    fun `when nobody has decided, the page comes back with our screen, at most twice`() {
        desk.resumed("one")
        asks(check(1))
        for (round in 1..2) {
            desk.paused("one")
            ends(5)
            time.live(60_000)
            assertEquals("not while the person is elsewhere", round, pages.size)
            desk.resumed("one")
            time.live(50)
            assertEquals(round + 1, pages.size)
        }
        assertEquals(emptyList<String>(), heard)
        ends(5)
        assertEquals(listOf("1 failed"), heard)
        assertEquals("nothing of it goes on", 3, pages.size)
    }

    /** A dark display first ends the page and then our screen. Opening it again in between would use up the tries. */
    @Test
    fun `a page that was cancelled in front of our screen waits a second`() {
        desk.resumed("one")
        asks(check(1))
        ends(5)
        time.live(300)
        desk.paused("one")
        time.live(60_000)
        assertEquals(1, pages.size)
        desk.resumed("one")
        time.live(50)
        assertEquals(2, pages.size)
        ends(5)
        time.live(SETTLES + 50)
        assertEquals("our screen has stayed in front, for example because of another app's page for a finger", 3, pages.size)
    }

    @Test
    fun `a page that Android has closed without a word opens again after a second`() {
        desk.resumed("one")
        asks(check(1))
        awayFor(10_000)
        time.live(SETTLES - 1)
        assertEquals(1, pages.size)
        time.live(1 + SETTLES + 50)
        assertTrue(pages[0].isClosed)
        assertEquals(2, pages.size)
        repeat(3) {
            awayFor(10_000)
            time.live(3 * SETTLES)
        }
        assertEquals(listOf("1 failed"), heard)
    }

    // ---- What Android's numbers mean ----

    /** The numbers are written out as Android's documentation of `BiometricPrompt` has them. */
    @Test
    fun `every end of a finger's page`() {
        val expected = mapOf(
            10 to "cancelled", 13 to "cancelled", 3 to "cancelled",
            7 to "failed", 9 to "failed",
            11 to "no screen lock", 12 to "no screen lock", 14 to "no screen lock",
            // Too weak a sensor for the task, no room, a fault of the maker's, an update that is due, and one that nobody knows.
            2 to "failed", 4 to "failed", 8 to "failed", 15 to "failed", 99 to "failed",
        )
        desk.resumed("one")
        for ((number, word) in expected) {
            asks(check(number.toLong()))
            ends(number)
            ends(number)
            assertEquals("$number $word", heard.last())
            assertTrue("the record has the number: ${record.last()}", record.last().startsWith("check: ") && "($number)" in record.last())
        }
        assertEquals(expected.size, heard.size)
    }

    @Test
    fun `hardware that isn't free gets a second try`() {
        desk.resumed("one")
        asks(check(1))
        ends(1)
        assertEquals(emptyList<String>(), heard)
        time.live(SETTLES + 50)
        assertEquals(2, pages.size)
        ends(1)
        assertEquals(listOf("1 not now"), heard)
    }

    @Test
    fun `a page that has passed gives its own signature back, and one without a signature has failed`() {
        desk.resumed("one")
        asks(check(1))
        says(FingerSays.Passed(signature))
        asks(check(2))
        says(FingerSays.Passed(null))
        assertEquals(listOf("1 confirmed true", "2 failed"), heard)
    }

    @Test
    fun `without a signature to begin with no page opens, and the next sheet is next`() {
        signature = null
        desk.resumed("one")
        asks(check(1), google(2))
        assertEquals(listOf("account on one"), pages.map { it.name })
        assertEquals("the core has answered itself", emptyList<String>(), heard)
    }

    @Test
    fun `every end of a passkey and of google's list`() {
        val expected = mapOf(
            AccountEnd.Closed to "cancelled", AccountEnd.NoneThere to "not available", AccountEnd.NoProvider to "not available",
            AccountEnd.NotSupported to "not available", AccountEnd.AnotherKind to "not available", AccountEnd.Refused to "not available",
            AccountEnd.Unknown to "not available",
        )
        desk.resumed("one")
        for ((end, word) in expected) {
            asks(passkey(1))
            says(AccountSays.Ended(end))
            assertEquals("1 $word", heard.last())
            assertEquals("passkey: ${end.inRecord}", record.last())
        }
        assertEquals("only the one that has a second try is missing", AccountEnd.entries.toSet() - AccountEnd.Interrupted, expected.keys)
        asks(passkey(2))
        says(AccountSays.Google(Secret("token")))
        asks(google(3))
        says(AccountSays.Passkey(Secret("{}")))
        assertEquals(listOf("2 not available", "3 not available"), heard.takeLast(2))
        asks(passkey(4))
        says(AccountSays.Passkey(Secret("{\"id\":1}")))
        assertEquals("4 passkey {\"id\":1}", heard.last())
        assertFalse("nothing of an answer is in the record", record.any { "token" in it || "{" in it })
    }

    @Test
    fun `an interrupted one gets a second try after a second`() {
        desk.resumed("one")
        asks(google(1))
        desk.paused("one")
        says(AccountSays.Ended(AccountEnd.Interrupted))
        desk.resumed("one")
        time.live(SETTLES - 100)
        assertEquals(1, pages.size)
        time.live(200)
        assertEquals(2, pages.size)
        says(AccountSays.Ended(AccountEnd.Interrupted))
        assertEquals(listOf("1 not available"), heard)
    }

    @Test
    fun `google's page may stay for ever, but our screen waits only half a minute for a word`() {
        desk.resumed("one")
        asks(google(1))
        time.live(20_000)
        awayFor(3_600_000)
        time.live(GIVES_UP - 1)
        assertEquals(emptyList<String>(), heard)
        time.live(1)
        assertEquals(listOf("1 not available"), heard)
        assertTrue(last.isClosed)
        says(AccountSays.Google(Secret("late")))
        assertEquals(1, heard.size)
    }

    // ---- The browser ----

    @Test
    fun `a closed tab is a no after a second`() {
        desk.resumed("one")
        asks(web(1))
        assertEquals("browser on one", last.name)
        time.live(3_000)
        awayFor(60_000)
        time.live(SETTLES - 1)
        assertEquals(emptyList<String>(), heard)
        time.live(1)
        assertEquals(listOf("1 cancelled"), heard)
    }

    @Test
    fun `a tab that comes back with an address isn't answered, however long the core takes`() {
        desk.resumed("one")
        asks(web(1))
        desk.paused("one")
        time.live(60_000)
        desk.addressCame()
        desk.resumed("one")
        time.live(60_000)
        assertEquals(emptyList<String>(), heard)
        assertEquals(1, pages.size)
        asks(check(2))
        assertEquals("others can open again", "finger on one", last.name)
    }

    @Test
    fun `coming back from a browser of its own means nothing, and it isn't opened twice`() {
        browser = Browser("some.browser", isTab = false)
        desk.resumed("one")
        val web = web(1)
        asks(web)
        awayFor(60_000)
        time.live(600_000)
        assertEquals(emptyList<String>(), heard)
        assertEquals(1, pages.size)
        asks(web, check(2))
        assertEquals("finger on one", last.name)
    }

    @Test
    fun `no browser, a tab that never comes, and an address that isn't ours`() {
        desk.resumed("one")
        browser = null
        asks(web(1))
        assertEquals(listOf("1 not available"), heard)
        browser = Browser("some.browser", isTab = true)
        asks(web(2))
        time.live(GIVES_UP)
        assertEquals("2 not available", heard.last())
        val before = pages.size
        asks(web(3, "https://github.com.evil.example/login"))
        assertEquals("3 not available", heard.last())
        assertEquals(before, pages.size)
        assertFalse(record.any { "evil" in it })
    }

    @Test
    fun `a page that can't even be opened has failed`() {
        desk.resumed("one")
        val broken = object : AccountPage<String> {
            override fun open(screen: String, ask: AccountAsk, says: (AccountSays) -> Unit) = throw IllegalStateException("a secret word")
        }
        asks(AccountErrand(1, AccountAsk.Google(Secret("nonce")), broken) { heard += word(it) })
        assertEquals(listOf("not available"), heard)
        assertEquals("google: java.lang.IllegalStateException", record.last())
    }
}
