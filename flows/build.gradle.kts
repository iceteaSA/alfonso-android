plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.flows"
}

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    // For the picture of a run, which draws its letters itself.
    implementation(project(":design"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    // The pages behind the card of a review close before the area does.
    implementation(libs.androidx.activity.compose)
    // Its canvas takes a change of place back by itself.
    implementation(libs.androidx.core)
    // No area knows another one. Only a picture here shows the place for a key, which is another area's, over the sheet of a flow.
    testImplementation(project(":keys"))
}

// The arrangement of a run is Rust's. Its own test makes the pictures that the tests here draw, and the cases for the two answers that both sides give.
tasks.withType<Test>().configureEach {
    val runs = rootProject.layout.projectDirectory.file("rust/phone-run/tests/behaviour/for-kotlin.json")
    inputs.file(runs).withPropertyName("runs").withPathSensitivity(PathSensitivity.RELATIVE)
    systemProperty("alfonso.runs", runs.asFile.path)
}
