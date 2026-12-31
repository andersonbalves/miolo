//! Starts the local installation: read sources, resolve precedence, check storage.
//! Every expected rejection happens before a storage directory is created.
use miolo_domain::runtime::decisions::local_configuration::{
    self as decisions, ConfigError, Configuration, Credential, ErrorKind, Layer, Source,
};
use miolo_infrastructure::runtime::configuration_source::{self as sources, TomlError};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub const CONFIG_FILE_VARIABLE: &str = "RAG_CONFIG_FILE";

#[derive(Debug)]
pub enum StartupError {
    Config(ConfigError),
    StorageUnavailable { field: String },
}

impl StartupError {
    /// One line for the operator: stable code, field and source, never a value.
    pub fn diagnostic(&self) -> String {
        match self {
            Self::Config(error) => format!(
                "invalid_config reason={} field={} source={}",
                error.kind.reason(),
                error.field,
                error.source.label()
            ),
            Self::StorageUnavailable { field } => {
                format!("storage_unavailable field={field}")
            }
        }
    }
}

/// `vars` is a snapshot of the process environment; `cwd` anchors relative paths without a file.
pub fn start(vars: &BTreeMap<String, String>, cwd: &Path) -> Result<Configuration, StartupError> {
    let environment = decisions::environment_layer(
        vars.iter()
            .map(|(name, value)| (name.as_str(), value.as_str())),
    );
    let (file, base) = read_file(vars, cwd)?;
    let mut configuration =
        decisions::resolve(&file, &environment).map_err(StartupError::Config)?;

    for (name, connection) in &configuration.connections {
        if let Credential::File(path) = &connection.credential.value {
            check_credential_file(name, &absolute(&base, path), connection.credential.source)?;
        }
    }

    configuration.database_path.value = absolute(&base, &configuration.database_path.value);
    configuration.documents_path.value = absolute(&base, &configuration.documents_path.value);
    for (field, path) in [
        ("storage.database_path", &configuration.database_path.value),
        (
            "storage.documents_path",
            &configuration.documents_path.value,
        ),
    ] {
        sources::ensure_directory(Path::new(path)).map_err(|_| {
            StartupError::StorageUnavailable {
                field: field.to_string(),
            }
        })?;
    }
    Ok(configuration)
}

/// The file's folder anchors its relative paths; without a file, the working directory does.
fn read_file(
    vars: &BTreeMap<String, String>,
    cwd: &Path,
) -> Result<(Layer, PathBuf), StartupError> {
    let Some(configured) = vars.get(CONFIG_FILE_VARIABLE) else {
        return Ok((Layer::new(), cwd.to_path_buf()));
    };
    let path = cwd.join(configured);
    let base = path.parent().unwrap_or(cwd).to_path_buf();
    let text = sources::read_text(&path).map_err(|_| {
        config_error(
            ErrorKind::UnreadableFile,
            CONFIG_FILE_VARIABLE,
            Source::Environment,
        )
    })?;
    let layer = sources::flatten_toml(&text).map_err(|error| match error {
        TomlError::Syntax => {
            config_error(ErrorKind::InvalidFile, CONFIG_FILE_VARIABLE, Source::File)
        }
        TomlError::UnsupportedValue { key } => {
            config_error(ErrorKind::InvalidFile, &key, Source::File)
        }
    })?;
    Ok((layer, base))
}

fn check_credential_file(name: &str, path: &str, source: Source) -> Result<(), StartupError> {
    let field = format!("connections.{name}.api_key_file");
    let secret = sources::read_credential(Path::new(path))
        .map_err(|_| config_error(ErrorKind::UnreadableCredential, &field, source))?;
    if decisions::credential_is_usable(&secret) {
        Ok(())
    } else {
        Err(config_error(ErrorKind::EmptyCredential, &field, source))
    }
}

fn absolute(base: &Path, value: &str) -> String {
    let path = Path::new(value);
    if path.is_absolute() {
        value.to_string()
    } else {
        base.join(path).to_string_lossy().into_owned()
    }
}

