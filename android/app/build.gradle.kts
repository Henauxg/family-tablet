import java.security.SecureRandom
import java.util.Properties

plugins {
    id("com.android.application")
}

/** The key that signs the family's app. A phone takes an update only from the same key. */
val signingFile = rootProject.file("signing.properties")
val signing = Properties().apply {
    if (signingFile.exists()) signingFile.inputStream().use(::load)
}

android {
    namespace = "app.familytablet"
    compileSdk = 37

    defaultConfig {
        applicationId = "app.familytablet"
        minSdk = 27
        targetSdk = 37
        versionCode = 1
        versionName = "1.0"
        // The family then only signs in. Empty, the app asks for the address.
        val server = providers.environmentVariable("FAMILY_TABLET_PHONE_APP_SERVER").getOrElse("")
        buildConfigField("String", "SERVER", "\"${server.replace("\"", "")}\"")
    }
    signingConfigs {
        if (signingFile.exists()) {
            create("family") {
                storeFile = rootProject.file(signing.getProperty("storeFile"))
                storePassword = signing.getProperty("password")
                keyAlias = signing.getProperty("alias")
                keyPassword = signing.getProperty("password")
            }
        }
    }
    buildTypes {
        release {
            signingConfig = signingConfigs.findByName("family")
        }
    }
    buildFeatures {
        buildConfig = true
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(project(":shared"))
    implementation("androidx.core:core:1.20.0")
    implementation("androidx.webkit:webkit:1.18.0")
    implementation("com.google.firebase:firebase-messaging:26.0.3")
    testImplementation("junit:junit:4.13.2")
}

tasks.configureEach {
    if (name == "preReleaseBuild") {
        val hasKey = signingFile.exists()
        doFirst { check(hasKey) { "The app has no signing key: run `just phone-app-key` once." } }
    }
}

tasks.register("createSigningKey") {
    description = "Creates the key that signs the app, and its password. Keep a copy of both files."
    val properties = signingFile
    val key = rootProject.file("signing.jks")
    doLast {
        check(!properties.exists() && !key.exists()) { "The key exists already: ${key.path}" }
        val bytes = ByteArray(24).also(SecureRandom()::nextBytes)
        val password = bytes.joinToString("") { "%02x".format(it) }
        val keytool = File(System.getProperty("java.home"), "bin/keytool").path
        val process = ProcessBuilder(
            keytool, "-genkeypair", "-keystore", key.path, "-storepass:env", "SIGNING_PASSWORD",
            "-alias", "family", "-keyalg", "RSA", "-keysize", "4096", "-validity", "18250",
            "-dname", "CN=Family tablet",
        )
        process.environment()["SIGNING_PASSWORD"] = password
        check(process.inheritIO().start().waitFor() == 0) { "keytool failed" }
        properties.writeText("storeFile=${key.name}\nalias=family\npassword=$password\n")
        println("Created ${key.path} and ${properties.path}. Keep a copy of both.")
    }
}
