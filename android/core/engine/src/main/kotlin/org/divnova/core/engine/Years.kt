package org.divnova.core.engine

import java.math.BigDecimal
import java.math.MathContext

enum class YearUnit { YEARS, MILLIONS, BILLIONS }

data class YearGap(val number: BigDecimal, val unit: YearUnit)

/** Time between two events as it is said: exact under 10,000 years, two significant digits above. */
fun approximateYears(years: Long): YearGap {
    val exact = BigDecimal(years)
    if (years < 10_000) return YearGap(exact, YearUnit.YEARS)
    val rounded = exact.round(MathContext(2))
    val unit = when {
        rounded >= BigDecimal(1_000_000_000) -> YearUnit.BILLIONS
        rounded >= BigDecimal(1_000_000) -> YearUnit.MILLIONS
        else -> YearUnit.YEARS
    }
    val number = rounded.movePointLeft(listOf(0, 6, 9)[unit.ordinal])
    return YearGap(BigDecimal(number.stripTrailingZeros().toPlainString()), unit)
}
