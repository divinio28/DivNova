package org.divnova.feature.diagram

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculateCentroid
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.geometry.isSpecified
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.dp
import org.divnova.core.design.R
import org.divnova.core.engine.ffi.DiagramAnchor
import org.divnova.core.engine.ffi.DiagramPoint
import org.divnova.core.engine.ffi.DiagramScene
import org.divnova.core.engine.ffi.DiagramTarget
import org.divnova.core.engine.targetAt

/** Position of the drawing in its window, in pixels. The drawing never leaves the window entirely. */
private class Viewport(private val scene: DiagramScene, val window: Size, density: Float) {
    private val whole = minOf(window.width / scene.width, window.height / scene.height)
    private val largest = density * 2.5f

    // Readable first: as wide as the window, but never larger than normal text.
    private val start = minOf(window.width / scene.width, density)

    var scale by mutableFloatStateOf(start)
        private set
    var offset by mutableStateOf(place(Offset.Zero, start))
        private set

    private fun place(wanted: Offset, scale: Float): Offset {
        fun axis(value: Float, room: Float, size: Float) =
            if (size <= room) (room - size) / 2 else value.coerceIn(room - size, 0f)
        return Offset(
            axis(wanted.x, window.width, scene.width * scale),
            axis(wanted.y, window.height, scene.height * scale),
        )
    }

    /** Returns whether something moved: when nothing did, the page may scroll instead. */
    fun move(zoom: Float, pan: Offset, around: Offset): Boolean {
        val before = scale to offset
        val next = (scale * zoom).coerceIn(minOf(whole, start), largest)
        val ratio = next / scale
        offset = place(around - (around - offset) * ratio + pan, next)
        scale = next
        return before != scale to offset
    }

    fun zoom(factor: Float) {
        move(factor, Offset.Zero, Offset(window.width / 2, window.height / 2))
    }

    fun showAll() {
        scale = whole
        offset = place(Offset.Zero, whole)
    }

    fun toScene(position: Offset): Offset = (position - offset) / scale
}

/** A diagram that can be zoomed, moved and touched. [onTouch] is null when touching has no meaning. */
@Composable
fun DiagramView(scene: DiagramScene, classNames: List<String>, selected: DiagramTarget?, onTouch: ((DiagramTarget) -> Unit)?) {
    val description = stringResource(R.string.diagram_description, classNames.joinToString())
    val touch by rememberUpdatedState(onTouch)
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val density = LocalDensity.current
        val width = constraints.maxWidth.toFloat()
        val fit = minOf(width / scene.width, density.density)
        val height = with(density) { minOf((scene.height * fit).toDp(), 440.dp) }
        val viewport = remember(scene, width, density) {
            Viewport(scene, Size(width, with(density) { height.toPx() }), density.density)
        }
        Column {
            OutlinedCard(border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline)) {
                Drawing(
                    scene,
                    viewport,
                    selected,
                    Modifier
                        .fillMaxWidth()
                        .height(height)
                        .testTag("diagram")
                        .semantics { contentDescription = description }
                        .pointerInput(viewport) {
                            awaitEachGesture {
                                awaitFirstDown(requireUnconsumed = false)
                                var travel = Offset.Zero
                                var moving = false
                                do {
                                    val event = awaitPointerEvent()
                                    val pan = event.calculatePan()
                                    travel += pan
                                    val fingers = event.changes.count { it.pressed }
                                    moving = moving || fingers > 1 || travel.getDistance() > viewConfiguration.touchSlop
                                    if (moving && fingers > 0) {
                                        val centre = event.calculateCentroid(useCurrent = false)
                                        val moved = centre.isSpecified && viewport.move(event.calculateZoom(), pan, centre)
                                        if (moved) event.changes.forEach { if (it.positionChanged()) it.consume() }
                                    }
                                } while (event.changes.any { it.pressed })
                            }
                        }
                        .pointerInput(viewport) {
                            detectTapGestures { position ->
                                val at = viewport.toScene(position)
                                val tolerance = 20.dp.toPx() / viewport.scale
                                scene.targetAt(at.x, at.y, tolerance)?.let { touch?.invoke(it) }
                            }
                        },
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                TextButton(onClick = { viewport.zoom(1.4f) }) { Text(stringResource(R.string.diagram_zoom_in)) }
                TextButton(onClick = { viewport.zoom(1 / 1.4f) }) { Text(stringResource(R.string.diagram_zoom_out)) }
                TextButton(onClick = viewport::showAll) { Text(stringResource(R.string.diagram_show_all)) }
            }
        }
    }
}

@Composable
private fun Drawing(scene: DiagramScene, viewport: Viewport, selected: DiagramTarget?, modifier: Modifier) {
    val measurer: TextMeasurer = rememberTextMeasurer(cacheSize = 96)
    val colors = MaterialTheme.colorScheme
    Canvas(modifier.clipToBounds()) {
        val scale = viewport.scale
        val offset = viewport.offset
        fun at(x: Float, y: Float) = Offset(offset.x + x * scale, offset.y + y * scale)
        fun path(points: List<DiagramPoint>, close: Boolean) = Path().apply {
            points.forEachIndexed { i, p ->
                val position = at(p.x, p.y)
                if (i == 0) moveTo(position.x, position.y) else lineTo(position.x, position.y)
            }
            if (close) close()
        }

        // A mistake or a selection is thicker as well as coloured: colour alone is not enough for everyone.
        fun ink(wrong: Boolean, chosen: Boolean): Pair<Color, Float> = when {
            wrong -> colors.error to 3f * scale
            chosen -> colors.primary to 3f * scale
            else -> colors.onSurface to 1.4f * scale
        }

        for (line in scene.lines) {
            val (color, width) = ink(line.wrong, selected == DiagramTarget.Link(line.index))
            val dash = if (line.dashed) PathEffect.dashPathEffect(floatArrayOf(6f * scale, 4f * scale)) else null
            drawPath(path(line.points, false), color, style = Stroke(width, pathEffect = dash))
        }
        for (mark in scene.marks) {
            val (color, width) = ink(mark.wrong, selected == DiagramTarget.Link(mark.index))
            val shape = path(mark.points, mark.closed)
            if (mark.closed) drawPath(shape, if (mark.filled) color else colors.surface, style = Fill)
            drawPath(shape, color, style = Stroke(width))
        }
        for (box in scene.boxes) {
            val (color, width) = ink(box.wrong, selected == DiagramTarget.Class(box.index))
            val size = Size(box.width * scale, box.height * scale)
            drawRect(colors.surfaceVariant, at(box.left, box.top), size)
            drawRect(color, at(box.left, box.top), size, style = Stroke(width))
            for (y in box.separators) drawLine(color, at(box.left, y), at(box.left + box.width, y), scale)
        }
        for (text in scene.texts) {
            val layout = measurer.measure(
                text.text,
                TextStyle(
                    color = if (text.wrong) colors.error else colors.onSurface,
                    // Part of the drawing: it follows the zoom, not the text size of the phone.
                    fontSize = (text.size * scale).toSp(),
                    fontWeight = if (text.bold) FontWeight.Bold else FontWeight.Normal,
                    fontStyle = if (text.italic) FontStyle.Italic else FontStyle.Normal,
                ),
                softWrap = false,
                maxLines = 1,
            )
            val shift = when (text.anchor) {
                DiagramAnchor.START -> 0f
                DiagramAnchor.MIDDLE -> layout.size.width / 2f
                DiagramAnchor.END -> layout.size.width.toFloat()
            }
            drawText(layout, topLeft = at(text.x, text.y) - Offset(shift, layout.firstBaseline))
        }
    }
}
