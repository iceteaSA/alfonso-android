package io.cortexkit.alfonso.flows

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.OwnWords
import io.cortexkit.alfonso.bridge.Reach
import io.cortexkit.alfonso.bridge.SilentReason
import io.cortexkit.alfonso.bridge.Rgb
import io.cortexkit.alfonso.bridge.details.ModelName
import io.cortexkit.alfonso.bridge.details.Transcript
import io.cortexkit.alfonso.bridge.details.WorkTime
import io.cortexkit.alfonso.bridge.features.RunPage
import io.cortexkit.alfonso.bridge.features.RunsOn
import io.cortexkit.alfonso.bridge.features.StartedBy
import io.cortexkit.alfonso.bridge.run.Card
import io.cortexkit.alfonso.bridge.run.Detail
import io.cortexkit.alfonso.bridge.run.Ground
import io.cortexkit.alfonso.bridge.run.Line
import io.cortexkit.alfonso.bridge.run.Opens
import io.cortexkit.alfonso.bridge.run.Picture
import io.cortexkit.alfonso.bridge.run.Point
import io.cortexkit.alfonso.bridge.run.Rect
import io.cortexkit.alfonso.bridge.run.RunKind
import io.cortexkit.alfonso.bridge.run.Shown
import io.cortexkit.alfonso.bridge.run.Stands
import io.cortexkit.alfonso.bridge.run.State
import io.cortexkit.alfonso.bridge.run.StepKind
import io.cortexkit.alfonso.bridge.run.Whole
import io.cortexkit.alfonso.bridge.run.Why
import java.io.File
import org.json.JSONArray
import org.json.JSONObject

/** The invented runs that `rust/phone-run/tests/behaviour/for_kotlin.rs` has arranged. No place in them was worked out here. */
internal object Runs {
    private val all by lazy { JSONObject(File(System.getProperty("alfonso.runs")!!).readText()) }

    operator fun get(name: String): Shown {
        val of = all.getJSONObject("pictures").getJSONObject(name)
        val picture = picture(of)
        return Shown(
            if (name.startsWith("consult")) RunKind.Consult else RunKind.Campaign, OwnWords(of.getString("title")),
            Whole(State.valueOf(of.getString("state")), time(of.getJSONObject("time")), of.getLong("done"), of.getLong("paused"), picture.cards.size.toLong(), false, null), picture,
        )
    }

    class Move(val before: Picture, val after: Picture, val middle: Point, val moved: Point, val sees: Rect, val scale: Float, val offers: Boolean)

    val moves: List<Move>
        get() = all.getJSONArray("moves").each { at ->
            val one = getJSONObject(at)
            Move(bare(one.getJSONObject("before")), bare(one.getJSONObject("after")), point(one.getJSONArray("middle")), point(one.getJSONArray("moved")), rect(one.getJSONArray("sees")), one.getDouble("scale").toFloat(), one.getBoolean("offers"))
        }

    private fun bare(of: JSONObject): Picture {
        val cards = of.getJSONArray("cards").each { at -> getJSONArray(at).let { card(it.getString(0), rect(it.getJSONArray(1))) } }
        return Picture(cards, emptyList(), emptyList(), 0f, 0f, Opens.Top(0f), of.getJSONArray("running").each { point(getJSONArray(it)) })
    }

    private fun picture(of: JSONObject) = Picture(
        of.getJSONArray("cards").each { at ->
            val one = getJSONObject(at)
            card(one.getString("id"), rect(one.getJSONArray("place"))).copy(
                name = OwnWords(one.getString("name")), model = one.text("model")?.let { ModelName(null, it) }, effort = one.text("effort"), state = State.valueOf(one.getString("state")),
                time = time(one.getJSONObject("time")), pausedReason = one.text("why")?.let(::OwnWords),
                detail = if (one.getBoolean("replaced")) Detail.Replaced(Why.NoRecord) else one.text("detail")?.let { Detail.Words(OwnWords(it)) },
                opens = if (one.getBoolean("opens")) Transcript("broca", "broca", "session-${one.getString("id")}") else null,
                after = one.getJSONArray("after").each(JSONArray::getLong), ground = if (one.isNull("ground")) null else one.getLong("ground"),
            )
        },
        of.getJSONArray("lines").each { at ->
            val one = getJSONObject(at)
            Line(one.getLong("from"), one.getLong("to"), one.getJSONArray("points").each { point(getJSONArray(it)) }, one.getBoolean("dashed"))
        },
        of.getJSONArray("grounds").each { at -> getJSONObject(at).let { Ground(OwnWords(it.getString("name")), rect(it.getJSONArray("place"))) } },
        of.getDouble("width").toFloat(), of.getDouble("height").toFloat(),
        of.getJSONObject("opens").let { if (it.has("card")) Opens.Card(it.getLong("card")) else Opens.Top(it.getDouble("middle").toFloat()) },
        of.getJSONArray("running").each { point(getJSONArray(it)) },
    )

    private fun card(id: String, place: Rect) = Card(id, StepKind.Seat, OwnWords(id), null, null, State.Done, WorkTime.Unknown, null, null, null, null, null, emptyList(), null, place)

    private fun time(of: JSONObject) = when {
        of.has("since") -> WorkTime.Since(of.getLong("since"), of.getLong("paused"))
        of.has("in") -> WorkTime.InState(of.getLong("in"))
        of.has("took") -> of.getLong("took").let { WorkTime.Took(it, began = 0, ended = it) }
        else -> WorkTime.Unknown
    }

    private fun JSONObject.text(name: String) = if (isNull(name)) null else getString(name)
    private fun point(of: JSONArray) = Point(of.getDouble(0).toFloat(), of.getDouble(1).toFloat())
    private fun rect(of: JSONArray) = Rect(of.getDouble(0).toFloat(), of.getDouble(1).toFloat(), of.getDouble(2).toFloat(), of.getDouble(3).toFloat())
    private fun <T> JSONArray.each(of: JSONArray.(Int) -> T): List<T> = List(length()) { of(it) }
}

internal fun runPage(shown: Shown?, stands: Stands = Stands.Good, color: Int? = 0x4f9c8a, isPaired: Boolean = true) = RunPage(
    if (isPaired) RunsOn(ComputerName("studio", null), if (stands == Stands.Good) Reach.Answering else Reach.Silent(null, SilentReason.NoAnswer)) else null,
    color?.let { StartedBy(FonsoId("Juniper"), "Juniper", Face("Juniper.png", Rgb(it))) }, stands, shown,
)
