package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.devices.OtherConnection

/** The few words about removing a computer from the account that the core doesn't bring along as finished sentences. */
object RemovalWords {
    /** "Attic · 4f2a91c0". The mark is there when something else in the account has this name, or when nobody has given it one. */
    fun name(of: OtherConnection): Sentence = say(R.string.name_alone, calledComputerName(of.name, of.keyMark))

    /** "macOS · Last seen 3d ago". */
    fun seen(what: OtherConnection, now: Long): Timed =
        Ages.ago(what.lastSeenMs, now).insideSpan { DeviceWords.system(what.platform).then(say(R.string.bell_computer_last_seen, it)) }

    /** In the place of what would be lost, when this phone couldn't read it. */
    fun lostUnread(): Sentence = say(R.string.remove_lost_unread)
}
