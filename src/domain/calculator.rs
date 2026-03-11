use super::models::Surah;
use rand::rng;
use rand::seq::SliceRandom;
use std::collections::HashSet;

pub struct SubsetSumCalculator;

impl SubsetSumCalculator {
    /// Count total combinations using Dynamic Programming
    pub fn count_combinations(surahs: &[Surah], target: usize) -> u128 {
        let mut dp = vec![0u128; target + 1];
        dp[0] = 1;

        for surah in surahs {
            let verses = surah.total_verses;
            if verses <= target {
                for i in (verses..=target).rev() {
                    dp[i] = dp[i].saturating_add(dp[i - verses]);
                }
            }
        }

        dp[target]
    }

    /// Generate diverse combinations by running backtracking with multiple
    /// random Surah orderings, collecting unique results from each.
    pub fn generate_combinations(
        surahs: &[Surah],
        target: usize,
        max_results: usize,
    ) -> Vec<Vec<Surah>> {
        let mut rng = rng();
        let mut all_results: Vec<Vec<Surah>> = Vec::new();
        let mut seen: HashSet<Vec<usize>> = HashSet::new();

        // Collect exactly 1 result per shuffle so every combination
        // comes from a completely different random ordering
        let max_rounds = max_results * 20;

        for _ in 0..max_rounds {
            if all_results.len() >= max_results {
                break;
            }

            let mut shuffled: Vec<Surah> = surahs.to_vec();
            shuffled.shuffle(&mut rng);

            // Only collect 1 new result from this shuffle
            let limit = all_results.len() + 1;
            let mut current = Vec::new();
            Self::backtrack(
                &shuffled,
                target,
                0,
                0,
                &mut current,
                &mut all_results,
                &mut seen,
                limit,
            );
        }

        all_results.truncate(max_results);
        all_results
    }

    fn backtrack(
        surahs: &[Surah],
        target: usize,
        start: usize,
        current_sum: usize,
        current: &mut Vec<Surah>,
        results: &mut Vec<Vec<Surah>>,
        seen: &mut HashSet<Vec<usize>>,
        max_collect: usize,
    ) {
        if results.len() >= max_collect {
            return;
        }

        if current_sum == target {
            let mut ids: Vec<usize> = current.iter().map(|s| s.id).collect();
            ids.sort();
            if seen.insert(ids) {
                let mut sorted_combo = current.clone();
                sorted_combo.sort_by_key(|s| s.id);
                results.push(sorted_combo);
            }
            return;
        }

        if current_sum > target {
            return;
        }

        for i in start..surahs.len() {
            let new_sum = current_sum + surahs[i].total_verses;
            if new_sum > target {
                continue;
            }

            current.push(surahs[i].clone());
            Self::backtrack(
                surahs,
                target,
                i + 1,
                new_sum,
                current,
                results,
                seen,
                max_collect,
            );
            current.pop();

            if results.len() >= max_collect {
                break;
            }
        }
    }
}
