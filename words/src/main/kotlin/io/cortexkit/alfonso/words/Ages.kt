package io.cortexkit.alfonso.words

import java.time.DateTimeException
import java.time.Instant
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.TextStyle
import java.util.Locale

/**
 * A sentence with a time in it.
 *
 * @property changesAt from this moment on it's another sentence, and until then surely this one. Null when it never changes by
 *   itself. It's on the clock whose time the sentence was made with.
 */
data class Timed(val words: Sentence, val changesAt: Long?)

/** The first of these moments, for the one alarm of a screen. Null when nothing changes by itself. */
fun earliest(vararg changes: Long?): Long? = changes.filterNotNull().minOrNull()

internal fun Sentence.always() = Timed(this, null)
internal inline fun Timed.inside(put: (Filling) -> Sentence) = Timed(put(Filling.Words(words)), changesAt)
internal inline fun Timed.insideSpan(put: (Filling) -> Sentence) = Timed(put(Filling.Span(words)), changesAt)

/** The shape of a relative time, independently of when its number next changes. */
enum class RelativeStyle { Compact, Abbreviated, SpelledOut }

enum class RelativeUnit { Minute, Hour, Day }

private fun relative(fallback: Sentence, count: Long, unit: Long, upcoming: Boolean, style: RelativeStyle): Sentence = say(
    R.string.name_alone,
    Filling.Relative(fallback, count, when (unit) {
        MINUTE -> RelativeUnit.Minute
        HOUR -> RelativeUnit.Hour
        DAY -> RelativeUnit.Day
        else -> error("Relative time must be in minutes, hours or days")
    }, upcoming, style),
)

/**
 * How long ago something was, in as few letters as possible.
 *
 * Every moment is the time of day in Unix milliseconds, and `now` is `Core.timeOfDay()`. The steps are the iPhone's: "now" for 90
 * seconds, then whole minutes, hours and days. A moment that is still to come counts as now, because the clocks of two devices
 * never agree.
 */
object Ages {
    /** "now", "5m ago", "2h ago", "3d ago". */
    fun ago(at: Long, now: Long): Timed = of(at, now, R.string.age_now, isAgo = true)

    /** The same without "ago", for the narrow place at the end of a row: "now", "5m", "2h", "3d". */
    fun short(at: Long, now: Long): Timed = of(at, now, R.string.age_now, isAgo = false)

    /** For something that stands by itself: "just now", "5m ago". */
    fun changed(at: Long, now: Long): Timed = of(at, now, R.string.age_just_now, isAgo = true)

    /** With the unit as a word, for a line of its own: "just now", "4 min ago", "2 h ago", "3 d ago". */
    fun spelled(at: Long, now: Long): Timed {
        val since = between(at, now)
        val (unit, words) = when {
            since < MINUTE -> return Timed(say(R.string.age_just_now), plus(at, MINUTE))
            since < HOUR -> MINUTE to R.string.age_min_ago
            since < DAY -> HOUR to R.string.age_h_ago
            else -> DAY to R.string.age_d_ago
        }
        val many = since / unit
        val fallback = say(words, number(many))
        val text = if (unit == MINUTE) relative(fallback, many, unit, upcoming = false, RelativeStyle.Abbreviated) else fallback
        return Timed(text, plus(at, (many + 1) * unit))
    }

    /** The same with the longer words that stand above a notice: "just now", "5 min ago", "2 hr ago", "1 day ago". */
    fun worded(at: Long, now: Long): Timed {
        val since = between(at, now)
        if (since < HOUR) return spelled(at, now)
        val unit = if (since < DAY) HOUR else DAY
        val many = since / unit
        val fallback = if (unit == HOUR) say(R.string.age_hr_ago, number(many)) else count(R.plurals.age_days_ago, many)
        val text = relative(fallback, many, unit, upcoming = false, if (unit == HOUR) RelativeStyle.Abbreviated else RelativeStyle.SpelledOut)
        return Timed(text, plus(at, (many + 1) * unit))
    }

