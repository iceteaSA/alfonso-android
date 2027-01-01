// Made by rust/phone-mirror from alfonso-rules/crates/phone-install/src/review.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.install

import io.cortexkit.alfonso.bridge.approval.Paragraph

/**
 * Words that an author wrote. **Draw them as plain text, never as Markdown and never as links.**
 *
 * A character that nobody can see stands there as its code, such as `\u202e`.
 */
data class Prose(
    /** They stand one below the other. */
    val paragraphs: List<Paragraph>,
)

/** What a computer has found out about an installation, an update or an approval. */
data class Review(
    /** Its number at the computer that made it. Together with the digest it's what a yes names. */
    val id: String,
    /** The computer's digest of everything in it. */
    val digest: String,
    /** The package that all of it is about. */
    val subject: Subject,
    /**
     * It belongs to something that a Fonso has proposed or the person is hiring, and only that page can say yes to it.
     */
    val proposal: Proposal?,
    /** Whether every package could be checked. */
    val isComplete: Boolean,
    /** The packages that couldn't, with the reason. "At most five" is up to the screen. */
    val notChecked: List<NotChecked>,
    /** Every package that belongs to it, in the computer's order. The subject is among them. */
    val packages: List<Package>,
    /** What each module says about its packages. */
    val sections: List<Section>,
    /** The sign-ins that the packages need, each once. */
    val signIns: List<SignIn>,
    /** What there is to choose. What is chosen is on the page, not here. */
    val choices: List<Choices>,
    /** For an update: the files, and who uses the packages now. */
    val update: Update?,
    /** Everything that takes the yes away because of what stands in the review. */
    val flaws: List<Flaw>,
)

/** What a review is about. */
data class Subject(
    /** The sort of the package. */
    val kind: PackageKind,
    /** Its name. */
    val name: String,
    /** Its version. */
    val version: String,
    /**
     * The title that its publisher has given it. **It's only a label:** another package can have the same one, so the
     * name always stands beside it.
     */
    val title: String?,
    /** The publisher's own words about it. */
    val summary: Prose,
)

/** Where a review comes from that isn't the person's own tap in the catalog. */
data class Proposal(
    /** The id of the Fonso that has asked for it. */
    val askedBy: String?,
    /** The id of the Fonso that would be hired with it. */
    val hires: String?,
)

/** A package that couldn't be checked. */
data class NotChecked(
    /** Its name. */
    val `package`: String,
    /** Its version. */
    val version: String,
    /** The module that has kept it from being checked. `null` if none has. */
    val module: String?,
    /** The computer's code for the reason. New ones can come, and then "couldn't be checked" is enough. */
    val code: String,
)

/** The sort of a package. */
sealed interface PackageKind {
    /** A skill. */
    data object Skill : PackageKind

    /** A persona. */
    data object Persona : PackageKind

    /** An ability. */
    data object Ability : PackageKind

    /** A flow. */
    data object Flow : PackageKind

    /** A plugin. */
    data object Plugin : PackageKind

    /** A memory pack. */
    data object MemoryPack : PackageKind

    /** One that this version doesn't know. There's never a yes to it. */
    data class Other(val word: String) : PackageKind
}

/** One package of a review. */
data class Package(
    /** Its name. It's unique in the review, and two packages with the same title still have different ones. */
    val name: String,
    /** The version that would be there afterwards. For a skill from GitHub it's the commit. */
    val version: String,
    /** Its sort. */
    val kind: PackageKind,
    /** What would happen to it. */
    val status: Status,
    /** Who has published it. */
    val from: From,
    /** The packages that bring it along. */
    val parents: List<String>,
    /** The publisher's own words about it. */
    val summary: Prose,
    /** The skills that a plugin has within it. */
    val skills: List<String>,
    /** The computer doesn't run it before somebody has approved it there. */
    val needsApprovalHere: Boolean,
    /** What its publisher says is new. `null` if the computer has sent nothing about it that can be shown. */
    val changelog: Changelog?,
)

/** What would happen to a package. */
sealed interface Status {
    /** It would be installed. */
    data object Added : Status

    /** It's there already and stays as it is. */
    data object Present : Status

    /** It would take the place of another version. */
    data class Updated(
        /** The version that is there now. */
        val from: String,
    ) : Status

    /** It goes, because nothing needs it any more. That matters as much as what comes. */
    data object Removed : Status

    /** Something that this version doesn't know. */
    data class Other(val word: String) : Status
}

/** Who has published a package. */
sealed interface From {
    /** A publisher of a registry. */
    data class Publisher(
        /** The publisher's own part of the name, such as `@cortexkit`. */
        val scope: String,
        /**
         * The fingerprint of the key that has signed it. Two registries can each have a publisher of the same name, and
         * this is what tells them apart.
         */
        val fingerprint: String,
        /** The registry has certified it as CortexKit's own. **Only this makes the mark, and never the name.** */
        val isCertified: Boolean,
    ) : From

    /** A place on GitHub. Nobody has certified it. */
    data class GitHub(
        /** The SHA-256 of what is there. */
        val content: String,
    ) : From
}

/** What one module says about its packages. */
data class Section(
    /** The module's id. */
    val module: String,
    /** The heading. */
    val label: String,
    /** What it says. */
    val content: Content,
)

/** What a section says. */
sealed interface Content {
    /** One text for all of its packages. */
    data class Text(
        /** The text. */
        val text: Prose,
        /** The packages, by name and version. */
        val packages: List<Pair<String, String>>,
    ) : Content

    /** Flows, each with what it may do. */
    data class Flows(
        /** In the computer's order. */
        val flows: List<Flow>,
    ) : Content

    /** Plugins, each with its service and what it may do there. */
    data class Plugins(
        /** In the computer's order. */
        val plugins: List<Plugin>,
    ) : Content
}

/** A sign-in that some of the packages need. A missing one doesn't stop the installation. */
data class SignIn(
    /** With whom. The person can have several accounts there, and nothing in a review says which. */
    val need: Need,
    /**
     * The computer's own name for the sign-ins of this review. It goes back exactly as it came when the person adds a
     * key right here, and it means nothing to them, so no page shows it. A review has only one. `null` when it names
     * two or an empty one: nobody could say which of them the key would be saved for, so an app offers no form for it.
     */
    val reference: String?,
    /** The packages that need it. */
    val neededBy: List<NeededBy>,
)

/** A package that needs a sign-in. */
data class NeededBy(
    /** Its name. */
    val `package`: String,
    /** Its version. */
    val version: String,
    /** The module that would use the sign-in. */
    val module: String,
)

/** What an update would change in the files, and whom it's about. */
data class Update(
    /** The packages that would be updated. */
    val files: List<Files>,
    /** Who uses them now. `null` if the computer doesn't say it. */
    val usedBy: UsedBy?,
    /**
     * "No additional access." The computer has compared every package that changes, and none of them can do more than
     * before. When this is `false`, the page says nothing about it: something may be new, or nobody has looked.
     */
    val addsNoAccess: Boolean,
)

/** The files of one package before and after. */
data class Files(
    /** The package. */
    val `package`: String,
    /** What is there now. */
    val before: Archive,
    /** What would be there. */
    val after: Archive,
    /**
     * The computer can compare the two. It can't for a skill from GitHub, because it only has the digest of the old
     * one.
     */
    val canBeCompared: Boolean,
)

/** The files of one version. */
data class Archive(
    /** The version. For a skill from GitHub it's the commit. */
    val version: String,
    /** The SHA-256 of all files. */
    val digest: String,
)
