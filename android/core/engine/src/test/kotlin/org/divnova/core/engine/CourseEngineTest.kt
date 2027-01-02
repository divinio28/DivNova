package org.divnova.core.engine

import java.io.ByteArrayOutputStream
import java.io.File
import java.util.zip.DeflaterOutputStream
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertFailsWith
import kotlin.test.assertNotNull
import kotlin.test.assertTrue
import kotlin.time.Duration.Companion.seconds
import kotlin.time.measureTime
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.divnova.core.engine.ffi.BlockType
import org.divnova.core.engine.ffi.CoreException
import org.divnova.core.engine.ffi.CourseLanguage
import org.divnova.core.engine.ffi.ExerciseContent
import org.divnova.core.engine.ffi.ExerciseKind
import org.divnova.core.engine.ffi.LessonStep
import org.divnova.core.engine.ffi.LinkKind
import org.divnova.core.engine.ffi.PracticeRequest
import org.divnova.core.engine.ffi.WordCoverage
import org.divnova.core.engine.ffi.subjects
import org.divnova.core.engine.ffi.AttemptRecord
import org.divnova.core.engine.ffi.MasteryLevel
import org.divnova.core.engine.ffi.SessionMode
import org.divnova.core.engine.ffi.SessionStep
import org.divnova.core.engine.ffi.StepReason
import org.divnova.core.engine.ffi.overallLevel
import org.divnova.core.engine.ffi.analyzeText
import org.divnova.core.engine.ffi.SheetCheck
import org.divnova.core.engine.ffi.remember
import org.divnova.core.engine.ffi.sameNumber

/** Runs the real Rust library through the generated bindings, without any double. */
class CourseEngineTest {
    private val engine = CourseEngine()

    private fun fixture(name: String): File =
        generateSequence(File("").absoluteFile) { it.parentFile }
            .map { File(it, "rust/document-parser/tests/fixtures/$name") }
            .first { it.exists() }

    @Test
    fun `marks a written term and names what was missed`() = runBlocking {
        for ((name, article) in listOf("digestion_fr.txt" to "la ", "markets_en.txt" to "the ")) {
            engine.open(fixture(name)).use { course ->
                val all = ExerciseKind.entries.flatMap { kind ->
                    course.practice(PracticeRequest(null, null, listOf(kind), 50u, emptyList(), emptyList(), 1u)).exercises
                }
                val recall = all.first { it.kind == ExerciseKind.RECALL }
                val term = (recall.content as ExerciseContent.Recall).answer.label
                assertTrue(recall.grade(Response.Written(article + term.uppercase())).correct, term)
                val wrong = recall.grade(Response.Written("licorne"))
                assertEquals(recall.notions, wrong.missed)
                assertFalse(recall.isComplete(Response.Written(" ")))

                val pairs = all.first { it.kind == ExerciseKind.MATCHING }
                val answers = (pairs.content as ExerciseContent.Matching).answers.map { it.toInt() }
                val swapped = answers.indices.associateWith { answers[if (it == 0) 1 else if (it == 1) 0 else it] }
                val verdict = pairs.grade(Response.Pairs(swapped))
                assertEquals(pairs.notions.take(2), verdict.missed, "only the two swapped notions are weak")
            }
        }
    }

    @Test
    fun `a doubtful formula comes with its picture and is never asked about`() = runBlocking {
        for ((name, risky, plain) in listOf(
            Triple("formules_fr.pdf", "vitesse moyenne", "trajectoire"),
            Triple("formulas_en.pdf", "arithmetic mean", "A sample"),
        )) {
            engine.open(fixture(name)).use { course ->
                val quotes = course.chapters().flatMap { course.chapterSentences(it.index) }
                val doubtful = quotes.first { risky in it.text }.originals.single()
                assertTrue(doubtful.left < doubtful.right && doubtful.top < doubtful.bottom && doubtful.bottom <= 1f)
                assertTrue(quotes.first { plain in it.text }.originals.isEmpty())
                assertTrue(course.page(1u)!!.doubtful)
                // The lesson that the learner opens holds the formula and its picture.
                val shown = course.lesson(0u, 1u).flatMap { step ->
                    when (step) {
                        is LessonStep.Notion -> listOfNotNull(step.lesson.definition) + step.lesson.facts
                        is LessonStep.Reading -> step.quotes
                        else -> emptyList()
                    }
                }
                assertTrue(shown.any { it.originals.isNotEmpty() })
                val exercises = ExerciseKind.entries.flatMap { kind ->
                    course.practice(PracticeRequest(null, null, listOf(kind), 50u, emptyList(), emptyList(), 1u)).exercises
                }
                assertTrue(exercises.isNotEmpty())
                exercises.flatMap { it.proof }.forEach { assertTrue(it.full.originals.isEmpty(), it.full.text) }
            }
        }
    }