    /** The age written out in full, such as “3 hours ago”. */
    fun full(at: Long, now: Long): Timed {
        val since = between(at, now)
        val (unit, form) = when {
            since < MINUTE -> return Timed(say(R.string.age_just_now), plus(at, MINUTE))
            since < HOUR -> MINUTE to R.plurals.age_minutes_ago
            since < DAY -> HOUR to R.plurals.age_hours_ago
            else -> DAY to R.plurals.age_days_ago
        }
        val many = since / unit
        val text = relative(count(form, many), many, unit, upcoming = false, RelativeStyle.SpelledOut)
        return Timed(text, plus(at, (many + 1) * unit))
    }

    /**
     * When the first of the ages of these moments changes. A list needs one alarm for all its visible rows, and this is when it
     * rings.
     */
    fun nextChange(moments: Iterable<Long>, now: Long): Long? = moments.mapNotNull { step(it, now).changesAt }.minOrNull()

    private fun of(at: Long, now: Long, new: Int, isAgo: Boolean): Timed {
        val step = step(at, now)
        val unit = step.unit ?: return Timed(say(new), step.changesAt)
        val age = say(unitOf(unit).second, number(step.count))
        val text = if (isAgo) relative(say(R.string.age_ago, Filling.Words(age)), step.count, unit, upcoming = false, RelativeStyle.Compact) else age
        return Timed(text, step.changesAt)
    }

    /** A null unit stands for "now". */
    private class Step(val unit: Long?, val count: Long, val changesAt: Long?)

    private fun step(at: Long, now: Long): Step {
        val since = between(at, now)
        if (since < NEW) return Step(null, 0, plus(at, NEW))
        val unit = unitOf(since).first
        val count = since / unit
        return Step(unit, count, plus(at, (count + 1) * unit))
    }

    /** For this long, something is new. */
    private const val NEW = 90 * SECOND
}

/**
 * How long a call of a tool runs by now, in whole seconds: "3 s", "1 m 00 s", "1 h 05 m". The words and the moments are those of all apps of Alfonso, see
 * `rows/running.rs` in Alfonso Rules' `chat-rows` crate.
 */
object Running {
    /**
     * @property words null in the first three seconds, so that short calls don't flash a number, and when nobody knows the beginning.
     * @property changesAt as in [Timed]. It's there before the first words, too, because they come by themselves.
     */
    data class SoFar(val words: Sentence?, val changesAt: Long?)

    /** @param began on the clock of the computer, which can be a little ahead of [now]. Zero when nobody knows it. */
    fun soFar(began: Long, now: Long): SoFar {
        if (began <= 0) return SoFar(null, null)
        val ran = between(began, now)
        if (ran < FIRST) return SoFar(null, plus(began, FIRST))
        val step = if (ran < HOUR) SECOND else MINUTE
        val words = when {
            ran < MINUTE -> say(R.string.running_seconds, number(ran / SECOND))
            ran < HOUR -> say(R.string.running_minutes, number(ran / MINUTE), two(ran % MINUTE / SECOND))
            else -> say(R.string.running_hours, number(ran / HOUR), two(ran % HOUR / MINUTE))
        }
        return SoFar(words, plus(began, (ran / step + 1) * step))
    }

    /** Always two digits, so that the number doesn't get narrower while it counts. */
    private fun two(number: Long) = Filling.Time(number.toString().padStart(2, '0'))

    private const val FIRST = 3 * SECOND
}

/** Complete plural sentences for the seconds-free spans that always display exactly one unit. */
internal class SpanForms(private val minutes: Int, private val hours: Int, private val days: Int) {
    fun with(unit: Long, many: Long): Sentence = count(when (unit) {
        MINUTE -> minutes
        HOUR -> hours
        DAY -> days
        else -> error("A single-unit span must be in minutes, hours or days")
    }, many)
}

