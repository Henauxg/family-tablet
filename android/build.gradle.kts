plugins {
    id("com.android.application") version "9.5.3" apply false
    id("com.android.library") version "9.5.3" apply false
}

/** The apps have the version of the whole project. Android only takes a number that grows. */
val cargo = rootProject.file("../Cargo.toml").readText()
val (major, minor, patch) = checkNotNull(Regex("""(?m)^version = "(\d+)\.(\d+)\.(\d+)"""").find(cargo)) {
    "Cargo.toml has no version"
}.destructured
extra["appVersionName"] = "$major.$minor.$patch"
extra["appVersionCode"] = major.toInt() * 1_000_000 + minor.toInt() * 1_000 + patch.toInt()
