package com.mirai.miaplusplus

import android.os.Bundle
import android.view.View
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

/**
 * The ITS sign-in page, in its own Activity so it never shares the app's
 * WebView (src-tauri/src/auth/mod.rs opens it). The SSO page does not know
 * about Android's edge-to-edge layout, so it is kept clear of the system
 * bars and the keyboard here.
 */
class SignInActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    // Status bar icons follow the light or dark theme, as in MainActivity.
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    val content = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout() or
          WindowInsetsCompat.Type.ime()
      )
      view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }
}
