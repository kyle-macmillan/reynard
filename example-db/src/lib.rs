use duckdb::{Connection, Result};
use optimizer_core::catalog::{Catalog, Column, Schema, TableStats};
use optimizer_core::datatypes::DataType;
use std::path::Path;

/// A `Catalog` implementation that sources its metadata from a DuckDB instance.
pub struct DuckDbCatalog {
    conn: Connection,
}

impl DuckDbCatalog {
    pub fn new() -> Result<Self> {
        let conn = Connection::open_in_memory()?;

        conn.execute(
            "CREATE TABLE users (id INTEGER, name VARCHAR, is_premium BOOLEAN);",
            [],
        )?;
        conn.execute(
            "INSERT INTO users VALUES (1, 'Alice', true), (2, 'Bob', false);",
            [],
        )?;

        Ok(Self { conn })
    }

    pub fn from_connection(conn: Connection) -> Self {
        Self { conn }
    }

    pub fn from_path(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        Ok(Self { conn })
    }
}

impl Catalog for DuckDbCatalog {
    fn stats(&self, table_name: &str) -> Option<TableStats> {
        let query = format!("SELECT COUNT(*) FROM {};", table_name);
        let mut stmt = self.conn.prepare(&query).ok()?;

        let row_count: Result<usize> = stmt.query_row([], |row| row.get(0));

        row_count.ok().map(|count| TableStats { row_count: count })
    }

    fn schema(&self, table_name: &str) -> Option<Schema> {
        let query = format!("PRAGMA table_info('{}');", table_name);
        let mut stmt = match self.conn.prepare(&query) {
            Ok(stmt) => stmt,
            Err(e) => {
                eprintln!("Failed to prepare query '{}: {}", query, e);
                return None;
            }
        };

        let columns_iter = stmt
            .query_map([], |row| {
                let name: String = row.get(1)?;
                let type_str: String = row.get(2)?;
                let not_null: bool = row.get(3)?;

                let data_type = duckdb_type_to_optimizer_type(&type_str);

                Ok(Column {
                    name,
                    data_type,
                    nullable: !not_null,
                })
            })
            .ok()?;

        let columns: Vec<Column> = columns_iter.filter_map(Result::ok).collect();

        if columns.is_empty() {
            None // Table doesn't exist or has no columns
        } else {
            Some(Schema { columns })
        }
    }
}

fn duckdb_type_to_optimizer_type(type_str: &str) -> DataType {
    match type_str.to_uppercase().as_str() {
        "INTEGER" | "BIGINT" | "SMALLINT" => DataType::Integer,
        "VARCHAR" | "TEXT" => DataType::String,
        "BOOLEAN" => DataType::Boolean,
        _ => {
            // For simplicity, default to String for unknown types.
            // A real implementation would be more robust.
            eprintln!(
                "Warning: Unknown DuckDB type '{}', defaulting to String.",
                type_str
            );
            DataType::String
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_duckdb_catalog_from_file() {
        let db_path = Path::new("../data/tpc-h.db");
        let catalog = DuckDbCatalog::from_path(db_path).unwrap();
        let schema = catalog.schema("nation").expect("Schema should be found");
        let stats = catalog.stats("nation").expect("Stats should be found");

        println!("{:?}", schema);
        println!("States for schema: {:?}", stats);
    }
}
