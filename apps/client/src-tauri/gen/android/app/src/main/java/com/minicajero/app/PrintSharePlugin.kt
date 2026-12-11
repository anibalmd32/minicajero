package com.minicajero.app

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.print.PrintAttributes
import android.print.PrintManager
import android.webkit.WebView
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin

@InvokeArg
class PrintArgs {
  var title: String? = null
}

@InvokeArg
class ShareArgs {
  lateinit var text: String
}

@TauriPlugin
class PrintSharePlugin(private val activity: Activity) : Plugin(activity) {
  private var webView: WebView? = null

  override fun load(webView: WebView) {
    this.webView = webView
  }

  @Command
  fun printPage(invoke: Invoke) {
    val title = invoke.parseArgs(PrintArgs::class.java).title?.takeIf { it.isNotBlank() } ?: DEFAULT_TITLE
    val view = webView ?: return invoke.reject(PRINT_FAILED)
    onUiThread(invoke, PRINT_FAILED) {
      val manager = activity.getSystemService(Context.PRINT_SERVICE) as PrintManager
      manager.print(title, view.createPrintDocumentAdapter(title), PrintAttributes.Builder().build())
    }
  }

  @Command
  fun shareText(invoke: Invoke) {
    val text = invoke.parseArgs(ShareArgs::class.java).text
    onUiThread(invoke, SHARE_FAILED) {
      val send = Intent(Intent.ACTION_SEND).apply {
        type = "text/plain"
        putExtra(Intent.EXTRA_TEXT, text)
      }
      activity.startActivity(Intent.createChooser(send, null))
    }
  }

  private fun onUiThread(invoke: Invoke, failure: String, action: () -> Unit) {
    activity.runOnUiThread {
      runCatching(action)
        .onSuccess { invoke.resolve() }
        .onFailure { invoke.reject(failure) }
    }
  }

  private companion object {
    const val DEFAULT_TITLE = "MiniCajero"
    const val PRINT_FAILED = "No se pudo abrir la impresión"
    const val SHARE_FAILED = "No se pudo abrir la hoja de compartir"
  }
}