    @Test
    fun `a diagnostic then a session follow the answers in both languages`() = runBlocking {
        for (name in listOf("digestion_fr.txt", "markets_en.txt")) {
            engine.open(fixture(name)).use { course ->
                val records = mutableListOf<AttemptRecord>()
                fun play(mode: SessionMode, now: Long): List<SessionStep> {
                    val steps = mutableListOf<SessionStep>()
                    while (true) {
                        val step = course.nextStep(mode, null, records, steps.size.toUInt(), now, 1u) ?: return steps
                        steps += step
                        val right = steps.size % 2 == 0
                        records += AttemptRecord(
                            step.exercise.id, step.exercise.notions, if (right) emptyList() else step.exercise.notions,
                            step.exercise.kind, step.exercise.difficulty, mode == SessionMode.DIAGNOSTIC, now,
                        )
                    }
                }
                assertEquals(MasteryLevel.NOT_STARTED, course.progress(emptyList(), 0).level)
                val first = play(SessionMode.DIAGNOSTIC, 1_000)
                assertTrue(first.size in 5..12 && first.all { it.before == null })
                val state = course.progress(records, 1_000)
                assertTrue(state.notions.any { it.weak } && state.notions.any { it.level >= MasteryLevel.BASICS })
                assertEquals(state.notions.size, state.counts.sumOf { it.toInt() })
                val next = play(SessionMode.ADAPTIVE, 1_000 + 86_400_000L)
                assertEquals(StepReason.MISTAKE, next.first().reason)
                // Every exercise points to its place in the document.
                next.flatMap { it.exercise.proof }.forEach { assertTrue(it.full.source.page >= 1u) }
            }
        }
        assertEquals(MasteryLevel.ADVANCED, overallLevel(listOf(0u, 0u, 1u, 0u, 9u, 0u)))
    }

    @Test
    fun `recognises the subject in both languages and doubts`() = runBlocking {
        val texts = File(fixture("cours_latex.pdf").parentFile, "../../../divcore/tests/subjects")
        for ((name, expected) in listOf(
            "accounting_fr_1" to "accounting", "technology_en_1" to "technology", "none_fr_1" to null, "none_en_1" to null,
        )) {
            engine.analyze(File(texts, "$name.txt").readText()).use { course ->
                val guess = course.subject("")
                assertEquals(expected, guess.subject, name)
                assertTrue(guess.suggestions.size <= 3 && guess.words.size <= 6)
            }
        }
        assertEquals(15, subjects().size)
    }

    @Test
    fun `reads a PDF and cites its pages`() = runBlocking {
        engine.open(fixture("cours_latex.pdf")).use { course ->
            assertEquals(2u, course.info().pageCount)
            assertEquals(CourseLanguage.FRENCH, course.info().language)
            val term = course.definitions().single { it.term == "respiration cellulaire" }
            assertEquals(2u, term.termSource.page)
            // Offsets are directly usable on Kotlin strings.
            val page = assertNotNull(course.pageText(2u))
            assertEquals(term.term, page.substring(term.termSource.start.toInt(), term.termSource.end.toInt()))
            assertTrue(course.regions(term.sentence.source).all { it.left < it.right && it.bottom <= 1f })
            assertTrue(assertNotNull(course.page(1u)).blocks.any { it.kind is BlockType.FormulaCandidate })
        }
    }

