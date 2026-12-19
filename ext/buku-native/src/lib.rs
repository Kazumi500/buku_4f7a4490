//! Buku's native side: a local SQLite ledger for the GAS JAYA weighbridge
//! business. All reads and writes go through `Api.request(route, body)`.

mod api;
mod db;
mod export;
mod ledger;
mod master;
mod ops;
mod pdf;
mod reports;
mod util;

#[cfg(test)]
mod tests;

use nsh_core::prelude::*;

/// The storage and reporting engine of Buku.
#[module]
pub struct Api;

#[module]
impl Api {
    /// Runs one JSON request (`route`, JSON `body`) and returns the JSON result.
    pub async fn request(route: String, body: String) -> Result<String, String> {
        blocking(move || api::handle(&route, &body)).await.map_err(|_| "Pekerjaan latar berhenti.".to_string())?
    }
}

#[native_module("buku-native")]
fn native(registry: &mut Registry) {
    registry.module::<Api>();
}
