// Made by rust/phone-mirror from rust/phone-hiring/src/form.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.hiring

import io.cortexkit.alfonso.bridge.Allowed
import io.cortexkit.alfonso.bridge.Asker
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.programs.ModelsWhy

/** A runner that can be chosen. */
data class Runner(
    /** The word that a hire has for it, such as `opencode2`. */
    val harness: String,
    /** Its name. */
    val name: String,
)

/** A model of a runner, out of the list that the creature's panel shows, too. */
data class Model(
    /** Who offers it. */
    val provider: String,
    /** The word for it. */
    val model: String,
    /** Its name. */
    val name: String,
    /** The line below it. */
    val note: String?,
    /** It's never chosen by itself. */
    val onlyByHand: Boolean,
)

/** How much a persona is made of: "24 capabilities, 3 flows, 2 skills". */
data class MadeOf(
    /** Its capabilities. */
    val capabilities: Long,
    /** Its flows. */
    val flows: Long,
    /** Its skills, only when the computer could read the whole inventory. */
    val skills: Long?,
)

/** The selected persona for the read-only preview. */
data class PersonaPreview(
    /** The selector already used for the row's configuration read. */
    val selector: String,
    /** Display facts from the matching choice, not from its selector. */
    val info: PersonaInfo?,
)

/** A field in which the person types. */
enum class Field {
    /** "In charge of". */
    Purpose,

    /** "Name". */
    Name,
}

/** The page with the form, and the one of the hire over it. */
data class FormPage(
    /** It goes up each time the page has changed. "Hire" names it. */
    val number: Long,
    /** Where the new Fonso belongs. `null` as long as no project and no head of a workspace is picked. */
    val place: Place?,
    /** The workspace, which can be picked before the project. `null` while nothing is picked. */
    val workspace: InWorkspace?,
    /** The computer that hires. It comes and goes with the place. */
    val computer: ComputerName?,
    /** "What is it in charge of?" */
    val purpose: TextField,
    /** It has to be there: for everybody who reports to the head of a project. A head finds out itself. */
    val needsPurpose: Boolean,
    /** "Name". */
    val name: TextField,
    /**
     * "Known as @issue-triage": the word that a proposal has for the Fonso beside its name. Only when it's another one.
     */
    val knownAs: String?,
    /** The persona. */
    val persona: PersonaNow,
    /** All that can be chosen, the built-in ones first. Empty if there's nothing to choose. */
    val personas: List<PersonaRow>,
    /** The persona of the proposal, when it isn't among them: a row more in the choice. */
    val proposedPersona: String?,
    /** "24 capabilities, 3 flows, 2 skills". */
    val madeOf: MadeOf?,
    /** What opens the read-only page when the person taps the Made of row. */
    val preview: PersonaPreview?,
    /**
     * The changes that a proposal has made to the persona. They're facts and no fields, and they go when another
     * persona is chosen.
     */
    val changes: List<Change>,
    /** Whom a workspace head reports to. `null` for a project. */
    val reportsTo: ReportsTo?,
    /** The runners. None without a place. */
    val runners: List<RunnerRow>,
    /** The models of the runner. Empty until they're known. */
    val models: List<ModelRow>,
    /**
     * Why the chosen runner has no models to choose from. A program line uses the same words and button as a sign-in
     * that needs it. For other reasons, the screen uses the name of the selected runner. `null` means there is no
     * specific explanation.
     */
    val modelsEmpty: ModelsWhy?,
    /** The model that is chosen: its name, or the word for it. It can be one that isn't in the list. */
    val model: String?,
    /** The creature. */
    val creature: String,
    /** Its picture is there. */
    val hasPicture: Boolean,
    /** "Works in". */
    val folders: List<String>,
    /** The form belongs to a proposal. */
    val isProposed: Boolean,
    /** Whether "Hire" works. */
    val can: Allowed<NotYet>,
    /** The page of the hire, which stands in front of the form. */
    val hire: HirePage?,
)

/** A field in which the person types. */
data class TextField(
    /**
     * **The screen writes the text into its field only when this number has gone up.** Otherwise it's what the screen
     * itself has reported, perhaps a moment late, and writing it back would take letters from under a finger.
     */
    val number: Long,
    /** The text. */
    val text: Words,
    /** So many Unicode scalars it may have, without the spaces around it. */
    val most: Long,
)

/** The persona that is chosen. */
data class PersonaNow(
    /**
     * Its title, or its id. `null` for the one that every computer has: "Fonso". It's chosen as long as nobody knows
     * the choices.
     */
    val title: String?,
    /** Where it comes from. */
    val from: From?,
    /** It's the one that the proposal has. */
    val isProposed: Boolean,
)

/** A persona in the choice. */
data class PersonaRow(
    /** The persona. */
    val persona: PersonaChoice,
    /** It's the one that is chosen. */
    val isChosen: Boolean,
)

/** Whom a workspace head reports to. */
data class ReportsTo(
    /** The Fonso. `null` is the person: "You". */
    val now: FonsoId?,
    /** The heads that can be chosen beside the person. */
    val heads: List<Asker>,
)

/** A runner in the choice. */
data class RunnerRow(
    /** The runner. */
    val runner: Runner,
    /** It's the one that is chosen. */
    val isChosen: Boolean,
)

/** A model in the choice. */
data class ModelRow(
    /** The model. */
    val model: Model,
    /** It's the one that is chosen. */
    val isChosen: Boolean,
)

/** Why "Hire" doesn't work yet. */
enum class NotYet {
    /** No project and no head of a workspace is picked. */
    PlaceMissing,

    /** There is no workspace for the new project yet. */
    WorkspaceMissing,

    /** A name for the registry contains characters it doesn't accept. */
    ProjectName,

    /** It has no name. */
    NameMissing,

    /** The name has more than 24 characters. */
    NameTooLong,

    /** Nobody has said what it's in charge of. */
    PurposeMissing,

    /** No model is chosen. */
    ModelMissing,

    /** The picture isn't drawn yet. */
    PictureMissing,

    /**
     * What the proposal says was too long for Android's saved state. It has to be read again, and `Event::Proposal`
     * brings it.
     */
    ProposalMissing,

    /** Nobody knows yet whether this form was sent before the app ended. */
    Checking,

    /** A hire of this form is on its way, or its end is on the page. */
    Hiring,

    /** What it is in charge of is longer than the service accepts. */
    PurposeTooLong,
}
