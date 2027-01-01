package io.cortexkit.alfonso.mail

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Compose skips a part when it gets the same again. For that every one of its parameters has to be of a type that says truthfully whether it
 * has changed. The compiler writes down what it thinks of each, and a part that it can't be sure of turns this red: usually it takes a type
 * with a `var`, or one of another module that isn't in `ui/never-changes.conf`.
 */
class CompilerReportTest {
    private val report = File(System.getProperty("alfonso.report")!!)

    @Test
    fun `every part can be skipped`() {
        val functions = File(report, "mail-composables.txt").readText().split(Regex("(?m)^(?=(\\S.*)?\\bfun )")).filter { "fun " in it }
        assertTrue("the report has only ${functions.size} parts", functions.size > 10)
        val wrong = functions.mapNotNull { function ->
            val name = function.substringAfter("fun ").substringBefore("(")
            val changing = function.lines().filter { it.trimStart().startsWith("unstable") }
            // One that gives a value back can't be skipped, because its caller needs the value.
            val isPart = function.startsWith("restartable")
            if (!isPart || changing.isEmpty() && "skippable" in function.substringBefore("fun ")) null else "$name ${changing.joinToString { it.trim() }}"
        }
        assertEquals("", wrong.joinToString("\n"))
    }
}
