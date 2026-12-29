package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.BoardTrouble
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.OwnAgreement
import io.cortexkit.alfonso.bridge.PostLinks
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.RoomListFacts
import io.cortexkit.alfonso.bridge.RoomPageFacts
import io.cortexkit.alfonso.bridge.RoomPart
import io.cortexkit.alfonso.bridge.rooms.Agreement
import io.cortexkit.alfonso.bridge.rooms.Answered
import io.cortexkit.alfonso.bridge.rooms.Author
import io.cortexkit.alfonso.bridge.rooms.Channel
import io.cortexkit.alfonso.bridge.rooms.Count
import io.cortexkit.alfonso.bridge.rooms.Fault
import io.cortexkit.alfonso.bridge.rooms.FormAnswer
import io.cortexkit.alfonso.bridge.rooms.Happened
import io.cortexkit.alfonso.bridge.rooms.HubTrouble
import io.cortexkit.alfonso.bridge.rooms.ListedRoom
import io.cortexkit.alfonso.bridge.rooms.Making
import io.cortexkit.alfonso.bridge.rooms.MakingState
import io.cortexkit.alfonso.bridge.rooms.Names
import io.cortexkit.alfonso.bridge.rooms.PostRow
import io.cortexkit.alfonso.bridge.rooms.Quote
import io.cortexkit.alfonso.bridge.rooms.RoomKind
import io.cortexkit.alfonso.bridge.rooms.RoomState
import io.cortexkit.alfonso.bridge.rooms.Shown
import io.cortexkit.alfonso.bridge.rooms.Way
import io.cortexkit.alfonso.bridge.rooms.Who

/** The words for the list of rooms and for one room. A post that is still on the phone has its words in [PostWords]. */
object RoomWords {
    /** What the room is called. */
    fun title(title: String?): Sentence = nameOf(title)?.let { say(R.string.name_alone, it) } ?: say(R.string.room_untitled)

    fun kind(kind: RoomKind): Sentence = when (kind) {
        RoomKind.Channel -> say(R.string.room_channel)
        RoomKind.Meeting -> say(R.string.room_meeting)
        RoomKind.Unknown -> say(R.string.room_unknown)
    }

    /** That it hasn't begun or is over. Null when it goes on. */
    fun state(state: RoomState): Sentence? = when (state) {
        RoomState.Active, RoomState.Unknown -> null
        RoomState.Convened -> say(R.string.room_not_begun)
        RoomState.Starting -> say(R.string.room_starting)
        RoomState.Adjourned -> say(R.string.room_ended)
        RoomState.Cancelled -> say(R.string.room_called_off)
        RoomState.Archived -> say(R.string.room_put_away)
    }

    /**
     * The small line below its name in the list: "Meeting · 3 members · Not started yet · studio". How many are in a channel says nothing about it.
     *
     * @param computer the one that it's read from, when there are several.
     */
    fun about(room: ListedRoom, computer: ComputerName?, now: Long): Timed {
        val members = room.memberCount?.takeIf { room.kind == RoomKind.Meeting }?.let { count(R.plurals.member_count, it) }
        val words = kind(room.kind).then(members).then(state(room.state)).then(computer?.let(::computerName))
        val silent = room.silentSince?.let { HomeWords.reach(Reach.Silent(it, SilentReason.NoAnswer), computer, now) } ?: return words.always()
        return Timed(words.then(silent.words), silent.changesAt)
    }

    /** That a room doesn't come together with its copies, in the list. */
    fun fault(fault: Fault): Sentence = when (fault) {
        Fault.Collided, Fault.Gapped, Fault.Unknown -> say(R.string.room_not_syncing)
    }

    /** The heading of a part of the list. Null for the first one, which has none. */
    fun part(part: RoomPart): Sentence? = when (part) {
        RoomPart.Making -> null
        RoomPart.Channels -> say(R.string.room_channels)
        RoomPart.Meetings -> say(R.string.room_meetings)
        RoomPart.Ended -> say(R.string.room_ended)
    }

