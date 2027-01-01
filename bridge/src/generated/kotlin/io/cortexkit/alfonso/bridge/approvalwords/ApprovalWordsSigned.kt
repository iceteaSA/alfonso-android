// Made by rust/phone-mirror from alfonso-rules/crates/approval-words/src/signed.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approvalwords

import io.cortexkit.alfonso.bridge.ApprovalSentenceSlot
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** The app's words for a signed approval. Names, ids, commands and other data remain in the corresponding facts. */
data class SignedWords(
    /** What is being requested and what a yes does. */
    val question: Heading,
    /** That this phone doesn't know who asks. */
    val askerNote: Sentence?,
    /** What can and can't be allowed in each request. */
    val requests: List<RequestWords>,
    /** The labels on the available lengths, in the order of `Signed::lengths`. */
    val lengths: List<ApprovalSentenceSlot>,
    /** The heading when there is a choice of length. */
    val lengthsTitle: Sentence?,
    /** Where the chosen answer counts, when the permissions don't name its scope. */
    val reach: Sentence?,
    /** Whom the chosen answer covers. */
    val covers: List<Sentence>,
    /** The warning about allowing something until it is revoked. */
    val lastsLong: Heading?,
    /** What stands on the yes button. */
    val yes: Sentence?,
    /** Why there's no yes. More than one reason can stand there. */
    val noYes: List<Sentence>,
    /** The button to set up a screen lock, if one is needed. */
    val openSettings: Sentence?,
    /** The permissions on the card, in fact order. */
    val permissions: List<SignedPermission>,
    /** What changes in the computer's settings. */
    val settings: SettingsWords?,
    /** The words around the automation and what it needs to run. */
    val install: InstallWords?,
    /** The words around what a program would get in the vault. */
    val vault: VaultWords?,
    /** The checked recovery transfer details, present only when the whole description renders. */
    val transfer: RecoveryTransferWords?,
)

/** The words around a request to use a saved item. */
data class RequestWords(
    /** The title if there is no readable request to name. */
    val unreadable: Sentence?,
    /** Why the switch stays off. */
    val switch: Sentence?,
    /** Where a secret may go and where it goes in a request. */
    val destination: DestinationWords?,
    /** What the Fonso says about undoing this request. */
    val undoable: Sentence?,
    /** Heading above the Fonso's own purpose. */
    val why: Sentence?,
    /** Heading above what the Fonso expects to happen. */
    val expects: Sentence?,
    /** That the request came from another computer. */
    val askedFrom: Sentence?,
    /**
     * That the computer also presses the sign-in button for this one, when it doesn't for every request on the card.
     */
    val signsIn: Sentence?,
    /** The labels for a single program that gets a saved password, when the full description can be shown. */
    val program: RequestProgramWords?,
)

/** The labels beside every destination. The actual addresses remain whole in the facts. */
data class DestinationWords(
    /** What the listed destinations mean. */
    val title: Sentence,
    /** Where the key goes in a request, if it is a key. */
    val keyPlace: Sentence?,
)

/** Words beside a local program's details. Paths and argument lines stay in `Wants::Program`. */
data class RequestProgramWords(
    /** Beside the requested program path. */
    val path: Sentence,
    /** Beside the resolved file when different from the requested path. */
    val file: Sentence,
    /** Above the arguments, or the whole line when there are none. */
    val arguments: Sentence,
    /** Beside the working folder. */
    val folder: Sentence,
    /** Beside the computer's name. */
    val computer: Sentence,
    /** The paired computer's name from the page. */
    val computerName: Sentence,
)

/** The words on one signed permission. */
data class SignedPermission(
    /** What each row covers, in order. */
    val rows: List<PermissionRow>,
    /** On which computers the permission counts, when that isn't said by a choice. */
    val computers: Sentence?,
    /** How long it lasts, when that isn't said by a choice. */
    val lasts: Sentence?,
    /** That it replaces other permissions. */
    val replaces: Sentence?,
)

/** The app's words beside a row's signed data. */
data class PermissionRow(
    /** Who may do it. */
    val holder: Sentence,
    /** The kind of thing they may use. */
    val subject: Sentence,
    /** That the app has no name it can show for the subject, if so. */
    val unnamed: Sentence?,
    /** The kind of resource it covers, if one is named. */
    val resource: Sentence?,
    /** The app's word for each ability. */
    val effects: List<Sentence>,
    /**
     * What each ability is, in the order of [PermissionRow.effects]. Show it in place of the ability's `label`, which
     * is signed in English. `null` where the words here wouldn't be sure to say the same: then show the `label` as it
     * came.
     */
    val abilities: List<ApprovalSentenceSlot>,
    /** The limit on the HTTP methods, if one is named. */
    val methods: Sentence?,
    /** Where a saved item may go, if given. */
    val destination: DestinationWords?,
    /**
     * What the computer does with the password when it signs in with this login by itself, the sign-in button included.
     */
    val signsIn: Sentence?,
)

/** What the page says about installing an automation. */
data class InstallWords(
    /** Where the automation runs. */
    val runsOn: Sentence,
    /** What version is installed. */
    val version: Sentence,
    /** The heading above what it may use, if there is anything. */
    val allows: Sentence?,
    /** Each request to the vault in fact order. */
    val requests: List<InstallRequestWords>,
    /** The heading that separates unsigned claims from facts. */
    val saysItself: Sentence?,
    /** The title above the unsigned source. */
    val source: Sentence?,
    /** The title above the unsigned trial. */
    val trial: Sentence?,
    /** The words around the unsigned account of what is different from the version before. */
    val comparison: ComparisonWords?,
    /** The heading above the unsigned account of what it can do. */
    val capabilities: Sentence?,
)

/** The app's labels for a thing an automation needs from the vault. */
data class InstallRequestWords(
    /** The kind of thing. */
    val subject: Sentence,
    /** Where it may be used. */
    val destination: DestinationWords,
    /** The limit on the HTTP methods, if there is one. */
    val methods: Sentence?,
    /** How long it may be used. */
    val lasts: Sentence,
)

/** The app's words on a vault access card. */
data class VaultWords(
    /** What access the program gets, in order. */
    val grants: List<Sentence>,
    /** That the plugin asked for a different name, when it did. */
    val askedName: Sentence?,
    /** How long the access lasts. */
    val lasts: Sentence,
)
