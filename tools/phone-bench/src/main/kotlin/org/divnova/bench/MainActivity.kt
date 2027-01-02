package org.divnova.bench

import android.app.Activity
import android.app.AlertDialog
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import org.json.JSONObject
import java.io.File
import kotlin.concurrent.thread

/** What is going on, kept outside the screen: the learner may be in DivNova meanwhile. */
object Now {
    @Volatile var text = ""
    @Volatile var busy = false
    @Volatile var bench: Bench? = null
    @Volatile var stopDownload = false
    /** A measure with DivNova open is complete only once its question is answered. */
    @Volatile var toAsk: File? = null
}

class BenchService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val channel = NotificationChannel("bench", getString(R.string.app), NotificationManager.IMPORTANCE_LOW)
        getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
        val shown = Notification.Builder(this, "bench").setSmallIcon(android.R.drawable.ic_menu_compass).setContentTitle(getString(R.string.running)).build()
        if (Build.VERSION.SDK_INT >= 34) startForeground(1, shown, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE) else startForeground(1, shown)
        val model = MODELS.firstOrNull { it.id == intent?.getStringExtra("model") }
        if (model == null || Now.busy) return START_NOT_STICKY
        val company = intent!!.getBooleanExtra("company", false)
        val fetch = intent.getBooleanExtra("fetch", false)
        Now.busy = true
        thread {
            val awake = getSystemService(PowerManager::class.java).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "divnova:bench")
            awake.acquire(3_600_000)
            try {
                if (fetch) {
                    Now.stopDownload = false
                    download(this, model, { Now.text = getString(R.string.fetching, model.name, it) }, { Now.stopDownload })
                    Now.text = if (place(model).exists()) getString(R.string.fetched, model.name) else getString(R.string.stopped)
                } else {
                    val file = File(results(), "${model.id}-${if (company) "divnova" else "seul"}-${System.currentTimeMillis()}.json")
                    // Written before the start: if the phone kills this app too, the trace stays.
                    file.writeText(JSONObject().put("model", model.id).put("with_divnova_open", company).put("completed", false).put("problem", "the measuring app itself was killed").put("phone", phone(this)).toString(1))
                    Now.text = getString(R.string.loading, model.name)
                    val bench = Bench(this) { Now.text = getString(R.string.answering, model.name, it) }.also { Now.bench = it }
                    val told = bench.run(model, place(model), company, if (company) QUESTIONS + QUESTIONS.take(2) else QUESTIONS, 220)
                    file.writeText(told.toString(1))
                    if (company) Now.toAsk = file
                    Now.text = summary(told)
                }
            } catch (e: Exception) {
                Now.text = getString(R.string.failed, e.message ?: e.javaClass.simpleName)
            } finally {
                Now.bench = null
                Now.busy = false
                awake.release()
                stopForeground(STOP_FOREGROUND_REMOVE)
                stopSelf()
            }
        }
        return START_NOT_STICKY
    }

    private fun summary(r: JSONObject) = getString(
        R.string.summary, if (r.getBoolean("completed")) "OK" else r.optString("problem"), r.optDouble("tokens_per_second", 0.0), r.optLong("peak_memory_mb"),
        r.optLong("least_free_memory_mb"), r.optDouble("hottest"),
    )
}

class MainActivity : Activity() {
    private val clock = Handler(Looper.getMainLooper())
    private lateinit var state: TextView
    private lateinit var actions: LinearLayout
    private var drawn = ""

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        if (Build.VERSION.SDK_INT >= 33) requestPermissions(arrayOf(android.Manifest.permission.POST_NOTIFICATIONS), 1)
        val edge = (16 * resources.displayMetrics.density).toInt()
        state = TextView(this).apply { textSize = 17f; id = android.R.id.text1 }
        actions = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val page = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(edge, edge * 3, edge, edge * 3)
            addView(TextView(context).apply { text = getString(R.string.intro); textSize = 15f })
            addView(state)
            addView(actions)
        }
        setContentView(ScrollView(this).apply { addView(page) })
    }

    override fun onResume() {
        super.onResume()
        tick()
    }

    override fun onPause() {
        super.onPause()
        clock.removeCallbacksAndMessages(null)
    }

    private fun tick() {
        val p = phone(this)
        val found = getString(R.string.phone, p.optString("model"), p.optLong("physical_memory_mb"), p.optLong("swap_mb"), p.optLong("free_memory_mb"))
        state.text = "\n$found\n\n${Now.text}\n"
        val key = "${Now.busy}${MODELS.map { place(it).exists() }}${results().list()?.size}"
        if (key != drawn) draw().also { drawn = key }
        Now.toAsk?.takeIf { !Now.busy }?.let { Now.toAsk = null; question(it) }
        clock.postDelayed(::tick, 1000)
    }

    private fun button(text: String, does: () -> Unit) = actions.addView(Button(this).apply { this.text = text; isAllCaps = false; setOnClickListener { does() } })

    private fun start(model: Model, company: Boolean = false, fetch: Boolean = false) {
        startForegroundService(Intent(this, BenchService::class.java).putExtra("model", model.id).putExtra("company", company).putExtra("fetch", fetch))
        if (company) packageManager.getLaunchIntentForPackage("org.divnova.app")?.let(::startActivity)
    }

    private fun draw() {
        actions.removeAllViews()
        if (Now.busy) return button(getString(R.string.stop)) { Now.stopDownload = true; Now.bench?.cancel() }
        for (m in MODELS) {
            if (!place(m).exists()) {
                button(getString(R.string.fetch, m.name, m.bytes / 1e9)) {
                    AlertDialog.Builder(this).setMessage(getString(R.string.wifi, m.bytes / 1e9)).setPositiveButton(android.R.string.ok) { _, _ -> start(m, fetch = true) }.setNegativeButton(android.R.string.cancel, null).show()
                }
            } else {
                button(getString(R.string.alone, m.name)) { start(m) }
                button(getString(R.string.together, m.name)) {
                    if (packageManager.getLaunchIntentForPackage("org.divnova.app") == null) Now.text = getString(R.string.no_divnova)
                    else AlertDialog.Builder(this).setMessage(R.string.together_how).setPositiveButton(android.R.string.ok) { _, _ -> start(m, company = true) }.show()
                }
                button(getString(R.string.forget, m.name)) { place(m).delete() }
            }
        }
        if (!results().list().isNullOrEmpty()) button(getString(R.string.share)) { share() }
    }

    private fun question(file: File) {
        fun keep(answer: String) = file.writeText(JSONObject(file.readText()).put("divnova_closed_or_reloaded", answer).toString(1))
        AlertDialog.Builder(this).setCancelable(false).setMessage(R.string.did_it_close)
            .setPositiveButton(R.string.yes) { _, _ -> keep("yes") }.setNegativeButton(R.string.no) { _, _ -> keep("no") }.setNeutralButton(R.string.unsure) { _, _ -> keep("unsure") }.show()
    }

    /** The person chooses where it goes. Samples are thinned so that a message can hold everything. */
    private fun share() {
        val all = results().listFiles().orEmpty().sortedBy { it.name }.map { JSONObject(it.readText()) }
        for (r in all) r.optJSONArray("samples")?.let { s -> r.put("samples", org.json.JSONArray((0 until s.length() step maxOf(1, s.length() / 40)).map(s::get))) }
        startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, org.json.JSONArray(all).toString()), getString(R.string.share)))
    }
}
