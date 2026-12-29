plugins {
    id("alfonso.library")
}

android {
    namespace = "io.cortexkit.alfonso.push"
    defaultConfig {
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        consumerProguardFiles("consumer-rules.pro")
    }
}

dependencies {
    // What a tap leads to, `Target`, is a type of the bridge, and whoever uses this module gets it.
    api(project(":bridge"))
    implementation(project(":words"))
    implementation(project(":host"))
    implementation(libs.androidx.core)
    implementation(libs.firebase.messaging) {
        // These only send statistics to Google. Messaging works without them, and what isn't there can't be switched on by mistake.
        // scripts/check-app.py fails when one of them comes back.
        exclude(group = "com.google.firebase", module = "firebase-measurement-connector")
        exclude(group = "com.google.android.datatransport", module = "transport-runtime")
        exclude(group = "com.google.android.datatransport", module = "transport-backend-cct")
        // An empty library that one of the old ones still names. Gradle finds it only sometimes, and then app/gradle.lockfile doesn't fit.
        exclude(group = "org.jetbrains.kotlin", module = "kotlin-stdlib-common")
    }
    testImplementation(libs.junit)
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.junit)
}