    /** The button above the rooms that have ended. */
    fun ended(count: Long, areShown: Boolean): Sentence =
        if (areShown) say(R.string.room_hide_ended) else count(R.plurals.room_show_ended, count)

    /** What stands in place of an empty list. */
    fun empty(facts: RoomListFacts): Heading = when {
        !facts.isRead && facts.mayCome -> Heading(say(R.string.rooms_reading))
        !facts.isWhole -> Heading(say(R.string.rooms_not_whole), say(R.string.rooms_not_whole_text))
        else -> Heading(say(R.string.room_none), say(R.string.room_none_text))
    }

    /** What has become of a room that the person has made. */
    fun making(making: Making, computer: ComputerName?): Heading = when (val state = making.state) {
        is MakingState.OnItsWay -> Heading(say(if (state.waitsFor == null) R.string.room_creating else R.string.post_hub), state.waitsFor?.let { hub(it, computer) })
        is MakingState.Refused -> Heading(
            say(R.string.room_not_created),
            when (state.reason) {
                "already_exists" -> say(R.string.room_exists)
                "forbidden" -> say(R.string.room_no_right)
                else -> computer?.let { say(R.string.room_not_accepted, it.calledComputer()) } ?: say(R.string.room_not_accepted_unknown)
            },
        )
        MakingState.Unknown -> Heading(say(R.string.room_not_known))
    }

    /** Why posts to rooms on several computers wait. */
    fun hub(trouble: HubTrouble, computer: ComputerName?): Sentence = when (trouble) {
        HubTrouble.NotSetUp -> computer?.let { say(R.string.room_hub_none, it.calledComputer()) } ?: say(R.string.room_hub_none_unknown)
        HubTrouble.Unreachable -> computer?.let { say(R.string.room_hub_away, it.calledComputer()) } ?: say(R.string.room_hub_away_unknown)
        HubTrouble.Moving -> say(R.string.room_hub_moving)
        HubTrouble.Unknown -> say(R.string.room_hub_waits)
    }

    /** The small badges: "@2" and "12". */
    fun namesYou(count: Count): Sentence = when (count) {
        is Count.Exactly -> say(R.string.room_names_you, number(count.number))
        Count.Over99 -> say(R.string.room_names_you_many)
    }

    fun unread(count: Count): Sentence = when (count) {
        is Count.Exactly -> say(R.string.name_alone, number(count.number))
        Count.Over99 -> say(R.string.room_many)
    }

    /** The same for somebody who hears them: "2 mentions · 12 unread". Null when there are none. */
    fun spoken(namesYou: Count?, unread: Count?): Sentence? {
        val named = when (namesYou) {
            null -> null
            is Count.Exactly -> count(R.plurals.room_mentions, namesYou.number)
            Count.Over99 -> say(R.string.room_mentions_many)
        }
        val all = when (unread) {
            null -> null
            is Count.Exactly -> say(R.string.room_unread, number(unread.number))
            Count.Over99 -> say(R.string.room_unread_many)
        }
        return named?.then(all) ?: all
    }

    // ---- One room ----

    /**
     * One line above the rows: why nothing comes or nothing can be sent. The most important one. Null when all is well.
     *
     * @param hasRows some of the room is there to be read. Then it's only said that nothing new comes, and never that it can't be read.
     */
    fun note(facts: RoomPageFacts, hasRows: Boolean): Sentence? = when {
        facts.fault != null -> say(R.string.room_stopped_syncing)
        facts.trouble != null -> trouble(facts.trouble!!, facts.computerName, hasRows)
        facts.hub != null -> hub(facts.hub!!, facts.computerName)
        facts.isBehind -> say(R.string.room_behind)
        else -> null
    }

    private fun trouble(trouble: BoardTrouble, computer: ComputerName?, hasRows: Boolean): Sentence = when (trouble) {
        BoardTrouble.Fails -> if (hasRows) ChatWords.noNews(computer) else say(R.string.room_unavailable)
        BoardTrouble.CantBeRead -> say(if (hasRows) R.string.room_cant_read_new else R.string.room_cant_read)
        BoardTrouble.NotOffered -> say(R.string.room_not_offered, computer.calledComputer())
    }

