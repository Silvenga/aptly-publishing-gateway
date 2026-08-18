use clap::Parser;
use serde::Deserialize;
use std::fs;
use std::io::Error as IoError;
use std::path::PathBuf;
use toml::de::Error as TomlError;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub api_keys: Vec<ApiKey>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ApiKey {
    pub key: String,
    pub scope: String,
}

#[derive(Debug, Parser, Clone)]
#[command(
    name = "aptly-publish-api",
    about = "HTTP gateway for publishing packages to Aptly"
)]
pub struct CliArgs {
    #[arg(long, env = "APTLY_PUBLISH_CONFIG")]
    pub config_file: Option<PathBuf>,

    #[arg(long, env = "APTLY_PUBLISH_BIND", default_value = "127.0.0.1:8080")]
    pub bind: String,

    #[arg(long, env = "APTLY_PUBLISH_APTLY_URL")]
    pub aptly_url: String,

    #[arg(long, env = "APTLY_PUBLISH_API_KEY", value_delimiter = ',')]
    pub api_key: Vec<String>,
}

impl CliArgs {
    pub fn resolve(self) -> Result<Config, ConfigError> {
        if let Some(path) = self.config_file {
            return Config::from_file(&path);
        }
        Ok(Config::from_flags(self))
    }
}

impl Config {
    pub fn from_file(path: &PathBuf) -> Result<Config, ConfigError> {
        let contents = fs::read_to_string(path).map_err(|e| ConfigError::ReadFile {
            path: path.display().to_string(),
            source: e,
        })?;
        let config: Config = toml::from_str(&contents).map_err(ConfigError::ParseToml)?;
        Ok(config)
    }

    pub fn from_flags(args: CliArgs) -> Config {
        let api_keys = args
            .api_key
            .into_iter()
            .map(|key| ApiKey {
                key,
                scope: "*".to_owned(),
            })
            .collect();
        Config { api_keys }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("failed to read config file {path}: {source}")]
    ReadFile {
        path: String,
        #[source]
        source: IoError,
    },
    #[error("failed to parse config file: {0}")]
    ParseToml(#[from] TomlError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_fs::NamedTempFile;
    use std::fs;

    #[test]
    fn when_config_file_provided_then_api_keys_loaded_from_toml() {
        let file = NamedTempFile::new("config.toml").unwrap();
        fs::write(
            &file,
            r#"
[[api_keys]]
key = "secret-key"
scope = "staging/*"
"#,
        )
        .unwrap();

        let config = Config::from_file(&file.to_path_buf()).unwrap();

        assert_eq!(config.api_keys.len(), 1);
        assert_eq!(config.api_keys[0].key, "secret-key");
        assert_eq!(config.api_keys[0].scope, "staging/*");
    }

    #[test]
    fn when_no_api_keys_in_toml_then_empty_list() {
        let file = NamedTempFile::new("config.toml").unwrap();
        fs::write(&file, "").unwrap();

        let config = Config::from_file(&file.to_path_buf()).unwrap();

        assert!(config.api_keys.is_empty());
    }

    #[test]
    fn when_no_config_file_then_api_keys_from_flags() {
        let args = CliArgs {
            config_file: None,
            bind: "0.0.0.0:7000".to_owned(),
            aptly_url: "http://localhost:8080".to_owned(),
            api_key: vec!["key-a".to_owned(), "key-b".to_owned()],
        };

        let config = Config::from_flags(args);

        assert_eq!(config.api_keys.len(), 2);
        assert_eq!(config.api_keys[0].key, "key-a");
        assert_eq!(config.api_keys[0].scope, "*");
        assert_eq!(config.api_keys[1].key, "key-b");
        assert_eq!(config.api_keys[1].scope, "*");
    }
}
