// Made by rust/phone-mirror from alfonso-rules/crates/package-words/src/install/review.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.packagewords

import io.cortexkit.alfonso.bridge.install.Prose
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** Everything that a computer has found out, and what the publishers say. It changes only with the review. */
data class ReviewSays(
    /** The names of the two tabs: what is new or what matters most, and everything. */
    val tabs: List<Sentence>,
    /** What the publisher says about the package that was tapped. */
    val summary: Line?,
    /** Who has asked for it, and what an installation doesn't do. */
    val notes: List<Sentence>,
    /** The packages that couldn't be checked. */
    val notChecked: NotCheckedSays?,
    /** What is wrong with the review itself, each once. */
    val flaws: List<Sentence>,
    /** That something comes from outside, and which packages. It stands above everything that can be allowed. */
    val outside: OutsideSays?,
    /**
     * That none of it can do more than before. **It's only there when a computer has compared every part of the
     * update.**
     */
    val noMoreAccess: Sentence?,
    /** Every package, in the order of the computer. */
    val packages: List<PackageSays>,
    /** What parts of CortexKit say about several packages at once. */
    val sections: List<SectionSays>,
    /** The sign-ins that the packages need. */
    val signIns: SignInsSays?,
    /** The lists to choose from. What is chosen is on the page. */
    val choices: List<ChoicesSays>,
    /** In place of the publishers' notes, for an update without any. */
    val noNotes: Sentence?,
    /** Who uses the packages of an update. */
    val usedBy: UsedBySays?,
)

/** Packages that couldn't be checked, so that nobody can say yes. */
data class NotCheckedSays(
    /** The heading. */
    val title: Sentence,
    /** Why, for the first few, and then how many more there are. */
    val lines: List<Sentence>,
)

/** Packages that CortexKit hasn't published. */
data class OutsideSays(
    /** The warning. */
    val words: Sentence,
    /** Their exact names. */
    val packages: List<Line>,
)

/** One package of a review. */
data class PackageSays(
    /** The title of an automation, or the exact name. */
    val title: Line,
    /** The exact name. It's how the other parts of the review name it. */
    val name: Line,
    /** Its kind. */
    val kind: Sentence,
    /** Who has published it. */
    val by: By,
    /** Its version, and for an update the one that is there now, too. */
    val version: Sentence,
    /** What would happen to it. */
    val status: Sentence,
    /** That somebody has to approve it on this computer. */
    val approval: Sentence?,
    /** The packages that bring it along. */
    val parents: List<Sentence>,
    /** What its publisher says about it. */
    val summary: Line?,
    /** The skills that it has within it. */
    val skills: Fact?,
    /** The checksum of a skill from GitHub. */
    val checksum: Fact?,
    /** What an automation may do. */
    val flow: FlowSays?,
    /** What a plugin reaches and asks for. */
    val plugin: PluginSays?,
    /** The publisher's own notes. **They stand below everything that the computer has checked.** */
    val notes: NotesSays?,
    /** The row that leads to the comparison of its files, and why it doesn't. */
    val compare: Pair<Sentence, Sentence?>?,
)

/** What a publisher says is new. */
data class NotesSays(
    /** The heading. */
    val title: Sentence,
    /** Who has written them. **It always stands beside the heading,** because no computer has checked what they say. */
    val by: Sentence,
    /** Each version with its points. */
    val versions: List<Pair<Line, List<Prose>>>,
    /** That there can be versions of which they say nothing. */
    val missing: Sentence?,
)

/** What an automation may do. No row is left out, also not one that the update changes. */
data class FlowSays(
    /** What it's for. */
    val purpose: Line?,
    /** What the person has to know first. */
    val warnings: List<Line>,
    /** What it can read. "Nothing" if that's all. */
    val canRead: Fact,
    /** What it can change. */
    val canChange: Fact,
    /** More that it may do, with the computer's own headings: whom it notifies, what it may spend. */
    val more: List<Pair<Line, Line>>,
    /** What an update would change. */
    val changes: List<ChangeSays>,
    /** That nobody could compare what it may do, or that its saved data is erased. */
    val access: List<Sentence>,
    /** The author's account of what is new. */
    val news: Fact?,
    /** The row that leads to the author's longer account, which is also the title of that page. */
    val details: Sentence,
    /** When it runs, and the author's account of what it does. */
    val account: List<Fact>,
    /** The row that leads to its program. */
    val source: Sentence,
)

