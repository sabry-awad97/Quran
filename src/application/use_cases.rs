use super::traits::QuranRepository;
use crate::domain::{CombinationResult, SubsetSumCalculator};
use std::error::Error;

pub struct FindCombinationsUseCase {
    repository: Box<dyn QuranRepository>,
}

impl FindCombinationsUseCase {
    pub fn new(repository: Box<dyn QuranRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(
        &self,
        target: usize,
        max_results: usize,
    ) -> Result<CombinationResult, Box<dyn Error>> {
        let surahs = self.repository.load_surahs()?;

        let total_count = SubsetSumCalculator::count_combinations(&surahs, target);
        let combinations = SubsetSumCalculator::generate_combinations(&surahs, target, max_results);

        Ok(CombinationResult {
            total_count,
            combinations,
        })
    }
}
