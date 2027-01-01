// Made by rust/phone-mirror from alfonso-rules/crates/phone-catalog/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.catalog

import io.cortexkit.alfonso.bridge.FonsoId

/**
 * What a package is called on the screen. **It's only a label:** its publisher has written it, and another package can
 * have the same.
 */
data class Title(
    /** The title, or the exact name of the package if it has none. */
    val text: String,
    /** The publisher's scope, which has to stand beside a title that isn't CortexKit's. */
    val scope: String?,
)

/** Who has published a package. */
data class Publisher(
    /** The scope with its `@`, or the repository of a skill from GitHub. */
    val name: String,
    /** It's from a repository on GitHub and not from a registry. */
    val isRepository: Boolean,
    /**
     * The registry has certified it as CortexKit's own. Only then the mark stands beside the name. The name alone never
     * says it.
     */
    val isCertified: Boolean,
)

/** One package in the list. */
data class Row(
    /** What it's known by. The exact name stands in it. */
    val id: PackageId,
    /** Its kind. */
    val kind: Kind,
    /** For grouping plugins only. A missing or unfamiliar category belongs under Other. */
    val category: String?,
    /** The public listing says the plugin learns its tools from its server. */
    val toolsFromServer: Boolean,
    /** The SHA-256 of its picture, in small hexadecimal digits. Without one the kind has a sign. */
    val picture: String?,
    /** What it's called. */
    val title: Title,
    /** Who has published it, if that's known. */
    val publisher: Publisher?,
    /** One line that its publisher has written about it. */
    val summary: String?,
    /** Whose memory a memory pack is for. */
    val role: String?,
    /** Where it's used. */
    val used: Used,
    /** The known name of the only Fonso using it, when the computers have said who all use it. */
    val soleFonsoName: String?,
    /** For an uninstalled plugin, the number of reads reported by its public listing. */
    val reads: Long?,
    /** For an uninstalled plugin, the number of changes reported by its public listing. */
    val changes: Long?,
    /** A computer has a newer version for it. */
    val update: Boolean,
)

/** Where a package is used, on all computers together. */
sealed interface Used {
    /** It isn't installed anywhere. */
    data object NotInstalled : Used

    /** It's installed, and nobody uses it. */
    data object ByNobody : Used

    /** A computer hasn't said it, so nobody can know. */
    data object NotKnown : Used

    /** So many use it, each counted once. */
    data class By(
        /** The Fonsos. */
        val fonsos: Long,
        /** The projects. */
        val projects: Long,
        /** The computers that use it for the person themselves. */
        val computers: kotlin.collections.List<WhichComputer>,
        /** These are surely all. If not, there may be more. */
        val isAll: Boolean,
    ) : Used
}

/** A computer that another one names by its id. */
data class WhichComputer(
    /** Its id. */
    val machine: String,
    /** `null` if it isn't paired with this phone, or if that isn't certain. */
    val paired: ComputerName?,
)

/** The list as it is now. */
data class List(
    /**
     * The packages that fit the search and the filter: those of the registry in its order, then those that only
     * computers know, by their names. Each stands there once.
     */
    val rows: kotlin.collections.List<Row>,
    /** Where the row is now that was at the top of the screen, see [View.top]. */
    val top: Long?,
    /** How the public list stands. */
    val public: Public,
    /** The computers that have said nothing, or not lately. */
    val notes: kotlin.collections.List<Note>,
    /** The switch for automatic updates. `null` without a paired computer. */
    val switch: Switch?,
    /** There is surely nothing: everything was read a moment ago, and as a whole. */
    val isSurelyEmpty: Boolean,
    /**
     * Only a complete, unsearched Plugins page can give totals. The controls on the screen may already have changed
     * while the rows of an earlier search are arriving.
     */
    val canCountPlugins: Boolean,
)

/** How the public list stands. */
data class Public(
    /** It's being read now. */
    val isReading: Boolean,
    /** Why the last reading of it broke off. What stands there is from before, as of [Public.readAt]. */
    val trouble: PublicTrouble?,
    /** The time of day at which it was read as a whole the last time. */
    val readAt: Long?,
    /** Packages are missing, because some couldn't be read or the end was never reached. */
    val isPartial: Boolean,
)

