plugins {
    id("alfonso.library")
}

android {
    namespace = "io.cortexkit.alfonso.call"
    defaultConfig {
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        consumerProguardFiles("keep-webrtc.pro")
    }
    testOptions {
        // Off a phone, every Android class throws when it is touched. The tests of the call as Android knows it only pass
        // some of them along.
        unitTests.isReturnDefaultValues = true
    }
    // One message of Google's of each sort, the same ones with which the rules are tested.
    sourceSets.getByName("androidTest").assets.directories.add("../rust/phone-call/fixtures/made-up")
}

dependencies {
    // Only for the sentences in the notification of a call. Without what words/ brings along, because a call knows nothing of the core's types.
    implementation(project(":words")) { isTransitive = false }
    implementation(libs.androidx.core.telecom)
    // core-telecom is made of these and brings them along, but doesn't pass them on to whoever compiles against it.
    implementation(libs.kotlinx.coroutines.core)
    implementation(libs.webrtc)
    testImplementation(libs.junit)
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.junit)
}
