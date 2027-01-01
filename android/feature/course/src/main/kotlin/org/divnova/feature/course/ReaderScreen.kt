package org.divnova.feature.course

import android.graphics.Bitmap
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextAlign
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.IconAction
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.Spacing
import org.divnova.core.engine.ffi.ReadingIssue
import org.divnova.core.engine.ffi.Region
import org.divnova.core.engine.ffi.Source

// Marks a white page like a highlighter, whatever the theme.
private val Highlighter = Color(0xFFFFE082)

/** The document itself, with the quoted passage marked when there is one. */
@Composable
fun ReaderScreen(viewModel: CourseViewModel, source: Source?, onBack: () -> Unit) {
    LaunchedEffect(viewModel) { viewModel.loadReader() }
    val state by viewModel.reader.collectAsStateWithLifecycle()
    val ready = (state as? Load.Ready)?.value
    var page by rememberSaveable { mutableIntStateOf(source?.page?.toInt() ?: 1) }
    var asText by rememberSaveable { mutableStateOf(false) }
    val text = asText || ready?.isPdf == false
    Scaffold(
        topBar = {
            DivTopBar(ready?.let { stringResource(R.string.reader_page, page, it.pageCount) }.orEmpty(), onBack) {
                if (ready?.isPdf == true) {
                    IconAction(
                        if (asText) R.drawable.ic_document else R.drawable.ic_text,
                        stringResource(if (asText) R.string.reader_show_image else R.string.reader_show_text),
                        { asText = !asText },
                    )
                }
            }
        },
        bottomBar = {
            if (ready != null && ready.pageCount > 1) {
                Row(Modifier.fillMaxWidth().navigationBarsPadding(), verticalAlignment = Alignment.CenterVertically) {
                    IconAction(R.drawable.ic_previous, stringResource(R.string.reader_previous), { page-- }, page > 1)
                    Text("$page / ${ready.pageCount}", Modifier.weight(1f), textAlign = TextAlign.Center)
                    IconAction(R.drawable.ic_next, stringResource(R.string.reader_next), { page++ }, page < ready.pageCount)
                }
            }
        },
    ) { padding ->
        LoadContent(state, padding, viewModel::loadReader) { reader ->
            val quoted = source?.takeIf { it.page.toInt() == page }
            Column(Modifier.padding(padding).fillMaxSize().verticalScroll(rememberScrollState())) {
                val issues = remember(reader, page) { reader.course.page(page.toUInt())?.issues.orEmpty() }
                issues.forEach { IssueNote(it) }
                if (text) {
                    val doubtful = remember(reader, page) { reader.course.page(page.toUInt())?.doubtful == true }
                    if (doubtful) Note(stringResource(R.string.formulas_to_check))
                    PageText(remember(reader, page) { reader.course.pageText(page.toUInt()).orEmpty() }, quoted)
                } else {
                    val regions = remember(reader, page) { quoted?.let(reader.course::regions).orEmpty() }
                    PageImage(reader, page, regions)
                }
            }
        }
    }
}

@Composable
private fun PageImage(reader: ReaderSource, page: Int, regions: List<Region>) {
    val pages = remember(reader.file) { PdfPages(reader.file) }
    DisposableEffect(pages) { onDispose { pages.close() } }
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        // Sharp enough to read, bounded for phones with little memory.
        val width = constraints.maxWidth.coerceIn(1, 1600)
        val image by produceState<Load<Bitmap>>(Load.Pending, pages, page, width) {
            value = Load.Pending
            value = pages.draw(page - 1, width)?.let { Load.Ready(it) } ?: Load.Failed
        }
        when (val current = image) {
            Load.Pending -> Message(
                stringResource(R.string.course_loading_title),
                stringResource(R.string.course_loading_text),
                loading = true,
            )
            Load.Failed -> Message(stringResource(R.string.error_title), stringResource(R.string.reader_unavailable))
            is Load.Ready -> Box {
                Image(
                    bitmap = remember(current) { current.value.asImageBitmap() },
                    contentDescription = stringResource(R.string.reader_page_image, page),
                    contentScale = ContentScale.FillWidth,
                    modifier = Modifier.fillMaxWidth().drawWithContent {
                        drawContent()
                        regions.forEach { r ->
                            drawRect(
                                Highlighter,
                                topLeft = Offset(r.left * size.width, r.top * size.height),
                                size = Size((r.right - r.left) * size.width, (r.bottom - r.top) * size.height),
                                blendMode = BlendMode.Multiply,
                            )
                        }
                    },
                )
            }
        }
    }
}

@Composable
private fun PageText(text: String, quoted: Source?) {
    val content = remember(text, quoted) {
        buildAnnotatedString {
            append(text)
            val start = quoted?.start?.toInt() ?: 0
            val end = quoted?.end?.toInt() ?: 0
            if (start < end && end <= text.length) {
                addStyle(SpanStyle(background = Highlighter, color = Color.Black), start, end)
            }
        }
    }
    SelectionContainer { Text(content, Modifier.padding(Spacing.medium), style = MaterialTheme.typography.bodyLarge) }
}

@Composable
private fun IssueNote(issue: ReadingIssue) {
    val text = when (issue) {
        is ReadingIssue.LikelyScanned -> R.string.issue_scanned
        is ReadingIssue.NoText -> R.string.issue_no_text
        is ReadingIssue.MultiColumn -> R.string.issue_columns
        is ReadingIssue.ImagesNotAnalyzed -> R.string.issue_images
        is ReadingIssue.RotatedTextSkipped -> R.string.issue_rotated
        is ReadingIssue.ExtractionFailed -> R.string.issue_failed
    }
    Note(stringResource(text))
}

@Composable
private fun Note(text: String) {
    Text(
        text,
        modifier = Modifier.padding(horizontal = Spacing.medium, vertical = Spacing.small),
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.tertiary,
    )
}
