use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
pub struct ThemeManifest {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub source: ThemeSource,
    pub variants: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct ThemeSource {
    #[serde(rename = "type")]
    pub source_type: String,
    pub repository: String,
    #[serde(rename = "ref")]
    pub git_ref: String,
}
