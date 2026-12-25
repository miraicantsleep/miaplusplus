package com.mirai.miaplusplus

import android.app.Activity
import android.app.UiModeManager
import android.os.Build
import androidx.appcompat.app.AppCompatActivity
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

@InvokeArg
class AppearanceArgs {
  var dark: Boolean = false

  /** Picked in the app, so it holds whatever mode the phone is in. */
  var chosen: Boolean = false
}

/**
 * Makes what Android draws around the page follow the app's own theme, which
 * can differ from the phone's (src/lib/styles/theme.svelte.ts).
 */
@TauriPlugin
class AppearancePlugin(private val activity: Activity) : Plugin(activity) {
  /** The activity that shows the page now. Tauri makes this plugin only once,
   *  while Android replaces the activity after some changes in its settings. */
  private var main = activity as? MainActivity

  override fun onResume(activity: AppCompatActivity) {
    if (activity is MainActivity) main = activity
  }

  @Command
  fun setDark(invoke: Invoke) {
    val args = invoke.parseArgs(AppearanceArgs::class.java)
    activity.runOnUiThread {
      main?.showTheme(args.dark)
      openIn(if (args.chosen) args.dark else null)
      invoke.resolve()
    }
  }

  /**
   * The mode Android opens the app in next time, from the splash screen on:
   * the one picked in the app, or without a pick the phone's own. Before
   * Android 12 it is always the phone's.
   */
  private fun openIn(dark: Boolean?) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return
    val mode = when (dark) {
      null -> UiModeManager.MODE_NIGHT_AUTO
      true -> UiModeManager.MODE_NIGHT_YES
      false -> UiModeManager.MODE_NIGHT_NO
    }
    activity.getSystemService(UiModeManager::class.java)?.setApplicationNightMode(mode)
  }
}
