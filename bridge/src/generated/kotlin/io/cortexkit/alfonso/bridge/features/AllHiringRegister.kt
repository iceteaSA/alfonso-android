// Made by rust/phone-mirror from rust/phone-all/src/hiring/register.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.sentences.Sentence

/** Words around the project step that aren't part of the editable form. */
sealed interface RegisterWords {
    /** What is being made. */
    data class Making(val sentence: Sentence) : RegisterWords

    /** The answer could not settle whether anything was made. */
    data class TryAgain(val sentence: Sentence) : RegisterWords

    /** An error at the Project row. */
    data class AtProject(val sentence: Sentence) : RegisterWords

    /** An error at the Workspace row. */
    data class AtWorkspace(val sentence: Sentence) : RegisterWords

    /** Verification ended without making anything. */
    data class NotVerified(val sentence: Sentence) : RegisterWords

    /** The request could not be sent. */
    data object NotSent : RegisterWords

    /** The service refused the request for another reason. */
    data class Refused(
        /** The code, when it has a specific sentence on the phone. */
        val code: String,
        /** A service reason in the same format as a refused hire. */
        val trouble: Trouble?,
    ) : RegisterWords

    /** The project was made, but the next step did not succeed. */
    data class Made(val sentence: Sentence) : RegisterWords
}
