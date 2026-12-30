package org.divnova.core.engine

import java.io.File
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.divnova.core.engine.ffi.Course
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.analyzeText
import org.divnova.core.engine.ffi.apiVersion
import org.divnova.core.engine.ffi.engineVersion
import org.divnova.core.engine.ffi.openCourse

/** Only entry point to the Rust engine. Heavy calls leave the calling thread. */
class CourseEngine(private val dispatcher: CoroutineDispatcher = Dispatchers.Default) {

    /** Reads and analyses a file. Throws `CoreException` when it cannot be used. */
    suspend fun open(file: File, language: CourseLanguage? = null): Course =
        withContext(dispatcher) { openCourse(file.absolutePath, language) }

    /** Analyses a text typed by the user. */
    suspend fun analyze(text: String, language: CourseLanguage? = null): Course =
        withContext(dispatcher) { analyzeText(text, language) }

    /** Runs a read on an analysed course away from the UI thread. */
    suspend fun <T> read(course: Course, block: Course.() -> T): T = withContext(dispatcher) { course.block() }

    val version: String get() = engineVersion()

    val interfaceVersion: Int get() = apiVersion().toInt()
}
