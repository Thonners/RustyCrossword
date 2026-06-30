# Skill: Crossword Architecture and System Rules
This file contains the strict development, schema, and architectural requirements for this workspace. Every sub-agent spawned for code generation, database migration, or UI rendering must adhere to these directives.

---

# CROSSWORD APPLICATION PRODUCT & TECHNICAL REQUIREMENTS
## 1. High-Level Architecture (UPDATED)
- Multi-crate Cargo Workspace separating concerns cleanly to allow seamless code-sharing between the backend and a WebAssembly (WASM) browser frontend.
- Crate 1: `shared_models` -> Pure Rust data structures using `serde` with NO database, network, or UI dependencies. Target architecture must remain `wasm32-unknown-unknown` safe.
- Crate 2: `backend` -> Hyper-performant async REST API server written in Rust using Axum and SeaORM, talking to a PostgreSQL database.
- Crate 3: `frontend` -> A web-exclusive browser interface built with Dioxus. **CRITICAL:** Do NOT include native desktop renderer features (`desktop`, `wry`, `tao`). The target toolchain must be strictly Web-based (`wasm32`).

## 2. Data Layer Strategy (Relational + Document Hybrid)
- Core relational elements (Users, Publishers) must map cleanly to strict SQL tables using proper Primary Key and Foreign Key constraints with `ON DELETE CASCADE`.
- Highly complex, volatile hierarchical structures (The Crossword structural layout grid and the Player's real-time input progress state) will NOT be split into individual relational cell/clue child tables. Instead, they must be stored inside binary JSON (`JSONB`) columns in PostgreSQL.
- The `backend` must use SeaORM to transparently parse these JSONB structures into the native types defined within the `shared_models` crate using `serde_json`.

## 3. Detailed Data Schemas
- **User:** `id` (i32, PK), `username` (String), `password_salted_hash` (String).
- **Publisher:** `id` (i32, PK), `name` (String).
- **Crossword:** `id` (i32, PK), `publisher_id` (i32, FK to Publisher), `publication_date` (DateTimeWithTimeZone), `num_rows` (i32), `num_cols` (i32).
  - `grid_data` (JSONB column mapping to `CrosswordGrid` struct: columns, rows, nested vectors of cell metadata [is_block, clue_number, solution_letter], and structured across/down clue string vectors).
- **UserProgress:** `id` (i32, PK), `user_id` (i32, FK to User), `crossword_id` (i32, FK to Crossword). Unique composite constraint: `[user_id, crossword_id]`.
  - `current_board_state` (JSONB column mapping to `ProgressGrid` struct: tracking cell coordinates and user text value entries).
  - `elapsed_seconds` (i32), `is_completed` (bool), `updated_at` (DateTimeWithTimeZone).

## 4. Route Execution & Performance Performance Rules
- All save-progress events sent from players must be treated via an Upsert transaction block utilizing SeaORM's native `OnConflict` query builder API against the composite key. Do not make multiple database trips to check for row existence first.
- The UI layer will render crossword grids purely as vectors via native `SVG` elements. Every cell block, background element, and text indicator must rely completely on standard CSS Custom Properties (Variables) to switch colors immediately whenever a global UI Dioxus state Context signal triggers a change (supporting Light, Dark, and Sepia presets, as well as the option for the user to specify their own colour scheme).

- **BUILD SYSTEM CONSTRAINT:** All development, building, and serving of the `frontend` crate must be executed strictly via the Dioxus CLI (`dx serve --platform web`). Do NOT generate code, scripts, or instructions requiring native Linux windowing linkers or local desktop automation packages (e.g., `libxdo`, `webkit2gtk`, `gtk3`).