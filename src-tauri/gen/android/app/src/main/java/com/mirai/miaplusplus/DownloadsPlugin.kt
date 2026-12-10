package com.mirai.miaplusplus

import android.Manifest
import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.ContentValues
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.webkit.MimeTypeMap
import androidx.core.content.FileProvider
import app.tauri.PermissionState
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.PermissionCallback
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class SaveArgs {
  lateinit var path: String
  lateinit var name: String
}

@InvokeArg
class OpenArgs {
  lateinit var uri: String
}

/**
 * Puts a downloaded Classroom file (already in the app cache, see
 * src-tauri/src/android_downloads.rs) into the phone's Downloads, where the
 * Files app shows it, and opens it with the app the user picks.
 */
@TauriPlugin(
  permissions = [
    // Android 9 and older only; later versions save through MediaStore.
    Permission(strings = [Manifest.permission.WRITE_EXTERNAL_STORAGE], alias = "storage"),
  ]
)
class DownloadsPlugin(private val activity: Activity) : Plugin(activity) {
  private val fileProvider = "${activity.packageName}.fileprovider"

  @Command
  fun save(invoke: Invoke) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q &&
      getPermissionState("storage") != PermissionState.GRANTED
    ) {
      requestPermissionForAlias("storage", invoke, "storageAnswered")
      return
    }
    saveNow(invoke)
  }

  @PermissionCallback
  private fun storageAnswered(invoke: Invoke) {
    if (getPermissionState("storage") == PermissionState.GRANTED) {
      saveNow(invoke)
    } else {
      invoke.reject("MIA++ is not allowed to save files. Allow storage access in Settings › Apps › MIA++ › Permissions.")
    }
  }

  @Command
  fun open(invoke: Invoke) {
    val uri = Uri.parse(invoke.parseArgs(OpenArgs::class.java).uri)
    // Only what save() handed out: a Downloads entry or this app's own provider.
    if (uri.scheme != "content" || (uri.authority != MediaStore.AUTHORITY && uri.authority != fileProvider)) {
      invoke.reject("This file cannot be opened.")
      return
    }
    val intent = Intent(Intent.ACTION_VIEW)
      .setDataAndType(uri, activity.contentResolver.getType(uri) ?: "*/*")
      .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
    try {
      activity.startActivity(intent)
      invoke.resolve()
    } catch (error: ActivityNotFoundException) {
      invoke.reject("No app on this phone can open this file.")
    }
  }

  private fun saveNow(invoke: Invoke) {
    val args = invoke.parseArgs(SaveArgs::class.java)
    val source = File(args.path)
    Thread {
      try {
        val saved = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
          intoMediaStore(source, args.name)
        } else {
          intoDownloadFolder(source, args.name)
        }
        invoke.resolve(JSObject().apply {
          put("uri", saved.first.toString())
          put("name", saved.second)
        })
      } catch (error: Exception) {
        invoke.reject("Could not save the file to Downloads.")
      }
    }.start()
  }

  private fun mimeOf(name: String): String =
    MimeTypeMap.getSingleton()
      .getMimeTypeFromExtension(name.substringAfterLast('.', "").lowercase())
      ?: "application/octet-stream"

  /** Android 10+: no permission needed; Android picks a free name. */
  private fun intoMediaStore(source: File, name: String): Pair<Uri, String> {
    val resolver = activity.contentResolver
    val values = ContentValues().apply {
      put(MediaStore.Downloads.DISPLAY_NAME, name)
      put(MediaStore.Downloads.MIME_TYPE, mimeOf(name))
      put(MediaStore.Downloads.IS_PENDING, 1)
    }
    val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
      ?: throw IllegalStateException("no Downloads entry")
    try {
      resolver.openOutputStream(uri)?.use { output ->
        source.inputStream().use { input -> input.copyTo(output) }
      } ?: throw IllegalStateException("no output stream")
      resolver.update(uri, ContentValues().apply { put(MediaStore.Downloads.IS_PENDING, 0) }, null, null)
    } catch (error: Exception) {
      resolver.delete(uri, null, null)
      throw error
    }
    val saved = resolver.query(uri, arrayOf(MediaStore.Downloads.DISPLAY_NAME), null, null, null)?.use {
      if (it.moveToFirst()) it.getString(0) else null
    } ?: name
    return uri to saved
  }

  /** Android 9 and older: the Download folder, with " (2)" and so on for taken names. */
  @Suppress("DEPRECATION")
  private fun intoDownloadFolder(source: File, name: String): Pair<Uri, String> {
    val folder = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS)
    folder.mkdirs()
    val stem = name.substringBeforeLast('.', name)
    val extension = name.substringAfterLast('.', "").let { if (it.isEmpty() || it == name) "" else ".$it" }
    var target = File(folder, name)
    var n = 2
    while (target.exists()) {
      target = File(folder, "$stem ($n)$extension")
      n++
    }
    source.copyTo(target)
    return FileProvider.getUriForFile(activity, fileProvider, target) to target.name
  }
}
