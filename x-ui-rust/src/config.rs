use std::env;
use std::sync::OnceLock;

#[derive(Debug)]
pub struct Config {
    pub db_path: String,
    pub port: u16,
    pub web_base_path: String,
}

static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn get_config() -> &'static Config {
    CONFIG.get_or_init(|| {
        dotenvy::dotenv().ok();
        Config {
            db_path: env::var("XUI_DB_PATH").unwrap_or_else(|_| "x-ui.db".to_string()),
            port: env::var("XUI_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(3000),
            web_base_path: env::var("XUI_WEB_BASE_PATH").unwrap_or_else(|_| "/".to_string()),
        }
    })
}

pub fn get_db_path() -> String {
    get_config().db_path.clone()
}

pub fn get_port() -> u16 {
    get_config().port
}
