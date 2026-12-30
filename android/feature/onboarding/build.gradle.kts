plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.compose)
}

android {
    namespace = "org.divnova.feature.onboarding"
    buildFeatures { compose = true }
}

dependencies {
    implementation(project(":core:design"))
}
