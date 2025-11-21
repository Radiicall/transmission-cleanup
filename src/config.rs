use std::{path::PathBuf, process::exit};

use log::{debug, error};
use serde::Deserialize;
use tokio::fs;
use transmission_client::Authentication as TransmissionAuthentication;
use url::Url;

#[derive(Deserialize)]
pub struct Config {
    pub general: General,
    pub authentication: Option<Authentication>,
}

#[derive(Deserialize)]
pub struct General {
    pub url: Url,
    pub directories: Vec<PathBuf>,
}

#[derive(Deserialize)]
pub struct Authentication {
    username: String,
    password: String,
}

impl From<Authentication> for TransmissionAuthentication {
    fn from(val: Authentication) -> TransmissionAuthentication {
        TransmissionAuthentication {
            username: val.username,
            password: val.password,
        }
    }
}

impl Config {
    pub async fn load(path: PathBuf) -> Config {
        if !path.is_file() {
            error!("{} is not a file!", path.display());
            exit(1)
        }

        debug!("loading {} as config", path.display());
        let contents = fs::read_to_string(path)
            .await
            .expect("unable to read config");

        debug!("config contents in string form: {}", contents);
        toml::from_str(&contents).expect("config is not valid toml!")
    }
}
