import com.android.build.api.dsl.CommonExtension
import org.gradle.api.JavaVersion
import org.gradle.api.Project
import org.gradle.api.provider.ProviderFactory
import org.gradle.api.tasks.testing.logging.TestExceptionFormat
import org.gradle.api.tasks.testing.logging.TestLogEvent

/** The oldest Android that the app runs on: Android 10. */
const val OLDEST_ANDROID = 29

/** The Android whose rules the app follows: Android 17. */
const val TARGET_ANDROID = 37

/** The NDK that compiles the native code. scripts/android-env.sh names the same one. */
const val NDK = "29.0.14206865"

/**
 * The processors that the app runs on, by Android's names. The cheapest phones still run Android for 32 bits, and x86_64 is for
 * Chromebooks and simulated phones. scripts/check-app.py expects the same three.
 */
val PHONES = listOf("arm64-v8a", "armeabi-v7a", "x86_64")

/** The one processor type that was asked for with -Palfonso.processor, or all of these. */
fun ProviderFactory.chosenProcessors(all: List<String>): List<String> = gradleProperty("alfonso.processor").map(::listOf).getOrElse(all)

/**
 * The languages of the app beside English, as Android names a folder for one: "de", or "b+zh+Hans" with a script. They are the folders of
 * the module `words`, and there is no second list. What lies in `src/debug` is only in test builds, see `words/README.md`.
 *
 * Android's own libraries name Chinese after a country and not after its script, so for them that name comes along.
 */
fun Project.translatedInto(isForTests: Boolean): List<String> = listOfNotNull("main", "debug".takeIf { isForTests })
    .flatMap { rootProject.file("words/src/$it/res").list().orEmpty().toList() }
    // Android also has folders such as values-night, values-v31 and values-car.
    .mapNotNull { Regex("values-(b\\+[A-Za-z0-9+]+|(?!car$)[a-z]{2,3}(?:-r[A-Z]{2})?)").matchEntire(it)?.groupValues?.get(1) }
    .flatMap { if (it == "b+zh+Hans") listOf(it, "zh-rCN") else listOf(it) }
    .distinct().sorted()

/** What is the same in every module: the versions of Android, Java and the tools, and how strict lint is. */
fun CommonExtension.alfonsoModule() {
    compileSdk {
        version = release(TARGET_ANDROID) { minorApiLevel = 2 }
    }
    buildToolsVersion = "37.0.0"
    ndkVersion = NDK
    defaultConfig.minSdk = OLDEST_ANDROID
    compileOptions.apply {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    // A failed test says in the log what was wrong, so that nobody needs the report of a machine that is gone.
    testOptions.unitTests.all { test ->
        test.testLogging {
            exceptionFormat = TestExceptionFormat.FULL
            events(TestLogEvent.FAILED)
        }
    }
    lint.apply {
        warningsAsErrors = true
        abortOnError = true
        // These three report that somebody published a newer version, so the same commit would pass today and fail tomorrow.
        disable += setOf("AndroidGradlePluginVersion", "GradleDependency", "NewerVersionAvailable")
        // A language that only test builds have may lag behind the English. AppLanguageTest is strict about those that people have.
        disable += "MissingTranslation"
    }
}
