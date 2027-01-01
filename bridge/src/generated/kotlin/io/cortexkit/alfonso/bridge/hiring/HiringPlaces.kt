// Made by rust/phone-mirror from rust/phone-hiring/src/places.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.hiring

import io.cortexkit.alfonso.bridge.Asker

/** Where a new Fonso belongs. */
data class Place(
    /** The project or the workspace. */
    val kind: PlaceKind,
    /** Its name. */
    val name: String,
    /** The workspace that a project belongs to, or the workspace itself. */
    val workspace: InWorkspace,
    /** The folders that the new Fonso works in, only to look at. */
    val folders: List<String>,
    /** The project surely has no folder, so the computer gives the new Fonso one of its own. */
    val hasOwnFolder: Boolean,
)

/** What a place is. */
sealed interface PlaceKind {
    /** A project. */
    data class Project(
        /** The project's id. */
        val id: String,
        /**
         * Its head, to whom the new Fonso reports. `null`: nobody leads it yet. The new Fonso becomes its head and
         * reports to the person.
         */
        val head: Asker?,
    ) : PlaceKind

    /** At the head of a workspace. */
    data class Workspace(
        /** The workspace's id. */
        val id: String,
        /** The heads that it has already, by their names. */
        val heads: List<Asker>,
    ) : PlaceKind

    /** A project and possibly a workspace to make before hiring their first Fonso. */
    data class New(
        /** How the project gets its name. */
        val project: NewProject,
        /** Where the project will belong. */
        val workspace: NewWorkspace,
    ) : PlaceKind
}

/** How a project to be made is named. */
sealed interface NewProject {
    /** The person picked this name in the project picker. */
    data class Named(val name: String) : NewProject

    /** "No project": the project will be called like its first Fonso. */
    data object LikeTheFonso : NewProject
}

/** The workspace of a project to be made. */
sealed interface NewWorkspace {
    /** The person still has to pick a workspace before anything can be made. */
    data object Missing : NewWorkspace

    /** One that is already there. */
    data class There(
        /** Its id. */
        val id: String,
        /** Its name. */
        val name: String,
    ) : NewWorkspace

    /** A workspace to be made together with the project. */
    data class Named(val name: String) : NewWorkspace
}

/** The workspace of a project. */
sealed interface InWorkspace {
    /** Nobody has said it. */
    data object Unknown : InWorkspace

    /** It belongs to none. */
    data object Nowhere : InWorkspace

    /** This one. */
    data class In(
        /** Its id. */
        val id: String,
        /** Its name. */
        val name: String,
    ) : InWorkspace
}
