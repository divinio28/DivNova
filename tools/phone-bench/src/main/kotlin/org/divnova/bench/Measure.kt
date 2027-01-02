package org.divnova.bench

import android.content.Context
import android.os.BatteryManager
import android.os.Build
import android.os.PowerManager
import android.os.StatFs
import android.os.SystemClock
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import kotlin.concurrent.thread

/** One open model, in exactly the form that answered the baseline of 2 January 2027. */
data class Model(val id: String, val name: String, val file: String, val url: String, val bytes: Long, val sha256: String)

private const val HOST = "https://huggingface.co/unsloth"
val MODELS = listOf(
    Model("qwen35-2b", "Qwen3.5-2B", "Qwen3.5-2B-Q4_K_M.gguf", "$HOST/Qwen3.5-2B-GGUF/resolve/main/Qwen3.5-2B-Q4_K_M.gguf", 1_280_835_840, "aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223"),
    Model("gemma4-e2b", "Gemma 4 E2B", "gemma-4-E2B-it-Q4_K_M.gguf", "$HOST/gemma-4-E2B-it-GGUF/resolve/main/gemma-4-E2B-it-Q4_K_M.gguf", 3_106_738_272, "740185b21d22ceb83a11c3aa62ad5842ef32c70f6096d756bbee85a1e4ec34b8"),
)

fun Context.place(model: Model) = File(filesDir, model.file)
fun Context.results() = File(filesDir, "results").apply { mkdirs() }

/** Fetches a model, goes on where it stopped, and refuses a file that is not exactly the expected one. */
fun download(context: Context, model: Model, told: (Int) -> Unit, stopped: () -> Boolean) {
    val whole = context.place(model)
    if (whole.length() == model.bytes) return
    val part = File(whole.path + ".part")
    val missing = model.bytes - part.length()
    check(StatFs(context.filesDir.path).availableBytes > missing + 500_000_000) { "storage" }
    if (missing > 0) {
        val link = URL(model.url).openConnection() as HttpURLConnection
        if (part.length() > 0) link.setRequestProperty("Range", "bytes=${part.length()}-")
        link.connectTimeout = 20_000
        link.readTimeout = 60_000
        check(link.responseCode in 200..206) { "HTTP ${link.responseCode}" }
        // A server that ignores the range sends everything again.
        val goesOn = link.responseCode == 206
        link.inputStream.use { from ->
            java.io.FileOutputStream(part, goesOn).use { to ->
                val block = ByteArray(1 shl 20)
                var seen = -1
                while (!stopped()) {
                    val n = from.read(block)
                    if (n < 0) break
                    to.write(block, 0, n)
                    val now = (part.length() * 100 / model.bytes).toInt()
                    if (now != seen) told(now).also { seen = now }
                }
            }
        }
        if (stopped()) return
    }
    val sum = MessageDigest.getInstance("SHA-256")
    part.inputStream().use { from ->
        val block = ByteArray(1 shl 20)
        while (true) {
            val n = from.read(block)
            if (n < 0) break
            sum.update(block, 0, n)
        }
    }
    if (sum.digest().joinToString("") { "%02x".format(it) } != model.sha256) {
        part.delete()
        error("sha256")
    }
    check(part.renameTo(whole)) { "rename" }
}

/** Numbers of a /proc file, in megabytes. */
private fun proc(path: String, vararg names: String): Map<String, Long> = try {
    File(path).readLines().mapNotNull { line ->
        val name = line.substringBefore(':')
        if (name in names) name to line.filter(Char::isDigit).toLong() / 1024 else null
    }.toMap()
} catch (_: java.io.IOException) {
    emptyMap()
}

private fun property(name: String) = try {
    ProcessBuilder("getprop", name).start().inputStream.bufferedReader().readText().trim()
} catch (_: java.io.IOException) {
    ""
}

/** What the phone really has: physical memory on one side, its virtual extension on the other. */
fun phone(context: Context): JSONObject {
    val memory = proc("/proc/meminfo", "MemTotal", "MemAvailable", "SwapTotal", "SwapFree")
    return JSONObject()
        .put("model", "${Build.MANUFACTURER} ${Build.MODEL}").put("device", Build.DEVICE).put("android", Build.VERSION.RELEASE)
        .put("chip", if (Build.VERSION.SDK_INT >= 31) "${Build.SOC_MANUFACTURER} ${Build.SOC_MODEL}" else Build.HARDWARE)
        .put("cpu", try { File("/proc/cpuinfo").readLines().firstOrNull { it.startsWith("Features") }?.substringAfter(':')?.trim() } catch (_: java.io.IOException) { null })
        .put("physical_memory_mb", memory["MemTotal"]).put("free_memory_mb", memory["MemAvailable"])
        .put("swap_mb", memory["SwapTotal"]).put("free_swap_mb", memory["SwapFree"])
        .put("extension_on", property("persist.miui.extm.enable")).put("extension_size", property("persist.miui.extm.bdsize"))
        .put("free_storage_mb", StatFs(context.filesDir.path).availableBytes / 1_000_000)
}