/** One thing that an update would change. */
data class ChangeSays(
    /** What it is. */
    val title: Line,
    /** Its exact name, if the title is only the publisher's word for it. */
    val name: Line?,
    /** What happens to it. */
    val mark: Sentence,
    /** How it is now. */
    val before: Fact?,
    /** How it would be. */
    val after: Fact?,
    /** What else is different and can't be seen from the two sides. */
    val also: List<Sentence>,
)

/** What a plugin reaches and asks for. */
data class PluginSays(
    /** What the person has to know first. */
    val warnings: List<Line>,
    /** The service that it connects. */
    val service: ServiceSays?,
    /** That it connects none. */
    val noService: Sentence?,
    /** The sign-ins that it needs. */
    val signIns: Fact?,
    /** What it asks for at the person's account. Installing doesn't give it. */
    val scopes: ScopesSays?,
    /** The heading over the changes, and each of them. */
    val changes: Pair<Sentence, List<ChangeSays>>?,
    /** Whether the Fonsos that can use it now still can after an update. */
    val keepsAccess: Sentence?,
)

/** A service that a plugin connects. */
data class ServiceSays(
    /** The heading. */
    val title: Sentence,
    /** Its name. */
    val name: Line,
    /** Its exact address. */
    val address: Fact,
    /** How many actions read and how many change something, if that was reviewed. */
    val tools: List<Fact>,
    /** Where the actions come from, if nobody has counted them. */
    val toolsNote: Sentence?,
)

/** What a plugin asks for at the person's account. */
data class ScopesSays(
    /** The heading. */
    val title: Sentence,
    /** Each permission. */
    val rows: List<ScopeSays>,
    /** What installing or updating does with them, and what it doesn't. **Always show it with the rows.** */
    val note: Sentence,
)

/** One permission that a plugin asks for. */
data class ScopeSays(
    /** What it means. */
    val title: Line,
    /** The service's own word for it. Two can have the same title, so it always stands there. */
    val scope: Line,
    /** What an update does to it. */
    val mark: Sentence?,
)

/** What one part of CortexKit says about its packages. */
data class SectionSays(
    /** The heading. */
    val title: Line,
    /** The packages that it's about. */
    val packages: List<Sentence>,
    /** What it says. */
    val text: Prose,
)

/** The sign-ins that packages need. */
data class SignInsSays(
    /** The heading. */
    val title: Sentence,
    /** Each sign-in, with the packages that need it. */
    val rows: List<Pair<Line, List<Sentence>>>,
    /** That a missing one doesn't stop the installation. */
    val note: Sentence,
)

/** One list to choose from. */
data class ChoicesSays(
    /** The key of the list, for the taps. */
    val key: String,
    /** The heading. */
    val title: Line,
    /** The packages for which the one answer counts, if there are several. */
    val packages: List<Sentence>,
    /** A quiet line below the heading. */
    val note: Line?,
    /** The things to choose from. */
    val options: List<OptionSays>,
    /** How many have to be chosen. */
    val limit: Sentence,
)

/** One thing to choose. */
data class OptionSays(
    /** Its id, for the taps. */
    val id: String,
    /** What it's called. */
    val title: Line,
    /** Its id, to show beside the title where another option has the same one. */
    val mark: Line?,
)

/** Who uses the packages of an update. */
data class UsedBySays(
    /** The heading. It has a number only when all are named. */
    val title: Sentence,
    /** Each Fonso once, by its id and its name. */
    val fonsos: List<Pair<String, Line>>,
    /** The button behind the first names of a long list. */
    val showAll: Sentence,
    /** That there's none, that more aren't named, or that the computer doesn't say it. */
    val note: Sentence?,
)
