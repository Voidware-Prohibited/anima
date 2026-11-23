use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct SiteConfig {
    pub title: String,
    pub subtitle: String,
    pub support_email: String,
}

#[cfg(feature = "ssr")]
#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub site: SiteConfig,
    pub server: ServerConfig,
}

#[cfg(feature = "ssr")]
#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[cfg(feature = "ssr")]
impl AppConfig {
    pub fn load() -> Result<Self, figment::Error> {
        use figment::{
            providers::{Env, Format, Toml},
            Figment,
        };

        Figment::new()
            .merge(Toml::file("config.toml"))
            .merge(Env::prefixed("APP_").split("__"))
            .extract()
    }
}
