package org.divnova.app

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation.NamedNavArgument
import androidx.navigation.NavBackStackEntry
import androidx.navigation.NavGraphBuilder
import androidx.navigation.NavType
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import androidx.navigation.navArgument
import org.divnova.core.data.Area
import org.divnova.core.engine.ffi.ExerciseKind
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.Source
import org.divnova.feature.course.ConceptScreen
import org.divnova.feature.course.CoursePages
import org.divnova.feature.course.CourseScreen
import org.divnova.feature.course.CourseViewModel
import org.divnova.feature.course.LessonScreen
import org.divnova.feature.course.PracticeChoice
import org.divnova.feature.course.PracticeScreen
import org.divnova.feature.course.ReaderScreen
import org.divnova.feature.course.SessionScreen
import org.divnova.feature.course.SessionViewModel
import org.divnova.feature.course.SheetScreen
import org.divnova.feature.course.SheetViewModel
import org.divnova.feature.course.TimeExerciseScreen
import org.divnova.feature.course.TimeViewModel
import org.divnova.feature.diagram.DiagramScreen
import org.divnova.feature.diagram.DiagramViewModel
import org.divnova.feature.library.LibraryScreen
import org.divnova.feature.library.LibraryViewModel
import org.divnova.feature.library.ProgressScreen
import org.divnova.feature.library.ProgressViewModel
import org.divnova.feature.math.MathScreen
import org.divnova.feature.math.MathViewModel
import org.divnova.feature.settings.SettingsScreen
import org.divnova.feature.settings.SettingsViewModel

private fun lessonRoute(id: String, chapter: Int) = "course/$id/lesson/$chapter"

private fun conceptRoute(id: String, index: Int) = "course/$id/concept/$index"

private fun readerRoute(id: String, source: Source? = null) =
    "course/$id/reader" + source?.let { "?page=${it.page}&start=${it.start}&end=${it.end}" }.orEmpty()

private fun practiceRoute(id: String, choice: PracticeChoice) =
    "course/$id/practice?chapter=${choice.chapter ?: -1}&concept=${choice.concept ?: -1}&count=${choice.count}" +
        "&mistakes=${choice.mistakesFirst}&kinds=${choice.kinds.joinToString(",") { it.name }}"

private fun sessionRoute(id: String, mode: SessionMode, chapter: Int?) = "course/$id/session/${mode.name}?chapter=${chapter ?: -1}"

private fun NavBackStackEntry.practiceChoice() = PracticeChoice(
    chapter = int("chapter").takeIf { it >= 0 },
    concept = int("concept").takeIf { it >= 0 },
    kinds = arguments?.getString("kinds").orEmpty().split(',')
        .mapNotNullTo(mutableSetOf()) { name -> ExerciseKind.entries.firstOrNull { it.name == name } },
    count = int("count"),
    mistakesFirst = arguments?.getBoolean("mistakes") ?: false,
)

private fun NavBackStackEntry.courseId() = requireNotNull(arguments?.getString("id"))

private fun NavBackStackEntry.int(name: String) = arguments?.getInt(name) ?: 0

