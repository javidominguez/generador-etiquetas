use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Template {
    pub nombre: String,
    pub page_width: f64,
    pub page_height: f64,
    pub label_width: f64,
    pub label_height: f64,
    pub rows: u32,
    pub cols: u32,
    pub margin_left: f64,
    pub margin_right: f64,
    pub margin_top: f64,
    pub margin_bottom: f64,
    pub horizontal_pitch: f64,
    pub vertical_pitch: f64,
}

pub fn load_templates<P: AsRef<Path>>(path: P) -> Result<Vec<Template>> {
    let file = File::open(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            anyhow!(
                "No se pudo encontrar el archivo de plantillas: '{}'.\n\
                Asegúrate de que el archivo existe o especifica la ruta correcta usando el flag '-f' (ej. -f mis-plantillas.json).",
                path.as_ref().display()
            )
        } else {
            e.into()
        }
    })?;
    let reader = BufReader::new(file);
    let templates: Vec<Template> = serde_json::from_reader(reader)?;
    Ok(templates)
}

pub fn save_templates<P: AsRef<Path>>(path: P, templates: &[Template]) -> Result<()> {
    let path = path.as_ref();
    let tmp_path = path.with_extension("json.tmp");

    {
        // Scope para asegurar que el archivo se cierre y se vuelquen los datos
        let file = File::create(&tmp_path)?;
        serde_json::to_writer_pretty(file, templates)?;
    } // El archivo se cierra automáticamente al salir de este bloque

    std::fs::rename(tmp_path, path)?;
    Ok(())
}

pub fn select_template(templates: &[Template], identifier: &str) -> Result<Template> {
    // Intentar seleccionar por número
    if let Ok(index) = identifier.parse::<usize>()
        && index > 0
        && index <= templates.len()
    {
        return Ok(templates[index - 1].clone());
    }


    // Intentar seleccionar por nombre
    templates
        .iter()
        .find(|t| t.nombre.to_lowercase() == identifier.to_lowercase())
        .cloned()
        .ok_or_else(|| anyhow!("Plantilla no encontrada: {}", identifier))
}
