// Made by rust/phone-mirror from alfonso-rules/crates/phone-project/src/rows.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.project

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.LastKind

/** One thing on the page. Each is read by itself, so one that can't be read costs the others nothing. */
sealed interface FactOfFolders {
    /** Nothing has come yet. */
    data object Reading : FactOfFolders

    /** The computer's last word. */
    data class Is(
        /** What it has said. */
        val value: Folders,
    ) : FactOfFolders

    /** The last reading has brought nothing. */
    data class CantRead(
        /** What the computer had said before. It may be another thing by now. */
        val last: Folders?,
    ) : FactOfFolders
}

/** One thing on the page. Each is read by itself, so one that can't be read costs the others nothing. */
sealed interface FactOfListOfMember {
    /** Nothing has come yet. */
    data object Reading : FactOfListOfMember

    /** The computer's last word. */
    data class Is(
        /** What it has said. */
        val value: List<Member>,
    ) : FactOfListOfMember

    /** The last reading has brought nothing. */
    data class CantRead(
        /** What the computer had said before. It may be another thing by now. */
        val last: List<Member>?,
    ) : FactOfListOfMember
}

/** One thing on the page. Each is read by itself, so one that can't be read costs the others nothing. */
sealed interface FactOfMaybeKind {
    /** Nothing has come yet. */
    data object Reading : FactOfMaybeKind

    /** The computer's last word. */
    data class Is(
        /** What it has said. */
        val value: Kind?,
    ) : FactOfMaybeKind

    /** The last reading has brought nothing. */
    data class CantRead(
        /** What the computer had said before. It may be another thing by now. */
        val last: LastKind?,
    ) : FactOfMaybeKind
}

/** One thing on the page. Each is read by itself, so one that can't be read costs the others nothing. */
sealed interface FactOfDefaultPack {
    /** Nothing has come yet. */
    data object Reading : FactOfDefaultPack

    /** The computer's last word. */
    data class Is(
        /** What it has said. */
        val value: DefaultPack,
    ) : FactOfDefaultPack

    /** The last reading has brought nothing. */
    data class CantRead(
        /** What the computer had said before. It may be another thing by now. */
        val last: DefaultPack?,
    ) : FactOfDefaultPack
}

/** One thing on the page. Each is read by itself, so one that can't be read costs the others nothing. */
sealed interface FactOfPackNow {
    /** Nothing has come yet. */
    data object Reading : FactOfPackNow

    /** The computer's last word. */
    data class Is(
        /** What it has said. */
        val value: PackNow,
    ) : FactOfPackNow

    /** The last reading has brought nothing. */
    data class CantRead(
        /** What the computer had said before. It may be another thing by now. */
        val last: PackNow?,
    ) : FactOfPackNow
}

/** The folders of a project on this computer. */
data class Folders(
    /** The paths, as the computer orders them. */
    val paths: List<String>,
    /**
     * The project was made without folders. Otherwise an empty list means that this computer has none of its folders.
     */
    val neverHasAny: Boolean,
)

/** A Fonso that works in the project. */
data class Member(
    /** Its id. */
    val id: FonsoId,
    /** Its name. */
    val name: String,
    /** It leads the project. The page has those first. */
    val leads: Boolean,
)

/** The kind of a project. The computers call it a domain. */
data class Kind(
    /** What it is. */
    val id: String,
    /** Its title. Without one the id stands on the screen. */
    val title: String?,
    /** What it's about. */
    val summary: String?,
)

/** One version of a memory pack. */
data class PackId(
    /** The package's name, for example `@cortexkit/memory-swe`. */
    val name: String,
    /** The version. */
    val version: String,
)

/** A memory pack. */
data class Pack(
    /** What it is. */
    val id: PackId,
    /** Its title in the installed version. Without one the name stands on the screen. */
    val title: String?,
    /**
     * Who has published it, if it isn't `@cortexkit`. It belongs beside a title, because anybody can call a package
     * anything.
     */
    val publisher: String?,
    /** Whether the registry has certified exactly this version as CortexKit's own. */
    val mark: Mark,
)