    @Test
    fun `offsets survive characters outside the basic plane`() = runBlocking {
        engine.analyze("😀 On note 𝑥 ici. La cellule est l'unité du vivant.").use { course ->
            val source = course.definitions().single().termSource
            assertEquals("cellule", course.pageText(1u)!!.substring(source.start.toInt(), source.end.toInt()))
        }
    }

    @Test
    fun `concept sheets carry links and their evidence`() = runBlocking {
        engine.open(fixture("cours_latex.pdf")).use { course ->
            val item = course.concepts(50u).first { it.label == "photosynthèse" }
            val sheet = assertNotNull(course.concept(item.index))
            val link = sheet.links.first { it.kind == LinkKind.REQUIRES }
            assertEquals("chlorophylle", link.toLabel)
            assertEquals("La photosynthèse nécessite la chlorophylle.", link.evidence.text)
        }
    }

    @Test
    fun `questions are answered with passages or with nothing`() = runBlocking {
        engine.open(fixture("two_columns_en.pdf")).use { course ->
            val answer = course.ask("What is pressure?", 3u)
            assertEquals(WordCoverage.FULL, answer.coverage)
            assertEquals("Pressure is the force applied on each unit of area.", answer.passages.first().text)
            assertEquals(WordCoverage.NONE, course.ask("mitochondria", 3u).coverage)
        }
    }

    @Test
    fun `a lesson explains, reads the whole chapter and checks`() = runBlocking {
        engine.open(fixture("cours_histoire.pdf")).use { course ->
            val relief = course.chapters().single { it.title == "1.1 Le relief" }
            val steps = course.lesson(relief.index, 1uL)
            assertTrue(steps.first() is LessonStep.Overview)
            val notions = steps.filterIsInstance<LessonStep.Notion>().map { it.lesson }
            val plain = notions.single { it.concept.label == "plaine" }
            assertEquals("une étendue plate", plain.parts?.category)
            assertEquals(listOf("altitude"), plain.needs.map { it.label })
            assertEquals(2u, assertNotNull(plain.check).proof.single().full.source.page)
            val read = steps.filterIsInstance<LessonStep.Reading>().flatMap { it.quotes }
            assertEquals(course.chapterSentences(relief.index), read)
            assertTrue(assertNotNull(steps.last() as? LessonStep.Recap).questions.isNotEmpty())
        }
    }

    @Test
    fun `right answers are accepted and wrong ones refused`() = runBlocking {
        engine.open(fixture("cours_histoire.pdf")).use { course ->
            val set = course.practice(request(count = 100u))
            assertEquals(ExerciseKind.entries.size, set.exercises.map { it.content::class }.toSet().size)
            for (exercise in set.exercises) {
                val (right, wrong) = when (val c = exercise.content) {
                    is ExerciseContent.Choice ->
                        Response.Option(c.correct.toInt()) to Response.Option((c.correct.toInt() + 1) % c.options.size)
                    is ExerciseContent.TrueFalse -> Response.Truth(c.truth) to Response.Truth(!c.truth)
                    is ExerciseContent.FillBlanks -> answers(c.answers)
                    is ExerciseContent.Matching -> answers(c.answers)
                    is ExerciseContent.Recall -> Response.Written(c.answer.label) to Response.Written("licorne")
                }
                assertTrue(exercise.isComplete(right) && exercise.grade(right).correct)
                assertTrue(!exercise.grade(wrong).correct)
                assertTrue(!exercise.isComplete(null))
                // Every correction can be opened at its page.
                for (clue in exercise.proof) {
                    val source = clue.full.source
                    val page = assertNotNull(course.pageText(source.page))
                    val written = page.substring(source.start.toInt(), source.end.toInt()).replace(Regex("\\s+"), " ")
                    assertEquals(clue.full.text, written)
                }
            }
        }
    }

    private fun answers(right: List<UInt>): Pair<Response, Response> {
        val chosen = right.withIndex().associate { it.index to it.value.toInt() }
        return Response.Pairs(chosen) to Response.Pairs(chosen + mapOf(0 to chosen.getValue(1), 1 to chosen.getValue(0)))
    }

