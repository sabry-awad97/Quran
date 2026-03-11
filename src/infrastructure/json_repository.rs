use crate::application::QuranRepository;
use crate::domain::Surah;
use std::error::Error;
use std::fs;

pub struct JsonQuranRepository {
    file_path: String,
}

impl JsonQuranRepository {
    pub fn new(file_path: String) -> Self {
        Self { file_path }
    }
}

impl QuranRepository for JsonQuranRepository {
    fn load_surahs(&self) -> Result<Vec<Surah>, Box<dyn Error>> {
        let content = fs::read_to_string(&self.file_path)?;
        let surahs: Vec<Surah> = serde_json::from_str(&content)?;
        Ok(surahs)
    }
}