class Bench(private val context: Context, private val say: (String) -> Unit) {
    @Volatile var stop = false
    private var engine: Process? = null

    fun cancel() {
        stop = true
        engine?.destroy()
    }

    private fun battery(): JSONObject {
        val state = context.registerReceiver(null, android.content.IntentFilter(android.content.Intent.ACTION_BATTERY_CHANGED))
        val manager = context.getSystemService(BatteryManager::class.java)
        return JSONObject()
            .put("temperature", (state?.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0) ?: 0) / 10.0)
            .put("level", state?.getIntExtra(BatteryManager.EXTRA_LEVEL, -1))
            .put("plugged", (state?.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) ?: 0) != 0)
            .put("charge_uah", manager.getIntProperty(BatteryManager.BATTERY_PROPERTY_CHARGE_COUNTER))
    }

    /** Number of the process, which Java hides before Android 26 and names differently after. */
    private fun number(process: Process): Int =
        Regex("pid=(\\d+)").find(process.toString())?.groupValues?.get(1)?.toInt()
            ?: File("/proc").listFiles().orEmpty().mapNotNull { it.name.toIntOrNull() }
                .firstOrNull { p -> try { "libllama_server.so" in File("/proc/$p/cmdline").readText() } catch (_: java.io.IOException) { false } } ?: -1

    fun run(model: Model, file: File, company: Boolean, questions: List<String>, longest: Int): JSONObject {
        val out = JSONObject().put("tool", 1).put("at", System.currentTimeMillis()).put("model", model.id).put("file", file.name).put("bytes", file.length())
            .put("with_divnova_open", company).put("phone", phone(context)).put("battery_before", battery())
        val samples = JSONArray()
        val answers = JSONArray()
        val log = File(context.filesDir, "engine.log")
        val started = SystemClock.elapsedRealtime()
        val threads = minOf(4, Runtime.getRuntime().availableProcessors())
        val process = ProcessBuilder(
            "${context.applicationInfo.nativeLibraryDir}/libllama_server.so", "-m", file.path, "--host", "127.0.0.1", "--port", "8091",
            "-c", "2048", "-np", "1", "-t", "$threads", "--jinja", "--reasoning-budget", "0", "--cache-ram", "0", "--no-warmup",
        ).redirectErrorStream(true).redirectOutput(log).start()
        engine = process
        val id = number(process)
        out.put("threads", threads).put("context", 2048)
        val power = context.getSystemService(PowerManager::class.java)
        var peak = 0L
        var peakAnonymous = 0L
        var peakSwap = 0L
        var leastFree = Long.MAX_VALUE
        var hottest = 0.0
        var worstHeat = 0
        var watching = true
        val watcher = thread {
            while (watching && process.isAlive) {
                val mine = proc("/proc/$id/status", "VmRSS", "RssAnon", "RssFile", "VmSwap")
                val all = proc("/proc/meminfo", "MemAvailable", "SwapFree")
                val now = battery()
                val heat = if (Build.VERSION.SDK_INT >= 29) power.currentThermalStatus else -1
                peak = maxOf(peak, mine["VmRSS"] ?: 0)
                peakAnonymous = maxOf(peakAnonymous, mine["RssAnon"] ?: 0)
                peakSwap = maxOf(peakSwap, mine["VmSwap"] ?: 0)
                leastFree = minOf(leastFree, all["MemAvailable"] ?: Long.MAX_VALUE)
                hottest = maxOf(hottest, now.getDouble("temperature"))
                worstHeat = maxOf(worstHeat, heat)
                samples.put(JSONArray(listOf((SystemClock.elapsedRealtime() - started) / 1000, mine["VmRSS"], mine["RssAnon"], mine["VmSwap"], all["MemAvailable"], all["SwapFree"], now.getDouble("temperature"), now.getInt("level"), heat)))
                Thread.sleep(2000)
            }
        }
        var problem: String? = null
        try {
            while (!healthy()) {
                check(process.isAlive) { "engine stopped while loading" }
                check(!stop) { "stopped by the user" }
                check(SystemClock.elapsedRealtime() - started < 600_000) { "loading takes more than ten minutes" }
                Thread.sleep(500)
            }
            out.put("load_seconds", (SystemClock.elapsedRealtime() - started) / 1000.0)
            for ((i, question) in questions.withIndex()) {
                check(!stop) { "stopped by the user" }
                say("${i + 1}/${questions.size}")
                answers.put(ask(question, longest))
                out.put("answers", answers)
            }
        } catch (e: Exception) {
            problem = if (!process.isAlive) "the engine was killed or crashed, code ${process.exitValue()}" else "${e.javaClass.simpleName}: ${e.message}"
        }
        val survived = process.isAlive
        // A clean stop matters as much as a start: the memory must come back.
        val asked = SystemClock.elapsedRealtime()
        process.destroy()
        val clean = process.waitFor(20, java.util.concurrent.TimeUnit.SECONDS)
        if (!clean) process.destroyForcibly()
        watching = false
        watcher.join(5000)
        Thread.sleep(2000)
        val rates = (0 until answers.length()).map { answers.getJSONObject(it) }
        return out.put("completed", problem == null).put("problem", problem).put("engine_survived", survived)
            .put("peak_memory_mb", peak).put("peak_own_memory_mb", peakAnonymous).put("peak_in_swap_mb", peakSwap)
            .put("least_free_memory_mb", leastFree.takeIf { it != Long.MAX_VALUE }).put("hottest", hottest).put("worst_thermal_status", worstHeat)
            .put("tokens_per_second", rates.map { it.optDouble("tokens_per_second") }.filter { it > 0 }.average().takeIf { !it.isNaN() })
            .put("slowest_first_word_seconds", rates.maxOfOrNull { it.optDouble("first_word_seconds") })
            .put("clean_stop", clean).put("stop_ms", SystemClock.elapsedRealtime() - asked - 2000)
            .put("memory_after", JSONObject(proc("/proc/meminfo", "MemAvailable", "SwapFree") as Map<*, *>))
            .put("battery_after", battery()).put("seconds", (SystemClock.elapsedRealtime() - started) / 1000)
            .put("samples_are", "seconds, engine MB, own MB, swapped MB, free MB, free swap MB, battery °C, battery %, thermal status").put("samples", samples)
            .put("engine_log_end", log.readText().takeLast(1500))
    }

    private fun healthy() = try {
        (URL("http://127.0.0.1:8091/health").openConnection() as HttpURLConnection).run { connectTimeout = 1000; readTimeout = 3000; responseCode == 200 }
    } catch (_: java.io.IOException) {
        false
    }

    private fun ask(question: String, longest: Int): JSONObject {
        val body = JSONObject().put("messages", JSONArray().put(JSONObject().put("role", "user").put("content", question)))
            .put("temperature", 0).put("max_tokens", longest).put("chat_template_kwargs", JSONObject().put("enable_thinking", false))
        val link = URL("http://127.0.0.1:8091/v1/chat/completions").openConnection() as HttpURLConnection
        link.doOutput = true
        link.readTimeout = 1_200_000
        link.setRequestProperty("Content-Type", "application/json")
        link.outputStream.use { it.write(body.toString().toByteArray()) }
        val told = JSONObject(link.inputStream.bufferedReader().readText())
        val times = told.optJSONObject("timings") ?: JSONObject()
        return JSONObject().put("question", question.take(60))
            .put("answer", told.getJSONArray("choices").getJSONObject(0).getJSONObject("message").optString("content"))
            .put("read_tokens", times.optInt("prompt_n")).put("first_word_seconds", times.optDouble("prompt_ms", 0.0) / 1000)
            .put("written_tokens", times.optInt("predicted_n")).put("tokens_per_second", times.optDouble("predicted_per_second", 0.0))
    }
}

