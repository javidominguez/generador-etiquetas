use anyhow::{Result, anyhow};
use rand::{seq::SliceRandom, thread_rng};
use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum FormatoIDError {
    #[error("Error de formato en máscara: {0}")]
    InvalidMask(String),
    #[error("Tipo de código desconocido: {0}")]
    UnknownCodeType(String),
}

static TOKEN_RE: OnceLock<Regex> = OnceLock::new();

fn get_token_re() -> &'static Regex {
    TOKEN_RE.get_or_init(|| Regex::new(r"%([dhaA])(?:\{(\d+)\}|(\d+))?").unwrap())
}

pub fn get_default_mask(tipo: &str) -> Result<String> {
    match tipo.to_lowercase().as_str() {
        "barcode" | "code128" => Ok("%d12".to_string()),
        "qr" | "aztec" => Ok("%h32".to_string()),
        _ => Err(FormatoIDError::UnknownCodeType(tipo.to_string()).into()),
    }
}

pub fn validate_mask(mask: &str) -> Result<()> {
    if mask.is_empty() {
        return Err(
            FormatoIDError::InvalidMask("La máscara no puede estar vacía.".to_string()).into(),
        );
    }
    if mask.contains(char::is_whitespace) {
        return Err(FormatoIDError::InvalidMask(
            "La máscara no puede contener espacios.".to_string(),
        )
        .into());
    }

    let re = get_token_re();
    let mut last_pos = 0;
    let mut total_length = 0;
    let mut token_found = false;

    for mat in re.find_iter(mask) {
        total_length += mat.start() - last_pos;

        let caps = re.captures(mat.as_str()).unwrap();
        let tipo = caps.get(1).unwrap().as_str();
        let longitud_str = caps
            .get(2)
            .map(|m| m.as_str())
            .or(caps.get(3).map(|m| m.as_str()));

        let longitud: usize = match longitud_str {
            Some(l) => l.parse()?,
            None => {
                if tipo == "A" {
                    4
                } else {
                    return Err(FormatoIDError::InvalidMask(format!(
                        "%{} debe indicar una longitud.",
                        tipo
                    ))
                    .into());
                }
            }
        };

        if longitud < 4 {
            return Err(FormatoIDError::InvalidMask(format!(
                "La longitud de %{} debe ser al menos 4.",
                tipo
            ))
            .into());
        }

        total_length += longitud;
        last_pos = mat.end();
        token_found = true;
    }

    if !token_found {
        return Err(FormatoIDError::InvalidMask(
            "La máscara debe contener al menos un token.".to_string(),
        )
        .into());
    }

    total_length += mask.len() - last_pos;

    if total_length > 64 {
        return Err(FormatoIDError::InvalidMask(
            "La máscara no puede exceder 64 caracteres.".to_string(),
        )
        .into());
    }

    Ok(())
}

fn get_alphabet(tipo: &str) -> &'static str {
    match tipo {
        "d" => "0123456789",
        "h" => "0123456789ABCDEF",
        "a" => "abcdefghijklmnopqrstuvwxyz0123456789",
        "A" => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
        _ => "",
    }
}

pub fn generate_id(mask: &str) -> Result<String> {
    validate_mask(mask)?;

    let re = get_token_re();
    let mut result = String::new();
    let mut last_pos = 0;
    let mut rng = thread_rng();

    for mat in re.find_iter(mask) {
        result.push_str(&mask[last_pos..mat.start()]);

        let caps = re.captures(mat.as_str()).unwrap();
        let tipo = caps.get(1).unwrap().as_str();
        let longitud_str = caps
            .get(2)
            .map(|m| m.as_str())
            .or(caps.get(3).map(|m| m.as_str()));
        let longitud: usize = longitud_str.map(|l| l.parse().unwrap()).unwrap_or(4);

        let alfabeto = get_alphabet(tipo);
        let id_part: String = (0..longitud)
            .map(|_| *alfabeto.as_bytes().choose(&mut rng).unwrap() as char)
            .collect();
        result.push_str(&id_part);

        last_pos = mat.end();
    }
    result.push_str(&mask[last_pos..]);

    Ok(result)
}

