package org.divnova.feature.course

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.R
import org.divnova.core.design.SectionTitle
import org.divnova.core.design.Spacing
import org.divnova.core.engine.ffi.Link
import org.divnova.core.engine.ffi.LinkKind
import org.divnova.core.engine.ffi.Quote
import org.divnova.core.engine.ffi.Source

/** Everything the course says about one notion. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ConceptScreen(
    viewModel: CourseViewModel,
    index: Int,
    onBack: () -> Unit,
    onOpenConcept: (Int) -> Unit,
    onPractise: () -> Unit,
    onOpenSource: (Source) -> Unit,
) {
    LaunchedEffect(viewModel, index) { viewModel.loadConcept(index) }
    val state by viewModel.concept.collectAsStateWithLifecycle()
    Scaffold(
        topBar = { DivTopBar((state as? Load.Ready)?.value?.detail?.concept?.label.orEmpty(), onBack) },
    ) { padding ->
        LoadContent(state, padding, { viewModel.loadConcept(index) }) { sheet ->
            val detail = sheet.detail
            LazyColumn(
                modifier = Modifier.padding(padding),
                contentPadding = PaddingValues(Spacing.medium),
                verticalArrangement = Arrangement.spacedBy(Spacing.medium),
            ) {
                quotes(R.string.concept_definitions, detail.definitions, sheet.paginated, onOpenSource)
                quotes(R.string.concept_key, detail.keySentences.take(MAX_SENTENCES), sheet.paginated, onOpenSource)
                quotes(R.string.concept_examples, detail.examples, sheet.paginated, onOpenSource)
                if (detail.links.isNotEmpty()) {
                    item {
                        SectionTitle(stringResource(R.string.concept_links))
                        Text(
                            stringResource(R.string.concept_links_note),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    items(detail.links) { QuoteItem(it.evidence, sheet.paginated, onOpenSource, title = describe(it)) }
                }
                if (sheet.exercises > 0) {
                    item { Button(onClick = onPractise) { Text(stringResource(R.string.concept_practise)) } }
                }
                if (detail.related.isNotEmpty()) {
                    item {
                        SectionTitle(stringResource(R.string.concept_related))
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(Spacing.small)) {
                            detail.related.take(MAX_RELATED).forEach { other ->
                                AssistChip(onClick = { onOpenConcept(other.index.toInt()) }, label = { Text(other.label) })
                            }
                        }
                    }
                }
            }
        }
    }
}

private fun LazyListScope.quotes(title: Int, quotes: List<Quote>, paginated: Boolean, onOpenSource: (Source) -> Unit) {
    if (quotes.isEmpty()) return
    item { SectionTitle(stringResource(title)) }
    items(quotes) { QuoteItem(it, paginated, onOpenSource) }
}

@Composable
internal fun describe(link: Link): String {
    val pattern = when (link.kind) {
        LinkKind.IS_A -> R.string.link_is_a
        LinkKind.CONTAINS -> R.string.link_contains
        LinkKind.PRODUCES -> R.string.link_produces
        LinkKind.CAUSES -> R.string.link_causes
        LinkKind.USES -> R.string.link_uses
        LinkKind.REQUIRES -> R.string.link_requires
    }
    return stringResource(pattern, link.fromLabel, link.toLabel)
}

private const val MAX_SENTENCES = 6
private const val MAX_RELATED = 10
