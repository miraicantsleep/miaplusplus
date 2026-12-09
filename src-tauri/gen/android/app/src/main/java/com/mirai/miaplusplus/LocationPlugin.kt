package com.mirai.miaplusplus

import android.Manifest
import android.app.Activity
import app.tauri.annotation.Permission
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Plugin

/**
 * Asks for the location permission before check-in reads the position from
 * the WebView (src-tauri/src/location.rs). Left to the WebView, a refusal
 * makes it ask again at once, which ends in a loop once Android stops
 * showing the dialog. "Approximate" alone is enough to check in.
 */
@TauriPlugin(
  permissions = [
    Permission(strings = [Manifest.permission.ACCESS_COARSE_LOCATION], alias = "coarseLocation"),
    Permission(strings = [Manifest.permission.ACCESS_FINE_LOCATION], alias = "location"),
  ]
)
class LocationPlugin(activity: Activity) : Plugin(activity)
