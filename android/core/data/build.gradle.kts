plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.ksp)
}

android { namespace = "org.divnova.core.data" }

ksp { arg("room.schemaLocation", "$projectDir/schemas") }

dependencies {
    api(project(":core:engine"))
    implementation(libs.androidx.datastore)
    implementation(libs.coroutines.android)
    implementation(libs.room.runtime)
    implementation(libs.room.ktx)
    ksp(libs.room.compiler)
}
