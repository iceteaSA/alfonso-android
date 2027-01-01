plugins {
    id("alfonso.screens")
}

android {
    namespace = "io.cortexkit.alfonso.catalog"
}

val rust = configurations.dependencyScope("rust")
val rustFolder = configurations.resolvable("rustFolder") { extendsFrom(rust.get()) }
val crateFolder = rootProject.layout.projectDirectory.file("scripts/crate-folder.sh").asFile

dependencies {
    api(project(":bridge"))
    api(project(":ui"))
    implementation(project(":ui:things"))
    implementation(project(":words"))
    implementation(libs.androidx.activity.compose)
    rust(project(path = ":bridge", configuration = "rustForTests"))
}

tasks.withType<Test>().configureEach {
    val library = files(rustFolder)
    fun records(crate: String) = providers.exec {
        commandLine(crateFolder.path, crate)
    }.standardOutput.asText.map { File(it.trim(), "fixtures") }
    val catalog = records("phone-catalog")
    val install = records("phone-install")
    inputs.files(library).withPropertyName("rust").withPathSensitivity(PathSensitivity.RELATIVE)
    inputs.files(catalog).withPropertyName("catalogRecords").withPathSensitivity(PathSensitivity.RELATIVE)
    inputs.files(install).withPropertyName("installRecords").withPathSensitivity(PathSensitivity.RELATIVE)
    jvmArgumentProviders.add {
        listOf("-Djava.library.path=${library.singleFile}", "-Dalfonso.catalog.records=${catalog.get()}", "-Dalfonso.install.records=${install.get()}")
    }
}
