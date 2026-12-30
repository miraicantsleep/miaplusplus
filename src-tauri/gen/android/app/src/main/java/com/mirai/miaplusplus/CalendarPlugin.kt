package com.mirai.miaplusplus

import android.Manifest
import android.app.Activity
import app.tauri.PermissionState
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONObject

@InvokeArg
class CalendarSyncArgs {
  lateinit var calendar: String
  lateinit var plan: String
}

/** The app's side of the phone's calendar (PhoneCalendar.kt). */
@TauriPlugin(
  permissions = [
    Permission(
      strings = [Manifest.permission.READ_CALENDAR, Manifest.permission.WRITE_CALENDAR],
      alias = "calendar"
    ),
  ]
)
class CalendarPlugin(private val activity: Activity) : Plugin(activity) {
  private val context get() = activity.applicationContext

  @Command
  fun list(invoke: Invoke) {
    if (getPermissionState("calendar") == PermissionState.GRANTED) listNow(invoke)
    else requestPermissionForAlias("calendar", invoke, "listAnswered")
  }

  @PermissionCallback
  private fun listAnswered(invoke: Invoke) {
    if (getPermissionState("calendar") == PermissionState.GRANTED) listNow(invoke)
    else invoke.resolve(JSObject().apply { put("calendars", JSONObject.NULL) })
  }

  private fun listNow(invoke: Invoke) = work(invoke) {
    put("calendars", PhoneCalendar.list(context))
  }

  @Command
  fun sync(invoke: Invoke) {
    val args = invoke.parseArgs(CalendarSyncArgs::class.java)
    work(invoke) {
      put("state", PhoneCalendar.sync(context, args.calendar.toLong(), JSONObject(args.plan)))
    }
  }

  @Command
  fun clear(invoke: Invoke) = work(invoke) { PhoneCalendar.clear(context) }

  /** Off the main thread: a first sync writes a semester of events. */
  private fun work(invoke: Invoke, answer: JSObject.() -> Unit) {
    Thread {
      try {
        invoke.resolve(JSObject().apply(answer))
      } catch (_: Exception) {
        invoke.reject("Could not use the phone's calendar.")
      }
    }.start()
  }
}