/** What the person has to know about the list beside its rows. */
sealed interface Note {
    /** This computer is asked at the moment. */
    data class Checking(
        /** The computer. */
        val computer: ComputerName,
        /** The time of day of its last answer, which stands in the rows. `null` if there's none. */
        val since: Long?,
    ) : Note

    /** This computer doesn't answer. */
    data class Silent(
        /** The computer. */
        val computer: ComputerName,
        /** As above. */
        val since: Long?,
    ) : Note

    /** This computer doesn't tell this phone what is installed. */
    data class Refused(
        /** The computer. */
        val computer: ComputerName,
        /** As above. */
        val since: Long?,
    ) : Note

    /** Some of what this computer says can't be read. */
    data class Unreadable(
        /** The computer. */
        val computer: ComputerName,
        /** How many packages or rows. */
        val count: Long,
    ) : Note
}

/** A service on a computer. */
data class Module(
    /** Its id. */
    val id: String,
    /** Its name, if the computer has named it. An id is never a name. */
    val name: String?,
)

/** The page of one package. */
data class Package(
    /** The same facts as in the list. */
    val row: Row,
    /**
     * Neither CortexKit nor anybody it knows: this scope has published the package and written what it says about
     * itself.
     */
    val outside: String?,
    /** What the registry says about the latest version. `null` for a package that only computers know. */
    val published: Published?,
    /** How the public list stands. */
    val public: Public,
    /** Each paired computer, in the order of pairing. */
    val computers: kotlin.collections.List<OnComputer>,
    /** Who uses it on any computer, each once. */
    val users: Users,
    /** The one button of the page. */
    val button: Button,
)

/** What the registry says about the latest version of a package. */
data class Published(
    /** The version. */
    val version: String,
    /** When it was published. */
    val at: Long?,
    /** The systems that it runs on, as far as that's said. */
    val platforms: kotlin.collections.List<Platform>,
    /** How many of its actions only read. `null` if that isn't said. */
    val reads: Long?,
    /** How many of them change something. */
    val changes: Long?,
    /** Its actions are known only when it's connected. */
    val actionsComeLater: Boolean,
    /** The part of an ability that says what it's about, such as `calendar`. */
    val namespace: String?,
    /** What a memory pack is for. */
    val memory: Memory?,
    /** It has come from the registry since the person has opened the catalog. If not, it's from before. */
    val isNew: Boolean,
)

/** A system that a computer runs. */
enum class Platform {
    /** macOS. */
    MacOs,

    /** Windows. */
    Windows,

    /** Linux. */
    Linux,

    /** One that this version of the app doesn't know. */
    Other,
}

/** A package on one computer. */
data class OnComputer(
    /** The computer. */
    val computer: ComputerName,
    /** How it stands there. */
    val state: State,
    /** Whether what is said below is how it is now. */
    val seen: Seen,
    /** The version that is chosen. */
    val chosen: Chosen,
    /**
     * Each version that the computer has. Two can be there at once: an older one is in use until the chosen one is
     * ready.
     */
    val versions: kotlin.collections.List<OneVersion>,
    /** Why the computer couldn't make a chosen version ready. It tries again by itself. */
    val trouble: Blocker?,
    /** The version that can be approved there, from this phone. */
    val approve: String?,
    /** The last look for updates there. */
    val check: UpdateCheck?,
)

/** How a package stands on a computer. */
sealed interface State {
    /** Ready to use. */
    data class Ready(
        /** It isn't chosen any more, and goes when nothing needs it. */
        val isGoing: Boolean,
    ) : State

    /** It has to be approved on this computer. */
    data object NeedsApproval : State

    /** Not ready yet. */
    data class NotReady(
        /** The services that haven't taken it. Empty if the computer names none. */
        val waitsFor: kotlin.collections.List<Module>,
    ) : State

    /** It can't run on this computer. */
    data object NotAvailable : State

    /** The computer itself says that it doesn't have it. */
    data object NotInstalled : State

    /** The computer hasn't said it. */
    data object Unknown : State

    /** The computer doesn't answer. */
    data object Offline : State
}

/** Whether what a computer has said is how it is now. */
sealed interface Seen {
    /** It is. */
    data object Now : Seen

    /** It's from this time of day. */
    data class Earlier(
        /** When it was. */
        val at: Long,
    ) : Seen

    /** There is none. */
    data object Never : Seen
}

/** Which version is chosen. */
sealed interface Chosen {
    /** This one. */
    data class Version(
        /** Its name. */
        val version: String,
    ) : Chosen