    /**
     * The same, also when it's the computer that doesn't answer: "studio · Not answering · last seen 2h ago". That a computer isn't connected yet says
     * nothing, because it's so after each start.
     */
    fun above(facts: RoomPageFacts, now: Long, hasRows: Boolean): Timed? {
        return HomeWords.away(facts.reach.takeIf { facts.fault == null }, facts.computerName, now) ?: note(facts, hasRows)?.always()
    }

    /** What stands in place of the members while nobody knows them, in the words of the room's own page. Null while they are on their way. */
    fun noMembers(reach: Reach?, trouble: BoardTrouble?, computer: ComputerName?, now: Long): Timed? =
        HomeWords.away(reach, computer, now) ?: trouble?.let { trouble(it, computer, hasRows = false).always() }

    /** "Meeting · Not started yet", for one that hasn't begun or is over. Null when it goes on. */
    fun stands(facts: RoomPageFacts): Sentence? = state(facts.state)?.let { kind(facts.kind).then(it) }

    /** What stands in place of the rows when there are none. */
    fun noRows(facts: RoomPageFacts): Heading =
        if (facts.isEmpty) Heading(say(R.string.room_empty), say(R.string.room_empty_text)) else Heading(say(R.string.room_reading))

    /** What stands in place of the field. Null when the person can write, and as long as nobody knows. */
    fun cantPost(facts: RoomPageFacts): Sentence? = if (facts.canPost == false) say(R.string.room_cant_post) else null

    /** A row that is no post. Null for a post, and for one that can't be read see [author], too. */
    fun row(shown: Shown): Sentence? = when (shown) {
        is Shown.Post -> null
        is Shown.Happened -> happened(shown.happened)
        is Shown.Unreadable -> say(R.string.post_unreadable)
        is Shown.Gap -> say(if (shown.isComing) R.string.room_earlier_coming else R.string.room_earlier)
        Shown.New -> say(R.string.room_new)
    }

    private fun happened(happened: Happened): Sentence = when (happened) {
        is Happened.Came -> if (isOnlyYou(happened.names)) say(R.string.room_you_joined) else say(R.string.room_joined, names(happened.names))
        is Happened.Invited -> when {
            happened.by.who == Who.You -> say(R.string.room_you_invited, names(happened.whom, isObject = true))
            isOnlyYou(happened.whom) -> say(R.string.room_invited_you, person(happened.by))
            else -> say(R.string.room_invited, person(happened.by), names(happened.whom, isObject = true))
        }
        is Happened.Left -> if (isOnlyYou(happened.names)) say(R.string.room_you_left) else say(R.string.room_left, names(happened.names))
        is Happened.Removed -> say(R.string.room_removed, names(happened.names, isObject = true))
        Happened.Began -> say(R.string.room_began)
        is Happened.Ended -> when {
            happened.author.who == Who.You -> say(R.string.room_you_adjourned)
            isSomebody(happened.author) -> say(R.string.room_adjourned_by, person(happened.author))
            else -> say(R.string.room_was_adjourned)
        }
        is Happened.Cancelled -> say(R.string.room_cancelled)
        is Happened.Agreed -> agreed(happened.agreement)
    }

    /** "Moss agreed". What they have added stands behind it, in their own words. */
    fun agreed(agreement: Agreement): Sentence =
        if (agreement.author.who == Who.You) say(R.string.room_you_agreed) else say(R.string.room_agreed, person(agreement.author))

    /** "Moss and Tally", on the small sign below a post. Null when nobody has agreed. */
    fun agreed(post: PostRow): Sentence? = if (post.agreed.isEmpty()) null
    else say(R.string.name_alone, names(Names(post.agreed.map { it.author }, 0)))

    /** The button with which the person agrees. */
    fun agreement(agreement: OwnAgreement): Sentence = when (agreement) {
        OwnAgreement.None -> say(R.string.room_agree)
        OwnAgreement.UnderWay -> say(R.string.room_agreeing)
        OwnAgreement.Stands -> say(R.string.room_you_agreed)
    }

