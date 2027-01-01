import com.android.build.api.dsl.ApplicationBuildType
import groovy.json.JsonSlurper

plugins {
    id("alfonso.app")
    // One test runs the whole app: with the code of Android, and with the core as it's built for this computer.
    id("alfonso.android-in-tests")
    id("alfonso.rust-in-tests")
}

// The number of a release, which only scripts/build-release.sh gives. An ordinary build has 1, and no release ever does.
val number = providers.gradleProperty("alfonso.number").map(String::toInt).getOrElse(1)

// -Palfonso.measured=true makes the release build into one for measuring how fast the app is on a phone, see scripts/measure-app.py. It's
// compiled and shrunk in the same way and has the same start profile. But it has invented computers instead of real ones, a name of its own,
// and app/src/measured. Without the property nobody even looks into that folder.
val isMeasured = providers.gradleProperty("alfonso.measured").map(String::toBoolean).getOrElse(false)

/** Whether Android offers the app to others that share something, and shows the Fonsos in its share sheet. */
fun ApplicationBuildType.offersShare(yes: Boolean) {
    manifestPlaceholders["offersShare"] = yes
    buildConfigField("boolean", "OFFERS_SHARE", "$yes")
}

// The app's project at Google, through which alerts reach a phone. Its file is no secret: these values are in every installed app and only
// name the project. It has a part for each name of the app, and only four values of it are needed.
val googleProject = JsonSlurper().parseText(providers.fileContents(layout.projectDirectory.file("google-services.json")).asText.get()) as Map<*, *>

/** The four values for the app with this name as an array in Java, in the order of `GoogleProject`. Null when Google doesn't know the name. */
fun firebaseOf(name: String): String? {
    fun Any?.at(vararg way: Any): Any? = way.fold(this) { its, step -> if (step is Int) (its as? List<*>)?.getOrNull(step) else (its as? Map<*, *>)?.get(step) }
    val client = (googleProject["client"] as? List<*>).orEmpty().find { it.at("client_info", "android_client_info", "package_name") == name } ?: return null
    val values = listOf(
        googleProject.at("project_info", "project_number"), googleProject.at("project_info", "project_id"),
        client.at("client_info", "mobilesdk_app_id"), client.at("api_key", 0, "current_key"),
    )
    // They become code, so nothing but what such values are made of.
    if (values.any { it !is String || !it.matches(Regex("[A-Za-z0-9:_-]+")) }) throw GradleException("app/google-services.json lacks a value for $name")
    return values.joinToString(", ", "{", "}") { "\"$it\"" }
}

android {
    namespace = "io.cortexkit.alfonso"
    defaultConfig {
        applicationId = "io.cortexkit.alfonso"
        versionCode = number
        versionName = "0.1.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        // The Google client ID of account.cortexkit.io, which is public. The account service takes only a token that was made for this
        // client, and none that was made for the app's own.
        buildConfigField("String", "GOOGLE_CLIENT", "\"803726822751-9oou8h5rd2j7js8a89nk0de7b9l0h6c7.apps.googleusercontent.com\"")
    }
    buildFeatures {
        buildConfig = true
    }
    androidResources {
        // A library's sentence in a language that the app doesn't speak would only be a break in the page. Android's table of sentences also
        // keeps a place for each sentence in each language, and with the 84 of Google's libraries that was 750 kB of nothing.
        // The other languages of a package are added below, from the folders of `words`.
        localeFilters += "en"
        // For Android's page "App languages". It's made of the same folders, and res/resources.properties says that `values` is English.
        generateLocaleConfig = true
    }
    testOptions { unitTests.isIncludeAndroidResources = true }
    // PDFs and videos for trying out the page for them, also broken ones.
    sourceSets.getByName("debug").assets.directories.add("../viewer/samples/files")
    if (isMeasured) sourceSets.getByName("release") {
        manifest.srcFile("src/measured/AndroidManifest.xml")
        kotlin.directories.add("src/measured/kotlin")
        res.directories.add("src/measured/res")
    }
    buildTypes {
        debug {
            // How the test world is played: story, still, or chance: with a number. -Palfonso.world=still chooses another one, and with none
            // it's the real app, from the sign-in page on.
            val world = providers.gradleProperty("alfonso.world").getOrElse("story")
            require(world in listOf("story", "still", "none") || world.startsWith("chance:")) { "no such world: $world" }
            buildConfigField("String", "WORLD", if (world == "none") "null" else "\"$world\"")
            offersShare(true)
            // A name of its own, so that it can be on a phone beside the released app.
            applicationIdSuffix = ".debug"
            // A debug build that Google doesn't know is an app without alerts.
            buildConfigField("String[]", "FIREBASE", firebaseOf("io.cortexkit.alfonso.debug") ?: "null")
        }
        release {
            buildConfigField("String", "WORLD", if (isMeasured) "\"long\"" else "null")
            // Nobody has seen the sheet over another app on a real phone yet, so Android must not offer it. Once somebody has: true.
            offersShare(false)
            // Without them nobody would notice until the first alert that doesn't come.
            val firebase = firebaseOf("io.cortexkit.alfonso") ?: throw GradleException("app/google-services.json doesn't know the released app")
            // Google doesn't know the one for measuring, so no alert comes in the middle of a scene.
            buildConfigField("String[]", "FIREBASE", if (isMeasured) "null" else firebase)
            // Left unsigned on purpose: signing is a step of its own, see signing/README.md. The one for measuring gets the key of a debug build, which
            // nobody takes for the app.
            if (isMeasured) {
                applicationIdSuffix = ".measured"
                // The report says of which commit it speaks: -Palfonso.commit=$(git rev-parse --short=10 HEAD)
                versionNameSuffix = "-" + providers.gradleProperty("alfonso.commit").getOrElse("unknown")
                signingConfig = signingConfigs.getByName("debug")
            }
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
        }
    }
}

