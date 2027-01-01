package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.approval.Checked
import io.cortexkit.alfonso.bridge.approval.NoCheck
import java.security.Signature
import io.cortexkit.alfonso.host.Answer as PhoneAnswer

/**
 * A [Sheet] for which Android checks the person: by a finger, a face or the screen lock.
 *
 * Android's prompt gets a signature of the key store as its `CryptoObject`, and the key store releases it only when the prompt has really
 * checked the person. So nobody here can say that a check has succeeded. [confirmed] hands the signature back, and what the core hears
 * depends on whether the key store signs with it.
 *
 * The prompt may offer the screen lock beside a fingerprint or a face, but on Android 10 only these two.
 */
sealed class PromptSheet : Sheet() {
    internal abstract val key: PromptKey

    /**
     * Asks for the signature that the prompt needs, a new one for each prompt. [then] gets it on the main thread. It gets null when none
     * can be had. The core knows why by then, and this sheet is closed.
     */
    fun open(then: (Signature?) -> Unit) = key.begin(then)

    /** The prompt has ended well, with this signature. */
    fun confirmed(signature: Signature) = key.finish(signature)

    /** The person has closed the prompt. */
    abstract fun cancelled()

    /** The prompt has ended without the person wanting it, for example after too many wrong fingers. */
    fun failed() = key.answered(Answer.Failed)

    /** This phone can't check the person, or can't do it now. */
    fun notPossible(why: NoCheck) = key.answered(Answer.Checked(Checked.NotPossible(why)))
}

/** A [PromptSheet] that only asks whether it's the person. */
sealed class PersonSheet : PromptSheet() {
    override fun cancelled() = key.answered(Answer.Checked(Checked.Cancelled))

}

/**
 * What stands between a prompt and the key store. Only the first of all answers counts.
 *
 * @property begin gets a signature that isn't released yet.
 * @property finish signs with it. What comes of that is the answer.
 * @property answered any other end.
 */
internal class PromptKey(
    val begin: ((Signature?) -> Unit) -> Unit,
    val finish: (Signature) -> Unit,
    val answered: (Answer) -> Unit,
)

/**
 * What the core hears about a check of the person. **This is the only place that says "verified",** and it can't without a
 * [PhoneAnswer.PersonVerified], which only `host/` can make.
 */
internal fun PhoneAnswer.forCheck(): Answer = when (this) {
    is PhoneAnswer.PersonVerified -> Answer.Checked(Checked.Verified)
    PhoneAnswer.NoScreenLock -> Answer.Checked(Checked.NotPossible(NoCheck.NoScreenLock))
    PhoneAnswer.NoFinger -> Answer.Checked(Checked.NotPossible(NoCheck.NoFinger))
    PhoneAnswer.NoSensor -> Answer.Checked(Checked.NotPossible(NoCheck.NoSensor))
    PhoneAnswer.CantCheckNow -> Answer.Checked(Checked.NotPossible(NoCheck.Other))
    else -> Answer.Failed
}
