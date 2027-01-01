plugins {
    id("alfonso.screens")
    id("alfonso.rust-in-tests")
}

android {
    namespace = "io.cortexkit.alfonso.asks"
}

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    implementation(project(":written"))
    // "Back" closes one answer and leads to the list below it.
    implementation(libs.androidx.activity.compose)
}
