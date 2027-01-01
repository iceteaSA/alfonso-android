// Made by rust/phone-mirror from alfonso-rules/crates/phone-signed/src/settings.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.signed

/** A change of the computer's settings. "This computer's settings" asks for it, never a Fonso. */
data class Settings(
    /** How often the card has come back because its answer couldn't be verified. Signed. */
    val round: Long,
    /**
     * Why the last answer couldn't be verified: `time`, `plan`, `decision`, `signature` or `key`. Nothing was changed
     * then.
     */
    val unverified: String?,
    /** The computer's digest of the whole plan. Signed. */
    val planDigest: String,
    /** The version of the settings that it changes. Signed. */
    val baseRevision: String,
    /** The settings that change. */
    val changes: List<Change>,
    /** How it takes effect. `null` if the card doesn't say so, and then it can only be declined. */
    val effect: TakesEffect?,
    /** The ids of the projects that it touches. */
    val projects: List<String>,
    /** Changes of what is permitted, and settings files that change without a setting. */
    val policies: List<Policy>,
    /** Modules that will start with other programs. */
    val starts: List<ModuleStart>,
    /** The settings files that are written or accepted. */
    val files: List<File>,
    /** The safety level that it sets for the whole computer. */
    val safetyLevel: SafetyLevelChange?,
    /** A module whose settings can't be read and are replaced completely. */
    val replaces: ReplacesUnreadable?,
    /**
     * The names of the parts that this app isn't shown or doesn't know. If there's one, the card can only be declined.
     */
    val notShown: List<String>,
)

/** One setting that changes. */
data class Change(
    /** The module it belongs to. `daemon` is CortexKit's own core. */
    val moduleId: String,
    /** The project it's for. `null`: not for a single project. */
    val projectId: String?,
    /** Which setting. */
    val path: String,
    /** The value before. */
    val old: Value,
    /** The value afterwards. */
    val new: Value,
    /** Whether they differ. */
    val compared: Compared,
    /** Where the old value comes from. */
    val oldSource: Source,
    /** Where the new one comes from. */
    val newSource: Source,
    /** When it takes effect. */
    val applies: Applies,
    /** It could take effect at once, but its module holds it back until this happens. */
    val heldUntil: Transition?,
)

/** Where a value comes from. */
sealed interface Source {
    /** Nobody has set it. */
    data object Default : Source

    /** The person's own setting. */
    data object User : Source

    /** A setting of the workspace. */
    data object Workspace : Source

    /** A setting of the project. */
    data object Project : Source

    /** A word that this version doesn't know. The card can only be declined. */
    data class Other(val word: String) : Source
}

/** When a setting takes effect. */
sealed interface Applies {
    /** At once. */
    data object Live : Applies

    /** When the module restarts. */
    data object ModuleRestart : Applies

    /** When CortexKit restarts. */
    data object DaemonRestart : Applies

    /** When the module starts the next time. */
    data object NextStart : Applies

    /** When the module's connections have been opened again. */
    data object RouteRebind : Applies

    /** For chats that begin afterwards. */
    data object NewSessions : Applies

    /** A word that this version doesn't know. The card can only be declined. */
    data class Other(val word: String) : Applies
}

/** What happens to a module. */
enum class Transition {
    /** Nothing, it takes the change at once. */
    Live,

    /** It restarts. */
    ModuleRestart,

    /** Its open connections close and open again. */
    RouteRebind,

    /** Nothing until it starts the next time. */
    NextStart,

    /** Nothing until CortexKit restarts. */
    DaemonRestart,
}

/** How the whole change takes effect. */
data class TakesEffect(
    /** The earlier version of the settings that it goes back to. `null`: it's an ordinary change. */
    val rollsBackTo: String?,
    /** What happens to each module. */
    val modules: List<ModuleEffect>,
    /** The computer compares what runs with the new settings afterwards, so modules may start, stop or restart. */
    val reconciles: Boolean,
    /** The programs that would run after going back. */
    val programs: List<RollbackProgram>,
)

/** What happens to one module. */
data class ModuleEffect(
    /** Which one. */
    val moduleId: String,
    /** What happens. */
    val transition: Transition,
    /** All its new settings take effect together. */
    val allTogether: Boolean,
    /** It isn't running, and it waits until it starts. */
    val waitsForStart: Boolean,
    /** It waits until CortexKit restarts. */
    val waitsForDaemon: Boolean,
    /** Settings that could take effect at once and wait with the rest. */
    val held: List<String>,
    /**
     * The computer's own words about it, in English and for developers. **A page leaves them out:** each transition
     * that can be read here has its own sentence in `approval-words`, which says the same in the person's language. A
     * plan with another transition can't be read at all.
     */
    val explanation: String,
)

/** A program that would run after going back. */
data class RollbackProgram(
    /** The module that starts it. */
    val moduleId: String,
    /** What it's for. */
    val input: String,
    /** The one that was allowed then. */
    val approvedThen: ProgramFile,
    /** The one that is there now. */
    val onDiskNow: ProgramFile,
)

