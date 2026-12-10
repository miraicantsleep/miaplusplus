package com.mirai.miaplusplus

import android.os.Bundle
import android.view.View
import androidx.activity.enableEdgeToEdge
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.webkit.WebViewCompat

class MainActivity : TauriActivity() {
  companion object {
    /** Whether the app is on screen; the background check waits until it is not. */
    @Volatile
    var visible = false
      private set
  }

  override fun onResume() {
    super.onResume()
    visible = true
  }

  override fun onPause() {
    visible = false
    super.onPause()
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // The app pads itself with CSS env(safe-area-inset-*), which WebView
    // reports for the system bars and cutouts from version 136. An older
    // WebView reports 0 there, so the page is kept clear of the bars here.
    // The keyboard is always handled here, so it never covers a field.
    val legacyWebView = webViewMajor() in 1 until 136
    val bars = WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
    val ime = WindowInsetsCompat.Type.ime()
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { view, insets ->
      val keyboard = insets.getInsets(ime)
      val padding = if (legacyWebView) insets.getInsets(bars) else Insets.NONE
      view.setPadding(padding.left, padding.top, padding.right, maxOf(padding.bottom, keyboard.bottom))
      val passed = WindowInsetsCompat.Builder(insets).setInsets(ime, Insets.NONE)
      if (legacyWebView) {
        passed.setInsets(bars, Insets.NONE)
      } else if (keyboard.bottom > 0) {
        // The keyboard covers the navigation bar; do not pad for both.
        val visible = insets.getInsets(bars)
        passed.setInsets(bars, Insets.of(visible.left, visible.top, visible.right, 0))
      }
      passed.build()
    }
  }

  private fun webViewMajor(): Int =
    WebViewCompat.getCurrentWebViewPackage(this)
      ?.versionName
      ?.substringBefore('.')
      ?.toIntOrNull() ?: 0
}
