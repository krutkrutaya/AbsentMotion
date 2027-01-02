//! Fuzzy scoring and ranked search helper for effect browser, command palette, and media bin.

/// Scores how well `query` matches `candidate` (higher is better; `0` means no match).
pub fn fuzzy_match_score(query: &str, candidate: &str) -> u32 {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return 1;
    }
    let c = candidate.to_ascii_lowercase();
    if c == q {
        return 200;
    }
    if c.starts_with(&q) {
        return 150;
    }
    if let Some(pos) = c.find(&q) {
        let word_boundary = pos == 0 || !c.as_bytes()[pos - 1].is_ascii_alphanumeric();
        return if word_boundary { 120 } else { 90 };
    }
    // Subsequence match with consecutive bonus.
    let mut score = 0u32;
    let mut q_chars = q.chars().peekable();
    let mut prev_hit = false;
    for ch in c.chars() {
        if let Some(&qc) = q_chars.peek() {
            if ch == qc {
                score += if prev_hit { 12 } else { 6 };
                prev_hit = true;
                q_chars.next();
            } else {
                prev_hit = false;
            }
        } else {
            break;
        }
    }
    if q_chars.peek().is_none() {
        score.max(1)
    } else {
        0
    }
}

/// Filters and ranks items by `fuzzy_match_score`, preserving relative order on ties.
pub fn rank_items<'a>(query: &str, items: &'a [&'a str]) -> Vec<&'a str> {
    let mut scored: Vec<(u32, usize, &'a str)> = items
        .iter()
        .enumerate()
        .filter_map(|(i, &s)| {
            let sc = fuzzy_match_score(query, s);
            if sc > 0 {
                Some((sc, i, s))
            } else {
                None
            }
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, _, s)| s).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_exact_prefix_and_subsequence() {
        let items = ["Gaussian Blur", "Blur", "Motion Blur", "Unsharp Mask"];
        let ranked = rank_items("blur", &items);
        assert_eq!(ranked[0], "Blur");
        assert!(ranked.contains(&"Gaussian Blur"));
        assert!(!ranked.contains(&"Unsharp Mask"));
    }
}
