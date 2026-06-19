//! Results exporting and reporting engine for DiffScan.
//!
//! Handles formatting and writing scan outputs into JSON, CSV, XML, Markdown,
//! and premium glassmorphic HTML reports.

use crate::errors::{DiffScanError, Result};
use crate::metadata::FileResult;
use csv::Writer as CsvWriter;
use quick_xml::se::to_string as to_xml_string;
use serde::Serialize;
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Filters file results when exporting.
#[derive(Debug, Clone, Default)]
pub struct ExportFilter {
    /// Export only duplicate files.
    pub duplicates_only: bool,
    /// Export only modified files (folder comparison mode).
    pub modified_only: bool,
    /// Export only similar files.
    pub similar_only: bool,
    /// Export only unique files.
    pub unique_only: bool,
    /// Export only failed/skipped files.
    pub failed_only: bool,
    /// Export only files with these specific extensions.
    pub extensions: Option<Vec<String>>,
    /// Export only files with size >= min_size.
    pub min_size: Option<u64>,
    /// Export only files with size <= max_size.
    pub max_size: Option<u64>,
}

impl ExportFilter {
    /// Returns `true` if the file result matches the filtering criteria.
    pub fn matches(&self, file: &FileResult) -> bool {
        if self.duplicates_only && file.status != "Duplicate" {
            return false;
        }
        if self.modified_only && file.status != "Modified" {
            return false;
        }
        if self.similar_only && file.status != "Similar" {
            return false;
        }
        if self.unique_only && file.status == "Duplicate" {
            return false;
        }
        if self.failed_only && file.status != "Failed" {
            return false;
        }

        if let Some(ref exts) = self.extensions {
            let file_ext = file.extension.as_ref().map(|e| e.to_lowercase());
            match file_ext {
                Some(ext) => {
                    let mut found = false;
                    for target in exts {
                        if ext == target.trim_start_matches('.').to_lowercase() {
                            found = true;
                            break;
                        }
                    }
                    if !found {
                        return false;
                    }
                }
                None => {
                    return false;
                }
            }
        }

        if let Some(min) = self.min_size
            && file.size < min
        {
            return false;
        }
        if let Some(max) = self.max_size
            && file.size > max
        {
            return false;
        }

        true
    }
}

