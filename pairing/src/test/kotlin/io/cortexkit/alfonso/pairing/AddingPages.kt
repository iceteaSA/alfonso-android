package io.cortexkit.alfonso.pairing

import io.cortexkit.alfonso.bridge.AddingButton
import io.cortexkit.alfonso.bridge.AddingMark
import io.cortexkit.alfonso.bridge.AddingPage
import io.cortexkit.alfonso.bridge.BeforeAdding
import io.cortexkit.alfonso.bridge.addcomputerpage.Field
import io.cortexkit.alfonso.bridge.addcomputerpage.Ground
import io.cortexkit.alfonso.bridge.addcomputerpage.Look
import io.cortexkit.alfonso.bridge.addcomputerpage.PageWords
import io.cortexkit.alfonso.bridge.addcomputerpage.Press
import io.cortexkit.alfonso.bridge.addcomputerpage.RowKey
import io.cortexkit.alfonso.bridge.addcomputerpage.RowWords
import io.cortexkit.alfonso.bridge.addcomputerpage.Says
import io.cortexkit.alfonso.bridge.addcomputerpage.Title
import io.cortexkit.alfonso.bridge.sentences.Language
import io.cortexkit.alfonso.bridge.sentences.Piece
import io.cortexkit.alfonso.bridge.sentences.Sentence

/**
 * The pages of the sheet that adds a computer, in every language of the app. The files in `resources/adding` are a copy of those with which the shared rules
 * check their words (`crates/add-computer-page/tests/pages`), without the pages for a tablet and for a computer. So the pictures show the real sentences,
 * and need no core.
 */
internal object AddingPages {
    val languages = mapOf(
        "en" to Language.English, "tr" to Language.Turkish, "de" to Language.German, "fr" to Language.French, "es" to Language.Spanish, "zh" to Language.SimplifiedChinese,
    )

    private class Button(val sort: String, val words: String)
    private class Row(val name: String, var says: String? = null)
    private class State {
        val lines = ArrayList<Pair<String, String>>()
        val rows = ArrayList<Row>()
        fun all(sort: String) = lines.filter { it.first == sort }.map { it.second }
        fun one(sort: String) = all(sort).singleOrNull()
        val buttons get() = lines.filter { it.first in SORTS }.map { Button(it.first, it.second) }
    }

    private val read = languages.keys.associateWith(::read)

    /** What the states are called, in the order in which a person comes to them. */
    val states: List<String> = read.getValue("en").keys.toList()

    /** What stands on the setup page above the button for the sheet, in `before-<language>.txt`: the sentences, the two names in them, and the button. */
    fun before(language: String): BeforeAdding {
        val lines = checkNotNull(javaClass.getResource("/adding/before-$language.txt")).readText().trim().lines()
        val (text, computers, addPhone, button) = lines.map { Sentence(languages.getValue(language), listOf(Piece.Words(it))) }
        return BeforeAdding(text, computers, addPhone, button)
    }

    private fun read(language: String): Map<String, State> {
        val text = checkNotNull(javaClass.getResource("/adding/$language.txt")).readText()
        return text.trim().split("\n\n").associate { block ->
            val lines = block.lines()
            val state = State()
            for (line in lines.drop(1)) when {
                line.startsWith("     -    ") -> state.rows += Row(line.substring(10))
                line.startsWith("             ") -> state.rows.last().says = line.trim()
                else -> state.lines += line.trim().split(Regex(" +"), 2).let { (sort, words) -> sort to words }
            }
            lines.first() to state
        }
    }

