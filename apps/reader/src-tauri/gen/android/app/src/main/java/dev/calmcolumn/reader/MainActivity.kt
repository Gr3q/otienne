package dev.calmcolumn.reader

import android.content.Context
import android.os.Bundle
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  companion object {
    init {
      // The secret-store context is captured before super.onCreate(); load the
      // shared native library before Tauri's Android bootstrap does.
      System.loadLibrary("calmcolumn_reader_lib")
    }
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    initPlatformSecretStorage(applicationContext)
    super.onCreate(savedInstanceState)
    initPlatformTls(applicationContext)
  }

  private external fun initPlatformSecretStorage(context: Context)

  private external fun initPlatformTls(context: Context)
}
