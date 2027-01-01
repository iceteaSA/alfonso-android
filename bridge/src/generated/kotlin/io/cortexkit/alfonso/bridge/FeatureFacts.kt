// Made by rust/phone-mirror from rust/phone-feature/src/facts.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** A Fonso. */
data class Fonso(
    /** Its id. */
    val id: FonsoId,
    /** Its name, if some computer has said it. */
    val name: String?,
    /**
     * The name that counts where the person signs something for it: the one of the computer that it lives on, and
     * [Fonso.name] if that one says none. `name` is the newest of all computers, and one that somebody has taken over
     * could call it by the name of another Fonso.
     */
    val nameAtHome: String?,
    /**
     * Its face, in the size of the home page's rows. **It's only sure to be drawn for one that the home page shows.** A
     * page asks for the pictures that it needs with `Order::Portraits`.
     */
    val face: Face,
    /**
     * The computer that it's on. `null` when nobody knows it, or when that one isn't paired. **It's the last word,**
     * and the computer that has said it can be silent by now.
     */
    val on: ComputerId?,
    /**
     * Where it is by the computers that answer at this moment, and the move to another computer that is under way. For
     * a page that must not say it unless it's certain.
     */
    val now: WhereNow,
    /** Its chat: the computer, the program and the session there. */
    val chat: ChatOf,
    /** What its project is called. Two projects can have the same name. */
    val project: String?,
    /** Which project that is. */
    val projectId: String?,
    /** It leads its project. */
    val leads: Boolean,
    /**
     * The row that its computer has of it, whole: its team, its workspace, its plan, its quiet times, a move of its.
     * **It tells three things apart:** without a row nobody has said anything, a member that isn't there means that the
     * Fonso has none, and one that is named in [FleetRow.leftOut] couldn't be read.
     */
    val row: FleetRow?,
    /** The pause as shown in lists, if nothing that needs the person takes its place. */
    val pause: PauseWords?,
    /**
     * The model of the next message to it. **Only for the Fonso whose chat is open,** because only the chat says it,
     * and `null` until that one has. As long as nothing about it has changed, it's the same piece.
     */
    val nextModel: NextModel?,
)

/** The model that the next message to a Fonso would use, in the words of its chat. */
data class NextModel(
    /** Who offers it, by its id. */
    val provider: String,
    /** The model, by its id there. */
    val model: String,
    /** The effort that was chosen, if one was. */
    val variant: String?,
    /** The effort that is sent when none was chosen. **It's nobody's choice,** so don't send it back as one. */
    val defaultVariant: String?,
    /** The speed. `null` when the chat doesn't say it. */
    val serviceTier: String?,
    /** For now another model answers in its place. */
    val standsIn: StandIn?,
)

/** One model answers for another one for a while. Both by the ids that `display.model_names` has names for. */
data class StandIn(
    /** The one that was chosen. */
    val requested: String,
    /** The one that answers. */
    val answered: String,
)
