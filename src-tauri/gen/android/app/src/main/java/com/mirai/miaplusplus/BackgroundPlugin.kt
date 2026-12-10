package com.mirai.miaplusplus

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class ConfigureArgs {
  var config: String? = null
  var enabled: Boolean = false
}

/** The app's side of the background check (BackgroundSync.kt). */
@TauriPlugin
class BackgroundPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun configure(invoke: Invoke) {
    val args = invoke.parseArgs(ConfigureArgs::class.java)
    try {
      BackgroundSync.configure(activity.applicationContext, args.config, args.enabled)
      invoke.resolve()
    } catch (_: Exception) {
      invoke.reject("Could not set up the background check.")
    }
  }

  @Command
  fun take(invoke: Invoke) {
    val result = JSObject()
    result.put("results", BackgroundSync.take(activity.applicationContext))
    invoke.resolve(result)
  }
}
