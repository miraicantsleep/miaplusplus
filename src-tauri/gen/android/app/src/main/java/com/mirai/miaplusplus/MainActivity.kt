package com.mirai.miaplusplus

import android.content.res.Configuration
import android.content.res.Resources
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.content.ContextCompat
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

    /** Whether the page is dark, once it has said so. It outlasts the activity,
     *  which Android replaces after a change of font size, for example. */
    private var darkPage: Boolean? = null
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
    drawAroundPage()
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

  /** The page has this theme now, whatever mode the phone is in. */
  fun showTheme(dark: Boolean) {
    darkPage = dark
    drawAroundPage()
  }

  /**
   * Lets the page reach under the system bars, with icons in them that show on
   * its theme, and gives the window behind it the same background. Until the
   * page has said which theme that is, the phone's mode decides.
   */
  private fun drawAroundPage() {
    val dark = { resources: Resources ->
      darkPage
        ?: (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK ==
          Configuration.UI_MODE_NIGHT_YES)
    }
    enableEdgeToEdge(
      SystemBarStyle.auto(Color.TRANSPARENT, Color.TRANSPARENT, dark),
      // The library's own two colours. Android 9 and older put them behind the
      // Back and Home buttons, which would be lost on a bar in the other theme.
      SystemBarStyle.auto(Color.argb(230, 255, 255, 255), Color.argb(128, 27, 27, 27), dark),
    )
    darkPage?.let { window.setBackgroundDrawable(ColorDrawable(background(it))) }
  }

  /** The app's background colour in that theme, whatever mode the phone is in. */
  private fun background(dark: Boolean): Int {
    val night = if (dark) Configuration.UI_MODE_NIGHT_YES else Configuration.UI_MODE_NIGHT_NO
    val themed = Configuration(resources.configuration).apply {
      uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or night
    }
    return ContextCompat.getColor(createConfigurationContext(themed), R.color.app_background)
  }

  /** Until the page is drawn, the window behind it shows instead of white. */
  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    webView.setBackgroundColor(Color.TRANSPARENT)
  }

  private fun webViewMajor(): Int =
    WebViewCompat.getCurrentWebViewPackage(this)
      ?.versionName
      ?.substringBefore('.')
      ?.toIntOrNull() ?: 0
}