@Composable
fun DivNovaNavigation(container: AppContainer) {
    val navigation = rememberNavController()
    val back: () -> Unit = { navigation.popBackStack() }
    val courseArgument = navArgument("id") { type = NavType.StringType }

    @Composable
    fun courseModel(entry: NavBackStackEntry): CourseViewModel =
        viewModel(entry, factory = viewModelFactory { initializer { CourseViewModel(container.courses, entry.courseId()) } })

    // Its screens can show a formula as printed in the file of the course.
    fun NavGraphBuilder.courseScreen(
        route: String,
        arguments: List<NamedNavArgument>,
        content: @Composable (NavBackStackEntry) -> Unit,
    ) = composable(route, arguments) { entry -> CoursePages(container.courses.file(entry.courseId())) { content(entry) } }

    NavHost(navigation, startDestination = "library") {
        composable("library") {
            LibraryScreen(
                viewModel = viewModel(factory = viewModelFactory { initializer { LibraryViewModel(container.courses) } }),
                onOpenCourse = { navigation.navigate("course/$it") },
                onResume = { id, chapter ->
                    // The course stays underneath, so "back" leads to its plan.
                    navigation.navigate("course/$id")
                    navigation.navigate(lessonRoute(id, chapter))
                },
                onOpenDiagrams = { navigation.navigate("diagrams") },
                onOpenMath = { navigation.navigate("math") },
                onOpenProgress = { navigation.navigate("progress") },
                onOpenSettings = { navigation.navigate("settings") },
            )
        }
        composable("diagrams") {
            DiagramScreen(
                viewModel = viewModel(factory = viewModelFactory { initializer { DiagramViewModel(container.diagrams) } }),
                onBack = back,
            )
        }
        composable("math") {
            MathScreen(
                viewModel = viewModel(factory = viewModelFactory { initializer { MathViewModel(container.math) } }),
                onBack = back,
            )
        }
        composable("progress") {
            ProgressScreen(
                viewModel = viewModel(factory = viewModelFactory { initializer { ProgressViewModel(container.courses, container.math, container.diagrams) } }),
                onBack = back,
                onOpenCourse = { navigation.navigate("course/$it") },
                onOpenTraining = { navigation.navigate(if (it == Area.UML) "diagrams" else "math") },
            )
        }
        composable("settings") {
            SettingsScreen(
                viewModel = viewModel(
                    factory = viewModelFactory { initializer { SettingsViewModel(container.settings, container.engine) } },
                ),
                onBack = back,
            )
        }
        courseScreen("course/{id}", listOf(courseArgument)) { entry ->
            val id = entry.courseId()
            CourseScreen(
                viewModel = courseModel(entry),
                onBack = back,
                onOpenLesson = { navigation.navigate(lessonRoute(id, it)) },
                onOpenConcept = { navigation.navigate(conceptRoute(id, it)) },
                onPractise = { navigation.navigate(practiceRoute(id, it)) },
                onStartSession = { mode, chapter -> navigation.navigate(sessionRoute(id, mode, chapter)) },
                onPractiseTime = { navigation.navigate("course/$id/time") },
                onOpenSheet = { navigation.navigate("course/$id/sheet") },
                onOpenDocument = { navigation.navigate(readerRoute(id)) },
                onOpenSource = { navigation.navigate(readerRoute(id, it)) },
            )
        }
        courseScreen("course/{id}/sheet", listOf(courseArgument)) { entry ->
            val id = entry.courseId()
            SheetScreen(
                viewModel = viewModel(entry, factory = viewModelFactory { initializer { SheetViewModel(container.courses, id) } }),
                onBack = back,
                onOpenSource = { navigation.navigate(readerRoute(id, it)) },
            )
        }
        courseScreen("course/{id}/time", listOf(courseArgument)) { entry ->
            val id = entry.courseId()
            TimeExerciseScreen(
                viewModel = viewModel(entry, factory = viewModelFactory { initializer { TimeViewModel(container.courses, id) } }),
                onBack = back,
                onOpenSource = { navigation.navigate(readerRoute(id, it)) },
            )
        }
        courseScreen(
            "course/{id}/session/{mode}?chapter={chapter}",
            listOf(
                courseArgument,
                navArgument("mode") { type = NavType.StringType },
                navArgument("chapter") { type = NavType.IntType; defaultValue = -1 },
            ),
        ) { entry ->
            val id = entry.courseId()
            val mode = SessionMode.valueOf(requireNotNull(entry.arguments?.getString("mode")))
            val chapter = entry.int("chapter").takeIf { it >= 0 }
            SessionScreen(
                viewModel = viewModel(
                    entry,
                    factory = viewModelFactory { initializer { SessionViewModel(container.courses, id, mode, chapter) } },
                ),
                mode = mode,
                onBack = back,
                onOpenSource = { navigation.navigate(readerRoute(id, it)) },
            )
        }
        courseScreen(
            "course/{id}/lesson/{chapter}",
            listOf(courseArgument, navArgument("chapter") { type = NavType.IntType }),
        ) { entry ->
            val id = entry.courseId()
            LessonScreen(courseModel(entry), entry.int("chapter"), back) { navigation.navigate(readerRoute(id, it)) }
        }
        courseScreen(
            "course/{id}/concept/{index}",
            listOf(courseArgument, navArgument("index") { type = NavType.IntType }),
        ) { entry ->
            val id = entry.courseId()
            ConceptScreen(
                viewModel = courseModel(entry),
                index = entry.int("index"),
                onBack = back,
                onOpenConcept = { navigation.navigate(conceptRoute(id, it)) },
                onPractise = {
                    navigation.navigate(practiceRoute(id, PracticeChoice(concept = entry.int("index"))))
                },
                onOpenSource = { navigation.navigate(readerRoute(id, it)) },
            )
        }
        courseScreen(
            "course/{id}/practice?chapter={chapter}&concept={concept}&count={count}&mistakes={mistakes}&kinds={kinds}",
            listOf(courseArgument) + listOf("chapter" to -1, "concept" to -1, "count" to 10).map { (name, value) ->
                navArgument(name) { type = NavType.IntType; defaultValue = value }
            } + listOf(
                navArgument("mistakes") { type = NavType.BoolType; defaultValue = false },
                navArgument("kinds") { type = NavType.StringType; defaultValue = "" },
            ),
        ) { entry ->
            val id = entry.courseId()
            val choice = remember(entry) { entry.practiceChoice() }
            PracticeScreen(courseModel(entry), choice, back) { navigation.navigate(readerRoute(id, it)) }
        }
        courseScreen(
            "course/{id}/reader?page={page}&start={start}&end={end}",
            listOf(courseArgument) + listOf("page", "start", "end").map { name ->
                navArgument(name) { type = NavType.IntType; defaultValue = 0 }
            },
        ) { entry ->
            val source = entry.int("page").takeIf { it > 0 }
                ?.let { Source(it.toUInt(), entry.int("start").toUInt(), entry.int("end").toUInt()) }
            ReaderScreen(courseModel(entry), source, back)
        }
    }
}
