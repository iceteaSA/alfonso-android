// Made by rust/phone-mirror from alfonso-rules/crates/mail-page/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.mailrules

import io.cortexkit.alfonso.bridge.approvalwords.Device

/**
 * The row “Mail” on the Fonso's page.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Row(
    /** It's there. */
    val isShown: Boolean,
    /** How many addresses the Fonso has, as far as that was ever read. */
    val addresses: Long?,
) {
    override fun toString() = "Row(..)"
}

/**
 * What is known of the list.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Reading {
    /** It's as the computers have it now. */
    data object Current : Reading

    /** It's being read. What stands there is from before. */
    data object Now : Reading

    /** It couldn't be read. */
    data object Failed : Reading

    /** It's from this moment, and nobody can be asked now. */
    data class Since(val at: Long) : Reading {
        override fun toString() = "Since(..)"
    }
}

/**
 * One line about a change or about why nothing can be changed.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Note {
    /** A change is under way. */
    data object Changing : Note

    /** Its answer was lost, and the crate asks what became of it. */
    data object Uncertain : Note

    /** Nobody could say what became of it. */
    data object ResultUnknown : Note

    /** It wasn't done, and why. */
    data class Refused(val refusal: Refusal) : Note {
        override fun toString() = "Refused(..)"
    }

    /** The address is different from what stood there. */
    data class Conflict(val conflict: io.cortexkit.alfonso.bridge.mailrules.Conflict) : Note {
        override fun toString() = "Conflict(..)"
    }

    /** The address can't be taken any more. */
    data class WhyNot(
        /** Why. */
        val why: io.cortexkit.alfonso.bridge.mailrules.WhyNot,
        /** The computer that has it. */
        val on: Computer,
        /** Where it's read. */
        val source: Source,
    ) : Note {
        override fun toString() = "WhyNot(..)"
    }

    /** What stands there is from this moment, and nobody can be asked now. */
    data class NotCheckedSince(val at: Long) : Note {
        override fun toString() = "NotCheckedSince(..)"
    }
}

/**
 * Accounts of one program Mail with the same address.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Twice(
    /** The Mac. */
    val computer: Computer,
    /** What all of them are called, if it's the same. */
    val name: Private?,
    /** How many. */
    val count: Long,
) {
    override fun toString() = "Twice(..)"
}

/**
 * A yes of this device wouldn't count on the computer that is asked for a change.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class NotCounted(
    /** Why not. */
    val why: io.cortexkit.alfonso.bridge.approvalstanding.Note,
    /** The computer. */
    val computer: Computer,
    /** This device. */
    val device: Device,
) {
    override fun toString() = "NotCounted(..)"
}

/**
 * The field for senders.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class FromField(
    /** The complete ones. Each can be taken away. */
    val addresses: List<Private>,
    /** What the text field behind them shows. */
    val typed: Private,
    /** What is wrong. */
    val issue: Issue?,
) {
    override fun toString() = "FromField(..)"
}

/**
 * The field for the subject.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class SubjectField(
    /** What the text field shows. */
    val typed: Private,
    /** What is wrong. */
    val issue: Issue?,
) {
    override fun toString() = "SubjectField(..)"
}

/**
 * What is wrong in a field.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
sealed interface Issue {
    /** It can't be sent like this. */
    data class Invalid(val invalid: io.cortexkit.alfonso.bridge.mailrules.Invalid) : Issue {
        override fun toString() = "Invalid(..)"
    }

    /** The service didn't take it. */
    data class Refused(val refusal: Refusal) : Issue {
        override fun toString() = "Refused(..)"
    }
}

/**
 * What a button does, for its words and its look.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
enum class Press {
    /** Go to the list to pick from. */
    AssignAddress,

    /** Go to the page of an address. */
    Open,

    /** Assign the address. */
    Assign,

    /** Assign it, which ends wider access. */
    LimitAndAssign,

    /** Take it from another Fonso. */
    Move,

    /** Save the rule. */
    Save,

    /** Go to the question before the address is taken away. Quiet, in the color of a no. */
    AskUnassign,

    /** Take it away. In the color of a no. */
    Unassign,

    /** Close the question. */
    Cancel,

    /** Sign in to Google again. */
    SignIn,

    /** Connect Gmail again. */
    ConnectGmail,

    /** Open Gmail. */
    OpenGmail,

    /** The person has looked into the mailbox, and the warning about missed mail can go. */
    Checked,

    /** Go to Sign-ins & keys. */
    ConnectAccount,

    /** Open the help. */
    WhatCounts,

    /** Ask once more what became of a change. */
    CheckAgain,

    /** Read the list once more. */
    TryAgain,
}
