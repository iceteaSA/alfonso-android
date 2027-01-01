// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/plugin.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

/** A plugin that belongs to a review. */
data class Plugin(
    /** Its package. */
    val `package`: String,
    /** The package's version. */
    val version: String,
    /** The service that it reaches. `null` if it reaches none. */
    val service: Service?,
    /**
     * What it may do at the person's account there. **Asking for it doesn't give it:** the person does that when they
     * sign in. For an update, each says whether it's new, goes or stays.
     */
    val scopes: List<ScopeRow>,
    /** The sign-in that it needs. */
    val needs: List<Need>,
    /** What the person has to know first. */
    val warnings: List<Prose>,
    /** What an update would change. */
    val update: PluginUpdate?,
)

/** A service that a plugin reaches. */
data class Service(
    /** Its name. */
    val name: String,
    /** Its address. */
    val address: String,
    /** Where its actions come from. */
    val tools: Tools,
    /** What it asks for at the person's account. [Plugin.scopes] has the same with what an update does to each. */
    val scopes: List<Scope>,
)

/** Where the actions of a service come from. */
sealed interface Tools {
    /** They were reviewed. So many of them only read, and so many change something. */
    data class Reviewed(
        /** How many only read. */
        val reads: Long,
        /** How many change something. */
        val writes: Long,
    ) : Tools

    /** The server itself says what there is, and it can say something else tomorrow. */
    data object FromTheServer : Tools

    /** Something that this version doesn't know. */
    data class Other(val word: String) : Tools
}

/** One thing that a plugin may do at an account. */
data class Scope(
    /** The service's own word for it. */
    val scope: String,
    /** What it means, in words. Two scopes can have the same words, so the page shows the scope beside them. */
    val label: String?,
)

/** A scope on the page. */
data class ScopeRow(
    /** The scope. */
    val scope: Scope,
    /** What an update does to it. `null` if this is no update. */
    val mark: Mark?,
)

/** What an update does to a scope. */
enum class Mark {
    /** The plugin asks for it from now on. */
    New,

    /** The plugin doesn't ask for it any more. */
    Removed,

    /** It stays. */
    Kept,
}

/** A sign-in. */
data class Need(
    /** With whom, such as `google-workspace`. `mcp` means the server at the address below. */
    val provider: String,
    /** The exact address. Two that differ in one letter are two sign-ins. */
    val address: String?,
)

/** What an update of a plugin would change. */
data class PluginUpdate(
    /** The version that is there now. */
    val from: String,
    /** The Fonsos that may use the plugin now still may afterwards. If not, all of them lose it. */
    val keepsAccess: Boolean,
    /** Everything that would be another thing. */
    val rows: List<PluginRow>,
)

/** One thing that an update of a plugin would change. */
sealed interface PluginRow {
    /** It reaches a service from now on. */
    data class ServiceAdded(val service: Service) : PluginRow

    /** It doesn't reach this service any more. */
    data class ServiceRemoved(val service: Service) : PluginRow

    /** The service has another address. */
    data class Address(
        /** The one now. */
        val before: String,
        /** The new one. */
        val after: String,
    ) : PluginRow

    /** The actions come from somewhere else. */
    data class Tools(
        /** The computer's word for where they come from now. */
        val before: String,
        /** And for where they would come from. */
        val after: String,
    ) : PluginRow

    /** The sign-in is another one. If both sides are the same, only the way of signing in has changed. */
    data class SignIn(
        /** The one now. */
        val before: Need?,
        /** The new one. */
        val after: Need?,
    ) : PluginRow

    /** An action of the plugin. */
    data class Action(
        /** Its name. */
        val name: String,
        /** What happens to it. */
        val change: Changed,
        /** How it is now. */
        val before: PluginAction?,
        /** How it would be. */
        val after: PluginAction?,
        /** What else is another thing and can't be seen from the two sides: the computer's words. */
        val also: List<String>,
    ) : PluginRow
}

/** How an action of a plugin is. */
data class PluginAction(
    /** What it does to things. */
    val risk: Risk,
    /** A Fonso has to ask before it. */
    val asksFirst: Boolean,
    /**
     * The sorts of what it's done to, such as `email`. For a word that the screen doesn't know there is a general one.
     */
    val targets: List<String>,
    /** The words for it. */
    val title: String?,
    /** It sends email. Then a rule for senders and recipients holds in place of `asks_first`. */
    val sendsEmail: Boolean,
    /** It can't be used in this version. */
    val isUnavailable: Boolean,
    /** It could give away keys, so it's blocked. */
    val returnsCredentials: Boolean,
    /** The plugin sets or limits some of what goes into it. */
    val hasLimitedInputs: Boolean,
)

/** What an action does to things. */
sealed interface Risk {
    /** It only reads. */
    data object Read : Risk

    /** It changes something. */
    data object Write : Risk

    /** It can destroy something. */
    data object Destructive : Risk

    /** Something that this version doesn't know. */
    data class Other(val word: String) : Risk
}
