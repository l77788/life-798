import java.util.Properties
import org.gradle.api.tasks.testing.Test

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

val releaseKeystorePath = providers.environmentVariable("ANDROID_KEYSTORE_PATH").orNull
val releaseKeystorePassword = providers.environmentVariable("ANDROID_KEYSTORE_PASSWORD").orNull
val releaseKeyAlias = providers.environmentVariable("ANDROID_KEY_ALIAS").orNull
val releaseKeyPassword = providers.environmentVariable("ANDROID_KEY_PASSWORD").orNull
val releaseSigningConfigured = listOf(
    releaseKeystorePath,
    releaseKeystorePassword,
    releaseKeyAlias,
    releaseKeyPassword
).all { !it.isNullOrBlank() }

// 敏感配置：签名盐值、API 地址等从 secrets.properties 读取，不提交到版本控制。
val secretsFile = rootProject.file("secrets.properties")
val secretsProps = Properties()
if (secretsFile.exists()) {
    secretsProps.load(secretsFile.inputStream())
}
val apiGateway = secretsProps.getProperty("API_GATEWAY", "")
val signSalt = secretsProps.getProperty("SIGN_SALT", "")
val miniSignSalt = secretsProps.getProperty("MINI_SIGN_SALT", "")
val apiCid = secretsProps.getProperty("API_CID", "")

// ===== Rust core (rust/water-core) =====
val rustProjectDir = rootProject.file("rust")
val rustManifest = rootProject.file("rust/Cargo.toml")
val rustTargetDir = rootProject.file("rust/target")
val hostOsName = System.getProperty("os.name").lowercase()
val hostRustLibraryName = when {
    hostOsName.contains("win") -> "water_core.dll"
    hostOsName.contains("mac") -> "libwater_core.dylib"
    else -> "libwater_core.so"
}
val hostRustLibrary = File(rustTargetDir, "release/$hostRustLibraryName")
val rustNdkVersion = "28.2.13676358"
val rustJniLibsDir = layout.buildDirectory.dir("generated/rustJniLibs")
val rustSourceDir = rootProject.file("rust/water-core/src")

val cargoBuildHost by tasks.registering(Exec::class) {
    group = "rust"
    description = "Build the Rust core for host JVM unit tests"
    workingDir(rustProjectDir)
    commandLine("cargo", "build", "--release", "--workspace", "--manifest-path", rustManifest.absolutePath)
    inputs.dir(rustSourceDir)
    inputs.file(rootProject.file("rust/Cargo.toml"))
    inputs.file(rootProject.file("rust/water-core/Cargo.toml"))
    inputs.file(rootProject.file("rust/Cargo.lock"))
    outputs.file(hostRustLibrary)
}

val cargoBuildAndroid by tasks.registering(Exec::class) {
    group = "rust"
    description = "Cross-compile the Rust core for Android arm64-v8a"
    val sdkRoot = providers.environmentVariable("ANDROID_HOME").orNull
        ?: providers.environmentVariable("ANDROID_SDK_ROOT").orNull
        ?: throw GradleException("ANDROID_HOME or ANDROID_SDK_ROOT is required to cross-compile the Rust core")
    val ndkHostTag = when {
        hostOsName.contains("win") -> "windows-x86_64"
        hostOsName.contains("mac") -> "darwin-x86_64"
        else -> "linux-x86_64"
    }
    val clangName = if (hostOsName.contains("win")) {
        "aarch64-linux-android33-clang.cmd"
    } else {
        "aarch64-linux-android33-clang"
    }
    val linker = File(sdkRoot, "ndk/$rustNdkVersion/toolchains/llvm/prebuilt/$ndkHostTag/bin/$clangName")
    workingDir(rustProjectDir)
    commandLine(
        "cargo", "build", "--release", "--target", "aarch64-linux-android", "-p", "water-core",
        "--manifest-path", rustManifest.absolutePath
    )
    environment("CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER", linker.absolutePath)
    inputs.dir(rustSourceDir)
    inputs.file(rootProject.file("rust/Cargo.toml"))
    inputs.file(rootProject.file("rust/water-core/Cargo.toml"))
    inputs.file(rootProject.file("rust/Cargo.lock"))
    val rustAndroidLibrary = File(rustTargetDir, "aarch64-linux-android/release/libwater_core.so")
    val packagedLibrary = rustJniLibsDir.get().asFile.resolve("arm64-v8a/libwater_core.so")
    outputs.file(packagedLibrary)
    doLast {
        if (!linker.exists()) {
            throw GradleException("Android NDK linker not found: ${linker.absolutePath}. Install NDK $rustNdkVersion with sdkmanager.")
        }
        if (!rustAndroidLibrary.exists()) {
            throw GradleException("Rust Android library was not produced: ${rustAndroidLibrary.absolutePath}")
        }
        packagedLibrary.parentFile.mkdirs()
        rustAndroidLibrary.copyTo(packagedLibrary, overwrite = true)
    }
}

