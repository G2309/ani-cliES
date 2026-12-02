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
// fetch("https://jkanime.net/buscar/naruto/") -> Ok("<!DOCTYPE html><html>...")
// fetch("https://jkanime.net/404/") -> Err (error_for_status por 404)
// fetch("https://host-invalido.invalid/") -> Err (DNS, TLS o timeout de 30s)
// fetch("") -> Err (URL vacía)
// Reutiliza client(), Response::error_for_status() y Response::text(); nunca desactives la verificación de certificados.
pub fn fetch(url: &str) -> Result<String> {
    todo!()
}
