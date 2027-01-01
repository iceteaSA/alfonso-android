package io.cortexkit.alfonso.words

/** With what this phone finds out whether it's the person. Only Android knows it. */
enum class Means { Fingerprint, Face, ScreenLock }

/** What TalkBack says where a page only draws something. The parts of `ui/` use these words, and they know nothing of the core. */
object SpokenWords {
    /** Behind the words of a button, for somebody who can't see the sign of the check on it: "Allow once, with your fingerprint". */
    fun check(means: Means): Sentence = when (means) {
        Means.Fingerprint -> say(R.string.check_said_fingerprint)
        Means.Face -> say(R.string.check_said_face)
        Means.ScreenLock -> say(R.string.check_said_screen_lock)
    }

    /** "Before: Off. After: On.", for somebody who can't see the two boxes. Each of the four is a finished text. */
    fun change(before: String, from: String, after: String, to: String): Sentence =
        say(R.string.settings_change_said, Filling.Exact(before), Filling.Exact(from), Filling.Exact(after), Filling.Exact(to))
}
