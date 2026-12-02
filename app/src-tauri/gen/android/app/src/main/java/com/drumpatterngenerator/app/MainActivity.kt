package com.drumpatterngenerator.app

import android.content.pm.ActivityInfo
import android.os.Build
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge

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

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    // Upright until the page brings back the last launch's lock.
    requestedOrientation = held[0]
    super.onCreate(savedInstanceState)
  }

  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(Orientation(), "DpgOrientation")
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