/** A program as a file. */
sealed interface ProgramFile {
    /** There's none. */
    data object Absent : ProgramFile

    /** This one. */
    data class File(
        /** Its path. */
        val program: String,
        /** The digest of its contents. */
        val sha256: String,
    ) : ProgramFile

    /** Something that this version doesn't understand. The card can only be declined. */
    data class Other(val value: Value) : ProgramFile
}

/** A change beside the settings. */
sealed interface Policy {
    /** What a module says that it needs. */
    data class Declaration(
        /** Which module. */
        val moduleId: String,
        /** Each part of it. */
        val entries: List<Entry>,
        /** There was none before. */
        val isNew: Boolean,
        /** There's none afterwards. */
        val isGone: Boolean,
        /** The computer's words. */
        val reason: String?,
    ) : Policy

    /** CortexKit's own settings file. */
    data class OwnSettings(
        /** Each part of it that the card names. The rest of the file stays as it is. `null` if it's hidden. */
        val entries: List<Entry>?,
        /** The computer's words. */
        val reason: String?,
    ) : Policy

    /** The program that a module was checked with. */
    data class ReviewedProgram(
        /** Which module. */
        val moduleId: String,
        /** The one before, if any. */
        val old: String?,
        /** The one afterwards, if any. */
        val new: String?,
        /** The computer's words. */
        val reason: String?,
    ) : Policy

    /** A settings file that changes without any setting changing. */
    data class LayerFile(
        /** Which module. */
        val moduleId: String,
        /** Whose settings the file holds, for example `user`. */
        val layer: String,
        /** The file before. */
        val old: FileState,
        /** The file afterwards. */
        val new: FileState,
    ) : Policy
}

/** One part of a declaration or of a settings file. */
data class Entry(
    /** The names that lead to it, from the outside in. */
    val path: List<String>,
    /** The value before. `null`: it wasn't there. */
    val old: Value?,
    /** The value afterwards. `null`: it's gone. */
    val new: Value?,
    /** Whether they differ. */
    val compared: Compared,
)

/** A file. */
sealed interface FileState {
    /** It isn't there. */
    data object Absent : FileState

    /** It is. */
    data class There(
        /** The digest of its contents. */
        val sha256: String,
        /** Its size. */
        val bytes: Long,
    ) : FileState
}

/** A module that will start with something else. */
data class ModuleStart(
    /** Which one. */
    val moduleId: String,
    /** Where that comes from, if the card says so. */
    val origin: Source?,
    /** Its programs. */
    val programs: List<ProgramChange>,
    /**
     * Its program has changed since the version that this goes to. It restarts on the program that's on the disk now.
     */
    val changedSinceTarget: Boolean,
    /** It runs an older program. It restarts on the program of this plan. */
    val changedSinceActive: Boolean,
)

/** A program that changes. */
data class ProgramChange(
    /** What it's for. */
    val input: String,
    /** The one before. */
    val old: Launch,
    /** The one afterwards. */
    val new: Launch,
)

/** How a program is started. */
sealed interface Launch {
    /** Not at all. */
    data object Absent : Launch

    /** Like this. */
    data class Program(
        /** The program. */
        val program: String,
        /** What it's started with, each part for itself. A part can hold spaces, so the page mustn't join them. */
        val arguments: List<String>,
    ) : Launch

    /** Something that this version doesn't understand. The card can only be declined. */
    data class Other(val value: Value) : Launch
}

/** A settings file of a project or a workspace. */
data class File(
    /** The module whose settings it holds. */
    val moduleId: String,
    /** What happens. */
    val operation: FileOperation,
    /** Whether it belongs to a project or a workspace. */
    val scope: FileScope,
    /** Which one. */
    val scopeId: String,
    /** The folder. */
    val folder: String,
    /** The file in it. */
    val file: String,
)

/** What happens to a settings file. */
enum class FileOperation {
    /** The computer writes the change into it. */
    Write,

    /** A person or a Fonso has changed it, and it's accepted as it is. */
    Adopt,

    /** A person or a Fonso has deleted it, and that's accepted. */
    Removed,
}

/** Whom a settings file belongs to. */
enum class FileScope {
    /** A project. */
    Project,

    /** A workspace. */
    Workspace,
}

/** A change of the safety level. */
data class SafetyLevelChange(
    /** The one before. `null`: the computer doesn't say. It can be the same as the new one. */
    val old: SafetyLevel?,
    /** The one afterwards, never [SafetyLevel.Custom]. */
    val new: SafetyLevel,
)

/** How much modules may do without asking. */
enum class SafetyLevel {
    /** Open. */
    Open,

    /** Balanced. */
    Balanced,

    /** Careful. */
    Careful,

    /** Locked. */
    Locked,

    /** The settings matched none of them. */
    Custom,
}

/** Settings that can't be read, and that a yes replaces completely. */
data class ReplacesUnreadable(
    /** The module. */
    val moduleId: String,
    /** The computer's words about why they can't be read. */
    val message: String,
    /** The file, if it's known. */
    val path: String?,
)
