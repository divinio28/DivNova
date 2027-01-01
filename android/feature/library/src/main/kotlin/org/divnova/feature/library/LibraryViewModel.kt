package org.divnova.feature.library

import android.net.Uri
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import java.io.IOException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import org.divnova.core.data.CourseEntity
import org.divnova.core.data.CourseRepository
import org.divnova.core.engine.ffi.CoreException

sealed interface ImportState {
    data object Idle : ImportState
    data object Running : ImportState
    data class Failed(val cause: CoreException) : ImportState
    data class Done(val courseId: String) : ImportState
}

class LibraryViewModel(private val repository: CourseRepository) : ViewModel() {
    /** Null until the first read of the database. */
    val courses: StateFlow<List<CourseEntity>?> =
        repository.courses.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), null)

    init {
        // Once after each start: an import may have been interrupted.
        viewModelScope.launch { runCatching { repository.recover() }.onFailure { if (it is CancellationException) throw it } }
    }

    private val _importState = MutableStateFlow<ImportState>(ImportState.Idle)
    val importState: StateFlow<ImportState> = _importState.asStateFlow()

    private var running: Job? = null

    fun import(uri: Uri) {
        if (_importState.value == ImportState.Running) return
        _importState.value = ImportState.Running
        running = viewModelScope.launch {
            _importState.value = try {
                ImportState.Done(repository.import(uri).id)
            } catch (stopped: CancellationException) {
                // Nothing is left of the import: the library is shown again.
                _importState.value = ImportState.Idle
                throw stopped
            } catch (failure: CoreException) {
                ImportState.Failed(failure)
            } catch (failure: IOException) {
                ImportState.Failed(CoreException.Io(failure.message.orEmpty()))
            } catch (failure: SecurityException) {
                ImportState.Failed(CoreException.Io(failure.message.orEmpty()))
            }
        }
    }

    /** Stops the import that is running. Its copy of the document is removed. */
    fun stopImport() {
        running?.cancel()
    }

    fun acknowledgeImport() {
        _importState.value = ImportState.Idle
    }

    fun rename(id: String, title: String) {
        viewModelScope.launch { repository.rename(id, title) }
    }

    fun chooseSubject(id: String, subject: String?) {
        viewModelScope.launch { repository.chooseSubject(id, subject) }
    }

    fun delete(id: String) {
        viewModelScope.launch { repository.delete(id) }
    }
}
