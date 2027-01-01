// For a module whose ordinary Java tests run the real code of Android, with Robolectric: every module with screens, and the app itself.
val libs = extensions.getByType<VersionCatalogsExtension>().named("libs")

// Android itself, as Robolectric runs it in a Java program. Gradle fetches it, so it has a checksum like every other library, and the
// tests need no internet.
val android4Tests = configurations.dependencyScope("androidForTests")
val android4TestsFiles = configurations.resolvable("androidForTestsFiles") {
    extendsFrom(android4Tests.get())
    isTransitive = false
}

dependencies {
    android4Tests(libs.findLibrary("robolectric-android").get())
}

tasks.withType<Test>().configureEach {
    val android: FileCollection = files(android4TestsFiles)
    inputs.files(android).withPropertyName("android").withNormalizer(ClasspathNormalizer::class)
    maxHeapSize = "3g"
    jvmArgs("--enable-native-access=ALL-UNNAMED")
    jvmArgumentProviders.add { listOf("-Drobolectric.offline=true", "-Drobolectric.dependency.dir=${android.singleFile.parentFile}") }
}
