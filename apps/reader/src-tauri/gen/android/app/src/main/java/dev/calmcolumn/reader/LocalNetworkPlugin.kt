package dev.calmcolumn.reader

import android.Manifest
import android.app.Activity
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.app.ActivityCompat
import app.tauri.annotation.Command
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

private const val LOCAL_NETWORK_SDK = 37
private const val LOCAL_NETWORK_ALIAS = "localNetwork"
private const val LOCAL_NETWORK_PREFERENCES = "calmcolumn_local_network"
private const val LOCAL_NETWORK_REQUESTED = "requested"

@TauriPlugin(
  permissions = [
    Permission(
      strings = [Manifest.permission.ACCESS_LOCAL_NETWORK],
      alias = LOCAL_NETWORK_ALIAS,
    )
  ]
)
class LocalNetworkPlugin(private val activity: Activity) : Plugin(activity) {
  private val preferences by lazy {
    activity.getSharedPreferences(LOCAL_NETWORK_PREFERENCES, Context.MODE_PRIVATE)
  }

  @Command
  fun status(invoke: Invoke) {
    resolveStatus(invoke)
  }

  @Command
  fun requestPermission(invoke: Invoke) {
    if (Build.VERSION.SDK_INT < LOCAL_NETWORK_SDK || isGranted()) {
      clearRequested()
      resolveStatus(invoke)
      return
    }
    preferences.edit().putBoolean(LOCAL_NETWORK_REQUESTED, true).apply()
    requestPermissionForAlias(LOCAL_NETWORK_ALIAS, invoke, "onPermissionResult")
  }

  @PermissionCallback
  fun onPermissionResult(invoke: Invoke) {
    if (isGranted()) {
      clearRequested()
    }
    resolveStatus(invoke)
  }

  @Command
  fun openSettings(invoke: Invoke) {
    try {
      val intent =
        Intent(
          Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
          Uri.fromParts("package", activity.packageName, null),
        )
      activity.startActivity(intent)
      invoke.resolve()
    } catch (error: Exception) {
      invoke.reject(error.message)
    }
  }

  private fun resolveStatus(invoke: Invoke) {
    val result = JSObject()
    result.put("status", permissionStatus())
    invoke.resolve(result)
  }

  private fun permissionStatus(): String {
    if (Build.VERSION.SDK_INT < LOCAL_NETWORK_SDK) {
      return "notRequired"
    }
    if (isGranted()) {
      return "granted"
    }
    val requested = preferences.getBoolean(LOCAL_NETWORK_REQUESTED, false)
    return if (!requested || ActivityCompat.shouldShowRequestPermissionRationale(
        activity,
        Manifest.permission.ACCESS_LOCAL_NETWORK,
      )
    ) {
      "requestable"
    } else {
      "blocked"
    }
  }

  private fun clearRequested() {
    preferences.edit().remove(LOCAL_NETWORK_REQUESTED).apply()
  }

  private fun isGranted(): Boolean =
    ActivityCompat.checkSelfPermission(
      activity,
      Manifest.permission.ACCESS_LOCAL_NETWORK,
    ) == PackageManager.PERMISSION_GRANTED
}
