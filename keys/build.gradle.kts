plugins {
    id("alfonso.screens")
    id("alfonso.rust-in-tests")
}

android {
    namespace = "io.cortexkit.alfonso.keys"
}

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":ui:things"))
    api(project(":words"))
    implementation(libs.androidx.activity.compose)
}
