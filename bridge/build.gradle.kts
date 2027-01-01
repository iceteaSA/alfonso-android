plugins {
    id("alfonso.rust-library")
}

// -Palfonso.hooks=true   a debug app that can be made to panic and to hang, for the tests on a phone
val hooks = providers.gradleProperty("alfonso.hooks").map(String::toBoolean).getOrElse(false)

// -Palfonso.world=none   a debug app for real computers, as app/build.gradle.kts says
val isReal = providers.gradleProperty("alfonso.world").orNull == "none"

// -Palfonso.measured=true   a release app with invented computers, as app/build.gradle.kts says
val isMeasured = providers.gradleProperty("alfonso.measured").map(String::toBoolean).getOrElse(false)

rustLibrary {
    workspace = rootProject.layout.projectDirectory.dir("rust")
    crate = "phone-jni"
    library = "phone_jni"
    cargoTarget = rootProject.layout.projectDirectory.dir("target/rust")
    // Real computers for people, and the test world for a debug app and for measuring. See rust/phone-jni/src/driver.rs.
    releaseFeatures = listOf(if (isMeasured) "test-world" else "net")
    debugFeatures = listOfNotNull(if (isReal) "net" else "test-world", "test-hooks".takeIf { hooks })
    testFeatures = listOf("test-world", "test-hooks")
}

// A local copy of the shared rules lives outside rust/. Its contents can change
// while Cargo.lock stays identical. Track it for both phone and test libraries.
val localRules = rootProject.layout.projectDirectory.dir("rules-from-disk").asFileTree
tasks.withType<CargoBuild>().configureEach { sources.from(localRules) }

android {
    namespace = "io.cortexkit.alfonso.bridge"
    defaultConfig {
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }
    sourceSets {
        // Written by scripts/mirror.sh.
        named("main") {
            java.directories.add("src/generated/java")
            kotlin.directories.add("src/generated/kotlin")
        }
        named("test") {
            kotlin.directories.add("src/generatedTest/kotlin")
            kotlin.directories.add("src/sharedTest/kotlin")
        }
        named("androidTest") { kotlin.directories.add("src/sharedTest/kotlin") }
    }
    testOptions {
        unitTests.all { test ->
            // Loading a library is something that Java wants to be told about.
            test.jvmArgs("--enable-native-access=ALL-UNNAMED")
            // -Palfonso.cases=1000 lets CoreTest look for longer.
            for (name in listOf("alfonso.cases", "alfonso.case")) providers.gradleProperty(name).orNull?.let { test.systemProperty(name, it) }
        }
    }
}

dependencies {
    // The pages are StateFlows, so whoever uses this module needs them, too.
    api(libs.coroutines.core)
    implementation(project(":host"))
    implementation(libs.flatbuffers)
    testImplementation(libs.junit)
    testImplementation(libs.kotlin.reflect)
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.junit)
}
