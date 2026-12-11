package com.minicajero.app

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.util.concurrent.Executors

@InvokeArg
class SaveTokenArgs {
  lateinit var token: String
}

@TauriPlugin
class SecureSessionPlugin(activity: Activity) : Plugin(activity) {
  private val vault = SessionVault(activity.applicationContext)
  private val worker = Executors.newSingleThreadExecutor()

  @Command
  fun read(invoke: Invoke) = respond(invoke, "No se pudo leer la sesión") {
    JSObject().put("token", vault.read())
  }

  @Command
  fun save(invoke: Invoke) {
    val token = invoke.parseArgs(SaveTokenArgs::class.java).token
    respond(invoke, "No se pudo guardar la sesión") {
      vault.save(token)
      JSObject()
    }
  }

  @Command
  fun clear(invoke: Invoke) = respond(invoke, "No se pudo borrar la sesión") {
    vault.clear()
    JSObject()
  }

  private fun respond(invoke: Invoke, failure: String, action: () -> JSObject) {
    worker.execute {
      runCatching(action)
        .onSuccess { invoke.resolve(it) }
        .onFailure { invoke.reject(failure) }
    }
  }
}
