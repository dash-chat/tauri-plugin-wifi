package org.dashchat.wifi

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class AddArgs {
    lateinit var ssid: String
    var passphrase: String = ""
}

@InvokeArg
class ForgetArgs {
    lateinit var ssid: String
}

@TauriPlugin
class WifiPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun current(invoke: Invoke) {
        val current = WifiControl.current(activity.applicationContext)
        invoke.resolve(JSObject().apply {
            put("ssid", current.ssid)
            put("address", current.address)
            put("prefixLength", current.prefixLength)
        })
    }

    @Command
    fun addedSsids(invoke: Invoke) {
        val ssids = JSArray()
        for (ssid in WifiControl.addedSsids(activity.applicationContext)) ssids.put(ssid)
        invoke.resolve(JSObject().apply { put("ssids", ssids) })
    }

    @Command
    fun add(invoke: Invoke) {
        val args = invoke.parseArgs(AddArgs::class.java)
        try {
            WifiControl.add(activity.applicationContext, args.ssid, args.passphrase)
            invoke.resolve()
        } catch (e: Exception) {
            invoke.reject(e.message ?: e.toString())
        }
    }

    @Command
    fun forget(invoke: Invoke) {
        val args = invoke.parseArgs(ForgetArgs::class.java)
        try {
            WifiControl.forget(activity.applicationContext, args.ssid)
            invoke.resolve()
        } catch (e: Exception) {
            invoke.reject(e.message ?: e.toString())
        }
    }
}