/** How long something still takes, or how much it's late. */
internal object Spans {
    /**
     * What is left until the end: "40 s", "3 min", "2 h 5 min". It's rounded up, so that nobody is told of less time than there is.
     * Null when it's over.
     *
     * @param seconds whether the last minute is counted. In a list, that would draw a row anew each second.
     */
    fun countdown(end: Long, now: Long, seconds: Boolean): Timed? {
        val left = between(now, end)
        if (left <= 0) return null
        val whole = up(left, SECOND)
        if (seconds && whole < 60) return Timed(say(R.string.countdown_seconds, number(whole)), end - (whole - 1) * SECOND)
        val minutes = up(whole, 60)
        val changesAt = if (minutes > 1) end - (minutes - 1) * MINUTE else if (seconds) end - 59 * SECOND else end
        val words = when {
            minutes < 60 -> say(R.string.countdown_minutes, number(minutes))
            minutes % 60 == 0L -> say(R.string.countdown_hours, number(minutes / 60))
            else -> say(R.string.countdown_hours_minutes, number(minutes / 60), number(minutes % 60))
        }
        return Timed(words, changesAt)
    }

    /** What is left, as an age is written: "3h". At least a minute. Null when it's over. */
    fun until(at: Long, now: Long, forms: SpanForms? = null): Timed? {
        val left = between(now, at)
        if (left <= 0) return null
        val (unit, words) = unitOf(left)
        val count = maxOf(1, left / unit)
        // It says "2m" as long as two whole minutes are left, and not a moment longer.
        val changesAt = if (left < 2 * MINUTE) at else at - count * unit + 1
        return Timed(forms?.with(unit, count) ?: say(words, number(count)), changesAt)
    }

    /** When something starts over: "in under a minute", "in 45m", "in 2h 13m", "in 1d 6h". Null when that has passed. */
    fun ahead(at: Long, now: Long): Timed? {
        val left = between(now, at)
        if (left <= 0) return null
        if (left < MINUTE) return Timed(say(R.string.ahead_under_minute), at)
        val isDays = left >= DAY
        val (large, small) = if (isDays) DAY to HOUR else HOUR to MINUTE
        val whole = left / large
        val rest = left % large / small
        val words = when {
            whole == 0L -> relative(say(R.string.ahead_minutes, number(rest)), rest, small, upcoming = true, RelativeStyle.Compact)
            rest == 0L -> relative(say(if (isDays) R.string.ahead_days else R.string.ahead_hours, number(whole)), whole, large, upcoming = true, RelativeStyle.Compact)
            else -> say(if (isDays) R.string.ahead_days_hours else R.string.ahead_hours_minutes, number(whole), number(rest))
        }
        return Timed(words, at - whole * large - rest * small + 1)
    }

    /** What is left, with whole words: "5 min", "2 hours", "3 days". At least a minute. Null when it's over. */
    fun left(end: Long, now: Long, forms: SpanForms): Timed? {
        val left = between(now, end)
        if (left <= 0) return null
        val unit = wordedUnit(left)
        val count = maxOf(1, left / unit)
        return Timed(forms.with(unit, count), if (left < 2 * MINUTE) end else end - count * unit + 1)
    }

    /** How long ago something was, in the same words. Null in the first minute. */
    fun passed(at: Long, now: Long, forms: SpanForms): Timed? {
        val since = between(at, now)
        if (since < MINUTE) return null
        val unit = wordedUnit(since)
        return Timed(forms.with(unit, since / unit), plus(at, (since / unit + 1) * unit))
    }

    private fun wordedUnit(span: Long): Long = when {
        span < HOUR -> MINUTE
        span < 2 * DAY -> HOUR
        else -> DAY
    }

    /** How much something is late, as an age is written. At least a minute. */
    fun since(at: Long, now: Long, forms: SpanForms? = null): Timed {
        val late = between(at, now)
        val (unit, words) = unitOf(late)
        val count = maxOf(1, late / unit)
        return Timed(forms?.with(unit, count) ?: say(words, number(count)), plus(at, (count + 1) * unit))
    }

    /** What is left in whole words and at most two units: "2 hours, 5 minutes". Null when it's over. */
    fun inWords(end: Long, now: Long): Timed? {
        val left = between(now, end)
        if (left < SECOND) return null
        val (words, shown) = inTwo(left, UNITS)
        return Timed(words, end - shown + 1)
    }

    /** A length of time in whole words and at most two units: "2 hours, 5 minutes". Rounded down, but never to nothing. */
    fun length(millis: Long): Sentence = inTwo(maxOf(SECOND, millis), UNITS.drop(1)).first

