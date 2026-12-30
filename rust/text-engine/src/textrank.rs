//! TextRank: PageRank on the graph of similarities between sentences.

use crate::vector::{cosine, SparseVector};

/// Largest graph built. Above it only the sentences closest to the average of
/// the text are ranked, to bound the quadratic cost on modest phones.
pub const MAX_GRAPH: usize = 800;
const DAMPING: f64 = 0.85;
const MIN_SIMILARITY: f64 = 0.05;

/// Importance of each vector. Scores sum to 1 over the ranked vectors; vectors
/// left out of an oversized graph score 0.
pub fn textrank(vectors: &[SparseVector]) -> Vec<f64> {
    let mut scores = vec![0.0; vectors.len()];
    let kept = preselect(vectors);
    let n = kept.len();
    if n == 0 {
        return scores;
    }
    let mut edges: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    for i in 0..n {
        for j in i + 1..n {
            let similarity = cosine(&vectors[kept[i]], &vectors[kept[j]]);
            if similarity >= MIN_SIMILARITY {
                edges[i].push((j, similarity));
                edges[j].push((i, similarity));
            }
        }
    }
    let out: Vec<f64> = edges.iter().map(|e| e.iter().map(|(_, w)| w).sum()).collect();
    let mut rank = vec![1.0 / n as f64; n];
    for _ in 0..100 {
        let dangling: f64 = (0..n).filter(|i| out[*i] == 0.0).map(|i| rank[i]).sum();
        let base = (1.0 - DAMPING + DAMPING * dangling) / n as f64;
        let next: Vec<f64> = (0..n)
            .map(|i| base + DAMPING * edges[i].iter().map(|(j, w)| rank[*j] * w / out[*j]).sum::<f64>())
            .collect();
        let change: f64 = next.iter().zip(&rank).map(|(a, b)| (a - b).abs()).sum();
        rank = next;
        if change < 1e-9 {
            break;
        }
    }
    for (position, index) in kept.into_iter().enumerate() {
        scores[index] = rank[position];
    }
    scores
}

fn preselect(vectors: &[SparseVector]) -> Vec<usize> {
    let mut kept: Vec<usize> = (0..vectors.len()).filter(|i| !vectors[*i].is_empty()).collect();
    if kept.len() > MAX_GRAPH {
        let mut centroid = std::collections::BTreeMap::new();
        for (id, w) in vectors.iter().flatten() {
            *centroid.entry(*id).or_insert(0.0) += w;
        }
        let centroid: SparseVector = centroid.into_iter().collect();
        let closeness: Vec<f64> = vectors.iter().map(|v| cosine(v, &centroid)).collect();
        kept.sort_by(|a, b| closeness[*b].total_cmp(&closeness[*a]).then(a.cmp(b)));
        kept.truncate(MAX_GRAPH);
        kept.sort_unstable();
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_ranks_first_and_scores_sum_to_one() {
        // 0 shares a term with 1 and 2, which share nothing with each other.
        let v = vec![vec![(0, 1.0), (1, 1.0)], vec![(0, 1.0)], vec![(1, 1.0)], vec![(9, 1.0)]];
        let s = textrank(&v);
        assert!((s.iter().sum::<f64>() - 1.0).abs() < 1e-6);
        assert!(s[0] > s[1] && s[1] > s[3]);
        assert!((s[1] - s[2]).abs() < 1e-9);
    }

    #[test]
    fn degenerate_inputs() {
        assert!(textrank(&[]).is_empty());
        assert_eq!(textrank(&[vec![]]), [0.0]);
        let many: Vec<SparseVector> = (0..MAX_GRAPH + 50)
            .map(|i| vec![(0, 1.0), (1 + i as u32, 1.0)])
            .collect();
        assert_eq!(textrank(&many).iter().filter(|s| **s > 0.0).count(), MAX_GRAPH);
    }
}
