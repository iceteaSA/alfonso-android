plugins {
    id("alfonso.library")
}

android {
    namespace = "io.cortexkit.alfonso.words"
    // Keep the old comparison tests on the same fixtures as the hand-built approval pictures.
    sourceSets.named("test") { kotlin.directories.add("../approvals/src/test/kotlin/io/cortexkit/alfonso/approvals/legacy") }
}

// The Rust library as it's built for the tests of bridge/: it makes an example of every row, and each of them has to get its words.
val rust = configurations.dependencyScope("rust")
val rustFolder = configurations.resolvable("rustFolder") { extendsFrom(rust.get()) }

dependencies {
    // The codes are its types, so whoever asks for words needs them, too.
    api(project(":bridge"))
    rust(project(path = ":bridge", configuration = "rustForTests"))
    testImplementation(libs.junit)
    testImplementation(libs.flatbuffers)
}

tasks.withType<Test>().configureEach {
    val library: FileCollection = files(rustFolder)
    val list = layout.projectDirectory.file("from-the-iphone.json")
    val sentences = layout.projectDirectory.file("src/main/res/values/strings.xml")
    // Those of page/, which takes only this folder.
    val ofPages = layout.projectDirectory.file("src/page/res/values/strings.xml")
    val fixtures = layout.projectDirectory.file("src/debug/res/values/approval_fixture_words.xml")
    val written = layout.buildDirectory.dir("written")
    outputs.dir(written).withPropertyName("written")
    inputs.files(library).withPropertyName("rust").withPathSensitivity(PathSensitivity.RELATIVE)
    inputs.files(list, sentences, ofPages, fixtures).withPropertyName("sentences").withPathSensitivity(PathSensitivity.RELATIVE)
    inputs.files(fileTree("src") { include("*/res/values*/**/*.xml") }).withPropertyName("resourceLanguages").withPathSensitivity(PathSensitivity.RELATIVE)
    jvmArgs("--enable-native-access=ALL-UNNAMED")
    jvmArgumentProviders.add {
        listOf(
            "-Djava.library.path=${library.singleFile}",
            "-Dalfonso.list=${list.asFile}",
            "-Dalfonso.sentences=${sentences.asFile}",
            "-Dalfonso.pageSentences=${ofPages.asFile}",
            "-Dalfonso.fixtureSentences=${fixtures.asFile}",
            "-Dalfonso.written=${written.get().asFile}",
        )
    }
}
