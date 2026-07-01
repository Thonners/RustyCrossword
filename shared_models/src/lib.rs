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
    // Note: this field is sent by the client as a hint but is *never* trusted
    // by the backend. The authoritative value is always computed server-side
    // via `is_grid_complete`.
    pub is_completed: bool,
}

/// Returns `true` iff every non-block cell that carries a solution letter has a
/// matching (case-insensitive) entry in `progress`.
///
/// Cells where `CellMetadata::solution` is `None` (e.g. numbered cells whose
/// solution was not provided in the grid definition) are skipped — they do not
/// block completion.
///
/// This function is pure and has no I/O or allocator dependencies beyond
/// iterating the input slices, so it is safe to call from WASM (frontend) and
/// from the backend alike.
pub fn is_grid_complete(grid: &CrosswordGrid, progress: &ProgressGrid) -> bool {
    for (row_idx, row) in grid.cells.iter().enumerate() {
        for (col_idx, cell) in row.iter().enumerate() {
            // Block cells and cells without a known solution are not checked.
            let solution_char = match (cell.is_block, cell.solution) {
                (false, Some(ch)) => ch,
                _ => continue,
            };

            // Look up what the player typed into this cell.
            let user_input = progress
                .cell_entries
                .iter()
                .find(|e| e.row == row_idx as u32 && e.col == col_idx as u32)
                .and_then(|e| e.input);

            // Any cell that is empty or has the wrong letter fails completion.
            match user_input {
                Some(ch) if ch.to_ascii_uppercase() == solution_char.to_ascii_uppercase() => {}
                _ => return false,
            }
        }
    }
    true
}
