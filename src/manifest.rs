use serde_json::{json, Value};
use std::{fs, io::Read, path::Path};

#[derive(Debug, PartialEq)]
pub struct Review {
    pub summary: Value,
    // Keep the full file for the approval check, never send it over IPC.
    original: Vec<u8>,
}

pub fn review(dir: &Path) -> Result<Review, Box<dyn std::error::Error>> {
    let manifest = dir.join("manifest.json");
    if !dir.is_absolute() || !manifest.is_file() || manifest.metadata()?.len() > 1_048_576 {
        return Err("Select a folder containing a manifest.json file up to 1 MB.".into());
    }
    let mut original = Vec::new();
    fs::File::open(manifest)?
        .take(1_048_577)
        .read_to_end(&mut original)?;
    if original.len() > 1_048_576 {
        return Err("Oversize manifest.".into());
    }
    let m: Value = serde_json::from_slice(
        original
            .strip_prefix(&[0xef, 0xbb, 0xbf])
            .unwrap_or(&original),
    )?;
    if m["manifest_version"] != 3
        || m["name"].as_str().is_none_or(str::is_empty)
        || m["version"].as_str().is_none_or(str::is_empty)
    {
        return Err("Vale accepts unpacked Manifest V3 extensions with a name and version.".into());
    }
    let mut access = std::collections::BTreeSet::new();
    for key in [
        "permissions",
        "host_permissions",
        "optional_permissions",
        "optional_host_permissions",
    ] {
        for item in m[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            access.insert(item);
        }
    }
    for script in m["content_scripts"].as_array().into_iter().flatten() {
        for entry in script["matches"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            access.insert(entry);
        }
    }
    Ok(Review {
        summary: json!({"name":m["name"],"version":m["version"],"access":access,"path":dir}),
        original,
    })
}
