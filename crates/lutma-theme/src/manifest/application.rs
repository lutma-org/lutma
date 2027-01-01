use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ApplicationManifest {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub category: String,
}
