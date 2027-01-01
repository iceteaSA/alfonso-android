package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.Became
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.ShareTo

/** The words for sharing something from another app. */
object ShareWords {
    /**
     * What has become of the message to one Fonso or into one room. For a refusal the core supplies the reason separately.
     *
     * @param name the name of the Fonso or the room.
     */
    fun became(became: Became, name: String?): Sentence {
        val to = nameOf(name) ?: return becameWithoutName(became)
        return when (became) {
            Became.Sending -> say(R.string.share_sending, to)
            is Became.Later -> became.computer.named()?.let { say(R.string.share_later, to, it) } ?: say(R.string.share_later_somewhere, to)
            Became.Sent -> say(R.string.share_sent, to)
            is Became.Refused -> say(R.string.share_refused, to)
            Became.MayHaveArrived -> say(R.string.share_maybe, to)
            Became.Gone -> say(R.string.share_gone, to)
        }
    }

    private fun becameWithoutName(became: Became): Sentence = when (became) {
        Became.Sending -> say(R.string.share_sending_unknown)
        is Became.Later -> became.computer.named()?.let { say(R.string.share_later_unknown, it) } ?: say(R.string.share_later_somewhere_unknown)
        Became.Sent -> say(R.string.share_sent_unknown)
        is Became.Refused -> say(R.string.share_refused_unknown)
        Became.MayHaveArrived -> say(R.string.share_maybe_unknown)
        Became.Gone -> say(R.string.share_gone_unknown)
    }

    /** The same below its name, when something went to several at once. */
    fun row(became: Became, name: String?): Sentence? = when (became) {
        Became.Sending -> say(R.string.post_sending)
        Became.Sent -> say(R.string.talk_sent)
        is Became.Later -> became.computer.named()?.let { say(R.string.share_later_row, it) } ?: say(R.string.share_later_row_somewhere)
        is Became.Refused -> null
        Became.MayHaveArrived, Became.Gone -> became(became, name)
    }

    /** The label before the core's reason in a list of targets. */
    fun notSent(why: Sentence): Sentence = say(R.string.share_not_sent, Filling.Words(why))

    /**
     * Where what was refused is now. The reasons are those of the chat and speak of changing it or sending it again, which nobody can do in the
     * sheet. Null when nothing was refused: what may have arrived mustn't be sent again, and what isn't on the phone any more can't be. A room that
     * has closed takes nothing more, so there it's only said where the words are.
     */
    fun whereItIs(sent: List<Pair<ShareTo, Became>>): Sentence? {
        val refused = sent.mapNotNull { (to, became) -> (became as? Became.Refused)?.let { to to it.roomHasEnded } }
        val open = refused.filterNot { (_, roomHasEnded) -> roomHasEnded }
        return when {
            refused.isEmpty() -> null
            open.isEmpty() -> say(R.string.share_stays_in_room)
            open.all { (to, _) -> to is ShareTo.Room } -> say(R.string.share_is_in_room)
            else -> say(R.string.share_is_in_chat)
        }
    }

    /** What a room is, and on which computer when there are several. */
    fun room(computer: ComputerName?): Sentence = say(R.string.room_channel).then(computer.named()?.let { say(R.string.name_alone, it) })

    /** That rooms can't take what is shared. Null when they can. */
    fun rooms(hasPhotos: Boolean, hasFiles: Boolean): Sentence? = when {
        hasPhotos && hasFiles -> say(R.string.share_rooms_words)
        hasPhotos -> say(R.string.share_rooms_photos)
        hasFiles -> say(R.string.share_rooms_files)
        else -> null
    }

    fun photos(count: Int): Sentence = count(R.plurals.share_photos, count.toLong())
    fun files(count: Int): Sentence = count(R.plurals.share_files, count.toLong())

    /**
     * How the words of another app begin, in one paragraph. They can be as long as a book, and no more of them is looked at than what is shown.
     * Null when nothing of them can be seen.
     */
    fun beginning(texts: List<String>): Sentence? {
        val some = StringBuilder()
        for (text in texts) {
            if (some.length >= LOOKED_AT) break
            some.append(text, 0, minOf(text.length, LOOKED_AT)).append(' ')
        }
        val name = nameOf(some.toString()) ?: return null
        if (name.text.length <= SHOWN) return say(R.string.name_alone, name)
        val end = name.text.lastIndexOf(' ', SHOWN).takeIf { it > SHOWN / 2 } ?: name.text.offsetByCodePoints(0, name.text.codePointCount(0, SHOWN) - 1)
        return say(R.string.name_alone, Filling.Name(name.text.substring(0, end).trimEnd() + "…"))
    }

    private const val LOOKED_AT = 600

    /** About three lines beside a sign. */
    private const val SHOWN = 110

    /** What stands in place of the Fonsos and rooms when there are none to choose. */
    fun nobody(search: String): Sentence = quoted(search)?.let { say(R.string.share_no_match, it) } ?: say(R.string.share_no_fonsos)

    /** That one more can't be chosen. */
    fun tooMany(limit: Long): Sentence = say(R.string.share_target_limit, number(limit))
}
