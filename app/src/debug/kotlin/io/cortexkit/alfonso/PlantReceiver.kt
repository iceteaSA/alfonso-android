package io.cortexkit.alfonso

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.FieldWords
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.ScreenNote
import io.cortexkit.alfonso.bridge.plant

/**
 * Does what scripts/hang-test.py asks for: `adb shell am broadcast -n …/io.cortexkit.alfonso.PlantReceiver --es do hang`.
 *
 * `panic`, `hang` and `work` need a library that was built with -Palfonso.hooks=true.
 */
class PlantReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val core = (context.applicationContext as AlfonsoApplication).core
        val text = intent.getStringExtra("text").orEmpty()
        when (val what = intent.getStringExtra("do")) {
            // The app has no field yet, so the words that a person would have typed come from here.
            "type" -> core.onScreen = {
                ScreenNote("main", "", listOf(FieldWords(ComputerKey("a computer"), Field.Fonso(FonsoId("a Fonso")), text, core.timeOfDay())))
            }
            "choose" -> core.pages.home.value?.rows?.find { it.name == text }?.let { row ->
                core.command(Kind.Dock(DockCommand.Chosen(row.fonso))) { Log.i(DEMO, "chose $text: $it") }
            }
            "tell" -> Log.i(DEMO, "$text: before ${core.before.value?.screen?.words?.map { it.text }}, offers restart: ${core.offersRestart.value}")
            // The demo without a tap on the first page. Only where nobody is signed in.
            "demo" -> Log.i(DEMO, "the demo begins: ${core.beginDemo()}")
            "own" -> core.endDemo()
            else -> plant(what.orEmpty())
        }
    }
}
