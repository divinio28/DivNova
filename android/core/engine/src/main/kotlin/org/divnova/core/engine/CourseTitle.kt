package org.divnova.core.engine

private const val MAX_TITLE = 120

/**
 * Readable title made from a file name: "731536286-Sujet-Cepe-Et-Correction.pdf"
 * gives "Sujet Cepe Et Correction". Null when nothing readable is left.
 */
fun titleFromFileName(name: String): String? {
    val base = name.replace(Regex("\\.[A-Za-z0-9]{1,5}$"), "")
    // Long numbers in front come from download sites; short ones may matter ("6e", "2024").
    val trimmed = base.replace(Regex("^\\d{6,}[-_ ]+"), "")
    val spaced = if (' ' in trimmed) trimmed.replace('_', ' ') else trimmed.replace(Regex("[-_+]+"), " ")
    return cleanTitle(spaced)?.replaceFirstChar { it.uppercase() }
}

/** Title typed by the user, without line ends or useless spaces. Null when empty. */
fun cleanTitle(title: String): String? =
    title.replace(Regex("\\s+"), " ").trim().take(MAX_TITLE).trim().ifEmpty { null }
