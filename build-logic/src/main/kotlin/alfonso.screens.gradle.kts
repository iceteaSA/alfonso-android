// A module that draws with Compose: the parts of the screens (ui/), and each area with its screens. It brings the libraries, the
// compiler's report about what can be skipped, and the way to draw a screen in an ordinary Java test.
import org.jetbrains.kotlin.gradle.tasks.KotlinCompile

plugins {
    id("alfonso.library")
    id("alfonso.android-in-tests")
    id("org.jetbrains.kotlin.plugin.compose")
}

val libs = extensions.getByType<VersionCatalogsExtension>().named("libs")
fun lib(name: String) = libs.findLibrary(name).get()

android {
    buildFeatures { compose = true }
    testOptions {
        // The tests draw with the real resources of the app.
        unitTests.isIncludeAndroidResources = true
    }
}

// The compiler writes its report for the tests of a module under the same name as the one for the module itself, so that one is kept.
val compilerWrites = layout.buildDirectory.dir("compose/last")
val compilerSays = layout.buildDirectory.dir("compose/main")
composeCompiler {
    reportsDestination = compilerWrites
    // What the compiler can't know, because these modules aren't compiled with it: which types never change.
    stabilityConfigurationFiles.add(rootProject.layout.projectDirectory.file("ui/never-changes.conf"))
}
tasks.withType<KotlinCompile>().matching { it.name == "compileDebugKotlin" }.configureEach {
    // A compiler that looks only at the changed files reports only about those. The Android plugin turns that on after this script was read,
    // so it's turned off when the task runs.
    doFirst { (this as KotlinCompile).incremental = false }
    val from = compilerWrites.get().asFile
    val to = compilerSays.get().asFile
    doLast { from.copyRecursively(to, overwrite = true) }
    // Without this line Gradle could take the compiled module from its store of finished work, and the report would be missing.
    outputs.dir(to).withPropertyName("composeReport")
}

dependencies {
    val bom = platform(lib("compose-bom"))
    "implementation"(bom)
    "implementation"(lib("compose-foundation"))
    "implementation"(lib("compose-runtime"))
    "implementation"(lib("compose-ui"))
    "testImplementation"(bom)
    "testImplementation"(lib("junit"))
}
if (path != ":ui:checks") dependencies { "testImplementation"(project(":ui:checks")) }

tasks.withType<Test>().configureEach {
    val pictures = layout.projectDirectory.dir("src/test/pictures")
    // -Palfonso.language=de draws the pages in this language and compares them with nothing, see scripts/pictures.sh.
    val language = providers.gradleProperty("alfonso.language").getOrElse("")
    val written = layout.buildDirectory.dir("pictures/$name" + if (language.isEmpty()) "" else "-$language")
    val report = compilerSays.get().asFile
    // -Palfonso.pictures=new writes the pictures and texts of the repository anew instead of comparing them.
    val makesNew = providers.gradleProperty("alfonso.pictures").getOrElse("") == "new"
    inputs.files(fileTree(pictures)).withPropertyName("pictures").withPathSensitivity(PathSensitivity.RELATIVE)
    inputs.property("makesNew", makesNew)
    inputs.property("language", language)
    outputs.dir(written).withPropertyName("written")
    jvmArgumentProviders.add {
        listOf(
            "-Dalfonso.pictures=$pictures",
            "-Dalfonso.pictures.new=$makesNew",
            "-Dalfonso.language=$language",
            "-Dalfonso.written=${written.get().asFile}",
            "-Dalfonso.report=$report",
        )
    }
}
