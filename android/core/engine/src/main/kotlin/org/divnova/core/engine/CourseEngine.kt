package org.divnova.core.engine

import java.io.File
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.Course
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.Opening
import org.divnova.core.engine.ffi.analyzeText
import org.divnova.core.engine.ffi.apiVersion
import org.divnova.core.engine.ffi.engineVersion

/** Only entry point to the Rust engine. Heavy calls leave the calling thread. */
class CourseEngine(private val dispatcher: CoroutineDispatcher = Dispatchers.Default) {

    /**
     * Reads and analyses a file. Throws `CoreException` when it cannot be used. When the calling
     * coroutine is cancelled, the engine stops too instead of finishing for nothing.
     */
    suspend fun open(file: File, language: CourseLanguage? = null): Course = coroutineScope {
        Opening().use { opening ->
            // Runs in the thread that cancels: the one that reads is busy.
            val watcher = launch(Dispatchers.Unconfined, CoroutineStart.UNDISPATCHED) {
                try {
                    awaitCancellation()
                } finally {
                    opening.stop()
                }
            }
            try {
                withContext(dispatcher) { opening.open(file.absolutePath, language) }
            } catch (stopped: CoreException.Cancelled) {
                ensureActive()
                throw stopped
            } finally {
                watcher.cancelAndJoin()
            }
        }
    }

    /** Analyses a text typed by the user. */
    suspend fun analyze(text: String, language: CourseLanguage? = null): Course =
        withContext(dispatcher) { analyzeText(text, language) }

    /** Runs a read on an analysed course away from the UI thread. */
    suspend fun <T> read(course: Course, block: Course.() -> T): T = withContext(dispatcher) { course.block() }

    val version: String get() = engineVersion()

    val interfaceVersion: Int get() = apiVersion().toInt()
}
