import java.util.Properties

plugins {
    id("com.android.application")
}

/** The key of the family's apps, which `just phone-app-key` creates. */
val signingFile = rootProject.file("signing.properties")
val signing = Properties().apply {
    if (signingFile.exists()) signingFile.inputStream().use(::load)
}

android {
    namespace = "app.familytablet.tablet"
    compileSdk = 37

    defaultConfig {
        applicationId = "app.familytablet.tablet"
        minSdk = 28
        // From 36 on, Android may put the app in a window on a large screen, whatever it asks.
        targetSdk = 35
        versionCode = 1
        versionName = "1.0"
        // Empty, the app asks for the address.
        val server = providers.environmentVariable("FAMILY_TABLET_TABLET_APP_SERVER").getOrElse("")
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
    testImplementation("junit:junit:4.13.2")
}

tasks.configureEach {
    if (name == "preReleaseBuild") {
        val hasKey = signingFile.exists()
        doFirst { check(hasKey) { "The app has no signing key: run `just phone-app-key` once." } }
    }
}
