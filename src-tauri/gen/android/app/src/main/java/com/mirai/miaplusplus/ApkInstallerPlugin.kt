package com.mirai.miaplusplus

import android.app.Activity
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.ConnectivityManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.webkit.WebView
import androidx.activity.result.ActivityResult
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.util.concurrent.atomic.AtomicReference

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
 *
 * `install` answers only when the install is over without having replaced the
 * app: "missing" (Android cleared the APK), "cancelled" or "failed".
 */
@TauriPlugin
class ApkInstallerPlugin(private val activity: Activity) : Plugin(activity) {
  companion object {
    @Volatile
    var current: ApkInstallerPlugin? = null

    /** How long an install may still take once the user is back from
     *  Android's question. A "yes" closes the app well before that. */
    private const val AFTER_QUESTION = 4_000L

    /** How long Android may stay silent about an install. */
    private const val NO_ANSWER = 45_000L
  }

  private val main = Handler(Looper.getMainLooper())

  /** The page's "Update now", which waits for how the install ends. */
  private val waiting = AtomicReference<Invoke?>()

  /** The install Android has not reported on yet. */
  @Volatile
  private var session: Int? = null

  /** Android's question about it is, or was, on screen. */
  private var asked = false
  private val unanswered = Runnable { settle(cancelled = true) }
  private val stuck = Runnable { settle(cancelled = false) }

  /** Android says nothing when its question is left with Back or Home, so
   *  coming back here without having been replaced means it was not a "yes". */
  override fun onResume() {
    if (!asked) return
    main.removeCallbacks(unanswered)
    main.postDelayed(unanswered, AFTER_QUESTION)
  }

  /** Android asks the user about the install [id]; false when that is not the
   *  one the app waits for. */
  fun asking(id: Int): Boolean {
    if (session != id) return false
    asked = true
    main.removeCallbacks(stuck)
    return true
  }

  /** Android stopped the install [id]. One given up for a newer try says so
   *  too, which is no news. */
  fun ended(id: Int, cancelled: Boolean) {
    if (session == id) settle(cancelled)
  }

  private fun settle(cancelled: Boolean) {
    if (session == null) return
    session = null
    asked = false
    main.removeCallbacks(unanswered)
    main.removeCallbacks(stuck)
    answer(if (cancelled) "cancelled" else "failed")
  }

  private fun answer(outcome: String) {
    waiting.getAndSet(null)?.resolve(JSObject().apply { put("outcome", outcome) })
  }

  override fun load(webView: WebView) {
    current = this
  }

  @Command
  fun canUpdateSilently(invoke: Invoke) {
    invoke.resolve(JSObject().apply { put("silent", silent()) })
  }

  /** Whether the current network may cost the user money (mobile data or a
   *  metered hotspot); background downloads wait for another network. */
  @Command
  fun isMetered(invoke: Invoke) {
    val connectivity = activity.getSystemService(ConnectivityManager::class.java)
    invoke.resolve(JSObject().apply { put("metered", connectivity?.isActiveNetworkMetered ?: true) })
  }

