pluginManagement {
    includeBuild("build-logic")
    repositories {
        google()
        // Google's copy of Maven Central, asked first: Maven Central itself shuts out a build server that asks too often. The checksums
        // in gradle/verification-metadata.xml hold for both, and what the copy lacks still comes from Maven Central.
        maven("https://maven-central-eu.storage-download.googleapis.com/maven2/")
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode = RepositoriesMode.FAIL_ON_PROJECT_REPOS
    repositories {
        google()
        maven("https://maven-central-eu.storage-download.googleapis.com/maven2/")
        mavenCentral()
    }
}

rootProject.name = "alfonso-android"
include(":app")
include(":asks")
include(":approvals")
include(":bridge")
include(":call")
include(":calls")
include(":catalog")
include(":chat")
include(":design")
include(":diagram")
include(":documents")
include(":drawing")
include(":exchange")
include(":files")
include(":fonso")
include(":hiring")
include(":flows")
include(":home")
include(":host")
include(":keys")
include(":mail")
include(":money")
include(":navigation")
include(":page")
include(":pairing")
include(":permissions")
include(":push")
include(":rooms")
include(":scan")
include(":settings")
include(":sheets")
include(":step")
include(":ui")
include(":ui:checks")
include(":ui:things")
include(":viewer")
include(":voice")
include(":words")
include(":writing")
include(":written")

// The build servers keep only target/ between two builds, so everything Gradle
// writes for a module goes below it, in a folder with the path of the module.
gradle.beforeProject {
    layout.buildDirectory = rootDir.resolve("target/gradle/${path.trim(':').replace(':', '/').ifEmpty { "root" }}")
}
