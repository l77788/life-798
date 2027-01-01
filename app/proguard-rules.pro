# Retain the scanner classes covered by the PR author's device tests for this R8 rollout.
-keep class com.google.mlkit.** { *; }
-keep class com.google.android.gms.internal.mlkit_** { *; }

# JNI bridge: Rust resolves these classes and native methods by literal name.
-keep class com.water.widget.RustCore { *; }

# JNI callbacks: Rust calls these static methods by literal class/method name.
-keep class com.water.widget.AuthRedactor { *; }
-keep class com.water.widget.ui.UsageHistoryStore { *; }
