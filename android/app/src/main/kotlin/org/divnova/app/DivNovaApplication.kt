package org.divnova.app

import android.app.Application
import androidx.room.Room
import org.divnova.core.data.CourseDatabase
import org.divnova.core.data.CourseRepository
import org.divnova.core.data.SettingsStore
import org.divnova.core.engine.CourseEngine

/** Objects that live as long as the app. Small enough not to need an injection framework. */
class AppContainer(application: Application) {
    val engine = CourseEngine()
    val settings = SettingsStore(application)
    val courses by lazy {
        val database = Room.databaseBuilder(application, CourseDatabase::class.java, "divnova.db").build()
        CourseRepository(application, database.courses(), engine)
    }
}

class DivNovaApplication : Application() {
    val container by lazy { AppContainer(this) }
}
