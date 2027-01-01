// For a module with screens whose tests get the words of their pages from the Rust library, as it's built for the tests of bridge/. So the
// pictures show the sentences that the app really has, in each language.

val rust = configurations.dependencyScope("rust")
val rustFolder = configurations.resolvable("rustFolder") { extendsFrom(rust.get()) }

dependencies {
    rust(project(path = ":bridge", configuration = "rustForTests"))
}

tasks.withType<Test>().configureEach {
    val library: FileCollection = files(rustFolder)
    inputs.files(library).withPropertyName("rust").withPathSensitivity(PathSensitivity.RELATIVE)
    jvmArgumentProviders.add { listOf("-Djava.library.path=${library.singleFile}") }
}
