pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode = RepositoriesMode.FAIL_ON_PROJECT_REPOS
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "DivNova"

include(":app")
include(":core:engine", ":core:data", ":core:design")
include(":feature:onboarding", ":feature:library", ":feature:course", ":feature:diagram", ":feature:math", ":feature:settings")
