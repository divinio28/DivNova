package org.divnova.feature.course

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import org.divnova.core.design.Message
import org.divnova.core.design.QuoteCard
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.engine.ffi.Quote
import org.divnova.core.engine.ffi.Source

/** Waiting, failure with a retry, or the content. */
@Composable
internal fun <T> LoadContent(state: Load<T>, padding: PaddingValues, retry: () -> Unit, content: @Composable (T) -> Unit) {
    when (state) {
        Load.Pending -> Message(
            stringResource(R.string.course_loading_title),
            stringResource(R.string.course_loading_text),
            Modifier.padding(padding),
            loading = true,
        )
        Load.Failed -> Message(
            stringResource(R.string.error_title),
            stringResource(R.string.error_io),
            Modifier.padding(padding),
        ) { Button(onClick = retry) { Text(stringResource(R.string.retry)) } }
        is Load.Ready -> content(state.value)
    }
}

@Composable
internal fun QuoteItem(quote: Quote, paginated: Boolean, onSource: (Source) -> Unit, title: String? = null) {
    val label = if (paginated) {
        stringResource(R.string.source_page, quote.source.page.toInt())
    } else {
        stringResource(R.string.source_document)
    }
    QuoteCard(
        text = quote.text,
        sourceLabel = label,
        onShowSource = { onSource(quote.source) },
        footer = { Originals(quote) },
    ) {
        if (title != null) SectionTitle(title)
    }
}