    private fun request(count: UInt, kinds: List<ExerciseKind> = emptyList(), weak: List<String> = emptyList()) =
        PracticeRequest(null, null, kinds, count, weak, emptyList(), 1uL)

    @Test
    fun `a set of problems has a full plan and no invented question`() = runBlocking {
        engine.open(fixture("sujets_examen.pdf")).use { course ->
            assertEquals(15, course.chapters().count { it.title.orEmpty().startsWith("PROBLEME") })
            assertEquals(0u, course.practice(request(count = 10u)).available)
        }
    }

    @Test
    fun `practice follows the wishes and the mistakes of the learner`() = runBlocking {
        engine.open(fixture("cours_histoire.pdf")).use { course ->
            val matching = course.practice(request(count = 5u, kinds = listOf(ExerciseKind.MATCHING)))
            assertTrue(matching.exercises.isNotEmpty())
            assertTrue(matching.exercises.all { it.content is ExerciseContent.Matching })
            val weak = course.practice(request(count = 1u, weak = listOf("barrage")))
            assertTrue("barrage" in weak.exercises.single().notions)
        }
    }

    @Test
    fun `file names become readable titles`() {
        assertEquals("Sujet Cepe Et Correction", titleFromFileName("731536286-Sujet-Cepe-Et-Correction.pdf"))
        assertEquals("NextIdea - Formation 01 - Cours complet", titleFromFileName("NextIdea - Formation 01 - Cours complet.pdf"))
        assertEquals("2024 maths 6e", titleFromFileName("2024_maths_6e.pdf"))
        assertEquals(null, titleFromFileName(".pdf"))
        assertEquals("Mon cours", cleanTitle("  Mon \n cours "))
        assertEquals(null, cleanTitle("   "))
    }

    @Test
    fun `failures are typed`() = runBlocking<Unit> {
        val broken = File.createTempFile("broken", ".pdf").apply { writeText("%PDF-1.7 broken"); deleteOnExit() }
        assertFailsWith<CoreException.Malformed> { engine.open(broken) }
        assertFailsWith<CoreException.NoText> { engine.analyze("   ") }
        assertFailsWith<CoreException.Io> { engine.open(File("/nowhere.pdf")) }
    }

    /** A few kilobytes that become a hundred megabytes once decompressed. */
    private fun bomb(): File {
        val packed = ByteArrayOutputStream()
        val piece = "q 1 0 0 1 0 0 cm Q ".repeat(1000).toByteArray()
        DeflaterOutputStream(packed).use { out -> repeat(5263) { out.write(piece) } }
        val file = ByteArrayOutputStream()
        val places = mutableListOf<Int>()
        fun write(text: String) = file.write(text.toByteArray())
        fun add(start: String, data: ByteArray = ByteArray(0), end: String = "") {
            places += file.size()
            write("${places.size} 0 obj\n$start")
            file.write(data)
            write("$end\nendobj\n")
        }
        write("%PDF-1.5\n")
        add("<</Type/Catalog/Pages 2 0 R>>")
        add("<</Type/Pages/Kids[3 0 R]/Count 1>>")
        add("<</Type/Page/Parent 2 0 R/MediaBox[0 0 600 800]/Resources<<>>/Contents 4 0 R>>")
        add("<</Filter/FlateDecode/Length ${packed.size()}>>stream\n", packed.toByteArray(), "\nendstream")
        val table = file.size()
        write("xref\n0 5\n0000000000 65535 f \n" + places.joinToString("") { "%010d 00000 n \n".format(it) })
        write("trailer<</Size 5/Root 1 0 R>>\nstartxref\n$table\n%%EOF")
        return File.createTempFile("bomb", ".pdf").apply { writeBytes(file.toByteArray()); deleteOnExit() }
    }

    @Test
    fun `a file made to fill the memory is refused`() = runBlocking<Unit> {
        val file = bomb()
        assertTrue(file.length() < 400_000)
        assertFailsWith<CoreException.TooComplex> { engine.open(file) }
    }