pub fn generate_ids(mask: &str, cantidad: usize) -> Result<Vec<String>> {
    if cantidad == 0 {
        return Err(anyhow!("La cantidad debe ser mayor que cero."));
    }

    validate_mask(mask)?;

    // Calcular capacidad combinatoria
    let capacidad = calculate_capacity(mask);
    if capacidad < cantidad as u128 {
        return Err(anyhow!(
            "La máscara tiene una capacidad combinatoria ({}) insuficiente para generar {} IDs únicos.",
            capacidad,
            cantidad
        ));
    }

    let mut ids = Vec::new();
    let mut seen = HashSet::new();

    while ids.len() < cantidad {
        let new_id = generate_id(mask)?;
        if seen.insert(new_id.clone()) {
            ids.push(new_id);
        }
    }
    Ok(ids)
}

fn calculate_capacity(mask: &str) -> u128 {
    let re = get_token_re();
    let mut capacity: u128 = 1;
    let mut token_found = false;

    for mat in re.find_iter(mask) {
        let caps = re.captures(mat.as_str()).unwrap();
        let tipo = caps.get(1).unwrap().as_str();
        let longitud_str = caps
            .get(2)
            .map(|m| m.as_str())
            .or(caps.get(3).map(|m| m.as_str()));
        let longitud: u32 = longitud_str.map(|l| l.parse().unwrap()).unwrap_or(4);

        let base = match tipo {
            "d" => 10,
            "h" => 16,
            "a" => 36,
            "A" => 62,
            _ => 1,
        };

        let token_capacity = (base as u128).checked_pow(longitud).unwrap_or(u128::MAX);
        capacity = capacity.saturating_mul(token_capacity);
        token_found = true;
    }

    if !token_found { 0 } else { capacity }
}

pub fn generate_ids_by_type(
    cantidad: usize,
    tipo: &str,
    mask: Option<&str>,
) -> Result<Vec<String>> {
    let final_mask = match mask {
        Some(m) => m.to_string(),
        None => get_default_mask(tipo)?,
    };

    // Code 128 specific check: only digits allowed
    if tipo.to_lowercase() == "code128" {
        let re = get_token_re();
        for mat in re.find_iter(&final_mask) {
            let caps = re.captures(mat.as_str()).unwrap();
            if caps.get(1).unwrap().as_str() != "d" {
                return Err(anyhow!("Code 128 sólo admite tokens de dígitos (%d)."));
            }
        }
    }

    generate_ids(&final_mask, cantidad)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_masks() {
        assert!(validate_mask("%d12").is_ok());
        assert!(validate_mask("%d{12}").is_ok());
        assert!(validate_mask("ID-%d4-END").is_ok());
        assert!(validate_mask("%A").is_ok());
    }

    #[test]
    fn test_invalid_masks() {
        assert!(validate_mask("").is_err());
        assert!(validate_mask("no tokens").is_err());
        assert!(validate_mask("%d3").is_err()); // < 4
        assert!(validate_mask("%h{3}").is_err()); // < 4
        assert!(validate_mask("%d100").is_err()); // too long
    }

    #[test]
    fn test_generate_id() {
        let mask = "%d4";
        let id = generate_id(mask).unwrap();
        assert_eq!(id.len(), 4);
        assert!(id.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn test_generate_ids() {
        let mask = "%d4";
        let cantidad = 5;
        let ids = generate_ids(mask, cantidad).unwrap();
        assert_eq!(ids.len(), cantidad);

        // Verificar unicidad
        let mut set: HashSet<String> = HashSet::new();
        for id in ids {
            assert!(set.insert(id));
        }
    }

    #[test]
    fn test_capacity_limit() {
        // %d4 has 10^4 = 10000 capacity. Requesting 10001 should fail.
        let mask = "%d4";
        let cantidad = 10001;
        assert!(generate_ids(mask, cantidad).is_err());
    }

    #[test]
    fn test_code128_restriction() {
        // Valid Code 128
        assert!(generate_ids_by_type(1, "code128", Some("%d12")).is_ok());
        // Invalid Code 128 (uses %h)
        assert!(generate_ids_by_type(1, "code128", Some("%h12")).is_err());
    }

    #[test]
    fn test_default_masks() {
        assert_eq!(get_default_mask("qr").unwrap(), "%h32");
        assert_eq!(get_default_mask("code128").unwrap(), "%d12");
        assert!(get_default_mask("unknown").is_err());
    }
}
