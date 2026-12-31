//! Resolves the local installation settings: defaults, then file, then environment.
use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::{fmt, net::SocketAddr};

/// Flat settings keyed by dotted paths, such as `search.result_limit`.
pub type Layer = BTreeMap<String, String>;

pub const ENVIRONMENT_PREFIX: &str = "RAG__";
pub const LOCAL_CONNECTION: &str = "local";
pub const MAX_RESULT_LIMIT: u16 = 100;

const DEFAULT_SERVER_ADDRESS: &str = "127.0.0.1:8787";
const DEFAULT_DATABASE_PATH: &str = "data/lancedb";
const DEFAULT_DOCUMENTS_PATH: &str = "data/documents";
const DEFAULT_RESULT_LIMIT: &str = "10";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Default,
    File,
    Environment,
}

impl Source {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::File => "file",
            Self::Environment => "environment",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sourced<T> {
    pub value: T,
    pub source: Source,
}

/// The value is never printed: only its kind and origin leave the core.
#[derive(Clone, PartialEq, Eq)]
pub enum Credential {
    Direct(String),
    File(String),
}

impl fmt::Debug for Credential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Direct(_) => f.write_str("Direct(<redacted>)"),
            Self::File(_) => f.write_str("File(<redacted>)"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    pub credential: Sourced<Credential>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub connection: Sourced<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    pub server_address: Sourced<SocketAddr>,
    pub database_path: Sourced<String>,
    pub documents_path: Sourced<String>,
    pub result_limit: Sourced<u16>,
    pub connections: BTreeMap<String, Connection>,
    pub profiles: BTreeMap<String, Profile>,
}

/// One line of the operator summary. Credentials appear as a kind, never as a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryLine {
    pub field: String,
    pub value: String,
    pub source: Source,
}

impl Configuration {
    pub fn summary(&self) -> Vec<SummaryLine> {
        let mut lines = Vec::new();
        push(
            &mut lines,
            "server.address",
            self.server_address.value.to_string(),
            self.server_address.source,
        );
        push(
            &mut lines,
            "storage.database_path",
            self.database_path.value.clone(),
            self.database_path.source,
        );
        push(
            &mut lines,
            "storage.documents_path",
            self.documents_path.value.clone(),
            self.documents_path.source,
        );
        push(
            &mut lines,
            "search.result_limit",
            self.result_limit.value.to_string(),
            self.result_limit.source,
        );
        for (name, connection) in &self.connections {
            let kind = match connection.credential.value {
                Credential::Direct(_) => "direct",
                Credential::File(_) => "file",
            };
            push(
                &mut lines,
                &format!("connections.{name}.credential"),
                kind.to_string(),
                connection.credential.source,
            );
        }
        for (name, profile) in &self.profiles {
            push(
                &mut lines,
                &format!("profiles.{name}.connection"),
                profile.connection.value.clone(),
                profile.connection.source,
            );
        }
        lines
    }
}

fn push(lines: &mut Vec<SummaryLine>, field: &str, value: String, source: Source) {
    lines.push(SummaryLine {
        field: field.to_string(),
        value,
        source,
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    UnknownOption,
    InvalidValue,
    MissingValue,
    AmbiguousCredential,
    EmptyCredential,
    UnknownConnection,
    UnreadableFile,
    InvalidFile,
    UnreadableCredential,
}

impl ErrorKind {
    pub const fn reason(self) -> &'static str {
        match self {
            Self::UnknownOption => "unknown_option",
            Self::InvalidValue => "invalid_value",
            Self::MissingValue => "missing_value",
            Self::AmbiguousCredential => "ambiguous_credential",
            Self::EmptyCredential => "empty_credential",
            Self::UnknownConnection => "unknown_connection",
            Self::UnreadableFile => "unreadable_file",
            Self::InvalidFile => "invalid_file",
            Self::UnreadableCredential => "unreadable_credential",
        }
    }
}

/// An expected rejection. It names the field and the source, never the value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError {
    pub kind: ErrorKind,
    pub field: String,
    pub source: Source,
}

impl ConfigError {
    pub fn new(kind: ErrorKind, field: &str, source: Source) -> Self {
        Self {
            kind,
            field: field.to_string(),
            source,
        }
    }
}

/// Keeps only `RAG__SECTION__KEY` variables and maps them to dotted keys.
pub fn environment_layer<'a>(variables: impl IntoIterator<Item = (&'a str, &'a str)>) -> Layer {
    variables
        .into_iter()
        .filter_map(|(name, value)| {
            let path = name.strip_prefix(ENVIRONMENT_PREFIX)?;
            let key = path
                .split("__")
                .map(str::to_lowercase)
                .collect::<Vec<_>>()
                .join(".");
            Some((key, value.to_string()))
        })
        .collect()
}

