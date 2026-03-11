use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Surah {
    pub id: usize,
    pub name: String,
    pub total_verses: usize,
}

#[derive(Debug, Clone)]
pub struct CombinationResult {
    pub total_count: u128,
    pub combinations: Vec<Vec<Surah>>,
}