androidComponents {
    onVariants { variant -> variant.androidResources.localeFilters.addAll(translatedInto(isForTests = variant.buildType == "debug")) }
}

// What goes into the released app is written down in gradle.lockfile, so a library that comes along unasked is seen in a
// change, and the page with the licenses can be compared with it. README.md says how to write it anew.
dependencyLocking {
    lockMode = LockMode.STRICT
}
configurations.matching { it.name == "releaseRuntimeClasspath" }.configureEach {
    resolutionStrategy.activateDependencyLocking()
}

dependencies {
    implementation(project(":asks"))
    implementation(project(":approvals"))
    implementation(project(":bridge"))
    implementation(project(":call"))
    implementation(project(":calls"))
    implementation(project(":catalog"))
    implementation(project(":chat"))
    implementation(project(":design"))
    implementation(project(":diagram"))
    implementation(project(":documents"))
    implementation(project(":exchange"))
    implementation(project(":files"))
    implementation(project(":fonso"))
    implementation(project(":hiring"))
    implementation(project(":flows"))
    implementation(project(":home"))
    implementation(project(":keys"))
    implementation(project(":mail"))
    implementation(project(":money"))
    implementation(project(":navigation"))
    implementation(project(":page"))
    implementation(project(":pairing"))
    implementation(project(":permissions"))
    implementation(project(":push"))
    implementation(project(":rooms"))
    implementation(project(":scan"))
    implementation(project(":settings"))
    implementation(project(":sheets"))
    implementation(project(":step"))
    implementation(project(":ui"))
    implementation(project(":ui:things"))
    implementation(project(":viewer"))
    implementation(project(":voice"))
    implementation(project(":words"))
    implementation(project(":writing"))
    implementation(project(":written"))
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.foundation)
    implementation(libs.compose.runtime)
    implementation(libs.compose.ui)
    implementation(libs.androidx.activity.compose)
    // Only the list of pages in the debug app opens it until a chat does.
    debugImplementation(project(":drawing"))
    testImplementation(libs.junit)
    testImplementation(project(":ui:checks"))
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.junit)
    androidTestImplementation(platform(libs.compose.bom))
    androidTestImplementation(libs.compose.ui.test)
}

// CallsForCoreTest compares the number that Kotlin has with the core's own.
tasks.withType<Test>().configureEach {
    val limits = rootProject.layout.projectDirectory.file("rust/phone-call/src/limits.rs")
    inputs.file(limits).withPropertyName("limits").withPathSensitivity(PathSensitivity.RELATIVE)
    systemProperty("alfonso.limits", limits.asFile.path)
    // Where the test of the demo puts what it has seen, for somebody who wants to look at it.
    val seen = layout.buildDirectory.dir("demo")
    outputs.dir(seen).withPropertyName("seen")
    systemProperty("alfonso.seen", seen.get().asFile.path)
    // -Palfonso.pictures=new also draws the demo on every kind of display, which takes ten minutes and compares nothing.
    val draws = providers.gradleProperty("alfonso.pictures").getOrElse("") == "new"
    inputs.property("draws", draws)
    systemProperty("alfonso.draws", draws)
}
