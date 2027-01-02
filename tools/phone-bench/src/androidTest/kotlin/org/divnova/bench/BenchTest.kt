package org.divnova.bench

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import kotlin.concurrent.thread

/** The whole chain on an emulator, with a tiny model that knows nothing. It proves the tool, not a model. */
@RunWith(AndroidJUnit4::class)
class BenchTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val tiny = File(context.filesDir, "tiny.gguf").apply {
        InstrumentationRegistry.getInstrumentation().context.assets.open("tiny.gguf").use { from -> outputStream().use(from::copyTo) }
    }
    private val model = MODELS[0].copy(file = tiny.name)

    @Test
    fun theToolMeasuresAndStopsCleanly() {
        val told = Bench(context) {}.run(model, tiny, false, listOf("Once upon a time", "A cat"), 40)
        assertTrue(told.toString(1), told.getBoolean("completed"))
        assertEquals(2, told.getJSONArray("answers").length())
        assertTrue(told.toString(1), told.getLong("peak_memory_mb") > 0 && told.getDouble("tokens_per_second") > 0)
        assertTrue(told.getJSONObject("phone").getLong("physical_memory_mb") > 500)
        assertTrue(told.getBoolean("clean_stop") && told.getBoolean("engine_survived"))
    }

    @Test
    fun anEngineThatDiesIsReported() {
        val broken = File(context.filesDir, "broken.gguf").apply { writeText("not a model") }
        val told = Bench(context) {}.run(model, broken, false, listOf("Hello"), 10)
        assertFalse(told.getBoolean("completed"))
        assertTrue(told.getString("problem"), "killed or crashed" in told.getString("problem"))
    }

    @Test
    fun theLearnerCanStop() {
        val bench = Bench(context) {}
        thread { Thread.sleep(1500); bench.cancel() }
        assertFalse(bench.run(model, tiny, false, List(5000) { "Tell a story" }, 200).getBoolean("completed"))
    }
}
