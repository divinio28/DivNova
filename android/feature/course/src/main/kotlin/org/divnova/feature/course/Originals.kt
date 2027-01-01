package org.divnova.feature.course

import android.graphics.Bitmap
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import java.io.File
import org.divnova.core.design.R
import org.divnova.core.design.Spacing
import org.divnova.core.engine.ffi.Quote
import org.divnova.core.engine.ffi.Region

private val LocalPages = staticCompositionLocalOf<PdfPages?> { null }

/** Lets the screens of a course show parts of its file. The file is opened only when one is needed. */
@Composable
fun CoursePages(file: File, content: @Composable () -> Unit) {
    val pages = remember(file) { PdfPages(file) }
    DisposableEffect(pages) { onDispose { pages.close() } }
    CompositionLocalProvider(LocalPages provides pages, content = content)
}

/** The formula as printed in the course, under a text that may not say the same. */
@Composable
internal fun Originals(quote: Quote) {
    if (quote.originals.isEmpty()) return
    Column(Modifier.fillMaxWidth().padding(top = Spacing.small)) {
        Text(
            stringResource(R.string.formula_to_check),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.tertiary,
        )
        quote.originals.forEach { Original(quote.source.page.toInt(), it) }
    }
}

@Composable
private fun Original(page: Int, part: Region) {
    val pages = LocalPages.current ?: return
    val density = LocalDensity.current.density * READABLE
    BoxWithConstraints(Modifier.fillMaxWidth().padding(vertical = Spacing.small).heightIn(min = 24.dp)) {
        val width = constraints.maxWidth.coerceIn(1, 1600)
        val image by produceState<Bitmap?>(null, pages, page, part, width) {
            value = pages.draw(page - 1, part, width, density)
        }
        image?.let {
            Image(
                bitmap = remember(it) { it.asImageBitmap() },
                contentDescription = stringResource(R.string.formula_original, page),
                contentScale = ContentScale.FillWidth,
                modifier = Modifier.fillMaxWidth().testTag("original"),
            )
        }
    }
}

// A little larger than on paper.
private const val READABLE = 1.5f
