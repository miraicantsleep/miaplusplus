package com.mirai.miaplusplus

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

/**
 * Closing a Tauri window on Android drops its WebView but leaves the
 * Activity it ran in on screen; src-tauri/src/auth/mod.rs calls this once
 * sign-in is over.
 */
@TauriPlugin
class SignInPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun finish(invoke: Invoke) {
    activity.runOnUiThread { SignInActivity.current?.get()?.finish() }
    invoke.resolve()
  }
}