    /** At least a second in the largest of these units and the one after it, and how much of it that says. */
    private fun inTwo(span: Long, units: List<Pair<Long, Int>>): Pair<Sentence, Long> {
        val first = units.indexOfFirst { span >= it.first }
        val (unit, name) = units[first]
        val large = span / unit
        val next = units.getOrNull(first + 1)
        val small = next?.let { span % unit / it.first } ?: 0
        val words = count(name, large)
        if (next == null || small == 0L) return words to large * unit
        return say(R.string.span_two, Filling.Span(words), Filling.Span(count(next.second, small))) to large * unit + small * next.first
    }

    /** How long something took, in at most two units and as short as an age: "14s", "2m 14s", "1h 5m". Rounded down. */
    fun took(from: Long, to: Long): Sentence = short(between(from, to), seconds = true).first

    /**
     * How long something runs by now, written in the same way.
     *
     * @param seconds whether the seconds are counted. In a list, that would draw a row anew each second. Without them it's at least
     *   a minute.
     */
    fun runs(since: Long, now: Long, seconds: Boolean): Timed {
        val (words, next) = short(between(since, now).let { if (seconds) it else maxOf(it, MINUTE) }, seconds)
        return Timed(words, next?.let { plus(since, it) })
    }

    /** The words for a span, and how long it is when they are other ones. Null when no clock will ever show that. */
    private fun short(span: Long, seconds: Boolean): Pair<Sentence, Long?> {
        val units = if (seconds) SHORT else SHORT.dropLast(1)
        val first = units.indexOfFirst { span >= it.first }.let { if (it < 0) units.lastIndex else it }
        val (unit, name) = units[first]
        val large = say(name, number(span / unit))
        val next = units.getOrNull(first + 1)
        val small = next?.let { span % unit / it.first } ?: 0
        val step = next?.first ?: unit
        val changes = plus(span / step * step, step)
        if (next == null || small == 0L) return large to changes
        return say(R.string.span_short_two, Filling.Words(large), Filling.Words(say(next.second, number(small)))) to changes
    }

    private val SHORT = listOf(
        DAY to R.string.age_days, HOUR to R.string.age_hours, MINUTE to R.string.age_minutes, SECOND to R.string.span_short_seconds,
    )

    private fun up(span: Long, unit: Long) = (span - 1) / unit + 1

    private val UNITS = listOf(
        7 * DAY to R.plurals.span_weeks, DAY to R.plurals.span_days, HOUR to R.plurals.span_hours,
        MINUTE to R.plurals.span_minutes, SECOND to R.plurals.span_seconds,
    )
}

private fun unitOf(span: Long) = when {
    span < HOUR -> MINUTE to R.string.age_minutes
    span < DAY -> HOUR to R.string.age_hours
    else -> DAY to R.string.age_days
}

/**
 * Writes moments as a time or a day, in the person's own way.
 *
 * @property zone where the person is.
 * @property pattern the pattern of `java.time` for these parts of a date in the person's language, as Android's
 *   `getBestDateTimePattern` gives it. A `j` in the parts stands for the hour, with 12 or 24 of them.
 */
class Clock(val zone: ZoneId, private val locale: Locale, private val pattern: (parts: String) -> String) {
    /** A text and the moment at which it's another one. */
    data class Written(val text: String, val changesAt: Long?)

    /** "14:05". */
    fun time(at: Long): String = write(at, "jmm")

    /** "08:00" or "8:00 AM", on whatever day. */
    fun timeOfDay(hour: Int): String = DateTimeFormatter.ofPattern(pattern("jmm"), locale).format(LocalTime.of(hour, 0))

    /** "23 Dec". */
    fun day(at: Long): String = write(at, "dMMM")

    /** "24 December 2026, 13:47:09", where somebody wants to know it exactly. */
    fun toTheSecond(at: Long): String = write(at, "dMMMMyyyyjmmss")

    /** Whether it's on the day that it is now. */
    fun isToday(at: Long, now: Long): Boolean = dateOf(at) == dateOf(now)

    /** As short as it can be without a doubt: "14:05" today, "Mon 14:05" in the six days before, "23 Dec" for all others. */
    fun point(at: Long, now: Long): Written {
        val date = dateOf(at)
        val today = dateOf(now)
        return when {
            date >= today -> Written(time(at), startOf(date.plusDays(1)))
            date >= today.minusDays(6) -> Written(write(at, "EEEjmm"), startOf(date.plusDays(7)))
            else -> Written(day(at), null)
        }
    }