    /** Who has written something. */
    fun author(author: Author): Sentence = say(R.string.name_alone, person(author))

    private fun isSomebody(author: Author) = when (author.who) {
        Who.You, is Who.Member -> true
        Who.Room, Who.Unknown -> nameOf(author.name) != null
    }

    /** The verb of a sentence about the person alone has another form in most languages, so it is a sentence of its own. */
    private fun isOnlyYou(names: Names) = names.others <= 0 && names.first.isNotEmpty() && names.first.all { it.who == Who.You }

    /** @param you how the person is called at this place of the sentence. */
    private fun person(author: Author, you: Int = R.string.talk_you): Filling = when (author.who) {
        Who.You -> words(you)
        is Who.Member, Who.Room, Who.Unknown -> calledSomeone(author.name)
    }

    /**
     * Up to three by their names, and of more only two.
     *
     * @param isObject something is done to them: "Moss invited you and Tally". Many languages have another word for "you" there.
     */
    private fun names(names: Names, isObject: Boolean = false): Filling {
        val inside = if (isObject) R.string.room_you_object else R.string.room_you_inside
        val all = names.first.mapIndexed { place, author -> person(author, if (isObject || place > 0) inside else R.string.talk_you) }.distinct()
        if (names.others <= 0 && all.size <= NAMED) return listed(all) ?: calledSomeone(null)
        val named = all.take(NAMED - 1)
        val list = named.reduceOrNull { one, next -> words(R.string.list_comma, one, next) } ?: calledSomeone(null)
        return Filling.Words(count(R.plurals.room_and_others, names.others + all.size - named.size, list))
    }

    /** What stands in place of the beginning of a post that another one answers. Null when it's here. */
    fun answered(answered: Answered): Sentence? = when (answered) {
        is Answered.Here -> null
        Answered.NotHere -> say(R.string.room_answers_earlier)
        Answered.Gone -> say(R.string.room_answers_gone)
    }

    /** "You answered on the phone", above words of the person that a post quotes. */
    fun quote(quote: Quote): Sentence = when (quote) {
        is Quote.Answer -> when (quote.channel) {
            null -> say(R.string.quote_answered)
            Channel.Phone -> say(R.string.quote_answered_phone)
            Channel.Desktop -> say(R.string.quote_answered_desktop)
            Channel.Apps -> say(R.string.quote_answered_apps)
        }
        is Quote.Clarification -> when (quote.channel) {
            null -> say(R.string.quote_clarified)
            Channel.Phone -> say(R.string.quote_clarified_phone)
            Channel.Desktop -> say(R.string.quote_clarified_desktop)
            Channel.Apps -> say(R.string.quote_clarified_apps)
        }
        is Quote.Message -> say(R.string.quote_wrote)
    }

    /** What stands in place of the choices of a form's question when the person has written something. */
    fun own(answer: FormAnswer): Sentence? = when (answer.chosen?.size) {
        null -> say(R.string.quote_own_words)
        0 -> say(R.string.answer_none)
        else -> null
    }

    fun unreadableQuotes(post: PostRow): Sentence? =
        if (post.unreadableQuotes > 0) count(R.plurals.quote_unreadable, post.unreadableQuotes) else null

    /** That a post goes on where nothing can be shown. */
    fun cut(post: PostRow): Sentence? = if (post.isCut) say(R.string.room_cut) else null

    /** Below a post that names a file which nobody can bring to this phone. Null for every other post, and as long as nobody knows. */
    fun notPaired(links: PostLinks?): Sentence? = if (links?.notPaired.isNullOrEmpty()) null else say(R.string.room_file_not_paired)

    fun urgent(post: PostRow): Sentence? = if (post.isUrgent) say(R.string.room_urgent) else null

    /** What to say after a tap on a post that another one names. Null when the page simply goes there. */
    fun way(way: Way): Sentence? = when (way) {
        is Way.Here -> null
        Way.Coming -> say(R.string.room_looking)
        Way.Gone -> say(R.string.room_post_gone)
    }

    private const val NAMED = 3
}
