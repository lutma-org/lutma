use std::error::Error;
use std::io::{self, Seek, SeekFrom};
use std::time::Duration;

use tempfile::{NamedTempFile, tempdir_in};
use zip::ZipArchive;
// This archive URL is temporary and used for testing only.
const ARCHIVE_URL: &str = "https://github.com/rokartur/rscode/releases/download/v1.151.0.4/RSCode-1.151.0.4-win32-x64.zip";

fn main() -> Result<(), Box<dyn Error>> {
    // Download the archive into a temporary file.
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(300))
        .build()?;

    println!("Downloading RSCode archive...");

    let mut response = client.get(ARCHIVE_URL).send()?.error_for_status()?;
    let mut archive_file = NamedTempFile::new()?;

    io::copy(&mut response, &mut archive_file)?;
    archive_file.as_file_mut().seek(SeekFrom::Start(0))?;

    // Create a separate directory for each run.
    let output_dir = tempdir_in(".")?;
    let mut archive = ZipArchive::new(archive_file.as_file_mut())?;

    println!("Extracting archive...");
    archive.extract(output_dir.path())?;

    // Keep the extracted files after the program exits.
    let output_path = output_dir.keep();

    println!("Extracted to: {}", output_path.display());

    Ok(())
}
