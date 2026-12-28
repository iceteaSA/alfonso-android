// Made by rust/phone-mirror from rust/phone-all/src/members.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.BoardTrouble
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.causes.Trouble

/** The page: the sheet "New room", or everything about changing the open room. */
data class MembersPage(
    /**
     * Everything that the rules say. **[Page.Made][io.cortexkit.alfonso.bridge.members.Page.Made] is the last word of
     * its page,** which is over with it.
     */
    val its: io.cortexkit.alfonso.bridge.members.Page,
    /** The paired computers, for their names. */
    val computers: List<MembersComputer>,
    /** The pictures of all Fonsos that the open sheet shows, in the size of a row. */
    val faces: List<FaceOf>,
    /**
     * Why nothing newer comes of the open room although its computer answers. It's the word of the room's own page, so
     * that the members say the same as that one. While the members aren't known, it stands in their place, and so does
     * a computer whose [MembersComputer.reach] says that it doesn't answer. It goes by itself as soon as the room was
     * read again.
     */
    val trouble: BoardTrouble?,
    /**
     * More about a new room that wasn't made or a change of the open room that wasn't done, where the page says only
     * that and the computer has said why.
     */
    val refused: Trouble?,
    /** The same for a repair of the open room. */
    val repairRefused: Trouble?,
)

/** A computer that can make a room or has one. */
data class MembersComputer(
    /** Which one. */
    val key: ComputerKey,
    /** What the person calls it. */
    val name: ComputerName,
    /** Whether it answers. */
    val reach: Reach,
)
