package org.divnova.feature.library

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import org.divnova.core.data.CourseEntity
import org.divnova.core.design.DivTopBar
import org.divnova.core.design.IconAction
import org.divnova.core.design.Message
import org.divnova.core.design.R
import org.divnova.core.design.Spacing
import org.divnova.core.design.SubjectChoice
import org.divnova.core.engine.ffi.CoreException

private val acceptedTypes = arrayOf("application/pdf", "text/*")

/** Home screen: the courses of the user, most recent first. */
@Composable
fun LibraryScreen(
    viewModel: LibraryViewModel,
    onOpenCourse: (String) -> Unit,
    onResume: (courseId: String, chapter: Int) -> Unit,
    onOpenDiagrams: () -> Unit,
    onOpenMath: () -> Unit,
    onOpenProgress: () -> Unit,
    onOpenSettings: () -> Unit,
) {
    val courses by viewModel.courses.collectAsStateWithLifecycle()
    val importState by viewModel.importState.collectAsStateWithLifecycle()
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) viewModel.import(uri)
    }
    var toDelete by remember { mutableStateOf<CourseEntity?>(null) }
    var toRename by remember { mutableStateOf<CourseEntity?>(null) }
    val running = importState == ImportState.Running

    LaunchedEffect(importState) {
        (importState as? ImportState.Done)?.let {
            viewModel.acknowledgeImport()
            onOpenCourse(it.courseId)
        }
    }

    Scaffold(
        topBar = {
            DivTopBar(stringResource(R.string.library_title)) {
                IconAction(R.drawable.ic_settings, stringResource(R.string.settings_title), onOpenSettings)
            }
        },
        floatingActionButton = {
            if (!running && !courses.isNullOrEmpty()) {
                ExtendedFloatingActionButton(
                    onClick = { picker.launch(acceptedTypes) },
                    icon = { Icon(painterResource(R.drawable.ic_add), contentDescription = null) },
                    text = { Text(stringResource(R.string.library_import)) },
                )
            }
        },
    ) { padding ->
        val list = courses
        when {
            running -> Message(
                stringResource(R.string.library_importing_title),
                stringResource(R.string.library_importing_text),
                Modifier.padding(padding),
                loading = true,
            ) {
                TextButton(onClick = viewModel::stopImport) { Text(stringResource(R.string.cancel)) }
            }
            list == null -> Unit
            list.isEmpty() -> Message(
                stringResource(R.string.library_empty_title),
                stringResource(R.string.library_empty_text),
                Modifier.padding(padding),
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Button(onClick = { picker.launch(acceptedTypes) }) { Text(stringResource(R.string.library_import)) }
                    TextButton(onClick = onOpenMath) { Text(stringResource(R.string.math_open)) }
                    TextButton(onClick = onOpenDiagrams) { Text(stringResource(R.string.diagram_open)) }
                    // Calculation and diagrams are followed even without a course.
                    TextButton(onClick = onOpenProgress) { Text(stringResource(R.string.progress_title)) }
                }
            }
            else -> LazyColumn(
                modifier = Modifier.padding(padding),
                // Room for the floating button under the last course.
                contentPadding = PaddingValues(
                    start = Spacing.medium, top = Spacing.medium, end = Spacing.medium, bottom = 96.dp,
                ),
                verticalArrangement = Arrangement.spacedBy(Spacing.medium),
            ) {
                item(key = "progress") {
                    Button(onClick = onOpenProgress, modifier = Modifier.fillMaxWidth()) {
                        Text(stringResource(R.string.progress_title))
                    }
                }
                item(key = "math") {
                    OutlinedButton(onClick = onOpenMath, modifier = Modifier.fillMaxWidth()) {
                        Text(stringResource(R.string.math_open))
                    }
                }
                item(key = "diagrams") {
                    OutlinedButton(onClick = onOpenDiagrams, modifier = Modifier.fillMaxWidth()) {
                        Text(stringResource(R.string.diagram_open))
                    }
                }
                items(list, key = { it.id }) { course ->
                    CourseCard(
                        course = course,
                        onOpen = { onOpenCourse(course.id) },
                        onResume = course.lastChapter?.let { { onResume(course.id, it) } },
                        onChooseSubject = { viewModel.chooseSubject(course.id, it) },
                        onRename = { toRename = course },
                        onDelete = { toDelete = course },
                    )
                }
            }
        }
    }

    (importState as? ImportState.Failed)?.let { failed ->
        AlertDialog(
            onDismissRequest = viewModel::acknowledgeImport,
            title = { Text(stringResource(R.string.error_title)) },
            text = { Text(explain(failed.cause)) },
            confirmButton = {
                TextButton(onClick = viewModel::acknowledgeImport) { Text(stringResource(R.string.close)) }
            },
        )
    }
    toRename?.let { course ->
        RenameDialog(
            title = course.title,
            onRename = { viewModel.rename(course.id, it); toRename = null },
            onDismiss = { toRename = null },
        )
    }
    toDelete?.let { course ->
        AlertDialog(
            onDismissRequest = { toDelete = null },
            title = { Text(stringResource(R.string.library_delete_title)) },
            text = { Text(stringResource(R.string.library_delete_text)) },
            confirmButton = {
                TextButton(onClick = { viewModel.delete(course.id); toDelete = null }) {
                    Text(stringResource(R.string.library_delete_confirm))
                }
            },
            dismissButton = { TextButton(onClick = { toDelete = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }
}

@Composable
private fun RenameDialog(title: String, onRename: (String) -> Unit, onDismiss: () -> Unit) {
    var text by rememberSaveable { mutableStateOf(title) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.library_rename_title)) },
        text = {
            OutlinedTextField(
                value = text,
                onValueChange = { text = it },
                label = { Text(stringResource(R.string.library_rename_label)) },
                singleLine = true,
            )
        },
        confirmButton = {
            TextButton(onClick = { onRename(text) }, enabled = text.isNotBlank()) {
                Text(stringResource(R.string.library_rename_confirm))
            }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.cancel)) } },
    )
}

