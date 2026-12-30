package com.mirai.miaplusplus

import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import androidx.core.app.NotificationManagerCompat
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequest
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import app.tauri.notification.Notification
import app.tauri.notification.NotificationStorage
import app.tauri.notification.PluginConfig
import app.tauri.notification.TauriNotificationManager
import app.tauri.plugin.PluginManager
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.TimeZone
import java.util.concurrent.TimeUnit

/**
 * The background check: about every six hours, while the phone is online
 * and its battery is not low, and never while the app is open, it restores
 * the saved sign-in, reads classes, deadlines and materials, and plans the
 * reminders the app would (src-tauri/src/auth/background.rs). Android runs
 * it in its own maintenance windows, so it costs no wakeups of its own.
 *
 * The app saves a config here (BackgroundPlugin.configure) and takes back
 * what the checks did (BackgroundPlugin.take), so it neither repeats a
 * reminder nor announces a material twice.
 */
object BackgroundSync {
  private const val WORK = "background-check"
  private const val CHANNEL = "reminders"
  private val lock = Any()

  /** One check, reported as JSON. Blocks; WorkManager's thread only. */
  @JvmStatic
  private external fun run(context: Context, config: String): String?

  private fun folder(context: Context) = File(context.noBackupFilesDir, "background").apply { mkdirs() }
  private fun configFile(context: Context) = File(folder(context), "config.json")
  private fun resultsFile(context: Context) = File(folder(context), "results.json")

  private fun write(file: File, text: String) {
    val next = File(file.parentFile, "${file.name}.tmp")
    next.writeText(text)
    if (!next.renameTo(file)) {
      file.delete()
      next.renameTo(file)
    }
  }

  private fun read(file: File): String? = try {
    if (file.exists()) file.readText() else null
  } catch (_: Exception) {
    null
  }

  /** Saves the config and turns the check on or off; no config forgets all. */
  fun configure(context: Context, config: String?, enabled: Boolean) {
    synchronized(lock) {
      if (config == null) {
        configFile(context).delete()
        resultsFile(context).delete()
      } else {
        write(configFile(context), config)
      }
    }
    val work = WorkManager.getInstance(context)
    if (config != null && enabled) {
      val constraints = Constraints.Builder()
        .setRequiredNetworkType(NetworkType.CONNECTED)
        .setRequiresBatteryNotLow(true)
        .build()
      // Any time in the last hour of every six, so Android can fold it into
      // a window it opens anyway.
      val request = PeriodicWorkRequest.Builder(BackgroundWorker::class.java, 6, TimeUnit.HOURS, 1, TimeUnit.HOURS)
        .setConstraints(constraints)
        .build()
      work.enqueueUniquePeriodicWork(WORK, ExistingPeriodicWorkPolicy.KEEP, request)
    } else {
      work.cancelUniqueWork(WORK)
    }
  }

  /** What the checks did since the app last asked, once. */
  fun take(context: Context): String? = synchronized(lock) {
    val file = resultsFile(context)
    read(file).also { file.delete() }
  }

  /** One check: run it, then arm and post what it planned. */
  fun check(context: Context) {
    val config = synchronized(lock) { read(configFile(context)) } ?: return
    val user = try {
      JSONObject(config).getString("user")
    } catch (_: Exception) {
      return
    }
    System.loadLibrary("miaplusplus_lib")
    val report = JSONObject(run(context, config) ?: return)
    when (report.optString("status")) {
      "ok" -> Unit
      // The saved sign-in no longer works: stay quiet until the app signs
      // in again and turns the check back on.
      "signedOut" -> {
        WorkManager.getInstance(context).cancelUniqueWork(WORK)
        return
      }
      else -> return
    }
    // Opened while checking: the app plans for itself.
    if (MainActivity.visible) return
    // Signed out or changed while checking: this plan is for the old config.
    if (synchronized(lock) { read(configFile(context)) } != config) return
    report.optJSONObject("calendar")?.let {
      try {
        PhoneCalendar.merge(context, user, it)
      } catch (_: Exception) {
        // The next check, or the app, brings the calendar up to date.
      }
    }
    val sent = JSONObject()
    val storage = NotificationStorage(context, NotificationStorage.defaultMapper())
    val manager = TauriNotificationManager(storage, null, context, pluginConfig(context))
    val allowed = NotificationManagerCompat.from(context).areNotificationsEnabled()
    report.optJSONArray("reminders")?.let { reminders ->
      arm(context, storage, manager, reminders, allowed)
      for (index in 0 until reminders.length()) {
        val item = reminders.getJSONObject(index)
        sent.put(item.getString("key"), item.getLong("at"))
      }
    }
    val notices = report.optJSONArray("notices") ?: JSONArray()
    if (allowed && notices.length() > 0) {
      ensureChannel(context)
      val shown = (0 until notices.length()).map { index ->
        val item = notices.getJSONObject(index)
        sent.put(item.getString("key"), item.getLong("at"))
        notification(
          JSONObject()
            .put("id", item.getInt("id"))
            .put("channelId", CHANNEL)
            .put("title", item.getString("title"))
            .put("body", item.getString("body"))
            .put("largeBody", item.getString("body"))
        )
      }
      manager.schedule(shown)
    }
    val seen = report.optJSONArray("seen")
    synchronized(lock) {
      // Signed out meanwhile: keep nothing.
      val current = read(configFile(context)) ?: return
      if (seen != null) {
        write(configFile(context), JSONObject(current).put("seen", seen).toString())
      }
      val results = read(resultsFile(context))?.let {
        try {
          JSONObject(it)
        } catch (_: Exception) {
          null
        }
      } ?: JSONObject()
      val allSent = results.optJSONObject("sent") ?: JSONObject()
      for (key in sent.keys()) allSent.put(key, sent.get(key))
      results.put("sent", allSent)
      if (seen != null) results.put("seen", JSONObject().put(user, seen))
      write(resultsFile(context), results.toString())
    }
  }

