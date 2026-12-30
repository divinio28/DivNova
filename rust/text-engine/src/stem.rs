//! Light stemming: merges number (and, in French, a final mute `e`). It is
//! deliberately conservative, because merging two different notions is worse for
//! a course than missing a variant.

use crate::Language;

/// Stem of a folded word.
pub fn stem(folded: &str, language: Language) -> String {
    let n = folded.chars().count();
    if n <= 3 || !folded.chars().all(|c| c.is_alphabetic() || c == '-') {
        return folded.to_string();
    }
    match language {
        Language::French => {
            let s = if let Some(base) = folded.strip_suffix("eaux") {
                format!("{base}eau")
            } else if let Some(base) = folded.strip_suffix("aux").filter(|_| n > 4) {
                format!("{base}al")
            } else {
                folded.strip_suffix(['s', 'x']).unwrap_or(folded).to_string()
            };
            if s.len() > 4 {
                s.strip_suffix('e').map(str::to_string).unwrap_or(s)
            } else {
                s
            }
        }
        Language::English => {
            if let Some(base) = folded.strip_suffix("ies").filter(|b| b.len() > 1) {
                format!("{base}y")
            } else if ["sses", "shes", "ches", "xes"].iter().any(|s| folded.ends_with(s)) {
                folded[..folded.len() - 2].to_string()
            } else if folded.ends_with("ss") || folded.ends_with("us") || folded.ends_with("is") {
                folded.to_string()
            } else {
                folded.strip_suffix('s').unwrap_or(folded).to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_number_and_gender() {
        let s = |w| stem(w, Language::French);
        assert_eq!(s("plantes"), s("plante"));
        assert_eq!(s("animaux"), s("animal"));
        assert_eq!(s("eaux"), s("eau"));
        assert_eq!(s("vertes"), s("verte"));
        assert_ne!(s("cellule"), s("cellulose"));
    }

    #[test]
    fn english_number() {
        let s = |w| stem(w, Language::English);
        assert_eq!(s("bodies"), s("body"));
        assert_eq!(s("processes"), s("process"));
        assert_eq!(s("cells"), s("cell"));
        assert_eq!(s("virus"), "virus");
        assert_eq!(s("photosynthesis"), "photosynthesis");
    }
}
