// Made by rust/phone-mirror from rust/phone-shells/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.shells

/** The page of a command, as it is now. The lines of its output are asked for with `Pages::lines_from`. */
data class ShellPage(
    /** What its row says. Once it's over, [ShellRow.ended] and `took` belong to the last line. */
    val row: ShellRow,
    /** The command as it was written, on as many lines. Its secrets are masked. */
    val command: String,
    /** Agent Foundational Toolkit has cut the command. */
    val isCommandCut: Boolean,
    /** What it has printed. None until something of it is here. */
    val output: ShellOutput?,
    /** The computer doesn't give out what this command prints. */
    val hasNoOutput: Boolean,
    /** The place of "Stop". */
    val stop: StopButton,
    /** What came of the last stop. */
    val said: StopSaid?,
)

/** What a command has printed, as far as it's here. */
data class ShellOutput(
    /** The text. While it only grows, or loses its oldest lines, it keeps its number. */
    val text: Text,
    /** It's the screen of a program that draws on a whole one, and not lines that follow each other. */
    val isScreen: Boolean,
    /** So many bytes were printed before the first line that is here. */
    val earlier: Long,
)
