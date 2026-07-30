use std::path::Path;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct AppConfig {
    pub app: ServerConfig,
    pub jwt: JwtConfig,
    pub database: DatabaseConfig,
    pub logging: LoggingConfig,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub environment: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct JwtConfig {
    pub secret: String,
    pub expiration: i64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DatabaseConfig {
    pub path: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LoggingConfig {
    pub filter: String,
}

impl AppConfig {
    pub fn load(config_dir: impl AsRef<Path>) -> anyhow::Result<Self> {
        let config_dir = config_dir.as_ref();
        let default_path = config_dir.join("config.yaml");
        let local_path = config_dir.join("config.local.yaml");

        let mut builder =
            config::Config::builder().add_source(config::File::from(default_path).required(true));
        if local_path.exists() {
            builder = builder.add_source(config::File::from(local_path).required(false));
        }

        let settings: Self = builder.build()?.try_deserialize()?;
        settings.validate()?;
        Ok(settings)
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(!self.app.host.trim().is_empty(), "app.host 不能为空");
        anyhow::ensure!(
            !self.database.path.trim().is_empty(),
            "database.path 不能为空"
        );
        anyhow::ensure!(self.jwt.expiration > 0, "jwt.expiration 必须大于 0");
        anyhow::ensure!(self.jwt.secret.len() >= 16, "jwt.secret 至少需要 16 个字符");
        Ok(())
    }
}
