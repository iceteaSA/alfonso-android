plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.exchange"
    defaultConfig { testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner" }
    // The cases that Rust and Kotlin both have to pass.
    sourceSets.named("test") { resources.directories.add("../rust/phone-core/fixtures") }
}

dependencies {
    // A page gives the fields and files of the one, and gets the troubles of the other.
    api(project(":bridge"))
    api(project(":files"))
    api(project(":ui"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    implementation(libs.androidx.core)
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.junit)
}

// ShareSheetTest compares the number of targets that Kotlin has with the core's own.
tasks.withType<Test>().configureEach {
    val sharing = rootProject.layout.projectDirectory.file("rust/phone-core/src/sharing.rs")
    inputs.file(sharing).withPropertyName("sharing").withPathSensitivity(PathSensitivity.RELATIVE)
    systemProperty("alfonso.sharing", sharing.asFile.path)
}
