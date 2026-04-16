use rusqlite::{Connection, Result, Row};
use std::path::Path;
use serde::{Deserialize, Serialize};

/// Species definition loaded from JSON and stored in database
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Species {
    pub id: String,
    pub name: String,
    pub element: String,
    pub rarity: String,
    pub asset_dir: String,
    pub description: String,
}

impl Species {
    /// Try to create a Species from a database row
    pub fn from_row(row: &Row) -> Result<Species, rusqlite::Error> {
        Ok(Species {
            id: row.get("id")?,
            name: row.get("name")?,
            element: row.get("element")?,
            rarity: row.get("rarity")?,
            asset_dir: row.get("asset_dir")?,
            description: row.get("description")?,
        })
    }
}

/// Initialize the SQLite database in the given directory, creating tables if missing.
pub fn init_db(data_dir: &Path) -> Result<Connection> {
    std::fs::create_dir_all(data_dir).expect("Failed to create database directory");
    let db_path = data_dir.join("sprites.db");
    println!("Database path: {:?}", db_path);

    let conn = Connection::open(db_path)?;

    // Create tables
    create_tables(&conn)?;

    Ok(conn)
}

/// Create all required tables if they don't exist
fn create_tables(conn: &Connection) -> Result<()> {
    // sprite_species table (static data, loaded from JSON)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS sprite_species (
            id          TEXT PRIMARY KEY,
            name        TEXT NOT NULL,
            element     TEXT NOT NULL,
            rarity      TEXT NOT NULL,
            asset_dir   TEXT NOT NULL,
            description TEXT
        )",
        [],
    )?;

    // sprite_instances table (player's caught sprites)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS sprite_instances (
            id            INTEGER PRIMARY KEY AUTOINCREMENT,
            species_id    TEXT NOT NULL REFERENCES sprite_species(id),
            nickname      TEXT,
            caught_at     INTEGER NOT NULL,
            caught_from   TEXT NOT NULL,
            is_companion  INTEGER NOT NULL DEFAULT 0
        )",
        [],
    )?;

    // encounter_cooldowns table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS encounter_cooldowns (
            hostname      TEXT PRIMARY KEY,
            last_spawn_at INTEGER NOT NULL
        )",
        [],
    )?;

    // habitats table (cached habitat pools)
    conn.execute(
        "CREATE TABLE IF NOT EXISTS habitats (
            hostname     TEXT PRIMARY KEY,
            pool_json    TEXT NOT NULL,
            created_at   INTEGER NOT NULL
        )",
        [],
    )?;

    println!("Database tables created/verified");
    Ok(())
}

/// Load species data from an embedded JSON string into the database.
pub fn load_species_from_str(conn: &Connection, json_content: &str) -> Result<()> {
    let species_list: Vec<Species> = serde_json::from_str(json_content)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let count = species_list.len();

    // Clear existing species data (for idempotent reload)
    conn.execute("DELETE FROM sprite_species", [])?;

    // Insert each species
    for species in &species_list {
        conn.execute(
            "INSERT INTO sprite_species (id, name, element, rarity, asset_dir, description)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            [
                &species.id,
                &species.name,
                &species.element,
                &species.rarity,
                &species.asset_dir,
                &species.description,
            ],
        )?;
    }

    println!("Loaded {} species into database", count);
    Ok(())
}

/// Get all species from the database
pub fn get_all_species(conn: &Connection) -> Result<Vec<Species>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT * FROM sprite_species ORDER BY id")?;
    let species_iter = stmt.query_map([], |row| Species::from_row(row))?;

    let mut species = Vec::new();
    for s in species_iter {
        species.push(s?);
    }
    Ok(species)
}

/// Get the last spawn time for a hostname
pub fn get_last_spawn_time(conn: &Connection, hostname: &str) -> Result<Option<i64>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT last_spawn_at FROM encounter_cooldowns WHERE hostname = ?1")?;
    let mut rows = stmt.query([hostname])?;

    if let Some(row) = rows.next()? {
        Ok(Some(row.get(0)?))
    } else {
        Ok(None)
    }
}

/// Update the last spawn time for a hostname
pub fn set_last_spawn_time(conn: &Connection, hostname: &str, timestamp: i64) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT OR REPLACE INTO encounter_cooldowns (hostname, last_spawn_at) VALUES (?1, ?2)",
        [hostname, &timestamp.to_string()],
    )?;
    Ok(())
}

/// Get cached habitat pool for a hostname
pub fn get_cached_pool(conn: &Connection, hostname: &str) -> Result<Option<String>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT pool_json FROM habitats WHERE hostname = ?1")?;
    let mut rows = stmt.query([hostname])?;

    if let Some(row) = rows.next()? {
        Ok(Some(row.get(0)?))
    } else {
        Ok(None)
    }
}

/// Insert a caught sprite into sprite_instances. Returns the new row id.
pub fn insert_sprite_instance(
    conn: &Connection,
    species_id: &str,
    caught_from: &str,
    caught_at: i64,
) -> Result<i64, rusqlite::Error> {
    conn.execute(
        "INSERT INTO sprite_instances (species_id, nickname, caught_at, caught_from, is_companion)
         VALUES (?1, NULL, ?2, ?3, 0)",
        rusqlite::params![species_id, caught_at, caught_from],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Cache a habitat pool for a hostname
pub fn cache_pool(conn: &Connection, hostname: &str, pool_json: &str, timestamp: i64) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT OR REPLACE INTO habitats (hostname, pool_json, created_at) VALUES (?1, ?2, ?3)",
        [hostname, pool_json, &timestamp.to_string()],
    )?;
    Ok(())
}

/// Simple test function to verify database operations
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_db_initialization() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = Connection::open(&db_path).unwrap();

        // Create tables
        create_tables(&conn).unwrap();

        // Verify tables exist by querying schema
        let mut stmt = conn.prepare(
            "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name"
        ).unwrap();
        let tables: Vec<String> = stmt.query_map([], |row| row.get(0)).unwrap()
            .collect::<Result<Vec<_>, _>>().unwrap();

        assert!(tables.contains(&"sprite_species".to_string()));
        assert!(tables.contains(&"sprite_instances".to_string()));
        assert!(tables.contains(&"encounter_cooldowns".to_string()));
        assert!(tables.contains(&"habitats".to_string()));
    }
}