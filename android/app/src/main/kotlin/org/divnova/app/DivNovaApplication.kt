package org.divnova.app

import android.app.Application
import org.divnova.core.data.CourseRepository
import org.divnova.core.data.SettingsStore
import org.divnova.core.engine.CourseEngine
import org.divnova.core.engine.DiagramEngine

/** Objects that live as long as the app. Small enough not to need an injection framework. */
class AppContainer(application: Application) {
    val engine = CourseEngine()
    val diagrams = DiagramEngine()
    val settings = SettingsStore(application)
    val courses by lazy { CourseRepository.create(application, engine) }
}

class DivNovaApplication : Application() {
    val container by lazy { AppContainer(this) }
}