/// Exports a slice of `FileResult` items into the designated file path and format.
///
/// Supported formats include:
/// - `json`: Formatted JSON list of files.
/// - `csv`: Flat CSV spreadsheet table.
/// - `xml`: XML structured hierarchy wrapped in `<DiffScanReport>`.
/// - `md` / `markdown`: Formatted markdown tables.
/// - `html`: Modern high-aesthetic HTML dashboard visualization.
pub fn export_results(
    files: &[FileResult],
    dest_path: &Path,
    format: &str,
    filter: &ExportFilter,
) -> Result<()> {
    let filtered_files: Vec<&FileResult> = files.iter().filter(|f| filter.matches(f)).collect();

    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| DiffScanError::Io {
            path: parent.to_path_buf(),
            source: e,
        })?;
    }

    let mut file = File::create(dest_path).map_err(|e| DiffScanError::Io {
        path: dest_path.to_path_buf(),
        source: e,
    })?;

    match format.to_lowercase().as_str() {
        "json" => {
            serde_json::to_writer_pretty(&mut file, &filtered_files)
                .map_err(|e| DiffScanError::Serialization(e.to_string()))?;
        }
        "csv" => {
            let mut writer = CsvWriter::from_writer(file);
            for f in filtered_files {
                #[derive(Serialize)]
                struct CsvRow {
                    id: String,
                    status: String,
                    path: String,
                    name: String,
                    extension: Option<String>,
                    size: u64,
                    created_at: String,
                    modified_at: String,
                    accessed_at: String,
                    mime_type: String,
                    hashes: String,
                    similarity_score: Option<f64>,
                    duplicate_group: Option<String>,
                    is_hidden: bool,
                    is_system: bool,
                    is_readonly: bool,
                    owner: Option<String>,
                    permissions: Option<String>,
                }

                let row = CsvRow {
                    id: f.id.clone(),
                    status: f.status.clone(),
                    path: f.path.clone(),
                    name: f.name.clone(),
                    extension: f.extension.clone(),
                    size: f.size,
                    created_at: f.created_at.map(|t| t.to_rfc3339()).unwrap_or_default(),
                    modified_at: f.modified_at.map(|t| t.to_rfc3339()).unwrap_or_default(),
                    accessed_at: f.accessed_at.map(|t| t.to_rfc3339()).unwrap_or_default(),
                    mime_type: f.mime_type.clone(),
                    hashes: serde_json::to_string(&f.hashes).unwrap_or_default(),
                    similarity_score: f.similarity_score,
                    duplicate_group: f.duplicate_group.clone(),
                    is_hidden: f.metadata.is_hidden,
                    is_system: f.metadata.is_system,
                    is_readonly: f.metadata.is_readonly,
                    owner: f.metadata.owner.clone(),
                    permissions: f.metadata.permissions.clone(),
                };
                writer
                    .serialize(row)
                    .map_err(|e| DiffScanError::Serialization(e.to_string()))?;
            }
            writer.flush().map_err(DiffScanError::GeneralIo)?;
        }
        "xml" => {
            #[derive(Serialize)]
            #[serde(rename = "DiffScanReport")]
            struct XmlReport<'a> {
                #[serde(rename = "File")]
                files: Vec<&'a FileResult>,
            }
            let report = XmlReport {
                files: filtered_files,
            };
            let xml_str =
                to_xml_string(&report).map_err(|e| DiffScanError::Serialization(e.to_string()))?;
            file.write_all(xml_str.as_bytes())
                .map_err(|e| DiffScanError::Io {
                    path: dest_path.to_path_buf(),
                    source: e,
                })?;
        }
        "md" | "markdown" => {
            let mut md = String::new();
            md.push_str("# DiffScan File Scan Report\n\n");
            md.push_str(&format!(
                "*Exported on: {}*\n\n",
                chrono::Utc::now().to_rfc2822()
            ));
            md.push_str("| File Name | Path | Size (Bytes) | Status | Group | Hashes |\n");
            md.push_str("| --- | --- | --- | --- | --- | --- |\n");

            for f in filtered_files {
                let hash_strs: Vec<String> = f
                    .hashes
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, v))
                    .collect();
                md.push_str(&format!(
                    "| `{}` | `{}` | {} | **{}** | {} | `{}` |\n",
                    f.name,
                    f.path,
                    f.size,
                    f.status,
                    f.duplicate_group.as_deref().unwrap_or("-"),
                    hash_strs.join(", ")
                ));
            }
            file.write_all(md.as_bytes())
                .map_err(|e| DiffScanError::Io {
                    path: dest_path.to_path_buf(),
                    source: e,
                })?;
        }
        "html" => {
            let mut html = String::new();
            html.push_str(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>DiffScan Analysis Report</title>
    <link href="https://fonts.googleapis.com/css2?family=Outfit:wght@300;400;600;800&family=JetBrains+Mono&display=swap" rel="stylesheet">
    <style>
        :root {
            --bg: #0a0e17;
            --surface: #121824;
            --primary: #4f46e5;
            --primary-glow: rgba(79, 70, 229, 0.15);
            --text: #f3f4f6;
            --text-secondary: #9ca3af;
            --border: #1f293d;
            --status-dup: #ef4444;
            --status-sim: #f59e0b;
            --status-uni: #10b981;
        }
        body {
            background-color: var(--bg);
            color: var(--text);
            font-family: 'Outfit', sans-serif;
            margin: 0;
            padding: 2rem;
            display: flex;
            flex-direction: column;
            align-items: center;
        }
        .container {
            width: 100%;
            max-width: 1200px;
        }
        header {
            margin-bottom: 2rem;
            text-align: center;
        }
        h1 {
            font-size: 2.5rem;
            font-weight: 800;
            margin: 0;
            background: linear-gradient(135deg, #a5b4fc 0%, #6366f1 100%);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
        }
        p.subtitle {
            color: var(--text-secondary);
            margin-top: 0.5rem;
        }
        .table-container {
            background-color: var(--surface);
            border: 1px solid var(--border);
            border-radius: 12px;
            overflow-x: auto;
            box-shadow: 0 10px 30px rgba(0,0,0,0.5);
        }
        table {
            width: 100%;
            border-collapse: collapse;
            text-align: left;
        }
        th, td {
            padding: 1rem 1.5rem;
            border-bottom: 1px solid var(--border);
        }
        th {
            background-color: rgba(255, 255, 255, 0.02);
            color: var(--text-secondary);
            font-weight: 600;
            text-transform: uppercase;
            font-size: 0.8rem;
            letter-spacing: 0.05em;
        }
        tr:hover {
            background-color: rgba(255, 255, 255, 0.01);
        }
        code {
            font-family: 'JetBrains Mono', monospace;
            background-color: rgba(0,0,0,0.3);
            padding: 0.2rem 0.4rem;
            border-radius: 4px;
            font-size: 0.9rem;
        }
        .status-badge {
            display: inline-block;
            padding: 0.25rem 0.75rem;
            border-radius: 9999px;
            font-size: 0.8rem;
            font-weight: 600;
        }
        .status-duplicate { background-color: rgba(239, 68, 68, 0.15); color: #f87171; }
        .status-similar { background-color: rgba(245, 158, 11, 0.15); color: #fbbf24; }
        .status-unique { background-color: rgba(16, 185, 129, 0.15); color: #34d399; }
        .status-unprocessed { background-color: rgba(156, 163, 175, 0.15); color: #d1d5db; }
    </style>
</head>
<body>
    <div class="container">
        <header>
            <h1>DiffScan Report</h1>
            <p class="subtitle">System File Scan results and similarity groupings</p>
        </header>
        <div class="table-container">
            <table>
                <thead>
                    <tr>
                        <th>File Name</th>
                        <th>Path</th>
                        <th>Size (Bytes)</th>
                        <th>Status</th>
                        <th>Group</th>
                        <th>Hashes</th>
                    </tr>
                </thead>
                <tbody>
"#);
            for f in filtered_files {
                let badge_class = match f.status.as_str() {
                    "Duplicate" => "status-duplicate",
                    "Similar" => "status-similar",
                    "Unique" => "status-unique",
                    _ => "status-unprocessed",
                };
                let hash_strs: Vec<String> = f
                    .hashes
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, v))
                    .collect();
                html.push_str(&format!(
                    r#"                    <tr>
                        <td><strong>{}</strong></td>
                        <td><code>{}</code></td>
                        <td>{}</td>
                        <td><span class="status-badge {}">{}</span></td>
                        <td>{}</td>
                        <td><code>{}</code></td>
                    </tr>
"#,
                    f.name,
                    f.path,
                    f.size,
                    badge_class,
                    f.status,
                    f.duplicate_group.as_deref().unwrap_or("-"),
                    hash_strs.join(", ")
                ));
            }
            html.push_str(
                r#"                </tbody>
            </table>
        </div>
    </div>
</body>
</html>
"#,
            );
            file.write_all(html.as_bytes())
                .map_err(|e| DiffScanError::Io {
                    path: dest_path.to_path_buf(),
                    source: e,
                })?;
        }
        _ => {
            return Err(DiffScanError::Serialization(format!(
                "Unsupported export format: {}",
                format
            )));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::PlatformMetadata;
    use std::collections::HashMap;

    #[test]
    fn test_export_filter_matches() {
        let file = FileResult {
            id: "1".to_string(),
            status: "Duplicate".to_string(),
            path: "/path/file.txt".to_string(),
            name: "file.txt".to_string(),
            extension: Some("txt".to_string()),
            size: 100,
            created_at: None,
            modified_at: None,
            accessed_at: None,
            mime_type: "text/plain".to_string(),
            hashes: HashMap::new(),
            similarity_score: None,
            duplicate_group: None,
            metadata: PlatformMetadata {
                is_hidden: false,
                is_system: false,
                is_readonly: false,
                owner: None,
                permissions: None,
            },
        };

        // 1. Filter duplicates only
        let filter1 = ExportFilter {
            duplicates_only: true,
            ..Default::default()
        };
        assert!(filter1.matches(&file));

        // 2. Filter unique only (should return false since status is Duplicate)
        let filter2 = ExportFilter {
            unique_only: true,
            ..Default::default()
        };
        assert!(!filter2.matches(&file));

        // 3. Filter extension
        let filter3 = ExportFilter {
            extensions: Some(vec!["txt".to_string()]),
            ..Default::default()
        };
        assert!(filter3.matches(&file));

        let filter4 = ExportFilter {
            extensions: Some(vec!["rs".to_string()]),
            ..Default::default()
        };
        assert!(!filter4.matches(&file));
    }
}
