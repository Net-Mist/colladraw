use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncWriteExt},
};
use tracing::info;
use uuid::Uuid;

pub async fn load_file(filename: &str, upload_dir: &Path) -> Result<Vec<u8>> {
    let file_path = upload_dir.join(filename);

    if !file_path.exists() {
        bail!("File not found: {}", filename);
    }

    let mut file = File::open(&file_path).await?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents)
        .await
        .context(format!("Failed to read file: {filename}"))?;

    Ok(contents)
}

pub async fn save_file(filename: &str, content: &[u8], upload_dir: &Path) -> Result<String> {
    let file_path = PathBuf::from(filename);
    let file_extension = file_path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("");
    let base_filename = file_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("file");

    let unique_filename = if file_extension.is_empty() {
        format!("{base_filename}_{}", Uuid::new_v4())
    } else {
        format!("{base_filename}_{}.{file_extension}", Uuid::new_v4())
    };

    let file_path = upload_dir.join(&unique_filename);

    let mut file = File::create(&file_path)
        .await
        .context(format!("Failed to create file {}", file_path.display()))?;
    file.write_all(content)
        .await
        .context("Failed to write file")?;

    info!("Saved file: {}", unique_filename);
    Ok(unique_filename)
}
