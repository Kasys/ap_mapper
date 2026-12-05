//! Exports the router's generated OpenAPI specification to the repository docs directory.

use std::{fs, path::Path};

use ap_mapper::api;
use anyhow::Result;

/// Generates the OpenAPI document from the registered API routes and writes it to docs/backend/openapi.json.
///
/// # Errors
///
/// Returns an error if OpenAPI serialization or writing the output file fails.
fn main() -> Result<()> {
    let openapi = api::router().into_openapi();
    let json = openapi.to_json()?;

    let output_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/backend/openapi.json");
    fs::write(output_path, json)?;

    Ok(())
}
