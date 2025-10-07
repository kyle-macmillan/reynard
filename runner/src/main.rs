use example_db::DuckDbCatalog;
use optimizer_core::catalog::Catalog;
use std::path::Path;

fn main() {
    println!("Running DuckDB Catalog example...");

    // Define the path for our temporary database
    let db_path = Path::new("data/tpc-h.db");

    let catalog = DuckDbCatalog::from_path(db_path).unwrap();
    let schema = catalog.schema("nation").expect("Schema should be found");
    let stats = catalog.stats("nation").expect("Stats should be found");

    println!("{:?}", schema);
    println!("States for schema: {:?}", stats);
}
