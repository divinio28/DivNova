package org.divnova.feature.course

import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.pdf.PdfRenderer
import android.os.ParcelFileDescriptor
import java.io.Closeable
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.divnova.core.engine.ffi.Region

/** Draws pages of a PDF. Android allows one open page at a time, hence the lock. */
internal class PdfPages(private val file: File) : Closeable {
    private val lock = Mutex()
    private var renderer: PdfRenderer? = null
    private var closed = false

    /** Image of a page (from 0), or null when Android cannot draw it. */
    suspend fun draw(index: Int, width: Int): Bitmap? = onPage(index) { page ->
        val height = (width.toLong() * page.height / page.width).coerceIn(1, 4L * width).toInt()
        blank(width, height).also { page.render(it, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY) }
    }

    /**
     * Image of a part of a page (from 0), at most [width] wide, drawn from the file itself. [density] is the
     * number of pixels of the screen for a point of the page.
     */
    suspend fun draw(index: Int, part: Region, width: Int, density: Float): Bitmap? = onPage(index) { page ->
        val wide = (part.right - part.left) * page.width
        val high = (part.bottom - part.top) * page.height
        val scale = minOf(width / wide, density, 2f * width / high)
        val place = Matrix().apply {
            setScale(scale, scale)
            postTranslate(-part.left * page.width * scale, -part.top * page.height * scale)
        }
        blank((wide * scale).toInt(), (high * scale).toInt())
            .also { page.render(it, null, place, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY) }
    }

    private fun blank(width: Int, height: Int): Bitmap =
        Bitmap.createBitmap(width.coerceAtLeast(1), height.coerceAtLeast(1), Bitmap.Config.ARGB_8888)
            .also { it.eraseColor(Color.WHITE) }

    private suspend fun onPage(index: Int, draw: (PdfRenderer.Page) -> Bitmap): Bitmap? = withContext(Dispatchers.IO) {
        lock.withLock {
            if (closed) return@withLock null
            try {
                val pdf = renderer
                    ?: PdfRenderer(ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)).also { renderer = it }
                pdf.openPage(index).use(draw)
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