pub fn credential_is_usable(value: &str) -> bool {
    !value.trim().is_empty()
}

pub fn resolve(file: &Layer, environment: &Layer) -> Result<Configuration, ConfigError> {
    let mut merged: BTreeMap<String, Sourced<String>> = BTreeMap::new();
    for (key, value) in file {
        merged.insert(
            key.clone(),
            Sourced {
                value: value.clone(),
                source: Source::File,
            },
        );
    }
    for (key, value) in environment {
        merged.insert(
            key.clone(),
            Sourced {
                value: value.clone(),
                source: Source::Environment,
            },
        );
    }

    let mut server_address = None;
    let mut database_path = None;
    let mut documents_path = None;
    let mut result_limit = None;
    let mut credential_entries: BTreeMap<String, Vec<(String, Sourced<String>)>> = BTreeMap::new();
    let mut profile_entries: BTreeMap<String, Sourced<String>> = BTreeMap::new();

    for (key, setting) in merged {
        let parts: Vec<&str> = key.split('.').collect();
        if parts.iter().any(|part| part.is_empty()) {
            return Err(ConfigError::new(
                ErrorKind::UnknownOption,
                &key,
                setting.source,
            ));
        }
        match parts.as_slice() {
            ["server", "address"] => server_address = Some(setting),
            ["storage", "database_path"] => database_path = Some(setting),
            ["storage", "documents_path"] => documents_path = Some(setting),
            ["search", "result_limit"] => result_limit = Some(setting),
            ["connections", name, field @ ("api_key" | "api_key_file")] => credential_entries
                .entry(name.to_string())
                .or_default()
                .push((field.to_string(), setting)),
            ["profiles", name, "connection"] => {
                profile_entries.insert(name.to_string(), setting);
            }
            _ => {
                return Err(ConfigError::new(
                    ErrorKind::UnknownOption,
                    &key,
                    setting.source,
                ));
            }
        }
    }

    let connections = credential_entries
        .into_iter()
        .map(|(name, entries)| Ok((name.clone(), connection(&name, entries)?)))
        .collect::<Result<BTreeMap<_, _>, ConfigError>>()?;

    let profiles = profile_entries
        .into_iter()
        .map(|(name, setting)| {
            if setting.value != LOCAL_CONNECTION && !connections.contains_key(&setting.value) {
                let field = format!("profiles.{name}.connection");
                return Err(ConfigError::new(
                    ErrorKind::UnknownConnection,
                    &field,
                    setting.source,
                ));
            }
            let profile = Profile {
                connection: setting,
            };
            Ok((name, profile))
        })
        .collect::<Result<BTreeMap<_, _>, ConfigError>>()?;

    Ok(Configuration {
        server_address: read_setting(
            server_address,
            "server.address",
            DEFAULT_SERVER_ADDRESS,
            |text| {
                text.parse::<SocketAddr>()
                    .ok()
                    .filter(|address| address.ip().is_loopback())
            },
        )?,
        database_path: read_setting(
            database_path,
            "storage.database_path",
            DEFAULT_DATABASE_PATH,
            path,
        )?,
        documents_path: read_setting(
            documents_path,
            "storage.documents_path",
            DEFAULT_DOCUMENTS_PATH,
            path,
        )?,
        result_limit: read_setting(
            result_limit,
            "search.result_limit",
            DEFAULT_RESULT_LIMIT,
            |text| {
                text.parse::<u16>()
                    .ok()
                    .filter(|limit| (1..=MAX_RESULT_LIMIT).contains(limit))
            },
        )?,
        connections,
        profiles,
    })
}

fn connection(
    name: &str,
    entries: Vec<(String, Sourced<String>)>,
) -> Result<Connection, ConfigError> {
    let mut direct = None;
    let mut file = None;
    for (field, setting) in entries {
        if field == "api_key" {
            direct = Some(setting);
        } else {
            file = Some(setting);
        }
    }
    let direct_field = format!("connections.{name}.api_key");
    let file_field = format!("connections.{name}.api_key_file");
    let credential = match (direct, file) {
        (Some(_), Some(setting)) => {
            let field = format!("connections.{name}");
            return Err(ConfigError::new(
                ErrorKind::AmbiguousCredential,
                &field,
                setting.source,
            ));
        }
        (Some(setting), None) if credential_is_usable(&setting.value) => Sourced {
            source: setting.source,
            value: Credential::Direct(setting.value),
        },
        (Some(setting), None) => {
            return Err(ConfigError::new(
                ErrorKind::EmptyCredential,
                &direct_field,
                setting.source,
            ));
        }
        (None, Some(setting)) if credential_is_usable(&setting.value) => Sourced {
            source: setting.source,
            value: Credential::File(setting.value),
        },
        (None, Some(setting)) => {
            return Err(ConfigError::new(
                ErrorKind::EmptyCredential,
                &file_field,
                setting.source,
            ));
        }
        (None, None) => {
            return Err(ConfigError::new(
                ErrorKind::MissingValue,
                &direct_field,
                Source::Default,
            ));
        }
    };
    Ok(Connection { credential })
}

