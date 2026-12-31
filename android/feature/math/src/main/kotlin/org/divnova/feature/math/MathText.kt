package org.divnova.feature.math

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import org.divnova.core.engine.MathPiece
import org.divnova.core.engine.mathPieces

/** A line of calculation. Fractions are drawn; screen readers get the plain text. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun MathText(line: String, modifier: Modifier = Modifier, style: TextStyle = LocalTextStyle.current) {
    FlowRow(
        modifier = modifier.clearAndSetSemantics { text = AnnotatedString(line) },
        horizontalArrangement = Arrangement.spacedBy(6.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        for (piece in mathPieces(line)) {
            when (piece) {
                is MathPiece.Plain -> Text(piece.text, style = style)
                is MathPiece.Fraction -> Column(
                    Modifier.width(IntrinsicSize.Max),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(piece.top, Modifier.padding(horizontal = 2.dp), style = style)
                    Box(Modifier.fillMaxWidth().height(1.5.dp).background(LocalContentColor.current))
                    Text(piece.bottom, Modifier.padding(horizontal = 2.dp), style = style)
                }
            }
        }
    }
}
