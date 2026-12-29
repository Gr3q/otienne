package dev.otienne.reader

import android.content.Context
import android.os.Bundle
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    initPlatformTls(applicationContext)
  }

  private external fun initPlatformTls(context: Context)
}
