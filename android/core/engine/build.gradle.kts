plugins { alias(libs.plugins.android.library) }

android {
    namespace = "org.divnova.core.engine"
    defaultConfig { consumerProguardFiles("consumer-rules.pro") }
}

dependencies {
    // The "aar" variant holds the Android builds of JNA, the plain jar the desktop ones for unit tests.
    api("${libs.jna.get()}@aar")
    api(libs.coroutines.core)
    testImplementation(libs.jna)
    testImplementation(libs.kotlin.test.junit)
}

// Unit tests load the library built for this computer (scripts/generate-bindings.sh).
tasks.withType<Test>().configureEach {
    systemProperty("jna.library.path", rootDir.resolve("../rust/target/debug").canonicalPath)
}

val checkBindings = tasks.register("checkBindings") {
    val bindings = layout.projectDirectory.file("src/main/kotlin/org/divnova/core/engine/ffi/divcore_bridge.kt").asFile
    doLast { check(bindings.exists()) { "Kotlin bindings are missing: run scripts/generate-bindings.sh first" } }
}
tasks.named("preBuild") { dependsOn(checkBindings) }
