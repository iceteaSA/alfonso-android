// Made by rust/phone-mirror from rust/phone-makeup/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.makeup

/** The tabs, in their order. */
enum class Tab {
    /** Its tools. */
    Tools,

    /** Its flows. */
    Flows,

    /** Its skills. */
    Skills,

    /** The roles of its workers. */
    Workers,

    /** The plugins that it may use. */
    Plugins,

    /** What it may read on the computer. */
    Abilities,

    /** The memory pack of its project. */
    Memory,
}

/** Where the Fonso is. */
enum class Place {
    /** On the computer that is asked. */
    Here,

    /** It's moving to another computer. Until that's over nothing can be changed. */
    Moving,

    /**
     * On another computer. That's the end of the draft, and this object stays as it is: for the other computer there's
     * a new one.
     */
    Elsewhere,
}

/** What the person changes. None of it goes to the computer before `Event::Save`. */
sealed interface Tap {
    /** The check box of a tool. */
    data class Tool(
        /** Its tag. */
        val tag: String,
        /** It's to be checked. */
        val on: Boolean,
    ) : Tap

    /** How a tool gets to the Fonso. */
    data class Way(
        /** Its tag. */
        val tag: String,
        /** The way. */
        val way: io.cortexkit.alfonso.bridge.makeup.Way,
    ) : Tap

    /** Which service has a tool. The new one begins with its own single tools. */
    data class ServedBy(
        /** Its tag. */
        val tag: String,
        /** The service. */
        val service: String,
    ) : Tap

    /** The check box of a single tool. */
    data class Single(
        /** The tag of its group. */
        val tag: String,
        /** Its name. */
        val name: String,
        /** It's to be checked. */
        val on: Boolean,
    ) : Tap

    /** The check box of a flow. */
    data class Flow(
        /** Its package. */
        val `package`: String,
        /** It's to be on. */
        val on: Boolean,
    ) : Tap

    /** The buttons of a skill. */
    data class Skill(
        /** Its id. */
        val id: String,
        /** What was chosen. */
        val wish: SkillWish,
        /** [SkillRow.list] of the row that was on the screen. */
        val list: String,
    ) : Tap

    /** The check box of a plugin. */
    data class Plugin(
        /** Its package. */
        val `package`: String,
        /** It's to be on. */
        val on: Boolean,
    ) : Tap

    /** The check box of an ability. Turning one on reads first what it may reach. */
    data class Ability(
        /** Its id. */
        val id: String,
        /** It's to be on. */
        val on: Boolean,
    ) : Tap

    /** Whether a checked ability may also make changes. */
    data class AbilityChanges(
        /** The ability whose access is being edited. */
        val id: String,
        /** The person wants to allow changes in the places they chose. */
        val on: Boolean,
    ) : Tap

    /** Something in a list of an ability. */
    data class Pick(
        /** The ability. */
        val ability: String,
        /** The list. */
        val section: String,
        /** The choice. */
        val id: String,
    ) : Tap
}