android {
    namespace = "com.water.widget"
    compileSdk = 37

    defaultConfig {
        // l77788 个人版：独立包名，可与上游原版及 wasdwx 个人版共存安装。
        applicationId = "com.l77788.waterwidget"
        minSdk = 33
        targetSdk = 35
        versionCode = 36
        versionName = "5.6.2-personal.5-liquid-glass"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"

        // 敏感配置注入 BuildConfig，源码不包含实际值。
        buildConfigField("String", "API_GATEWAY", "\"${apiGateway}\"")
        buildConfigField("String", "SIGN_SALT", "\"${signSalt}\"")
        buildConfigField("String", "MINI_SIGN_SALT", "\"${miniSignSalt}\"")
        buildConfigField("String", "API_CID", "\"${apiCid}\"")

        // 面向现代安卓真机分发；移除 32 位 ARM 与 x86 系列原生库以缩减 bundled ML Kit 扫码库体积。
        ndk {
            abiFilters += listOf("arm64-v8a")
        }
    }

    sourceSets {
        getByName("main") {
            manifest.srcFile("../src/main/AndroidManifest.xml")
            java.directories += "../src/main/java"
            kotlin.directories += "../src/main/kotlin"
            res.directories += "../src/main/res"
            jniLibs.srcDir(rustJniLibsDir.get().asFile)
        }
        getByName("test") {
            kotlin.directories += "../src/test/kotlin"
        }
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    packaging {
        dex {
            useLegacyPackaging = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
        isCoreLibraryDesugaringEnabled = true
    }

    signingConfigs {
        if (releaseSigningConfigured) {
            create("release") {
                storeFile = file(requireNotNull(releaseKeystorePath))
                storePassword = requireNotNull(releaseKeystorePassword)
                keyAlias = requireNotNull(releaseKeyAlias)
                keyPassword = requireNotNull(releaseKeyPassword)
            }
        }
    }

    buildTypes {
        getByName("release") {
            if (releaseSigningConfigured) {
                signingConfig = signingConfigs.getByName("release")
            }
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
        // 诊断包同样启用 R8 优化：debug 默认不混淆、不裁剪资源，包体约为 release 的 7 倍，
        // 运行时也明显更卡。这里保持 isDebuggable 默认 true（run-as 可拉日志），只打开优化。
        getByName("debug") {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }
}

androidComponents {
    // 允许 debug 诊断包安装在 Android 12 (API 32) 模拟器/测试机上；
    // release 保持 minSdk = 33 不变。API < 33 上已对 miuix-blur 做运行时降级。
    beforeVariants(selector().withBuildType("debug")) { variantBuilder ->
        variantBuilder.minSdk = 32
    }
}

kotlin {
    jvmToolchain(21)
    compilerOptions {
        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)
    }
}

tasks.withType<Test>().configureEach {
    dependsOn(cargoBuildHost)
    systemProperty("water.core.lib", hostRustLibrary.absolutePath)
}

tasks.configureEach {
    if (name == "mergeDebugJniLibFolders" || name == "mergeReleaseJniLibFolders") {
        dependsOn(cargoBuildAndroid)
    }
}

dependencies {
    coreLibraryDesugaring("com.android.tools:desugar_jdk_libs:2.1.5")

    val composeBom = platform("androidx.compose:compose-bom:2026.05.01")
    implementation(composeBom)
    androidTestImplementation(composeBom)

    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.core:core-ktx:1.17.0")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-extended")
    implementation("androidx.compose.animation:animation")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.7")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.8.7")
    implementation("androidx.lifecycle:lifecycle-viewmodel-ktx:2.8.7")
    implementation("top.yukonga.miuix.kmp:miuix-ui-android:0.9.3")
    implementation("top.yukonga.miuix.kmp:miuix-blur-android:0.9.3")
    // 2.0.1 is the newest backdrop release built against compileSdk 37.0 (2.0.2's AAR requires
    // compileSdk 37.2, which this project's AGP/SDK do not provide).
    implementation("io.github.kyant0:backdrop:2.0.1")
    implementation("com.alipay.sdk:alipaysdk-android:15.8.16")
    // 与 ImageToolbox 相同的 CameraX + ML Kit 扫码路线；bundled 模型无需依赖 Google Play 服务。
    implementation("com.github.T8RIN.QuickieExtended:quickie-bundled:1.18.1")

    debugImplementation("androidx.compose.ui:ui-tooling")
    debugImplementation("androidx.compose.ui:ui-test-manifest")

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20250517")
    androidTestImplementation("androidx.test.ext:junit:1.2.1")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.6.1")
    androidTestImplementation("androidx.compose.ui:ui-test-junit4")
}
