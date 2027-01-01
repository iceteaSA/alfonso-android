package io.cortexkit.alfonso.writing

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FieldFacts
import io.cortexkit.alfonso.bridge.FieldWords
import io.cortexkit.alfonso.bridge.FileField
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.InField
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnCommands
import io.cortexkit.alfonso.bridge.PageInput
import io.cortexkit.alfonso.bridge.Refused
import io.cortexkit.alfonso.bridge.RoomId
import io.cortexkit.alfonso.bridge.SentWords
import io.cortexkit.alfonso.bridge.WritingField
import io.cortexkit.alfonso.bridge.chat.Stops
import io.cortexkit.alfonso.bridge.commands.CommandKey
import io.cortexkit.alfonso.bridge.files.File
import io.cortexkit.alfonso.bridge.outbox.RequestTooLong
import io.cortexkit.alfonso.exchange.Added
import io.cortexkit.alfonso.ui.passageOf
import io.cortexkit.alfonso.ui.quotesIn
import io.cortexkit.alfonso.voice.Hold
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class WritingTest {
    private val juniper = Field.Fonso(FonsoId("juniper"))
    private val studio = ComputerKey("studio")
    private val core = PlayedCore()
    private val time = PlayedTime()
    private var now = 5_000L
    private val refused = End.Refused(Refused.StorageFull)

    private fun writing(field: Field = juniper) = Writing(field, core, time) { now }.apply { computer = studio }
    private fun opened(end: End = draft()): Writing {
        core.startsAnew()
        return writing().apply { opens(); core.answers<Kind.ReadDraft>(end) }
    }
    private val Writing.words get() = text.text.toString()
    private fun edition(number: Long) = FieldFacts(WritingField.Message(juniper), number, null, null, trouble = null, hasButton = true, inRoom = null, left = null, tooManyBytes = null, recordingOn = null, recordingComputer = null)

    @Test
    fun `half a second after the last letter the core has the words, and never two savings at once`() {
        val its = opened()
        for (letter in "Hello") {
            its.types("$letter")
            time.goes(400)
        }
        assertEquals("not while somebody types", 0, core.count<Kind.Draft>())
        time.goes(100)
        assertEquals("Hello", core.last<Kind.Draft>().text)
        its.types(" Ada")
        time.goes(5_000)
        assertEquals("the first one isn't answered", 1, core.count<Kind.Draft>())
        core.answers<Kind.Draft>(End.Done)
        assertEquals("Hello Ada", core.last<Kind.Draft>().text)
        core.answers<Kind.Draft>(End.Done)
        time.goes(5_000)
        its.leaves()
        assertEquals("nothing new", 2, core.count<Kind.Draft>())
    }

    @Test
    fun `whoever leaves right after a letter loses nothing`() {
        val its = opened()
        its.types("H")
        its.leaves()
        assertEquals("H", core.last<Kind.Draft>().text)
    }

    @Test
    fun `letters before the draft is here stand below it`() {
        val its = writing()
        its.opens()
        its.types("And the map")
        time.goes(1_000)
        assertEquals("nobody knows yet over what they were written", 0, core.count<Kind.Draft>())
        core.answers<Kind.ReadDraft>(draft("The sign is fine."))
        assertEquals("The sign is fine.\n\nAnd the map", its.words)
        assertEquals(its.words, core.last<Kind.Draft>().text)
    }

    @Test
    fun `spoken words come while somebody types, and both are there`() {
        val its = opened(draft("See you", edition = 1))
        its.cursorToEnd()
        its.hears(edition(2))
        its.types(", Ada")
        core.answers<Kind.ReadDraft>(draft("Hello. See you", edition = 2))
        assertEquals("Hello. See you, Ada", its.words)
        val saved = core.last<Kind.Draft>()
        assertEquals("Hello. See you, Ada" to 2L, saved.text to saved.edition)
    }

    @Test
    fun `a saving over old words is refused, and then both are joined`() {
        val its = opened(draft("See you", edition = 1))
        its.cursorToEnd()
        its.types(", Ada")
        time.goes(500)
        core.answers<Kind.Draft>(End.Refused(Refused.Changed))
        core.answers<Kind.ReadDraft>(draft("Hello. See you", edition = 2))
        assertEquals("Hello. See you, Ada", its.words)
        assertEquals(2L, core.last<Kind.Draft>().edition)
    }

    @Test
    fun `one message is sent once, and the next letters belong to the next one`() {
        val its = opened()
        its.types("Order it")
        its.send()
        assertEquals("", its.words)
        its.send()
        its.types("And")
        its.send()
        assertEquals("the first one has no answer yet", 1, core.count<Kind.Send>())
        assertEquals("And", its.words)
        core.answers<Kind.Send>(End.Done)
        assertEquals("And", its.words)
        assertEquals("And", core.last<Kind.Draft>().text)
        its.send()
        assertEquals(listOf("Order it", "And"), core.all.mapNotNull { (it.kind as? Kind.Send)?.message?.text })
    }

    @Test
    fun `what the core refuses comes back in front of the newer words`() {
        val its = opened()
        its.types("Order it")
        its.send()
        its.types("And")
        core.answers<Kind.Send>(refused)
        assertEquals("Order it\n\nAnd", its.words)
        assertEquals(Remark.Ended(refused), its.remark)
        assertEquals(its.words, core.last<Kind.Draft>().text)
    }

    @Test
    fun `words that the core puts in while a message is on its way are in the field, and nothing twice`() {
        val its = opened()
        its.types("Order it")
        its.leaves()
        core.answers<Kind.Draft>(End.Done)
        its.send()
        core.answers<Kind.Send>(End.Refused(Refused.Changed))
        core.answers<Kind.ReadDraft>(draft("Order it today", edition = 3))
        assertEquals("Order it today", its.words)
        assertNull("the person sees it", its.remark)
    }

    @Test
    fun `spoken words behind a sent message don't bring the letters twice`() {
        val its = opened()
        its.types("Order it")
        its.send()
        its.types("And")
        time.goes(500)
        core.answers<Kind.Send>(End.Done)
        while (core.waiting().any { it.kind is Kind.Draft }) core.answers<Kind.Draft>(End.Done)
        its.hears(edition(4))
        core.answers<Kind.ReadDraft>(draft("And the map", edition = 4))
        assertEquals("And the map", its.words)
    }

    @Test
    fun `the files of a message that is on its way don't come back`() {
        val photo = file("photo")
        val its = opened(End.Draft(InField("", 100, 0, null, null, false, listOf(photo), null, null)))
        its.hears(edition(1))
        its.send()
        assertEquals(listOf(photo.id), core.last<Kind.Send>().message.files)
        core.answers<Kind.ReadDraft>(End.Draft(InField("", 100, 0, null, null, false, listOf(photo), null, null)))
        assertEquals(emptyList<Any>(), its.files)
        core.answers<Kind.Send>(refused)
        assertEquals(listOf(photo), its.files)
    }

    @Test
    fun `what was drawn on a photo stands and is sent in its place`() {
        val (one, two, new) = listOf(file("one"), file("two"), file("new"))
        fun has(vararg all: File) = End.Draft(InField("", 100, 0, null, null, false, all.toList(), null, null))
        val its = opened(has(one, two))
        its.added(listOf(Added(1, FileField.Draft(juniper), Added.State.There(new, onlyFirstPicture = false, instead = one.id))))
        assertEquals(listOf(new, two), its.files)
        core.answers<Kind.ReadDraft>(has(two, new))
        assertEquals("the core has it at the end", listOf(new, two), its.files)
        its.send()
        assertEquals(listOf(new.id, two.id), core.last<Kind.Send>().message.files)
    }

    @Test
    fun `a text that the core finds too long comes back, and the next letter takes the word about it away`() {
        for (why in listOf(Refused.TooLong, Refused.MessageTooLong(RequestTooLong(100_100, 64_000)))) {
            val its = opened()
            its.types("a".repeat(100_001))
            its.send()
            core.answers<Kind.Send>(End.Refused(why))
            assertEquals(Remark.Ended(End.Refused(why)), its.remark)
            assertEquals(100_001, its.words.length)
            its.types("a".repeat(9))
            assertNull(its.remark)
        }
    }

    // ---- Quotes ----

    @Test
    fun `a quote stands at the end with a line for the answer, and the same one only once`() {
        val its = opened()
        its.quotes("  It’s level apart from one short ramp.\n\nAnd dry. ")
        val quote = "> It’s level apart from one short ramp.\n>\n> And dry.\n\n"
        assertEquals(quote, its.words)
        assertEquals(quote.length, its.text.selection.end)
        its.types("How steep is it?")
        its.quotes("It’s level apart from one short ramp.\n\nAnd dry.")
        assertEquals("$quote" + "How steep is it?", its.words)
        assertEquals("the keyboard comes both times", 2, its.asks)
        its.quotes("Clear weather")
        assertEquals("$quote" + "How steep is it?\n\n> Clear weather\n\n", its.words)
        its.save()
        assertEquals("the core has what goes out", its.words, core.last<Kind.Draft>().text)
    }

    @Test
    fun `words of the core that come while quotes stand there leave them whole`() {
        val its = opened(draft("> One\n\nYes\n\n> Two\n\n", edition = 1))
        its.types("No")
        its.hears(edition(2))
        core.answers<Kind.ReadDraft>(draft("> One\n\nYes\n\n> Two\n\nSpoken", edition = 2, at = 200))
        assertEquals(listOf("One", "Two"), quotesIn(its.words).map { passageOf(its.words, it) })
        assertEquals(true, "No" in its.words && "Spoken" in its.words)
    }

    // ---- In a room ----

    private fun inRoom(answers: Long? = null, urgent: Boolean = false, text: String = "", edition: Long = 0) = End.Draft(InField(text, 100, edition, null, answers, urgent, emptyList(), null, null))
    private fun opensRoom(end: End? = inRoom()) = Writing(Field.Room(RoomId("room")), core, time) { now }.apply {
        computer = ComputerKey("key")
        opens()
        if (end != null) core.answers<Kind.ReadDraft>(end)
    }

    @Test
    fun `the core hears at once which post is answered, also without words, and when it isn't any more`() {
        val its = opensRoom()
        its.answer(7)
        assertEquals(7L, core.last<Kind.Draft>().answers)
        core.answers<Kind.Draft>(End.Done)
        its.answer(null)
        assertNull(core.last<Kind.Draft>().answers)
        assertEquals(2, core.count<Kind.Draft>())
    }

    @Test
    fun `an older draft takes nothing back that the person has chosen since it was asked for`() {
        val its = opensRoom(end = null)
        its.answer(7)
        core.answers<Kind.ReadDraft>(inRoom(answers = 3))
        assertEquals(7L, its.answers)
        assertEquals("and then the core knows it", 7L, core.last<Kind.Draft>().answers)
        assertEquals(3L, opensRoom(inRoom(answers = 3, urgent = true)).answers)
    }

    @Test
    fun `a post takes along what it answers and whether it's urgent, and brings both back when it's refused`() {
        val its = opensRoom()
        its.types("@Moss which lamp?")
        its.answer(7)
        its.turnsUrgent(true)
        its.send()
        assertEquals(7L to true, core.last<Kind.Post>().post.run { answers to urgent })
        assertEquals(null to false, its.answers to its.isUrgent)
        core.answers<Kind.Post>(refused)
        assertEquals(7L to true, its.answers to its.isUrgent)

        its.send()
        // The next post answers another one already.
        its.answer(9)
        core.answers<Kind.Post>(refused)
        assertEquals(9L to false, its.answers to its.isUrgent)
    }

    // ---- The end of the app ----

    private fun Writing.goesOn(end: End, again: Set<Long> = emptySet()): Writing {
        val left = words()
        core.startsAnew()
        return writing().also {
            if (left != null) it.opens(left, again)
            it.opens()
            core.answers<Kind.ReadDraft>(end)
        }
    }

    @Test
    fun `the app ends in the middle of a word`() {
        val its = opened(draft("See", edition = 1))
        its.cursorToEnd()
        its.types(" yo")
        assertEquals("See yo", its.goesOn(draft("See", edition = 1)).words)
    }

    @Test
    fun `ending before a draft deletion is saved does not bring the words back`() {
        val old = draft("See you", edition = 1)
        val its = opened(old)
        its.text.edit { replace(0, length, "") }
        its.typed()
        assertEquals(0, core.count<Kind.Draft>())
        assertEquals("deleted draft words came back after restart", "", its.goesOn(old).words)
    }

    @Test
    fun `an old note never takes the place of newer words`() {
        val its = opened(draft("See", edition = 1))
        its.cursorToEnd()
        its.types(" yo")
        assertEquals("the core has changed them", "See the map", its.goesOn(draft("See the map", edition = 2)).words)
        assertEquals("a newer draft", "See you", its.goesOn(draft("See you", edition = 1, at = 9_000)).words)
    }

    @Test
    fun `the app ends right after Send, and the words are sent or in the field`() {
        fun sent() = opened().apply {
            types("Order it")
            send()
            types("And")
        }
        val number = { core.all.last { it.kind is Kind.Send }.number }
        assertEquals("the core never got it", "Order it\n\nAnd", sent().goesOn(draft()).words)
        sent().goesOn(draft(), setOf(number())).let {
            assertEquals("the core does it now", "And", it.words)
            assertEquals("and the next note still has it", listOf("Order it"), it.words()!!.sent.map(SentWords::text))
            it.lastEnd(number(), refused)
            assertEquals("Order it\n\nAnd", it.words)
        }
        sent().goesOn(draft(), setOf(number())).let {
            it.lastEnd(number(), End.Done)
            assertEquals("And", it.words)
        }
    }

    @Test
    fun `an end before the draft has come keeps what the last process has left`() {
        val left = FieldWords(studio, juniper, "Order it", 4_000, 0)
        val its = writing()
        its.opens(left)
        assertEquals("Order it", its.words()?.text)
        its.types("And")
        assertEquals("Order it\n\nAnd", its.words()?.text)
        core.answers<Kind.ReadDraft>(draft())
        assertEquals("Order it\n\nAnd", its.words)
    }

    // ---- The rest ----

    @Test
    fun `a command with a slash is said with each letter, and its letters go when it's taken`() {
        val its = opened()
        fun said() = core.all.mapNotNull { ((it.kind as? Kind.OnPage)?.input as? PageInput.Commands)?.what as? OnCommands.Field }.map { it.text }
        its.chatIs(3)
        its.types("Hello")
        assertEquals("nobody's business there", emptyList<String>(), said())
        its.text.edit { replace(0, length, "") }
        its.typed()
        its.types("/")
        its.types("s")
        assertEquals(listOf("/", "/s"), said())
        its.does(3, OnCommands.Pick(CommandKey("prefrontal", "status")))
        its.emptied(3, 1)
        assertEquals("", its.words)
        its.types("Hello")
        its.emptied(3, 1)
        assertEquals("only once", "Hello", its.words)
    }

    @Test
    fun `a slash command does not clear text that was typed after the pick`() {
        val its = opened()
        its.chatIs(3)
        its.types("/s")
        its.does(3, OnCommands.Pick(CommandKey("prefrontal", "status")))
        its.text.edit { replace(0, length, "/another draft") }
        its.typed()
        its.emptied(3, 1)
        assertEquals("the command cleared a different draft", "/another draft", its.words)
    }

    @Test
    fun `a reply is stopped once`() {
        val its = opened()
        val reply = Stops("harness", "chat", "run 1")
        its.stop(reply)
        its.stop(reply)
        assertEquals(1, core.count<Kind.Tap>())
        core.answers<Kind.Tap>(End.NotSent)
        assertEquals(Remark.Ended(End.NotSent), its.remark)
        assertNull(its.stopping)
    }

    @Test
    fun `each field keeps its own words, also after the end of the app`() {
        fun all() = Writings(core, time, { now }, { Hold(1f, 400) { true } }, {}, Previews { _, _ -> })
        val moss = Field.Fonso(FonsoId("moss"))
        val room = Field.Room(RoomId("harbour"))
        val its = all()
        for ((field, words) in listOf(juniper to "For Juniper", moss to "For Moss", room to "For all")) its.of(field).writing.run {
            computer = studio
            opens()
            core.answers<Kind.ReadDraft>(draft())
            types(words)
            leaves()
            core.answers<Kind.Draft>(End.Done)
        }
        assertEquals(setOf("For Juniper", "For Moss", "For all"), its.words().map { it.text }.toSet())
        val next = all()
        next.begin(its.words(), emptySet())
        // The core has the draft of one of them, and the others are only in the note.
        for (one in core.waiting().toList()) one.then(if ((one.kind as Kind.ReadDraft).field == moss) draft("For Moss", at = 9_000) else draft())
        assertEquals("they were drafts and there are none any more, so they were sent", listOf("For Moss"), next.words().map { it.text })
    }
}
