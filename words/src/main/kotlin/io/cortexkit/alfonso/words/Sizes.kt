package io.cortexkit.alfonso.words

import java.math.BigDecimal
import java.math.RoundingMode
import java.util.Locale
import kotlin.math.roundToLong

/** The size of a file as a person reads it: "812 bytes", "4 KB", "1.2 MB". A thousand bytes are a KB, as Android counts them. */
fun size(bytes: Long): Sentence {
    val kilobytes = tenths(bytes, KILOBYTE).roundToLong()
    return when {
        bytes < KILOBYTE -> count(R.plurals.size_bytes, maxOf(0, bytes))
        kilobytes < 1_000 -> say(R.string.size_kb, number(kilobytes))
        bytes < GIGABYTE -> say(R.string.size_mb, Filling.Decimal(tenths(bytes, MEGABYTE)))
        else -> say(R.string.size_gb, Filling.Decimal(tenths(bytes, GIGABYTE)))
    }
}

internal fun sized(bytes: Long): Filling = Filling.Words(size(bytes))

/**
 * Money that the core counts in billionths of a dollar: "$14.20", and "<$0.01" for less than half a cent, because "$0.00" would say
 * that nothing was spent. It's always in dollars; only the number is written as the person's language does it.
 */
fun dollars(nanoUsd: Long): Sentence = money(BigDecimal.valueOf(nanoUsd, NANO), R.string.money_dollars, CENTS)

internal fun inDollars(nanoUsd: Long): Filling = Filling.Words(dollars(nanoUsd))

/**
 * An amount as a provider has reported it: "$12.40", "€3.00", "250 credits". The name of a unit that this app doesn't know is the
 * provider's own word and is marked as that. Null when the number makes no sense.
 *
 * @param exponent how many digits of the number stand behind the point.
 */
fun amount(minor: Long, exponent: Long, unit: String): Sentence? {
    if (exponent !in 0..MOST_DIGITS) return null
    val amount = BigDecimal.valueOf(minor, exponent.toInt())
    val currency = unit.uppercase(Locale.ROOT)
    currencyWords(currency)?.let { return money(amount, it, if (currency == "JPY") 0 else CENTS) }
    val short = amount.setScale(CENTS, RoundingMode.HALF_UP).stripTrailingZeros()
    val number = Filling.Amount(if (short.scale() < 0) short.setScale(0) else short)
    return when (unit.lowercase(Locale.ROOT)) {
        "credit", "credits" -> say(if (short.compareTo(BigDecimal.ONE) == 0) R.string.amount_credit else R.string.amount_credits, number)
        else -> quoted(unit)?.let { say(R.string.amount_other, number, it) }
    }
}

/** A sentence can name a cost smaller than a cent: keep all of the reported precision. */
internal fun sentenceMoney(nanos: ULong, currency: String): Sentence {
    val exact = BigDecimal(nanos.toString()).movePointLeft(NANO).stripTrailingZeros()
    val number = Filling.Amount(exact.setScale(maxOf(CENTS, exact.scale())))
    return currencyWords(currency)?.let { say(it, number) }
        ?: quoted(currency)?.let { say(R.string.amount_other, number, it) }
        ?: say(R.string.name_alone, number)
}

private fun currencyWords(currency: String): Int? = when (currency) {
    "USD" -> R.string.money_dollars
    "EUR" -> R.string.money_euros
    "GBP" -> R.string.money_pounds
    "JPY" -> R.string.money_yen
    "CNY" -> R.string.money_yuan
    "CHF" -> R.string.money_francs
    "CAD" -> R.string.money_canadian
    "AUD" -> R.string.money_australian
    else -> null
}

private fun money(amount: BigDecimal, words: Int, digits: Int): Sentence {
    val rounded = amount.abs().setScale(digits, RoundingMode.HALF_UP)
    val written = say(words, Filling.Amount(rounded))
    return when {
        rounded.signum() == 0 && amount.signum() > 0 -> say(R.string.money_less, Filling.Words(say(words, Filling.Amount(BigDecimal.ONE.movePointLeft(digits)))))
        rounded.signum() != 0 && amount.signum() < 0 -> say(R.string.money_below, Filling.Words(written))
        else -> written
    }
}

/**
 * How much of something is used, with one digit behind the point if it needs it: "37.5%". It's rounded here and nowhere before.
 *
 * It says 0 and 100 only when that is so. A limit with 99.97 percent used still lets something through.
 */
fun percentUsed(percent: Double): Sentence = percentIn(percent, steps = 10)

/** A part from 0 to 1 as whole percent, for the narrow place inside a ring: "63%". It says 0 and 100 only when that is so. */
fun wholePercent(part: Double): Sentence = percentIn(part * 100, steps = 1)

/** @param steps of one percent: 10 for one digit behind the point. */
private fun percentIn(percent: Double, steps: Int): Sentence {
    // A number that isn't one can't be rounded either.
    val exact = if (percent.isFinite()) percent else 0.0
    val rounded = (exact * steps).roundToLong() / steps.toDouble()
    val shown = when {
        rounded == 0.0 && exact > 0 -> 1.0 / steps
        rounded == 100.0 && exact < 100 -> 100 - 1.0 / steps
        else -> rounded
    }
    return say(R.string.percent, Filling.Decimal(shown))
}

private const val NANO = 9
private const val CENTS = 2
private const val MOST_DIGITS = 18L

/** How much of a file has arrived: "84 of 231 MB". A smaller or a much larger one has the unit at both numbers. */
internal fun loaded(received: Long, total: Long): Sentence {
    val here = received.coerceIn(0, maxOf(0, total))
    return if (total in MEGABYTE..<GIGABYTE) say(R.string.programs_mb_of, number(whole(here)), number(whole(total)))
    else say(R.string.programs_size_of, sized(here), sized(total))
}

private fun whole(bytes: Long) = (bytes.toDouble() / MEGABYTE).roundToLong()

private fun tenths(bytes: Long, unit: Long) = (bytes.toDouble() / unit * 10).roundToLong() / 10.0

private const val KILOBYTE = 1_000L
private const val MEGABYTE = 1_000 * KILOBYTE
private const val GIGABYTE = 1_000 * MEGABYTE

/** A number of tokens in as few letters as possible: "594", "18.2k", "1.24M". The core gives it whole, so it's rounded only here. */
fun tokens(count: Long): Sentence {
    val thousands = rounded(count, 1_000, 10)
    return when {
        count < 1_000 -> say(R.string.name_alone, number(maxOf(0, count)))
        thousands < 1_000 -> say(R.string.tokens_thousands, Filling.Decimal(thousands))
        else -> say(R.string.tokens_millions, Filling.Decimal(rounded(count, 1_000_000, 100)))
    }
}

/** A part of a whole, rounded like [percentUsed]: "62%", "99.9%". 1.0 is the whole. */
fun percent(part: Double): Sentence = percentUsed((part * 100).coerceIn(0.0, 1e12))

/** @param steps 10 for one decimal, 100 for two. */
private fun rounded(count: Long, unit: Long, steps: Int) = (count.toDouble() / unit * steps).roundToLong() / steps.toDouble()
