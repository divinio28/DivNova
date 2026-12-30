package org.divnova.feature.course

import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.pdf.PdfRenderer
import android.os.ParcelFileDescriptor
import java.io.Closeable
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

/** Draws pages of a PDF. Android allows one open page at a time, hence the lock. */
internal class PdfPages(private val file: File) : Closeable {
    private val lock = Mutex()
    private var renderer: PdfRenderer? = null
    private var closed = false

    /** Image of a page (from 0), or null when Android cannot draw it. */
    suspend fun draw(index: Int, width: Int): Bitmap? = withContext(Dispatchers.IO) {
        lock.withLock {
            if (closed) return@withLock null
            try {
                val pdf = renderer
                    ?: PdfRenderer(ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)).also { renderer = it }
                pdf.openPage(index).use { page ->
                    val height = (width.toLong() * page.height / page.width).coerceIn(1, 4L * width).toInt()
                    Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888).also {
                        it.eraseColor(Color.WHITE)
                        page.render(it, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
                    }
                }
            } catch (_: Exception) {
                // Protected, damaged or out-of-range page: the caller offers the text instead.
                null
            }
        }
    }

    override fun close() {
        closed = true
        // A page may still be drawing: only close when nobody holds the lock.
        if (lock.tryLock()) {
            try {
                renderer?.close()
                renderer = null
            } finally {
                lock.unlock()
            }
        }
    }
}