  @Command
  fun install(invoke: Invoke) {
    val args = invoke.parseArgs(InstallArgs::class.java)
    // One given up for this newer try, such as by a page that was reloaded.
    answer("cancelled")
    waiting.set(invoke)
    val apk = File(args.path)
    if (!apk.isFile) {
      answer("missing")
      return
    }
    if (!activity.packageManager.canRequestPackageInstalls()) {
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
        start(apk)
      }
      return
    }
    start(apk)
  }

  /** The APK waiting for the "Install unknown apps" switch. */
  private var pending: File? = null

  @ActivityCallback
  private fun sourceAnswered(invoke: Invoke, result: ActivityResult) {
    val apk = pending
    pending = null
    if (apk != null && apk.isFile && activity.packageManager.canRequestPackageInstalls()) {
      // Back from the switch, in the app.
      start(apk, opened = true)
      return
    }
    // Left off: the update stays ready, as if the install were cancelled.
    answer("cancelled")
  }

  /**
   * [opened]: started from the open app ("Update now"). Android closes the
   * app to replace it and will not let it reopen itself, so the new version
   * offers to open with a notification. A silent update after the user left
   * does not.
   */
  private fun start(
    apk: File,
    opened: Boolean = (activity as? LifecycleOwner)?.lifecycle?.currentState
      ?.isAtLeast(Lifecycle.State.RESUMED) == true
  ) {
    Thread {
      try {
        commit(apk, opened)
      } catch (error: Exception) {
        answer("failed")
      }
    }.start()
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

  private fun commit(apk: File, opened: Boolean) {
    val installer = activity.packageManager.packageInstaller
    // An earlier try that was never answered still holds a copy of its APK.
    session = null
    for (old in installer.mySessions) {
      try {
        installer.abandonSession(old.sessionId)
      } catch (error: Exception) {
        // It ended by itself.
      }
    }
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
          Intent(activity, InstallResultReceiver::class.java)
            .setPackage(activity.packageName)
            .putExtra(InstallResultReceiver.OPENED, opened),
          flags
        )
        main.post {
          asked = false
          main.removeCallbacks(unanswered)
          main.removeCallbacks(stuck)
          main.postDelayed(stuck, NO_ANSWER)
        }
        this.session = id
        session.commit(result.intentSender)
      }
    } catch (error: Exception) {
      this.session = null
      main.removeCallbacks(stuck)
      installer.abandonSession(id)
      throw error
    }
  }
}

/** Receives the install outcome from Android; not exported. */
class InstallResultReceiver : BroadcastReceiver() {
  companion object {
    const val OPENED = "com.mirai.miaplusplus.OPENED"
    private const val CHANNEL = "updates"
    private const val NOTICE_ID = 0x4d494101
  }

  /** Offers to open the new version; Android does not let it open itself. */
  private fun offerToOpen(context: Context) {
    val notices = NotificationManagerCompat.from(context)
    if (!notices.areNotificationsEnabled()) return
    context.getSystemService(NotificationManager::class.java)?.createNotificationChannel(
      NotificationChannel(
        CHANNEL,
        context.getString(R.string.updates_channel),
        NotificationManager.IMPORTANCE_HIGH
      )
    )
    val launch = context.packageManager.getLaunchIntentForPackage(context.packageName) ?: return
    val open = PendingIntent.getActivity(
      context,
      NOTICE_ID,
      launch,
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )
    val version = try {
      context.packageManager.getPackageInfo(context.packageName, 0).versionName
    } catch (error: Exception) {
      null
    } ?: ""
    val notice = NotificationCompat.Builder(context, CHANNEL)
      .setSmallIcon(context.applicationInfo.icon)
      .setContentTitle(context.getString(R.string.updated_title))
      .setContentText(context.getString(R.string.updated_body, version))
      .setPriority(NotificationCompat.PRIORITY_HIGH)
      .setContentIntent(open)
      .setAutoCancel(true)
      .setTimeoutAfter(15 * 60 * 1000L)
      .build()
    try {
      notices.notify(NOTICE_ID, notice)
    } catch (error: SecurityException) {
      // Notifications were turned off in the meantime.
    }
  }

  override fun onReceive(context: Context, intent: Intent) {
    val id = intent.getIntExtra(PackageInstaller.EXTRA_SESSION_ID, -1)
    when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
      PackageInstaller.STATUS_PENDING_USER_ACTION -> {
        val confirm = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
          intent.getParcelableExtra(Intent.EXTRA_INTENT, Intent::class.java)
        } else {
          @Suppress("DEPRECATION")
          intent.getParcelableExtra(Intent.EXTRA_INTENT)
        }
        if (confirm == null) {
          ApkInstallerPlugin.current?.ended(id, false)
          return
        }
        if (ApkInstallerPlugin.current?.asking(id) == false) return
        // Cleared, as a question left with Home is still there and would come
        // back in place of this one, for an install that is given up.
        confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)
        try {
          context.startActivity(confirm)
        } catch (error: Exception) {
          ApkInstallerPlugin.current?.ended(id, false)
        }
      }
      // Android has replaced the app; this runs in the new version.
      PackageInstaller.STATUS_SUCCESS ->
        if (intent.getBooleanExtra(OPENED, false)) offerToOpen(context)
      PackageInstaller.STATUS_FAILURE_ABORTED -> ApkInstallerPlugin.current?.ended(id, true)
      else -> ApkInstallerPlugin.current?.ended(id, false)
    }
  }
}