/** What this computer knows about the publisher of a pack. */
enum class Mark {
    /** It's certified as CortexKit's own. */
    Certified,

    /** It isn't. */
    NotCertified,

    /** This version isn't in the list of installed packages, or that list isn't there. */
    NotKnown,
}

/** Which memory pack looks after the project. */
sealed interface PackNow {
    /** The person has chosen it for this project. */
    data class Chosen(
        /** The pack. */
        val pack: Pack,
        /** How it stands on the computer. */
        val status: PackStatus,
    ) : PackNow

    /** Nobody has chosen one, so the project follows the default. What that is has to be asked by itself. */
    data class Default(val fact: FactOfDefaultPack) : PackNow
}

/** How a chosen pack stands on the computer. */
enum class PackStatus {
    /** It works. */
    Ready,

    /** The registry has withdrawn this version, or blocked it. */
    Blocked,

    /** It isn't on this computer. */
    NotHere,

    /** The computer doesn't say it. */
    NotKnown,
}

/** What the default is. */
sealed interface DefaultPack {
    /** This pack. */
    data class Pack(
        /** The pack. */
        val pack: io.cortexkit.alfonso.bridge.project.Pack,
        /** Why this one. */
        val from: Origin,
    ) : DefaultPack

    /** No pack fits, or several do. The project saves no new memories. */
    data object Nothing : DefaultPack
}

/** Where a pack comes from. */
enum class Origin {
    /** The person has chosen it for this project. */
    Chosen,

    /** It's the default of the project's kind. */
    KindDefault,

    /** It's the built-in one. */
    BuiltIn,
}

/** What a wish is about, with what the screen shows of it. */
sealed interface Subject {
    /** A kind, or `null` for no kind. */
    data class Kind(val kind: io.cortexkit.alfonso.bridge.project.Kind?) : Subject

    /** A pack. */
    data class Pack(val pack: io.cortexkit.alfonso.bridge.project.Pack) : Subject

    /** The default. */
    data object DefaultPack : Subject
}

/** One line of the list to choose from. */
data class Choice(
    /** What it is. */
    val subject: Subject,
    /** It's how the project stands now. A tap on it does nothing. */
    val isCurrent: Boolean,
)

/** What a change means for the memories that are there. All of them stay stored in any case. */
sealed interface Meaning {
    /** The project keeps the pack that was chosen for it. Only its kind changes. */
    data class PackStays(
        /** That pack. */
        val pack: Pack,
        /** How it stands. A change of the kind doesn't repair a pack that is blocked or missing. */
        val status: PackStatus,
    ) : Meaning

    /** This pack looks after the project from then on. */
    data class Uses(
        /** The pack. */
        val pack: Pack,
        /** Why this one. */
        val from: Origin,
        /** The memories in categories that it doesn't have. The nightly upkeep will skip them. */
        val outside: Outside,
    ) : Meaning

    /** **The project will stop saving new memories,** because no pack takes over. */
    data class StopsSaving(
        /** So many memories are there that the nightly upkeep will skip. */
        val memories: Long,
    ) : Meaning

    /** The computer can't say whether the project will go on saving. */
    data object NotKnown : Meaning
}

/** How many memories fall outside of a pack. */
sealed interface Outside {
    /** None. */
    data object None : Outside

    /** So many, and at least one. */
    data class Memories(val number: Long) : Outside

    /** The computer can't count them now. */
    data object CantRead : Outside
}

/** Which question a yes is for. A question that says something else is another one. A screen only gives it back. */
@JvmInline
value class QuestionId internal constructor(val number: Long)

/** The question before a change. Its words never change while it's there. */
data class Question(
    /** For `Project::confirm`. */
    val id: QuestionId,
    /** What the person has chosen. */
    val subject: Subject,
    /** What it means. */
    val meaning: Meaning,
)

