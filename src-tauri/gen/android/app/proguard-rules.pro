# Add project specific ProGuard rules here.
# You can control the set of applied configuration files using the
# proguardFiles setting in build.gradle.
#
# For more details, see
#   http://developer.android.com/guide/developing/tools/proguard.html

# If your project uses WebView with JS, uncomment the following
# and specify the fully qualified class name to the JavaScript interface
# class:
#-keepclassmembers class fqcn.of.javascript.interface.for.webview {
#   public *;
#}

# Uncomment this to preserve the line number information for
# debugging stack traces.
#-keepattributes SourceFile,LineNumberTable

# If you keep the line number information, uncomment this to
# hide the original source file name.
#-renamesourcefileattribute SourceFile

# wry calls these RustWebView methods from Rust over JNI, but its generated
# proguard-wry.pro does not keep them, so a release build strips them and
# crashes (getCookies is called when sign-in finishes). Keep every public
# method, so a method wry adds later is covered too.
-keep class com.mirai.miaplusplus.RustWebView {
  public <methods>;
}

# The notification plugin ships no keep rules, and Jackson reads and writes
# its classes by reflection (PendingNotification, DateMatch, ...). Without
# this, listing scheduled reminders fails in a release build.
-keep class app.tauri.notification.** { *; }

# The background check: Rust exports BackgroundSync.run by its JNI name, and
# WorkManager creates the worker from its class name.
-keep class com.mirai.miaplusplus.BackgroundSync {
  native <methods>;
}
-keep class com.mirai.miaplusplus.BackgroundWorker {
  public <init>(android.content.Context, androidx.work.WorkerParameters);
}

# WorkManager keeps its queue in a Room database, which Room creates by
# reflection. Room 2.6's own rule keeps the class but, under R8's full mode
# (the AGP 9 default), not its constructor, and the app crashes at launch.
-keep class * extends androidx.room.RoomDatabase {
  <init>();
}
