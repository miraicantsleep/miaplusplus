package com.mirai.miaplusplus

import android.app.Activity
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.webkit.WebView
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class InstallArgs {
  lateinit var path: String
}

/**
 * Installs an update APK that the Rust side has already downloaded and
 * verified (src-tauri/src/android_update.rs) into the app cache.
 *
 * Android 12+ lets an app update itself without asking once it is the
 * installer of record, which it becomes after it installs its first update.
 * Before that, Android shows its own confirmation. The very first time,
 * MIA++ also needs the "Install unknown apps" switch: that page is opened
 * first, and the install continues when the user comes back with it on.
 * (Android's own prompt for it ends the install, so the user would have to
 * start it again.)
 */
@TauriPlugin
class ApkInstallerPlugin(private val activity: Activity) : Plugin(activity) {
  companion object {
    @Volatile
    var current: ApkInstallerPlugin? = null
  }

  override fun load(webView: WebView) {
    current = this
  }

  @Command
  fun canUpdateSilently(invoke: Invoke) {
    invoke.resolve(JSObject().apply { put("silent", silent()) })
  }

  @Command
  fun install(invoke: Invoke) {
    val args = invoke.parseArgs(InstallArgs::class.java)
    val apk = File(args.path)
    if (!apk.isFile) {
      invoke.resolve(JSObject().apply { put("started", false) })
      return
    }
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O &&
      !activity.packageManager.canRequestPackageInstalls()
    ) {
      pending = apk
      val settings = Intent(
        Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
        Uri.parse("package:${activity.packageName}")
      )
      try {
        startActivityForResult(invoke, settings, "sourceAnswered")
      } catch (error: Exception) {
        // No such settings page; let Android's installer ask instead.
        pending = null
        start(invoke, apk)
      }
      return
    }
    start(invoke, apk)
  }

  /** The APK waiting for the "Install unknown apps" switch. */
  private var pending: File? = null

  @ActivityCallback
  private fun sourceAnswered(invoke: Invoke, result: ActivityResult) {
    val apk = pending
    pending = null
    if (apk != null && apk.isFile && activity.packageManager.canRequestPackageInstalls()) {
      start(invoke, apk)
      return
    }
    // Left off: the update stays ready, as if the install were cancelled.
    invoke.resolve(JSObject().apply { put("started", true) })
    failed(true)
  }

  private fun start(invoke: Invoke, apk: File) {
    Thread {
      try {
        commit(apk)
        invoke.resolve(JSObject().apply { put("started", true) })
      } catch (error: Exception) {
        invoke.reject("Could not install the update.")
      }
    }.start()
  }

  /** Android tells the receiver below how the install went. */
  fun failed(cancelled: Boolean) {
    trigger("installFailed", JSObject().apply { put("cancelled", cancelled) })
  }

  private fun silent(): Boolean {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return false
    val packages = activity.packageManager
    if (!packages.canRequestPackageInstalls()) return false
    val installer = packages.getInstallSourceInfo(activity.packageName)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      val owner = installer.updateOwnerPackageName
      if (owner != null && owner != activity.packageName) return false
    }
    return installer.installingPackageName == activity.packageName
  }

  private fun commit(apk: File) {
    val installer = activity.packageManager.packageInstaller
    val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
    params.setAppPackageName(activity.packageName)
    params.setSize(apk.length())
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
      params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
    }
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      params.setRequestUpdateOwnership(true)
    }
    val id = installer.createSession(params)
    try {
      installer.openSession(id).use { session ->
        apk.inputStream().use { input ->
          session.openWrite("MIA++.apk", 0, apk.length()).use { output ->
            input.copyTo(output)
            session.fsync(output)
          }
        }
        val flags = PendingIntent.FLAG_UPDATE_CURRENT or
          (if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0)
        val result = PendingIntent.getBroadcast(
          activity,
          id,
          Intent(activity, InstallResultReceiver::class.java).setPackage(activity.packageName),
          flags
        )
        session.commit(result.intentSender)
      }
    } catch (error: Exception) {
      installer.abandonSession(id)
      throw error
    }
  }
}

/** Receives the install outcome from Android; not exported. */
class InstallResultReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
      PackageInstaller.STATUS_PENDING_USER_ACTION -> {
        val confirm = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
          intent.getParcelableExtra(Intent.EXTRA_INTENT, Intent::class.java)
        } else {
          @Suppress("DEPRECATION")
          intent.getParcelableExtra(Intent.EXTRA_INTENT)
        }
        if (confirm == null) {
          ApkInstallerPlugin.current?.failed(false)
          return
        }
        confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        try {
          context.startActivity(confirm)
        } catch (error: Exception) {
          ApkInstallerPlugin.current?.failed(false)
        }
      }
      // Android replaces this process with the new version.
      PackageInstaller.STATUS_SUCCESS -> {}
      PackageInstaller.STATUS_FAILURE_ABORTED -> ApkInstallerPlugin.current?.failed(true)
      else -> ApkInstallerPlugin.current?.failed(false)
    }
  }
}
