use crate::datatypes::DataType;

#[derive(Debug, Clone)]
pub struct Column {
    pub name: String,
    pub data_type: DataType,
    pub nullable: bool,
}

#[derive(Debug, Clone)]
pub struct Schema {
    pub columns: Vec<Column>,
}

#[derive(Debug, Clone)]
pub struct TableStats {
    pub row_count: usize,
}

pub trait Catalog {
    fn stats(&self, table_name: &str) -> Option<TableStats>;

    fn schema(&self, table_name: &str) -> Option<Schema>;
}
