plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.mail"
}

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    implementation(libs.androidx.activity.compose)
}
