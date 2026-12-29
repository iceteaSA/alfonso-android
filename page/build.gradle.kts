import javax.inject.Inject
import org.gradle.process.ExecOperations

plugins {
    id("alfonso.library")
}

/**
 * Makes the certificates for the trial of the hostile page: an authority that only the test app trusts, and one for the
 * listeners on the computer. Each build folder has its own, so no key is ever in the repository.
 */
abstract class TrialCertificates @Inject constructor(private val exec: ExecOperations) : DefaultTask() {
    @get:OutputDirectory
    abstract val resources: DirectoryProperty

    /** For page/trial/listeners.py. The password is "invented". */
    @get:OutputDirectory
    abstract val keys: DirectoryProperty

    @TaskAction
    fun make() {
        val store = keys.file("listeners.p12").get().asFile.apply { delete() }
        val keytool = File(System.getProperty("java.home"), "bin/keytool").path
        fun keytool(vararg words: String) =
            exec.exec { commandLine(listOf(keytool) + words + listOf("-keystore", store.path, "-storepass", "invented", "-storetype", "PKCS12")) }
        val common = arrayOf("-keyalg", "EC", "-groupname", "secp256r1", "-startdate", "-2d", "-validity", "700")
        keytool("-genkeypair", "-alias", "authority", "-dname", "CN=Page trial", "-ext", "bc:critical=ca:true", "-ext", "ku:critical=keyCertSign", *common)
        val names = "san=ip:10.0.2.2,ip:127.0.0.1,dns:web.trial.example,dns:*.web.trial.example,dns:router.lan"
        keytool("-genkeypair", "-alias", "listeners", "-signer", "authority", "-dname", "CN=Listeners", "-ext", names, "-ext", "eku=serverAuth", *common)
        // Signed by an authority that the phone trusts, and still wrong for the address at which it's shown.
        keytool("-genkeypair", "-alias", "elsewhere", "-signer", "authority", "-dname", "CN=Elsewhere", "-ext", "san=dns:elsewhere.example", "-ext", "eku=serverAuth", *common)
        val raw = resources.dir("raw").get().asFile.apply { mkdirs() }
        keytool("-exportcert", "-rfc", "-alias", "authority", "-file", File(raw, "page_trial_authority.pem").path)
    }
}

val trialCertificates = tasks.register<TrialCertificates>("trialCertificates") {
    keys = layout.buildDirectory.dir("trial")
}

android {
    namespace = "io.cortexkit.alfonso.page"
    defaultConfig {
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        // -PpageTrial=open builds a test app that may also talk without encryption, for the page without rules.
        manifestPlaceholders["pageTrialNetwork"] = "page_trial_" + providers.gradleProperty("pageTrial").getOrElse("closed")
    }
    // Its sentences stand below words/, where translators find them. Only that folder comes along: with the module itself, the process of a page
    // would also load the types of the core.
    sourceSets.named("main") { res.directories.add("../words/src/page/res") }
    // The languages that only test builds have.
    sourceSets.named("debug") { res.directories.add("../words/src/pageDebug/res") }
    buildFeatures {
        // For the border between the process that shows a page and the app.
        aidl = true
    }
}

androidComponents {
    onVariants { variant ->
        variant.androidTest?.sources?.res?.addGeneratedSourceDirectory(trialCertificates, TrialCertificates::resources)
    }
}

dependencies {
    implementation(project(":design"))
    implementation(libs.androidx.webkit)
    testImplementation(libs.junit)
    androidTestImplementation(libs.junit)
    androidTestImplementation(libs.androidx.test.runner)
    androidTestImplementation(libs.androidx.test.junit)
}
