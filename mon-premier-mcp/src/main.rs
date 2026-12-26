//! Mon premier serveur MCP : le code complet du tutoriel LiteMCP.
//!
//! Lancer : `cargo run`, puis ouvrir http://127.0.0.1:23080/health

use litemcp::prelude::*;
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};

const ADRESSE: &str = "127.0.0.1:23080";

/// Dit bonjour à quelqu'un
#[tool]
fn hello(name: String) -> ToolResult {
    Ok(json!({ "message": format!("Bonjour, {name} !") }))
}

/// Statistiques d'un texte (mots, caractères, mot le plus long)
#[tool]
fn analyze(text: String, uppercase: Option<bool>) -> ToolResult {
    let longest = text
        .split_whitespace()
        .max_by_key(|mot| mot.chars().count())
        .unwrap_or("");

    let mut resultat = json!({
        "words": text.split_whitespace().count(),
        "chars": text.chars().count(),
        "longest": longest,
    });

    if uppercase == Some(true) {
        resultat["shout"] = json!(text.to_uppercase());
    }

    Ok(resultat)
}

/// Divise a par b (erreur si b vaut 0)
#[tool]
fn divide(a: f64, b: f64) -> ToolResult {
    if b == 0.0 {
        return Err("division par zéro".into());
    }
    Ok(json!({ "quotient": a / b }))
}

static COMPTEUR: AtomicU64 = AtomicU64::new(0);

/// Incrémente et renvoie le compteur interne
#[tool]
fn counter() -> ToolResult {
    let count = COMPTEUR.fetch_add(1, Ordering::SeqCst) + 1;
    Ok(json!({ "count": count }))
}

fn main() -> std::io::Result<()> {
    println!("Mon serveur MCP démarre sur http://{ADRESSE}/mcp");

    ServerBuilder::new("mon-premier-mcp", "0.1.0")
        .legacy(true)
        .register(register_hello)
        .register(register_analyze)
        .register(register_divide)
        .register(register_counter)
        .bind(ADRESSE)?
        .serve()
}