fn read_setting<T>(
    entry: Option<Sourced<String>>,
    key: &str,
    default: &str,
    parse: impl Fn(&str) -> Option<T>,
) -> Result<Sourced<T>, ConfigError> {
    let (text, source) = match entry {
        Some(setting) => (setting.value, setting.source),
        None => (default.to_string(), Source::Default),
    };
    let value =
        parse(&text).ok_or_else(|| ConfigError::new(ErrorKind::InvalidValue, key, source))?;
    Ok(Sourced { value, source })
}

fn path(text: &str) -> Option<String> {
    (!text.trim().is_empty()).then(|| text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(entries: &[(&str, &str)]) -> Layer {
        entries
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn req_base_02_environment_overrides_file_and_reports_origin() {
        let file = layer(&[("search.result_limit", "5")]);
        let environment = layer(&[("search.result_limit", "8")]);
        let configuration = resolve(&file, &environment).ok();
        assert_eq!(
            configuration.map(|config| (config.result_limit.value, config.result_limit.source)),
            Some((8, Source::Environment))
        );
    }

    #[test]
    fn req_base_02_environment_mapping_keeps_only_prefixed_variables() {
        let mapped = environment_layer([
            ("RAG__CONNECTIONS__GEMINI__API_KEY", "value"),
            ("RAG_CONFIG_FILE", "/x/config.toml"),
            ("PATH", "/bin"),
        ]);
        let expected = layer(&[("connections.gemini.api_key", "value")]);
        assert_eq!(mapped, expected);
    }

    #[test]
    fn req_base_02_rejects_ambiguous_credential_without_value() {
        let file = layer(&[
            ("connections.gemini.api_key", "segredo-sintetico"),
            ("connections.gemini.api_key_file", "secrets/gemini"),
        ]);
        let error = resolve(&file, &Layer::new()).err();
        assert_eq!(
            error,
            Some(ConfigError::new(
                ErrorKind::AmbiguousCredential,
                "connections.gemini",
                Source::File
            ))
        );
    }

    #[test]
    fn req_base_02_rejects_blank_credential() {
        let environment = layer(&[("connections.gemini.api_key", "   ")]);
        let error = resolve(&Layer::new(), &environment).err();
        assert_eq!(
            error,
            Some(ConfigError::new(
                ErrorKind::EmptyCredential,
                "connections.gemini.api_key",
                Source::Environment
            ))
        );
    }

    #[test]
    fn req_base_02_rejects_profile_pointing_to_missing_connection() {
        let environment = layer(&[("profiles.padrao.connection", "gemini")]);
        let error = resolve(&Layer::new(), &environment).err();
        assert_eq!(
            error,
            Some(ConfigError::new(
                ErrorKind::UnknownConnection,
                "profiles.padrao.connection",
                Source::Environment
            ))
        );
    }

    #[test]
    fn req_base_02_rejects_unknown_option() {
        let file = layer(&[("search.resultado", "3")]);
        let error = resolve(&file, &Layer::new()).err();
        assert_eq!(
            error,
            Some(ConfigError::new(
                ErrorKind::UnknownOption,
                "search.resultado",
                Source::File
            ))
        );
    }

    #[test]
    fn req_base_02_rejects_non_loopback_server_address() {
        let environment = layer(&[("server.address", "0.0.0.0:8787")]);
        let error = resolve(&Layer::new(), &environment).err();
        assert_eq!(
            error,
            Some(ConfigError::new(
                ErrorKind::InvalidValue,
                "server.address",
                Source::Environment
            ))
        );
    }

    #[test]
    fn req_base_02_accepts_local_profile_without_credentials() {
        let environment = layer(&[("profiles.padrao.connection", LOCAL_CONNECTION)]);
        let configuration = resolve(&Layer::new(), &environment).ok();
        assert_eq!(configuration.map(|config| config.profiles.len()), Some(1));
    }

    #[test]
    fn req_base_02_summary_never_exposes_credential_values() {
        let environment = layer(&[("connections.gemini.api_key", "segredo-sintetico")]);
        let configuration = resolve(&Layer::new(), &environment).ok();
        let rendered = configuration
            .map(|config| {
                config
                    .summary()
                    .iter()
                    .map(|line| format!("{} {} {}", line.field, line.value, line.source.label()))
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();
        assert!(rendered.contains("connections.gemini.credential direct environment"));
        assert!(!rendered.contains("segredo-sintetico"));
    }
}
