plugins {
    id("alfonso.screens")
    id("alfonso.rust-in-tests")
}

android {
    namespace = "io.cortexkit.alfonso.pairing"
}

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":scan"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    implementation(libs.androidx.activity.compose)
    // The setup overlay test opens the real approval screen so its buttons and accessibility are exercised together with setup.
    testImplementation(project(":approvals"))
}
