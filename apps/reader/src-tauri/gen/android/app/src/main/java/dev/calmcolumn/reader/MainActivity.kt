package dev.calmcolumn.reader

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts

class MainActivity : TauriActivity() {
  companion object {
    init {
      // The secret-store context is captured before super.onCreate(); load the
      // shared native library before Tauri's Android bootstrap does.
      System.loadLibrary("calmcolumn_reader_lib")
    }

    private const val LOCAL_NETWORK_SDK = 37
    private const val PERMISSION_PREFERENCES = "calmcolumn_permissions"
    private const val LOCAL_NETWORK_REQUESTED = "local_network_requested"
  }

  private val localNetworkPermissionRequest =
    registerForActivityResult(ActivityResultContracts.RequestPermission()) {}

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    initPlatformSecretStorage(applicationContext)
    super.onCreate(savedInstanceState)
    initPlatformTls(applicationContext)
    requestLocalNetworkPermission()
  }

  private fun requestLocalNetworkPermission() {
    if (Build.VERSION.SDK_INT < LOCAL_NETWORK_SDK) {
      return
    }
    if (checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED) {
      return
    }
    val preferences = getSharedPreferences(PERMISSION_PREFERENCES, MODE_PRIVATE)
    if (preferences.getBoolean(LOCAL_NETWORK_REQUESTED, false)) {
      return
    }
    preferences.edit().putBoolean(LOCAL_NETWORK_REQUESTED, true).apply()
    localNetworkPermissionRequest.launch(Manifest.permission.ACCESS_LOCAL_NETWORK)
  }

  private external fun initPlatformSecretStorage(context: Context)

  private external fun initPlatformTls(context: Context)
}