/** How far a change is. */
sealed interface Step {
    /** The computer is being asked what the change means. */
    data class Checking(val subject: Subject) : Step

    /** The person can say yes. */
    data class Ask(val question: Question) : Step

    /**
     * The computer didn't say what it means, so there's no yes. "Check again" is `Project::choose` with the same wish.
     */
    data class CantCheck(val subject: Subject) : Step

    /** The computer can't name a pack that would take over, so there's no yes to the default. */
    data object NoReplacement : Step

    /** The person has said yes. The computer checks who is there, and that can take minutes. */
    data class Sending(val question: Question) : Step

    /** Nobody knows whether it was saved. "Check status" is `Project::check_status`. */
    data class NotKnown(
        /** What the person has said yes to. */
        val question: Question,
        /** The computer is being asked. */
        val isLooking: Boolean,
    ) : Step

    /** It's over. */
    data class Ended(
        /** What the person had chosen. */
        val subject: Subject,
        /** How it has ended. */
        val ending: Ending,
    ) : Step
}

/** How a change has ended. */
sealed interface Ending {
    /** The computer has it now. */
    data object Saved : Ending

    /** Nothing was changed, because the person didn't verify that it's them. */
    data object Declined : Ending

    /**
     * The project isn't as the person saw it any more, and the page shows how it is now. Nothing was changed, unless
     * nobody knew the end before ([Step.NotKnown]): then the change can have been made, and somebody has changed it
     * again.
     */
    data object Changed : Ending

    /** Nothing was changed, because the computer has refused. */
    data class Refused(
        /** Why. */
        val why: Refusal,
        /** Its code, for the record. `null` if it isn't one that surely has no private text in it. */
        val code: String?,
    ) : Ending

    /** Surely nothing has reached the computer. */
    data object NotSent : Ending
}

/** Why a computer has refused a change. */
enum class Refusal {
    /** The project isn't there any more. */
    ProjectGone,

    /** The pack isn't installed on this computer any more. */
    NotInstalled,

    /** This version of the pack was withdrawn or blocked. */
    VersionBlocked,

    /** The package isn't a memory pack for projects. */
    NotForProjects,

    /** This computer doesn't trust the publisher of the pack. */
    PublisherNotTrusted,

    /** The computer couldn't ask who is there. */
    CantVerify,

    /** The computer is asking somebody already. */
    VerifyingAnother,

    /** This phone may not change projects there. */
    NotAllowed,

    /** Another reason. The screens have a general sentence. */
    Other,
}

/** The page at one moment. */
data class Page(
    /** What the person calls the computer. */
    val computer: String,
    /** The project's name. `null` until the computer has said one. */
    val name: String?,
    /** The computer says that it doesn't have this project any more. */
    val isGone: Boolean,
    /** Its folders. */
    val folders: FactOfFolders,
    /** Who works there, those that lead it first. */
    val members: FactOfListOfMember,
    /** Its kind. `null` as its value if it has none. */
    val kind: FactOfMaybeKind,
    /** Its memory pack. */
    val pack: FactOfPackNow,
    /** The kinds to choose from. `null` if there's nothing to choose, for example while something can't be read. */
    val kinds: List<Choice>?,
    /** The packs to choose from, like [Page.kinds]. */
    val packs: List<Choice>?,
    /** A tap on a line of the two lists or on "Back to …" does something. While a yes is on its way it doesn't. */
    val mayChoose: Boolean,
    /** This computer doesn't let the phone change any of it. It can be changed at the computer itself. */
    val onlyAtTheComputer: Boolean,
    /**
     * "Back to …": what the last change from this page has replaced. A tap on it is `Project::choose`, so there's a new
     * question first.
     */
    val back: Subject?,
    /** The change that is under way, or how the last one has ended. */
    val step: Step?,
)
