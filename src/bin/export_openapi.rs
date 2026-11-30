use std::{fs, path::Path};

use ap_mapper::api;
use anyhow::Result;

fn main() -> Result<()> {
    let openapi = api::router().into_openapi();
    let json = openapi.to_json()?;

    let output_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/openapi.json");
    fs::write(output_path, json)?;

    Ok(())
}
