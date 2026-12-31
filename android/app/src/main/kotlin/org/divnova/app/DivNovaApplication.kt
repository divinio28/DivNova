package org.divnova.app

import android.app.Application
import org.divnova.core.data.CourseRepository
import org.divnova.core.data.MathRepository
import org.divnova.core.data.SettingsStore
import org.divnova.core.data.openDatabase
import org.divnova.core.engine.CourseEngine
import org.divnova.core.engine.DiagramEngine
import org.divnova.core.engine.MathEngine

/** Objects that live as long as the app. Small enough not to need an injection framework. */
class AppContainer(application: Application) {
    val engine = CourseEngine()
    val diagrams = DiagramEngine()
    val settings = SettingsStore(application)
    private val database by lazy { openDatabase(application) }
    val courses by lazy { CourseRepository.create(application, database, engine) }
    val math by lazy { MathRepository(database.training(), MathEngine()) }
}

class DivNovaApplication : Application() {
    val container by lazy { AppContainer(this) }
}