  /**
   * Holds exactly the planned reminders, as the app's `schedule` does:
   * cancels those no longer planned and arms the rest, the way the
   * notification plugin's `batch` arms and saves them.
   */
  private fun arm(
    context: Context,
    storage: NotificationStorage,
    manager: TauriNotificationManager,
    reminders: JSONArray,
    allowed: Boolean,
  ) {
    val format = SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss.SSS'Z'", Locale.US).apply {
      timeZone = TimeZone.getTimeZone("UTC")
    }
    val planned = (0 until reminders.length()).map { index ->
      val item = reminders.getJSONObject(index)
      notification(
        JSONObject()
          .put("id", item.getInt("id"))
          .put("channelId", CHANNEL)
          .put("title", item.getString("title"))
          .put("body", item.getString("body"))
          .put("largeBody", item.getString("body"))
          .put(
            "schedule",
            JSONObject().put(
              "at",
              JSONObject()
                .put("date", format.format(Date(item.getLong("fireAt"))))
                .put("repeating", false)
                .put("allowWhileIdle", true)
            )
          )
      )
    }
    val wanted = planned.map { it.id }.toSet()
    val stale = storage.getSavedNotificationIds().mapNotNull { it.toIntOrNull() }.filter { it !in wanted }
    if (stale.isNotEmpty()) manager.cancel(stale)
    if (allowed && planned.isNotEmpty()) {
      ensureChannel(context)
      manager.schedule(planned)
      storage.appendNotifications(planned)
    }
  }

  /**
   * One of the plugin's notifications. Android cuts `body` to one line;
   * `largeBody` is the text it shows once the notification is expanded.
   */
  private fun notification(json: JSONObject): Notification {
    val source = json.toString()
    return NotificationStorage.defaultMapper().readValue(source, Notification::class.java).also {
      it.sourceJson = source
    }
  }

  private fun pluginConfig(context: Context): PluginConfig? = try {
    PluginManager.loadConfig(context, "notification", PluginConfig::class.java)
  } catch (_: Exception) {
    null
  }

  /** The app's reminder channel, as notifications.svelte.ts creates it. */
  private fun ensureChannel(context: Context) {
    val system = context.getSystemService(NotificationManager::class.java) ?: return
    if (system.getNotificationChannel(CHANNEL) != null) return
    system.createNotificationChannel(
      NotificationChannel(
        CHANNEL,
        context.getString(R.string.reminders_channel),
        NotificationManager.IMPORTANCE_HIGH
      ).apply {
        description = context.getString(R.string.reminders_channel_about)
        lockscreenVisibility = android.app.Notification.VISIBILITY_PRIVATE
        enableVibration(false)
        enableLights(false)
      }
    )
  }
}

class BackgroundWorker(context: Context, params: WorkerParameters) : Worker(context, params) {
  override fun doWork(): Result {
    // The open app keeps itself current.
    if (MainActivity.visible) return Result.success()
    try {
      BackgroundSync.check(applicationContext)
    } catch (_: Throwable) {
      // Nothing to retry sooner for; the next period tries again.
    }
    return Result.success()
  }
}
