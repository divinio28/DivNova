// A measuring tool, apart from DivNova on purpose: it needs the Internet to fetch the models,
// and DivNova itself never has that permission.
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
    versionCatalogs { create("libs") { from(files("../../android/gradle/libs.versions.toml")) } }
}
rootProject.name = "DivNovaMesure"
