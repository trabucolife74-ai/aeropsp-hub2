package com.aeropsp.hub

import android.app.Activity
import android.content.ComponentName
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class OpenArgs { lateinit var uri: String }

@TauriPlugin
class EmulatorPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun pick(invoke: Invoke) {
        startActivityForResult(invoke, Intent(Intent.ACTION_OPEN_DOCUMENT_TREE), "picked")
    }

    @ActivityCallback
    fun picked(invoke: Invoke, result: ActivityResult) {
        val tree = result.data?.data ?: return invoke.reject("Nenhuma pasta escolhida")
        try {
            activity.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
            val games = JSArray()
            scan(tree, DocumentsContract.getTreeDocumentId(tree), games, 0)
            invoke.resolve(JSObject().put("games", games))
        } catch (e: Exception) {
            invoke.reject("Erro ao ler a pasta: ${e.message}")
        }
    }

    private fun scan(tree: Uri, id: String, out: JSArray, depth: Int) {
        val children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, id)
        val cols = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE)
        activity.contentResolver.query(children, cols, null, null, null)?.use { c ->
            while (c.moveToNext()) {
                val child = c.getString(0)
                val name = c.getString(1)
                if (c.getString(2) == Document.MIME_TYPE_DIR) {
                    if (depth < 4) scan(tree, child, out, depth + 1)
                } else if (name.substringAfterLast('.').lowercase() in listOf("iso", "cso", "chd", "pbp")) {
                    val uri = DocumentsContract.buildDocumentUriUsingTree(tree, child)
                    out.put(JSObject().put("name", name).put("uri", uri.toString()))
                }
            }
        }
    }

    @Command
    fun open(invoke: Invoke) {
        val uri = Uri.parse(invoke.parseArgs(OpenArgs::class.java).uri)
        for (pkg in listOf("org.ppsspp.ppssppgold", "org.ppsspp.ppsspp")) {
            try {
                activity.startActivity(Intent(Intent.ACTION_VIEW).apply {
                    component = ComponentName(pkg, "org.ppsspp.ppsspp.PpssppActivity")
                    setDataAndType(uri, "application/octet-stream")
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)
                })
                return invoke.resolve()
            } catch (e: android.content.ActivityNotFoundException) {
            }
        }
        invoke.reject("Instale o PPSSPP para jogar")
    }
}
