package org.divnova.app

import android.app.Application
import org.divnova.core.data.SettingsStore
import org.divnova.core.data.Storage
import org.divnova.core.engine.CourseEngine
import org.divnova.core.engine.DiagramEngine
import org.divnova.core.engine.MathEngine

/** Objects that live as long as the app. Small enough not to need an injection framework. */
class AppContainer(application: Application) {
    val engine = CourseEngine()
    val settings = SettingsStore(application)
    private val storage by lazy { Storage(application) }
    val courses by lazy { storage.courses(engine) }
    val math by lazy { storage.math(MathEngine()) }
    val diagrams by lazy { storage.diagrams(DiagramEngine()) }
}

class DivNovaApplication : Application() {
    val container by lazy { AppContainer(this) }
}
