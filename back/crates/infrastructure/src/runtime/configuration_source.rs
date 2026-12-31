//! Reads configuration files, credential files and storage directories.
use miolo_domain::runtime::decisions::local_configuration::Layer;
use std::{fs, io, path::Path};

#[derive(Debug, PartialEq, Eq)]
pub enum TomlError {
    Syntax,
    UnsupportedValue { key: String },
}

pub fn read_text(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

/// Flattens tables into dotted keys. Arrays and dates are not settings.
pub fn flatten_toml(text: &str) -> Result<Layer, TomlError> {
    let table: toml::Table = toml::from_str(text).map_err(|_| TomlError::Syntax)?;
    let mut layer = Layer::new();
    flatten(&mut layer, None, &table)?;
    Ok(layer)
}

fn flatten(layer: &mut Layer, prefix: Option<&str>, table: &toml::Table) -> Result<(), TomlError> {
    for (name, value) in table {
        let key = prefix.map_or_else(|| name.clone(), |prefix| format!("{prefix}.{name}"));
        match value {
            toml::Value::Table(inner) => flatten(layer, Some(&key), inner)?,
            toml::Value::String(text) => {
                layer.insert(key, text.clone());
            }
            toml::Value::Integer(number) => {
                layer.insert(key, number.to_string());
            }
            toml::Value::Boolean(flag) => {
                layer.insert(key, flag.to_string());
            }
            toml::Value::Float(_) | toml::Value::Datetime(_) | toml::Value::Array(_) => {
                return Err(TomlError::UnsupportedValue { key });
            }
        }
    }
    Ok(())
}

/// Creates the configured directory only. A file in its place is an error, never a new base.
pub fn ensure_directory(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    if fs::metadata(path)?.is_dir() {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            "configured path is not a directory",
        ))
    }
}

pub fn read_credential(path: &Path) -> io::Result<String> {
    Ok(fs::read_to_string(path)?.trim().to_string())
}
