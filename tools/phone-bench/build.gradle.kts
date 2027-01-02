buildscript { dependencies { classpath(libs.kotlin.gradle.plugin) } }

plugins { alias(libs.plugins.android.application) }

android {
    namespace = "org.divnova.bench"
    compileSdk = 37

    defaultConfig {
        applicationId = "org.divnova.bench"
        minSdk = 28
        targetSdk = 34
        versionCode = 1
        versionName = "1"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    // The engine is a program: it must be a real file on the phone to be started.
    packaging { jniLibs { useLegacyPackaging = true } }
    sourceSets.getByName("main") { jniLibs.directories.add("build/engine") }
    sourceSets.getByName("androidTest") { assets.directories.add("build/tiny") }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    androidTestImplementation(libs.androidx.test.junit)
    androidTestImplementation(libs.androidx.test.runner)
}
