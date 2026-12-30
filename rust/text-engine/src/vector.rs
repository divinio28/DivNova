//! TF-IDF weighting and cosine similarity on sparse vectors.

use std::collections::{BTreeMap, HashMap, HashSet};

/// Sparse vector: `(term id, weight)` sorted by term id.
pub type SparseVector = Vec<(u32, f64)>;

/// TF-IDF model fitted on a set of token lists.
#[derive(Debug, Clone, Default)]
pub struct TfIdf {
    vocabulary: HashMap<String, u32>,
    idf: Vec<f64>,
}

impl TfIdf {
    /// Learns the vocabulary and the smoothed idf `ln((1+n)/(1+df)) + 1`.
    pub fn fit<S: AsRef<str>>(documents: &[Vec<S>]) -> Self {
        let mut vocabulary: HashMap<String, u32> = HashMap::new();
        let mut df: Vec<usize> = Vec::new();
        for document in documents {
            let mut seen = HashSet::new();
            for term in document {
                let id = *vocabulary.entry(term.as_ref().to_string()).or_insert_with(|| {
                    df.push(0);
                    (df.len() - 1) as u32
                });
                if seen.insert(id) {
                    df[id as usize] += 1;
                }
            }
        }
        let n = documents.len() as f64;
        let idf = df.iter().map(|d| ((1.0 + n) / (1.0 + *d as f64)).ln() + 1.0).collect();
        Self { vocabulary, idf }
    }

    /// Unit-length vector of a token list; unknown terms are ignored.
    pub fn transform<S: AsRef<str>>(&self, terms: &[S]) -> SparseVector {
        let mut counts: BTreeMap<u32, f64> = BTreeMap::new();
        for term in terms {
            if let Some(id) = self.vocabulary.get(term.as_ref()) {
                *counts.entry(*id).or_default() += 1.0;
            }
        }
        let mut vector: SparseVector = counts
            .into_iter()
            .map(|(id, tf)| (id, tf * self.idf[id as usize]))
            .collect();
        let norm = vector.iter().map(|(_, w)| w * w).sum::<f64>().sqrt();
        if norm > 0.0 {
            vector.iter_mut().for_each(|(_, w)| *w /= norm);
        }
        vector
    }
}

/// Cosine similarity; 0 when either vector is empty.
pub fn cosine(a: &SparseVector, b: &SparseVector) -> f64 {
    let (mut i, mut j, mut dot) = (0, 0, 0.0);
    while i < a.len() && j < b.len() {
        match a[i].0.cmp(&b[j].0) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                dot += a[i].1 * b[j].1;
                i += 1;
                j += 1;
            }
        }
    }
    let norm = |v: &SparseVector| v.iter().map(|(_, w)| w * w).sum::<f64>().sqrt();
    let denominator = norm(a) * norm(b);
    if denominator > 0.0 {
        dot / denominator
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idf_matches_a_hand_computation() {
        // "a" is in 2 of 2 documents: idf = ln(3/3)+1 = 1. "b" in 1 of 2: ln(3/2)+1.
        let model = TfIdf::fit(&[vec!["a", "b"], vec!["a"]]);
        let v = model.transform(&["a", "b"]);
        let b = 1.5f64.ln() + 1.0;
        let norm = (1.0 + b * b).sqrt();
        assert!((v[0].1 - 1.0 / norm).abs() < 1e-12);
        assert!((v[1].1 - b / norm).abs() < 1e-12);
    }

    #[test]
    fn cosine_bounds() {
        let a = vec![(0, 1.0), (2, 2.0)];
        assert!((cosine(&a, &a) - 1.0).abs() < 1e-12);
        assert_eq!(cosine(&a, &vec![(1, 5.0)]), 0.0);
        assert_eq!(cosine(&a, &vec![]), 0.0);
        // (1,1)·(1,0) = cos 45°
        assert!((cosine(&vec![(0, 1.0), (1, 1.0)], &vec![(0, 1.0)]) - 0.5f64.sqrt()).abs() < 1e-12);
    }
}
