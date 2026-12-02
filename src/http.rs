use anyhow::Result;
use reqwest::blocking::Client;
use std::time::Duration;

use crate::model::USER_AGENT;

pub fn client() -> Client {
    Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()
        .expect("no se pudo crear el cliente HTTP")
}

// Hace un GET y devuelve el cuerpo como UTF-8, con verificación TLS activa.
pub fn fetch(url: &str) -> Result<String> {
    Ok(client().get(url).send()?.error_for_status()?.text()?)
}