/** Short courses written for DivNova, the same as in its tests. */
val QUESTIONS = listOf(
    "Voici une partie d'un cours. Créez un exercice qui fait travailler ce qu'elle enseigne, puis son corrigé détaillé.\n\nCours : L'intensité du courant dans une résistance est égale à la tension divisée par la valeur de la résistance : I = U / R. U est en volts, R en ohms et I en ampères. Si la tension double et que la résistance ne change pas, l'intensité double.",
    "Expliquez cette partie d'un cours à un élève qui ne l'a pas comprise, avec vos propres mots et un exemple nouveau.\n\nCours : Le chiffre d'affaires est le prix de vente multiplié par la quantité vendue. Le bénéfice est le chiffre d'affaires moins l'ensemble des coûts. Une entreprise peut donc vendre davantage et gagner moins, si ses coûts augmentent plus vite que ses ventes.",
    "Explain this part of a course to a learner who did not understand it, in your own words and with one new example.\n\nCourse: The kinetic energy of an object is half of its mass multiplied by the square of its speed: E = 1/2 × m × v². Doubling the speed multiplies the kinetic energy by four.",
    "Here is part of a course. Create one exercise that trains what it teaches, then its detailed correction.\n\nCourse: The mean of a set of values is their sum divided by how many there are. The median is the middle value once they are sorted. One very large value pulls the mean up but hardly changes the median.",
)
