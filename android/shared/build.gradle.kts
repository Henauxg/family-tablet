plugins {
    id("com.android.library")
}

android {
    namespace = "app.familytablet.shared"
    compileSdk = 37

    defaultConfig {
        minSdk = 27
        buildConfigField("String", "APP_VERSION", "\"${rootProject.extra["appVersionName"]}\"")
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
    testImplementation("junit:junit:4.13.2")
}
