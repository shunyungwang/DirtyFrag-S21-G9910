// Modified by the DirtyFrag fork, 2026-12-23: overrides
// KSU_MANAGER_VERSION_CODE / KSU_MANAGER_VERSION_NAME and falls back to
// 33355 / "v3.4.2-samsung-g9910" when git metadata is unavailable; builds
// with the installed Android build-tools 36.0.0.
// See README.md, "Non-GKI kernel support (Galaxy S21 SM-G9910)".
import com.android.build.api.dsl.ApplicationDefaultConfig
import com.android.build.api.dsl.CommonExtension
import com.android.build.gradle.api.AndroidBasePlugin
import java.io.ByteArrayOutputStream

plugins {
    alias(libs.plugins.agp.app) apply false
    alias(libs.plugins.agp.lib) apply false
    alias(libs.plugins.kotlin) apply false
    alias(libs.plugins.compose.compiler) apply false
    alias(libs.plugins.lsplugin.cmaker)
}

cmaker {
    default {
        arguments.addAll(
            arrayOf(
                "-DANDROID_STL=none",
            )
        )
        abiFilters("arm64-v8a", "x86_64", "riscv64")
    }
    buildTypes {
        if (it.name == "release") {
            arguments += "-DDEBUG_SYMBOLS_PATH=${layout.buildDirectory.asFile.get().absolutePath}/symbols"
        }
    }
}

val androidMinSdkVersion = 26
val androidTargetSdkVersion = 36
val androidCompileSdkVersion = 36
val androidBuildToolsVersion = "36.0.0"
val androidCompileNdkVersion by extra(libs.versions.ndk.get())
val androidSourceCompatibility = JavaVersion.VERSION_21
val androidTargetCompatibility = JavaVersion.VERSION_21
val managerVersionCode by extra(getVersionCode())
val managerVersionName by extra(getVersionName())

fun getGitCommitCount(): Int {
    val process = Runtime.getRuntime().exec(arrayOf("git", "rev-list", "--count", "HEAD"))
    return process.inputStream.bufferedReader().use { it.readText().trim().toInt() }
}

fun getGitDescribe(): String {
    val process = Runtime.getRuntime().exec(arrayOf("git", "describe", "--tags", "--always"))
    return process.inputStream.bufferedReader().use { it.readText().trim() }
}

// This checkout is not a git repository, so both git-derived values have an
// explicit override and a fallback: the S21 LKM for KernelSU-Next is built with
// KSU_VERSION=33355 (the v3.4.2 manager versionCode) and expects a manager
// that reports the same versionCode.
fun envOrProp(name: String): String? =
    System.getenv(name)?.takeIf { it.isNotBlank() }
        ?: (project.findProperty(name)?.toString()?.takeIf { it.isNotBlank() })

fun getVersionCode(): Int {
    envOrProp("KSU_MANAGER_VERSION_CODE")?.toIntOrNull()?.let { return it }
    return try {
        30000 + getGitCommitCount()
    } catch (e: Exception) {
        33355
    }
}

fun getVersionName(): String {
    envOrProp("KSU_MANAGER_VERSION_NAME")?.let { return it }
    return try {
        getGitDescribe().ifBlank { "v3.4.2-samsung-g9910" }
    } catch (e: Exception) {
        "v3.4.2-samsung-g9910"
    }
}

subprojects {
    plugins.withType(AndroidBasePlugin::class.java) {
        extensions.configure(CommonExtension::class.java) {
            compileSdk = androidCompileSdkVersion
            ndkVersion = androidCompileNdkVersion

            defaultConfig {
                minSdk = androidMinSdkVersion
                if (this is ApplicationDefaultConfig) {
                    targetSdk = androidTargetSdkVersion
                    versionCode = managerVersionCode
                    versionName = managerVersionName
                }
                ndk {
                    abiFilters += listOf("arm64-v8a", "x86_64", "riscv64")
                }
            }

            lint {
                abortOnError = true
                checkReleaseBuilds = false
            }

            compileOptions {
                sourceCompatibility = androidSourceCompatibility
                targetCompatibility = androidTargetCompatibility
            }
        }
    }
}
