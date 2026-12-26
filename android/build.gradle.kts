import com.github.jk1.license.render.ReportRenderer
import com.github.jk1.license.render.TextReportRenderer
import groovy.json.JsonSlurper
import java.util.zip.ZipFile

plugins {
    id("com.android.application") version "9.5.3" apply false
    id("com.android.library") version "9.5.3" apply false
    id("com.github.jk1.dependency-license-report") version "3.1.6"
}

/** The apps have the version of the whole project. Android only takes a number that grows. */
val cargo = rootProject.file("../Cargo.toml").readText()
val (major, minor, patch) = checkNotNull(Regex("""(?m)^version = "(\d+)\.(\d+)\.(\d+)"""").find(cargo)) {
    "Cargo.toml has no version"
}.destructured
extra["appVersionName"] = "$major.$minor.$patch"
extra["appVersionCode"] = major.toInt() * 1_000_000 + minor.toInt() * 1_000 + patch.toInt()

licenseReport {
    configurations = arrayOf("releaseRuntimeClasspath")
    renderers = arrayOf<ReportRenderer>(TextReportRenderer("licenses.txt"))
    allowedLicensesFile = file("allowed-licenses.json")
}

/** Google's libraries hold the notices of the code that they include. The plugin does not open them. */
fun includedNotices(library: File): Map<String, String> = ZipFile(library).use { zip ->
    fun read(name: String) = zip.getEntry(name)?.let { zip.getInputStream(it).readBytes() }
    val texts = read("third_party_licenses.txt") ?: return emptyMap()
    val places = JsonSlurper().parse(checkNotNull(read("third_party_licenses.json"))) as Map<*, *>
    places.entries.associate { (name, place) ->
        val (start, length) = listOf("start", "length").map { ((place as Map<*, *>)[it] as Number).toInt() }
        name.toString() to texts.decodeToString(start, start + length).trim()
    }
}

tasks.generateLicenseReport {
    val libraries = files(listOf(":app", ":tablet").map { app ->
        provider {
            project(app).configurations.getByName("releaseRuntimeClasspath").incoming
                .artifactView { componentFilter { it is ModuleComponentIdentifier } }.files
        }
    })
    val apache = file("../LICENSE-APACHE")
    val report = file("${licenseReport.outputDir}/licenses.txt")
    inputs.files(libraries, apache)
    doLast {
        val notices = libraries.filter { it.extension == "aar" }.map(::includedNotices)
            .flatMap { it.entries }.map { "${it.key}\n\n${it.value}" }.toSortedSet()
        val parts = listOf("The Apache License, Version 2.0\n\n${apache.readText()}") + notices
        report.appendText(parts.joinToString("\n\n${"-".repeat(80)}\n\n"))
    }
}