    /** None. */
    data object Nothing : Chosen

    /** The computer doesn't say it, or it contradicts itself. */
    data object Unknown : Chosen
}

/** What is in the way of a package on a computer. */
data class Blocker(
    /** What it is. */
    val what: Trouble,
    /** The service that it's about, if the computer names one. */
    val module: Module?,
)

/** One version of a package on one computer. */
data class OneVersion(
    /** The version. For a skill from GitHub it's the commit. */
    val version: String,
    /** What this version is called, where that's something else than on the top of the page. */
    val title: Title?,
    /** Who has published it. */
    val publisher: Publisher?,
    /** How it stands. */
    val state: State,
    /** Whether it's the chosen one. `null` if the computer doesn't say so. */
    val isChosen: Boolean?,
    /**
     * Somebody has chosen the package itself. `Some(false)` if it's only there because others need it, and `null` while
     * the computer doesn't know that.
     */
    val isWantedItself: Boolean?,
    /** The packages that need it, as far as the computer names any. */
    val neededBy: kotlin.collections.List<String>?,
    /** Whether there's a newer one. */
    val update: Newer,
    /** It has come by itself. */
    val cameByItself: ByItself?,
    /** Who uses it. */
    val users: Users,
    /** What a memory pack is for, by this version. */
    val memory: Memory?,
    /** Where a skill from GitHub comes from. */
    val github: GitHub?,
)

/** Where a skill from GitHub comes from. */
data class GitHub(
    /** The repository. */
    val repository: String,
    /** The skill's name in it. */
    val skill: String?,
    /** The SHA-256 of what is installed. */
    val digest: String?,
)

/** Whether there's a newer version. */
sealed interface Newer {
    /** This one. */
    data class Available(
        /** The version. */
        val version: String,
        /** Whether it comes by itself, and why not. */
        val how: UpdateHow,
        /** It has to be approved on this computer first. */
        val needsApproval: Boolean,
    ) : Newer

    /** There's none, by a complete look of the computer. */
    data object None : Newer

    /** Nobody can say it. */
    data object Unknown : Newer
}

/** A version that has come by itself. */
data class ByItself(
    /** When, by the clock of the computer that has done it. */
    val at: Long,
    /** That computer. */
    val on: WhichComputer,
)

/** Who uses something. */
data class Users(
    /** The Fonsos, each a way to its page. */
    val fonsos: kotlin.collections.List<UsedByFonso>,
    /** The projects. */
    val projects: kotlin.collections.List<UsedInProject>,
    /** The computers that use it for the person themselves. */
    val computers: kotlin.collections.List<WhichComputer>,
    /** These are surely all. If not, there may be more. */
    val isAll: Boolean,
)

/** A Fonso that uses something. */
data class UsedByFonso(
    /** Which one. */
    val id: FonsoId,
    /** Its name. `null` if nobody knows it. An id is never a name. */
    val name: String?,
)

/** A project that uses something. */
data class UsedInProject(
    /** Which one. */
    val id: String,
    /** As above. */
    val name: String?,
)

/** The one button of a package's page. */
sealed interface Button {
    /** Look at the review of an installation. Nothing is installed by that. */
    data class Install(
        /** The computer that makes the review. The choice counts for all. */
        val computer: ComputerName,
        /** The version. */
        val version: String,
    ) : Button

    /** Look at the review of an update. */
    data class Update(
        /** The computer that makes the review. */
        val computer: ComputerName,
        /** The version that is chosen now. */
        val from: String,
        /** The newer one. */
        val to: String,
    ) : Button

    /** There is none. */
    data class None(val why: NoButton) : Button
}

/** Why there's no button. */
enum class NoButton {
    /** It's installed, and there's nothing newer that is known. */
    Installed,

    /** Something is still being asked: the registry, a computer, or what the computer can do. */
    Checking,

    /** The public list doesn't have it. */
    NotInTheCatalog,

    /** What the registry has said about it is from an earlier time. */
    ListingIsOld,

    /** No computer answers. */
    NoComputerAnswers,

    /** No computer is paired. */
    NoComputer,

    /** The computers that answer don't let the phone do it. */
    NotFromThePhone,

    /** What the computer says about it is incomplete or contradicts itself. */
    Unclear,

    /** This version of the app doesn't know such a package, or its version can't be read. */
    NotUnderstood,
}
