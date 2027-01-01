package org.divnova.app

import android.app.Activity
import android.app.Instrumentation.ActivityResult
import android.content.Intent
import android.net.Uri
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.test.espresso.intent.Intents
import androidx.test.espresso.intent.Intents.intending
import androidx.test.espresso.intent.matcher.IntentMatchers.hasAction
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.io.ByteArrayOutputStream
import java.io.File
import java.util.zip.DeflaterOutputStream
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.divnova.core.design.R
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** A file made to fill the memory is refused with a clear message, and a long import can be stopped. */
@RunWith(AndroidJUnit4::class)
class HostileFileTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val learner = Learner(compose)
    private val folder get() = File(compose.activity.filesDir, "courses")

    @Before
    fun prepare() {
        learner.emptyLibrary()
        Intents.init()
    }

    @After
    fun release() {
        Intents.release()
        learner.speak("")
    }

    @Test
    fun aTrapIsRefusedInFrench() = refuse("fr", 20)

    @Test
    fun aTrapIsRefusedInEnglish() = refuse("en", 100)

    /** The two files of the audit: 20 and 100 million bytes once decompressed. */
    private fun refuse(language: String, millions: Int) = with(learner) {
        speak(language)
        openLibrary()
        pick("trap.pdf", trap(millions))
        tap(hasText(text(R.string.library_import)))
        waitFor(hasText(text(R.string.error_too_complex)))
        capture("60-refused-$language")
        tap(hasText(text(R.string.close)))
        nothingIsLeft()
        // The application still works.
        openCourse(importFile(if (language == "fr") "digestion_fr.txt" else "markets_en.txt"))
    }

    @Test
    fun aLongImportCanBeStopped() = with(learner) {
        speak("fr")
        openLibrary()
        val long = (0 until 60_000).joinToString("") { "La cellule numéro $it est l'unité de base du tissu ${it % 977}. " }
        pick("long.txt", long.encodeToByteArray())
        tap(hasText(text(R.string.library_import)))
        waitFor(hasText(text(R.string.library_importing_title)))
        capture("61-importing-fr")
        tap(hasText(text(R.string.cancel)))
        // The engine ends its current step first.
        compose.waitUntil(60_000) { shown(hasText(text(R.string.library_empty_title))) }
        nothingIsLeft()
    }

    private fun nothingIsLeft() {
        assertEquals(0, runBlocking { learner.courses.courses.first() }.size)
        assertEquals(emptyList<String>(), folder.list().orEmpty().toList())
    }

    private fun pick(name: String, content: ByteArray) {
        val file = File(compose.activity.cacheDir, name).apply { writeBytes(content) }
        intending(hasAction(Intent.ACTION_OPEN_DOCUMENT))
            .respondWith(ActivityResult(Activity.RESULT_OK, Intent().setData(Uri.fromFile(file))))
    }

    private fun trap(millions: Int): ByteArray {
        val piece = "q 1 0 0 1 0 0 cm Q ".repeat(1000).encodeToByteArray()
        val packed = ByteArrayOutputStream()
        DeflaterOutputStream(packed).use { out -> repeat(millions * 1_000_000 / piece.size) { out.write(piece) } }
        val file = ByteArrayOutputStream()
        val places = mutableListOf<Int>()
        fun write(text: String) = file.write(text.encodeToByteArray())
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
        return file.toByteArray().also { assertTrue(it.size < 400_000) }
    }
}