@Composable
private fun CourseCard(
    course: CourseEntity,
    onOpen: () -> Unit,
    onResume: (() -> Unit)?,
    onChooseSubject: (String?) -> Unit,
    onRename: () -> Unit,
    onDelete: () -> Unit,
) {
    Card(Modifier.fillMaxWidth().clickable(onClick = onOpen)) {
        Row(Modifier.padding(Spacing.medium), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(
                    course.title,
                    style = MaterialTheme.typography.titleMedium,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
                if (course.paginated) {
                    Text(
                        pluralStringResource(R.plurals.library_pages, course.pageCount, course.pageCount),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                if (course.subjectLevel != null) {
                    SubjectChoice(
                        subject = course.subject,
                        chosen = course.chosenSubject != null,
                        sure = course.subjectLevel == 2,
                        suggestions = course.suggestions,
                        words = course.subjectWords.orEmpty().lines().filter { it.isNotEmpty() },
                        onChoose = onChooseSubject,
                    )
                }
                if (onResume != null) {
                    TextButton(onClick = onResume, contentPadding = PaddingValues(0.dp)) {
                        Text(stringResource(R.string.library_resume))
                    }
                }
            }
            IconAction(R.drawable.ic_edit, stringResource(R.string.library_rename, course.title), onRename)
            IconAction(R.drawable.ic_delete, stringResource(R.string.library_delete, course.title), onDelete)
        }
    }
}

/** What went wrong and what the user can do, without technical detail. */
@Composable
private fun explain(cause: CoreException): String = when (cause) {
    is CoreException.TooLarge -> stringResource(R.string.error_too_large, (cause.limit / (1024uL * 1024uL)).toInt())
    is CoreException.TooComplex -> stringResource(R.string.error_too_complex)
    is CoreException.UnsupportedFormat -> stringResource(R.string.error_unsupported)
    is CoreException.Malformed -> stringResource(R.string.error_malformed)
    is CoreException.PasswordProtected -> stringResource(R.string.error_password)
    is CoreException.NoText -> stringResource(R.string.error_no_text)
    is CoreException.Io -> stringResource(R.string.error_io)
    // A stopped import shows the library again, without any message.
    is CoreException.Internal, is CoreException.Cancelled -> stringResource(R.string.error_internal)
}