    /**
     * @param number of the first button. The second one has the next.
     * @param name in the place of “Test Mac”.
     */
    fun page(state: String, language: String = "en", number: Long = 1, name: String? = null): AddingPage {
        val its = read.getValue(language).getValue(state)
        val english = read.getValue("en").getValue(state)
        fun sentence(words: String) = Sentence(languages.getValue(language), listOf(Piece.Words(if (name == null) words else words.replace("Test Mac", name))))
        val kind = kindOf(state)
        val buttons = its.buttons.zip(english.buttons) { button, in_english -> button to PRESSES.getValue(in_english.words) }
        // While the computer is looked for, the only button is the one that leaves, and it stands where it stood.
        val slots = if (state == "looking") listOf(null) + buttons else buttons
        fun button(at: Int) = slots.getOrNull(at)?.let { (button, press) ->
            val checks = button.sort == "check" || button.sort == "gray" && (press == Press.Add || press == Press.Connect)
            AddingButton(number + at, press, if (press == Press.Close && at == 0) Look.Strong else if (press == Press.Done && at == 1) Look.Plain else lookOf(press), works = button.sort != "gray", checks)
        }
        fun keyOf(at: Int) = if (at == its.rows.lastIndex) RowKey.ThisDevice else RowKey.Computer("key $at")
        return AddingPage(
            life = 7, kind, if (its.one("strong") != null || state == "almost done") Ground.Warning else Ground.Usual, its.one("field")?.let(Field::valueOf),
            PageWords(
                sentence(its.one("title")!!), its.one("strong")?.let(::sentence), its.all("text").map(::sentence), its.one("heading")?.let(::sentence),
                its.rows.mapIndexed { at, row -> RowWords(keyOf(at), sentence(row.name), row.says?.let(::sentence)) },
                its.all("below").map(::sentence), its.one("note")?.let(::sentence),
                slots.getOrNull(0)?.let { sentence(it.first.words) }, slots.getOrNull(1)?.let { sentence(it.first.words) },
            ),
            later = if (kind != Title.Add && kind != Title.Connect) null else later(state, kind, language, name),
            marks = english.rows.mapIndexed { at, row -> AddingMark(keyOf(at), row.says?.let { if (it == "didn’t take it") Says.NotTaken else Says.OnNow }) },
            main = button(0), second = button(1), waitsToBeDrawn = kind == Title.Removing || kind == Title.WasAdded,
        )
    }

    /** The words that come into the same places after the yes, which a real page of the question carries with it. */
    private fun later(question: String, kind: Title, language: String, name: String?): PageWords {
        val isFar = read.getValue("en").getValue(question).one("strong") != null
        val isAlone = read.getValue("en").getValue(question).rows.isEmpty()
        val end = page(if (kind == Title.Connect) "can connect" else if (isFar || isAlone) "done, another network" else "done", language, name = name).words
        val armed = if (kind == Title.Connect) "only connect, another network, after the first press" else "another network, after the first press"
        val main = if (!isFar) null else read.getValue(language).getValue(armed).buttons.first().words
        return end.copy(main = main?.let { Sentence(languages.getValue(language), listOf(Piece.Words(it))) })
    }

    private fun kindOf(state: String) = when {
        state == "connecting" -> Title.Connecting
        state == "can connect" -> Title.CanConnect
        state.startsWith("adding") || state == "almost done" -> Title.Adding
        state.startsWith("done") -> Title.Added
        state.startsWith("removing") -> Title.Removing
        state.startsWith("the card") -> Title.WasAdded
        state == "removed" -> Title.Removed
        state.startsWith("only connect") || state.endsWith("it only gets connected") -> Title.Connect
        states.indexOf(state) in states.indexOf("the same network")..states.indexOf("the device has no lock") -> Title.Add
        else -> Title.AddAComputer
    }

    private fun lookOf(press: Press) = when (press) {
        Press.Continue, Press.OpenSettings, Press.Add, Press.Connect, Press.Done, Press.ScanAgain, Press.OpenComputers, Press.SignIn -> Look.Strong
        Press.DontAdd, Press.NotNow, Press.Remove, Press.NotMe -> Look.Red
        else -> Look.Plain
    }

    private val SORTS = setOf("button", "check", "gray")

    /** The files have only the words of a button, and in English each of them means one thing. */
    private val PRESSES = mapOf(
        "Type the code instead" to Press.TypeInstead, "Cancel" to Press.Cancel, "Open Settings" to Press.OpenSettings, "Type the code" to Press.TypeCode,
        "Continue" to Press.Continue, "Add" to Press.Add, "Don’t add" to Press.DontAdd, "Add it anyway" to Press.AddAnyway, "Press again to add it" to Press.PressAgainToAdd,
        "Connect" to Press.Connect, "Not now" to Press.NotNow, "Connect it anyway" to Press.ConnectAnyway, "Press again to connect it" to Press.PressAgainToConnect,
        "Close" to Press.Close, "Done" to Press.Done, "Open “Test Mac”" to Press.Open, "Remove" to Press.Remove, "Scan again" to Press.ScanAgain,
        "Open the list of computers" to Press.OpenComputers, "Sign in" to Press.SignIn,
        "That wasn’t me: remove it" to Press.NotMe,
    )
}