    @Test
    fun `a cancelled opening stops the engine`() = runBlocking<Unit> {
        // Several minutes of work for the debug library.
        val line = "La cellule numéro %d est l'unité de base du vivant dans le tissu %d de la plante. "
        val long = File.createTempFile("long", ".txt").apply { deleteOnExit() }
        long.bufferedWriter().use { out -> repeat(70_000) { out.write(line.format(it, it % 977)); if (it % 5 == 0) out.write("\n\n") } }
        val opening = launch(Dispatchers.Default) { engine.open(long) }
        delay(300)
        assertTrue(opening.isActive)
        val time = measureTime { opening.cancelAndJoin() }
        assertTrue(opening.isCancelled)
        println("stopped after $time")
        assertTrue(time < 60.seconds, "$time")
        // The engine is ready for the next course.
        engine.open(fixture("digestion_fr.txt")).close()
    }

    @Test
    fun `one course can be read from several coroutines`() = runBlocking<Unit> {
        engine.open(fixture("cours_latex.pdf")).use { course ->
            val answers = List(32) { async { engine.read(course) { ask("noyau", 5u) } } }.awaitAll()
            assertEquals(1, answers.toSet().size)
        }
    }

    @Test
    fun `versions are exposed`() {
        assertEquals(6, engine.interfaceVersion)
        assertTrue(engine.version.isNotEmpty())
    }

    @Test
    fun `exercises of the document come with their own solutions`() = runBlocking {
        val text = "Exercise 1. Calculate 12 / 0.5.\n\nExercise 2. Which metal? (a) glass (b) copper\n\nExercise 3. Why?\n\n" +
            "Solutions\n\nSolution 2. (b) copper.\n\nSolution 1. 12 / 0.5 = 24\n"
        analyzeText(text, CourseLanguage.ENGLISH).use { course ->
            val found = course.worksheet()
            assertEquals(listOf("12 / 0.5 = 24", "(b) copper.", null), found.map { it.solution?.text })
            assertEquals(SheetCheck.Number("24"), found[0].check)
            assertEquals(SheetCheck.Choice(listOf("glass", "copper"), 1u), found[1].check)
            assertTrue(sameNumber("24", "24.0 ohms") && !sameNumber("24", "twelve"))
            val page = course.pageText(1u)!!
            for (source in found.flatMap { it.statement.sources }) {
                assertTrue(page.substring(source.start.toInt(), source.end.toInt()).trim() in found.map { it.statement.text })
            }
            assertEquals(listOf(found[0].activity.exercise), remember(found[0].activity, false, emptyList(), false, 1).missed)
        }
    }

    @Test
    fun `an exercise has variants whose solution is worked out again`() = runBlocking {
        val text = "Exercise 1. A bag costs 12 euros. Calculate the price of 4 bags.\n\nExercise 2. Why?\n\n" +
            "Exercise 3. Calculate:\n\na) 7 + 3 × 5\n\nSolutions\n\nSolution 1. 4 × 12 = 48 euros.\n"
        analyzeText(text, CourseLanguage.ENGLISH).use { course ->
            val found = course.worksheet()
            assertEquals(listOf(true, false, true), found.map { it.variants })
            assertEquals(null, course.sheetVariant(1u, 5uL))
            for (seed in 1uL..30uL) {
                val bags = assertNotNull(course.sheetVariant(0u, seed))
                val (number, price, total) = Regex("\\d+").findAll(bags.solution).map { it.value.toInt() }.toList()
                assertEquals(number * price, total)
                assertTrue("$number bags" in bags.statement && "$price euros" in bags.statement && bags.statement != found[0].statement.text)
                assertTrue(sameNumber(bags.answer, "$total"))
                assertEquals(found[0].activity.skills, bags.activity.skills)
                assertTrue(bags.activity.exercise.startsWith(found[0].activity.exercise))
                val sum = assertNotNull(course.sheetVariant(2u, seed))
                val (a, b, c) = Regex("\\d+").findAll(sum.statement.lines().last()).map { it.value.toInt() }.toList()
                assertTrue(sameNumber(sum.answer, "${a + b * c}"))
                // Forgetting the order of operations is recognised.
                assertTrue(sum.mistakes.any { sameNumber(it.result, "${(a + b) * c}") })
            }
        }
    }
}
