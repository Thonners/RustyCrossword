use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CellMetadata {
    pub is_block: bool,
    pub clue_number: Option<u32>,
    pub solution: Option<char>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CrosswordGrid {
    pub columns: u32,
    pub rows: u32,
    pub cells: Vec<Vec<CellMetadata>>,
    pub across_clues: Vec<String>,
    pub down_clues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CellProgress {
    pub row: u32,
    pub col: u32,
    pub input: Option<char>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProgressGrid {
    pub cell_entries: Vec<CellProgress>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncProgressDTO {
    pub crossword_id: i32,
    pub progress: ProgressGrid,
    pub elapsed_seconds: i32,
    pub is_completed: bool,
}
