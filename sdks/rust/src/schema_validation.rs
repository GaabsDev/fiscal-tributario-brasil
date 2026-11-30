use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// Validates an XML file against a trusted entry XSD from the coverage archive.
pub fn validate_xml(schema_path: impl AsRef<Path>, xml_path: impl AsRef<Path>) -> io::Result<()> {
    let output = Command::new("xmllint")
        .args(["--nonet", "--noout", "--schema"])
        .arg(std::path::absolute(schema_path)?)
        .arg(std::path::absolute(xml_path)?)
        .stdin(Stdio::null())
        .output()?;
    if output.status.success() {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, String::from_utf8_lossy(&output.stderr).into_owned()))
    }
}
