plugins {
    id("alfonso.screens")
    id("alfonso.rust-in-tests")
}

android {
    namespace = "io.cortexkit.alfonso.settings"
}

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    // For what the new versions bring, which a computer writes in Markdown.
    implementation(project(":written"))
    implementation(libs.androidx.activity.compose)
}
