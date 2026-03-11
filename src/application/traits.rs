use crate::domain::Surah;
use std::error::Error;

pub trait QuranRepository {
    fn load_surahs(&self) -> Result<Vec<Surah>, Box<dyn Error>>;
}
