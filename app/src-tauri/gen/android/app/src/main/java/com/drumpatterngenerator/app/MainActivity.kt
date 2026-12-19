package com.drumpatterngenerator.app

import android.content.pm.ActivityInfo
import android.os.Build
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  // The padlock in the corner: held, the screen stays which way up it was;
  // free, it turns with the phone, all four ways. The session keeps the
  // lock and the page asks for it here.
  private val held = intArrayOf(
    ActivityInfo.SCREEN_ORIENTATION_PORTRAIT,
    ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE,
    ActivityInfo.SCREEN_ORIENTATION_REVERSE_PORTRAIT,
    ActivityInfo.SCREEN_ORIENTATION_REVERSE_LANDSCAPE,
  )

  // The room the system bars and the camera take, in CSS px - top, right,
  // bottom, left. Edge to edge, the page draws under them, and the web
  // view's own safe-area insets cover only the camera.
  @Volatile private var bars = "0,0,0,0"

  private var page: WebView? = null

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    // Upright until the page brings back the last launch's lock.
    requestedOrientation = held[0]
    super.onCreate(savedInstanceState)
    onBackPressedDispatcher.addCallback(this, back)
  }

  // Back closes what the page has open - a sheet, Edit, a screen other
  // than Pattern - and leaves the app only once there's nothing left.
  private val back = object : OnBackPressedCallback(true) {
    override fun handleOnBackPressed() {
      val view = page ?: return leave()
      view.evaluateJavascript("window.dpgBack?.() === true") { closed ->
        if (closed != "true") leave()
      }
    }

    private fun leave() {
      isEnabled = false
      onBackPressedDispatcher.onBackPressed()
      isEnabled = true
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    page = webView
    webView.addJavascriptInterface(Orientation(), "DpgOrientation")
    webView.addJavascriptInterface(Insets(), "DpgInsets")
    ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
      val room = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      val density = resources.displayMetrics.density
      bars = listOf(room.top, room.right, room.bottom, room.left)
        .joinToString(",") { (it / density).toString() }
      webView.evaluateJavascript("window.dispatchEvent(new Event('dpginsets'))", null)
      ViewCompat.onApplyWindowInsets(view, insets)
    }
  }

  /** What the page may call, as `window.DpgInsets`. */
  inner class Insets {
    /** The system bars' room, `top,right,bottom,left` in CSS px. */
    @JavascriptInterface
    fun bars(): String = bars
  }

  /** What the page may call, as `window.DpgOrientation`. */
  inner class Orientation {
    /**
     * Which way up the screen is now: 0 upright, then a quarter turn
     * each, as `held` lists them - true of a phone, whose own way up is
     * portrait.
     */
    @JavascriptInterface
    fun rotation(): Int =
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
        display?.rotation ?: 0
      } else {
        @Suppress("DEPRECATION")
        windowManager.defaultDisplay.rotation
      }

    /** Holds the screen at `rotation` (0 to 3); -1 lets it turn. */
    @JavascriptInterface
    fun hold(rotation: Int) {
      runOnUiThread {
        requestedOrientation = held.getOrElse(rotation) {
          ActivityInfo.SCREEN_ORIENTATION_FULL_SENSOR
        }
      }
    }
  }
}
