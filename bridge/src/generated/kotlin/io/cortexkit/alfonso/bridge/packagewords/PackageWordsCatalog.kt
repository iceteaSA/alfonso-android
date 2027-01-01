// Made by rust/phone-mirror from alfonso-rules/crates/package-words/src/catalog.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.packagewords

import io.cortexkit.alfonso.bridge.sentences.Sentence

/**
 * What a plugin is for, as the registry sorts it. **It only helps to find a plugin:** no signature covers the word, and
 * it says nothing about what the plugin may do.
 */
enum class Category {
    AiModels,
    Browser,
    Calendar,
    Code,
    Communication,
    Data,
    Design,
    Documents,
    Finance,
    Infrastructure,
    Lifestyle,
    Media,
    Meetings,
    Observability,
    Sales,
    Search,
    Tasks,

    /**
     * Also every plugin without a category, or with one that this version doesn't know. It belongs at the end of the
     * list.
     */
    Other,
}

/** The words around the rows of the list. */
data class CatalogSays(
    /** The page title. */
    val title: Sentence,
    /** Placeholder for the search field. */
    val search: Sentence,
    /** Heading over the plugins that are in use, on the page that shows only plugins. */
    val inUse: Sentence,
    /** Heading over the categories on that page. */
    val find: Sentence,
    /** The switch for automatic updates, if there is one. */
    val switch: SwitchSays?,
    /** What stands in place of the rows when there's surely nothing. Otherwise, the notes say why there's none. */
    val empty: Sentence?,
    /** How the public list stands. */
    val public: List<Sentence>,
    /** How the computers stand. */
    val notes: List<NoteSays>,
    /** The button for another try, when one can help. */
    val tryAgain: Sentence?,
)

/** What isn't known of one computer. */
data class NoteSays(
    /** The words. */
    val words: Sentence,
    /** The computer is only being asked. It usually answers at once, so show this only after a few seconds. */
    val isChecking: Boolean,
)

/** The switch for automatic updates. */
data class SwitchSays(
    /** Its name. */
    val title: Sentence,
    /**
     * What has to be said about the last change, or why nobody knows how it stands. Without a word of a computer show
     * no switch at all: one that looks off would say something.
     */
    val status: Sentence?,
    /** For what it counts. */
    val scope: Sentence,
    /** What an update may bring along. */
    val access: Sentence,
)

/** One package in the list. */
data class RowSays(
    /** Its publisher's title for it. It's only a label: another package can have the same one. */
    val title: Line,
    /** Who has published it. It stands beside every title. */
    val by: By?,
    /** What its publisher says about it. */
    val summary: Line?,
    /** Its kind and where it's used. */
    val detail: Sentence,
    /** That there's a newer version. */
    val update: Sentence?,
)

/** The page of one package. */
data class CatalogPackageSays(
    /** Its publisher's title for it. */
    val title: Line,
    /** Its exact name, by which it's known. */
    val name: Line,
    /** Its kind. */
    val kind: Sentence,
    /** Who has published it. */
    val by: By?,
    /** The version that is there now, or the one that would come. */
    val version: Sentence?,
    /** What its publisher says about it. */
    val summary: Line?,
    /** That CortexKit has neither published nor reviewed it. */
    val outside: Sentence?,
    /** How the public list stands, if something about it has to be said. */
    val public: List<Sentence>,
    /** What the registry says about the latest version, and where the package is used. */
    val facts: List<Fact>,
    /** What it can do. */
    val tools: ToolsSays?,
    /** The one button of the page, or why there's none. */
    val button: ButtonSays,
    /** Heading over the computers. */
    val onComputers: Sentence,
    /** How it stands on each computer, in the order of the rules. */
    val computers: List<ComputerSays>,
    /** Who uses it. */
    val users: UsersSays?,
    /**
     * The button that leads to the Fonsos for which it can be turned on, and the title of that page. Offer it only if
     * there are Fonsos.
     */
    val turnOn: Pair<Sentence, Sentence>?,
    /** Where it can be removed. The phone can't do it. */
    val remove: Sentence?,
)

/** What a package can do, by the registry's count. */
data class ToolsSays(
    /** The heading. */
    val title: Sentence,
    /** How many actions read, and how many change something. */
    val facts: List<Fact>,
    /** That they are known only later. */
    val note: Sentence?,
)

/** The one button of a package's page. */
sealed interface ButtonSays {
    /** It opens the review. Nothing is installed by a tap. */
    data class Review(val label: Sentence) : ButtonSays

    /** It isn't known yet whether there's one. */
    data class Checking(val label: Sentence) : ButtonSays

    /** There's none, and why. */
    data class Not(val label: Sentence) : ButtonSays

    /** There's none, and nothing has to be said. */
    data object Nothing : ButtonSays
}

/** Who uses a package. */
data class UsersSays(
    /** How many, as a heading. */
    val title: Sentence,
    /** The Fonsos by name, in the order of the rules. */
    val fonsos: List<Line>,
    /** The projects by name, in the order of the rules. */
    val projects: List<Line>,
    /** Where the person uses it themselves. */
    val computers: List<Sentence>,
    /** The button behind the first names of a long list. */
    val showAll: Sentence,
)

/** How a package stands on one computer. */
data class ComputerSays(
    /** The computer. */
    val name: Sentence,
    /** How the package stands there. */
    val state: Sentence,
    /** That this is from an earlier time. */
    val seen: Sentence?,
    /** What is in the way. */
    val trouble: Sentence?,
    /** The way to the review of a version that needs approval there. */
    val review: Sentence?,
    /** Which version is chosen, when there's none to show. */
    val chosen: Sentence?,
    /** Each version that is there. */
    val versions: List<VersionSays>,
    /** What the last look for updates didn't see. Each can name a registry or a publisher. */
    val check: List<Pair<Sentence, Line?>>,
)

/** One version on one computer. */
data class VersionSays(
    /** Its number, or the commit of a skill from GitHub. */
    val version: Line,
    /** What this version is called, where that's something else than on the top of the page. */
    val title: Line?,
    /** Who has published it. */
    val by: By?,
    /** Whether it's the chosen one. */
    val selection: Sentence,
    /** How it stands. */
    val state: Sentence,
    /** The newer version, how it can come, and that it needs approval. */
    val update: List<Sentence>,
    /** That it has come by itself. */
    val cameByItself: Sentence?,
    /** That only other packages need it, and which. */
    val needed: Pair<Sentence, List<Line>>?,
    /** What this version of a memory pack is for, and what it says about itself. */
    val memory: List<Line>,
    /** Where a skill from GitHub comes from, and the checksum of what is there. */
    val github: List<Fact>,
    /** Who uses it. */
    val users: UsersSays?,
)
