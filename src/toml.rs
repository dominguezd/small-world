use super::card;
use std::fs::File;
use std::io::Read;
use serde::Deserialize;

#[derive(Deserialize)]
struct Format {
    card: Vec<card::Card>
}

pub fn load(filename: String) -> Result<Vec<card::Card>, Box<dyn std::error::Error>> {
    let mut file = File::open(filename)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let cards: Format = toml::from_str(&contents)?;

    return Ok(cards.card);
}