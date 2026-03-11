use super::models::Surah;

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

    /// Generate actual combinations using Backtracking
    pub fn generate_combinations(
        surahs: &[Surah],
        target: usize,
        max_results: usize,
    ) -> Vec<Vec<Surah>> {
        let mut results = Vec::new();
        let mut current = Vec::new();

        Self::backtrack(
            surahs,
            target,
            0,
            0,
            &mut current,
            &mut results,
            max_results,
        );

        results
    }

    fn backtrack(
        surahs: &[Surah],
        target: usize,
        start: usize,
        current_sum: usize,
        current: &mut Vec<Surah>,
        results: &mut Vec<Vec<Surah>>,
        max_results: usize,
    ) {
        if results.len() >= max_results {
            return;
        }

        if current_sum == target {
            results.push(current.clone());
            return;
        }

        if current_sum > target {
            return;
        }

        for i in start..surahs.len() {
            if results.len() >= max_results {
                break;
            }

            current.push(surahs[i].clone());
            Self::backtrack(
                surahs,
                target,
                i + 1,
                current_sum + surahs[i].total_verses,
                current,
                results,
                max_results,
            );
            current.pop();
        }
    }
}