    /** Whether both stand below the same heading of [dayName]. Moments that nobody knows belong together. */
    fun isSameDay(one: Long?, other: Long?): Boolean = if (one == null || other == null) one == other else dateOf(one) == dateOf(other)

    /** [near] as a sentence of its own, for a time that stands by itself. */
    fun moment(at: Long, now: Long): Timed = near(at, now).let { Timed(say(R.string.name_alone, Filling.Time(it.text)), it.changesAt) }

    /**
     * A moment on either side of now, always with its time: "14:05" today, "Tue 14:05" for less than six days, "23 Dec, 14:05" for all
     * others.
     */
    fun near(at: Long, now: Long): Written {
        val day = dateOf(at)
        val today = dateOf(now)
        val far = NEAR * DAY
        return when {
            day == today -> Written(time(at), startOf(day.plusDays(1)))
            day > today -> if (between(now, at) < far) Written(write(at, "EEEjmm"), startOf(day)) else Written(write(at, "dMMMjmm"), at - far + 1)
            else -> if (between(at, now) < far) Written(write(at, "EEEjmm"), plus(at, far)) else Written(write(at, "dMMMjmm"), null)
        }
    }

    /** A day to come: "23 Dec", with the year if that is another one. */
    fun dayToCome(at: Long, now: Long): Written {
        val year = dateOf(at).year
        val present = dateOf(now).year
        return if (year == present) Written(day(at), null)
        else Written(write(at, "dMMMyyyy"), if (year > present) startOf(LocalDate.of(year, 1, 1)) else null)
    }

    /** A day on either side of now, with the year if that is another one: "12 Jan", "12 Jan 2027". */
    fun date(at: Long, now: Long, fullMonth: Boolean = false): Written {
        val year = dateOf(at).year
        val present = dateOf(now).year
        val changesAt = if (year < present) null else startOf(LocalDate.of(if (year > present) year else year + 1, 1, 1))
        val month = if (fullMonth) "dMMMM" else "dMMM"
        return Written(write(at, if (year == present) month else "${month}yyyy"), changesAt)
    }

    /** A moment at the beginning of a line: "Today at 18:00", "Tomorrow at 07:30", "Yesterday at 22:41", "27 Dec at 09:00". */
    fun dayAndTime(at: Long, now: Long): Timed = dayOf(at, now).let { Timed(say(R.string.day_and_time, it.first, Filling.Time(time(at))), it.changesAt) }

    /** The same inside of a sentence: "today at 18:00". */
    internal fun dayAndTimeInside(at: Long, now: Long): Part =
        dayOf(at, now).let { Part(words(R.string.day_and_time, it.inside, Filling.Time(time(at))), it.changesAt) }

    /** @property away how many days it is until then, as in [daysTo]. */
    internal class Day(val away: Long, val date: Filling, val changesAt: Long?) {
        val first: Filling = word(R.string.day_today, R.string.day_tomorrow, R.string.day_yesterday)
        val inside: Filling = word(R.string.day_today_inside, R.string.day_tomorrow_inside, R.string.day_yesterday_inside)

        private fun word(today: Int, tomorrow: Int, yesterday: Int): Filling = when (away) {
            0L -> words(today)
            1L -> words(tomorrow)
            -1L -> words(yesterday)
            else -> date
        }
    }

    /** A moment inside of a sentence, with the word before it: "at 14:30" today, "on Friday at 14:30" for less than six days, "on 2 January at 14:30". */
    internal fun atOrOn(at: Long, now: Long): Part {
        val changesAt = near(at, now).changesAt
        val time = Filling.Time(time(at))
        if (isToday(at, now)) return Part(words(R.string.moment_at, time), changesAt)
        val isNear = between(minOf(at, now), maxOf(at, now)) < NEAR * DAY
        return Part(words(R.string.moment_on, Filling.Time(write(at, if (isNear) "EEEE" else "dMMMM")), time), changesAt)
    }