fn config_error(kind: ErrorKind, field: &str, source: Source) -> StartupError {
    StartupError::Config(ConfigError::new(kind, field, source))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Each test owns a fresh directory; nothing is shared between runs.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("miolo-config-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).ok();
        dir
    }

    fn vars(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
        entries
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn req_base_02_environment_only_starts_with_local_profile() {
        let dir = scratch("env-only");
        let data = dir.join("data");
        let database = data.join("lancedb");
        let documents = data.join("documents");
        let environment = vars(&[
            (
                "RAG__STORAGE__DATABASE_PATH",
                database.to_str().unwrap_or_default(),
            ),
            (
                "RAG__STORAGE__DOCUMENTS_PATH",
                documents.to_str().unwrap_or_default(),
            ),
            ("RAG__PROFILES__PADRAO__CONNECTION", "local"),
        ]);
        let started = start(&environment, &dir).ok();
        assert!(
            started.is_some_and(|config| config.profiles["padrao"].connection.value == "local")
        );
        assert!(database.is_dir() && documents.is_dir());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn req_base_02_rejects_missing_file_before_creating_storage() {
        let dir = scratch("missing-file");
        let environment = vars(&[(CONFIG_FILE_VARIABLE, "absent.toml")]);
        let error = start(&environment, &dir).err();
        assert!(matches!(
            error,
            Some(StartupError::Config(ConfigError {
                kind: ErrorKind::UnreadableFile,
                ..
            }))
        ));
        assert!(!dir.join("data").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn req_base_02_rejects_storage_path_that_is_a_file() {
        let dir = scratch("storage-file");
        let blocker = dir.join("not-a-directory");
        fs::write(&blocker, "x").ok();
        let environment = vars(&[(
            "RAG__STORAGE__DATABASE_PATH",
            blocker.to_str().unwrap_or_default(),
        )]);
        let error = start(&environment, &dir).err();
        assert!(matches!(
            error,
            Some(StartupError::StorageUnavailable { ref field }) if field == "storage.database_path"
        ));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn req_base_02_rejects_unknown_option_before_creating_storage() {
        let dir = scratch("unknown-option");
        fs::write(dir.join("config.toml"), "[search]\nresultado = 3\n").ok();
        let environment = vars(&[(CONFIG_FILE_VARIABLE, "config.toml")]);
        let error = start(&environment, &dir).err();
        assert_eq!(
            error.map(|e| e.diagnostic()),
            Some("invalid_config reason=unknown_option field=search.resultado source=file".into())
        );
        assert!(!dir.join("data").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn req_base_02_file_secret_is_read_relative_to_the_config_file() {
        let dir = scratch("secret-file");
        let secrets = dir.join("secrets");
        fs::create_dir_all(&secrets).ok();
        fs::write(secrets.join("gemini"), "   \n").ok();
        fs::write(
            dir.join("config.toml"),
            "[connections.gemini]\napi_key_file = \"secrets/gemini\"\n",
        )
        .ok();
        let environment = vars(&[
            (CONFIG_FILE_VARIABLE, "config.toml"),
            ("RAG__STORAGE__DATABASE_PATH", "lancedb"),
            ("RAG__STORAGE__DOCUMENTS_PATH", "documents"),
        ]);
        let error = start(&environment, &dir).err();
        assert_eq!(
            error.map(|e| e.diagnostic()),
            Some(
                "invalid_config reason=empty_credential field=connections.gemini.api_key_file source=file"
                    .into()
            )
        );
        assert!(!dir.join("lancedb").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn req_base_02_environment_overrides_file_for_result_limit() {
        let dir = scratch("precedence");
        fs::write(
            dir.join("config.toml"),
            "[search]\nresult_limit = 5\n[storage]\ndatabase_path = \"lancedb\"\ndocuments_path = \"documents\"\n",
        )
        .ok();
        let environment = vars(&[
            (CONFIG_FILE_VARIABLE, "config.toml"),
            ("RAG__SEARCH__RESULT_LIMIT", "8"),
        ]);
        let started = start(&environment, &dir).ok();
        assert_eq!(
            started.map(|config| (config.result_limit.value, config.result_limit.source)),
            Some((8, Source::Environment))
        );
        assert!(dir.join("lancedb").is_dir());
        let _ = fs::remove_dir_all(&dir);
    }
}
