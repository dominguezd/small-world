use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Card {
    pub title: String,
    pub monster_type: String,
    pub attribute: String,
    pub level: i32,
    pub attack: i32,
    pub defense: i32
}