    /** The day of a moment, by its name if it's beside this one. */
    internal fun dayOf(at: Long, now: Long): Day {
        val day = dateOf(at)
        val date = date(at, now)
        val away = daysTo(at, now)
        val changesAt = when {
            away == 0L -> startOf(day.plusDays(1))
            away == 1L -> startOf(day)
            away == -1L -> startOf(day.plusDays(2))
            away > 1 -> earliest(dayBefore(at), date.changesAt)
            else -> date.changesAt
        }
        return Day(away, Filling.Time(date.text), changesAt)
    }

    /** A time that is always the same, in whatever zone: "09:00". Null for one that no clock shows. */
    internal fun weekday(day: java.time.DayOfWeek): Filling = Filling.Time(day.getDisplayName(TextStyle.FULL, locale))

    internal fun hour(hour: Long, minute: Long): Filling? {
        if (hour !in 0..23 || minute !in 0..59) return null
        val time = LocalTime.of(hour.toInt(), minute.toInt())
        return Filling.Time(DateTimeFormatter.ofPattern(pattern("jmm"), locale).format(time))
    }

    /** What people call a time zone: "Central European Time". Null for one that this phone doesn't know. */
    internal fun zoneName(id: String): Filling? {
        val zone = try { ZoneId.of(id) } catch (_: DateTimeException) { return null }
        return Filling.Time(zone.getDisplayName(TextStyle.FULL, locale).replace('_', ' '))
    }

    /** Under which heading something of a day stands: "Today", "Yesterday", "23 Dec". */
    fun dayName(at: Long, now: Long): Timed {
        val day = dateOf(at)
        return when (daysTo(at, now)) {
            0L -> Timed(say(R.string.day_today), startOf(day.plusDays(1)))
            -1L -> Timed(say(R.string.day_yesterday), startOf(day.plusDays(2)))
            // The clock of a computer can be a little ahead.
            else -> Timed(say(R.string.name_alone, Filling.Time(day(at))), if (at > now) startOf(day) else null)
        }
    }

    /** How many days it is until then: 1 for tomorrow, whatever the hour. */
    internal fun daysTo(at: Long, now: Long): Long = dateOf(at).toEpochDay() - dateOf(now).toEpochDay()

    /** When the day before begins. */
    internal fun dayBefore(at: Long): Long? = startOf(dateOf(at).minusDays(1))

    /** The time alone today, and otherwise with its day: "23 Dec 2026 at 14:05". */
    internal fun exactly(at: Long, now: Long): Part {
        val time = Filling.Time(time(at))
        val day = dateOf(at)
        val today = dateOf(now)
        if (day == today) return Part(time, startOf(day.plusDays(1)))
        val changesAt = if (day > today) startOf(day) else null
        return Part(words(R.string.day_and_time, Filling.Time(write(at, "dMMMyyyy")), time), changesAt)
    }

    /** A part of a sentence, and the moment at which it's another one. */
    internal class Part(val filling: Filling, val changesAt: Long?)

    private fun dateOf(at: Long): LocalDate = Instant.ofEpochMilli(at).atZone(zone).toLocalDate()

    /** Null for a day so far away that no clock can show it. Only a broken one of a computer names a moment just before it. */
    private fun startOf(day: LocalDate): Long? = day.atStartOfDay(zone).toInstant().takeIf { it <= LAST }?.toEpochMilli()

    private fun write(at: Long, parts: String): String =
        DateTimeFormatter.ofPattern(pattern(parts), locale).format(Instant.ofEpochMilli(at).atZone(zone))

    private companion object {
        val LAST: Instant = Instant.ofEpochMilli(Long.MAX_VALUE)
        const val NEAR = 6
    }
}

internal const val SECOND = 1_000L
internal const val MINUTE = 60 * SECOND
internal const val HOUR = 60 * MINUTE
internal const val DAY = 24 * HOUR

/** How long it's from one moment to a later one, and 0 if it isn't later. A computer can send any number, so nothing may overflow. */
internal fun between(from: Long, to: Long): Long =
    if (to <= from) 0 else (to - from).let { if (it < 0) Long.MAX_VALUE else it }

/** Null when no clock will ever show it. */
internal fun plus(at: Long, span: Long): Long? = (at + span).takeIf { span >= 0 && it >= at }
