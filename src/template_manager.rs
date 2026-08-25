use crate::templates::{load_templates, save_templates, Template};
use anyhow::Result;
use std::io::{self, Write};
use std::path::Path;
use std::str::FromStr;

pub fn validar(p: &Template) -> bool {
    // 1. Comprobaciones de invariantes estrictas
    if p.rows == 0 || p.cols == 0 {
        println!("Error: Filas y columnas deben ser >= 1.");
        return false;
    }
    if p.page_width <= 0.0 || p.page_height <= 0.0 {
        println!("Error: Dimensiones de página deben ser positivas.");
        return false;
    }
    if p.label_width <= 0.0 || p.label_height <= 0.0 {
        println!("Error: Dimensiones de etiqueta deben ser positivas.");
        return false;
    }
    if p.horizontal_pitch < p.label_width || p.vertical_pitch < p.label_height {
        println!("Error: El paso debe ser >= que la etiqueta.");
        return false;
    }
    if p.margin_left < 0.0 || p.margin_right < 0.0 || p.margin_top < 0.0 || p.margin_bottom < 0.0 {
        println!("Error: Márgenes no pueden ser negativos.");
        return false;
    }

    // 2. Comprobación de encaje geométrico
    let ancho_necesario =
        p.margin_left + p.margin_right + p.label_width + ((p.cols - 1) as f64 * p.horizontal_pitch);
    let alto_necesario =
        p.margin_top + p.margin_bottom + p.label_height + ((p.rows - 1) as f64 * p.vertical_pitch);

    let tolerancia = 0.5; // mm

    let ancho_ok = (ancho_necesario - p.page_width).abs() <= tolerancia;
    let alto_ok = (alto_necesario - p.page_height).abs() <= tolerancia;

    if !ancho_ok {
        println!(
            "ADVERTENCIA: El ancho calculado ({:.2}mm) no coincide con el ancho de página ({}mm).",
            ancho_necesario, p.page_width
        );
    }
    if !alto_ok {
        println!(
            "ADVERTENCIA: El alto calculado ({:.2}mm) no coincide con el alto de página ({}mm).",
            alto_necesario, p.page_height
        );
    }

    ancho_ok && alto_ok
}

fn pedir_campo<T: FromStr + ToString + Clone>(label: &str, actual: Option<&T>) -> T {
    loop {
        print!(
            "{}{}: ",
            label,
            if let Some(a) = actual {
                format!(" [{}]", a.to_string())
            } else {
                "".to_string()
            }
        );
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let val = input.trim();
        if val.is_empty() {
            if let Some(a) = actual {
                return a.clone();
            }
        }
        match T::from_str(val) {
            Ok(v) => return v,
            Err(_) => println!("Valor no válido."),
        }
    }
}

pub fn editar(p: &Template) -> Template {
    let mut r = p.clone();
    r.nombre = pedir_campo("Nombre de la plantilla", Some(&p.nombre));
    r.page_width = pedir_campo("Ancho de página (mm)", Some(&p.page_width));
    r.page_height = pedir_campo("Alto de página (mm)", Some(&p.page_height));
    r.label_width = pedir_campo("Ancho de etiqueta (mm)", Some(&p.label_width));
    r.label_height = pedir_campo("Alto de etiqueta (mm)", Some(&p.label_height));
    r.rows = pedir_campo("Filas", Some(&p.rows));
    r.cols = pedir_campo("Columnas", Some(&p.cols));
    r.margin_left = pedir_campo("Margen izquierdo (mm)", Some(&p.margin_left));
    r.margin_right = pedir_campo("Margen derecho (mm)", Some(&p.margin_right));
    r.margin_top = pedir_campo("Margen superior (mm)", Some(&p.margin_top));
    r.margin_bottom = pedir_campo("Margen inferior (mm)", Some(&p.margin_bottom));
    r.horizontal_pitch = pedir_campo("Paso horizontal (mm)", Some(&p.horizontal_pitch));
    r.vertical_pitch = pedir_campo("Paso vertical (mm)", Some(&p.vertical_pitch));
    r
}

pub fn manage(path: &Path) -> Result<()> {
    let mut data = load_templates(path)?;

    loop {
        println!("\nPLANTILLAS\n==========");
        for (i, p) in data.iter().enumerate() {
            println!(
                "{}. {} — {} × {} mm — {} × {}",
                i + 1,
                p.nombre,
                p.label_width,
                p.label_height,
                p.rows,
                p.cols
            );
        }
        println!(
            "\nOpciones: Escribe el número para editar, -NÚMERO para borrar, N+ para duplicar, ADD para crear o EXIT para salir."
        );

        print!("> ");
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let op = input.trim();

        if op.to_lowercase() == "exit" {
            break;
        }

        if op.to_lowercase() == "add" {
            let nueva = editar(&Template {
                nombre: "Nueva".to_string(),
                page_width: 210.0,
                page_height: 297.0,
                label_width: 0.0,
                label_height: 0.0,
                rows: 1,
                cols: 1,
                margin_left: 0.0,
                margin_right: 0.0,
                margin_top: 0.0,
                margin_bottom: 0.0,
                horizontal_pitch: 0.0,
                vertical_pitch: 0.0,
            });
            if validar(&nueva) {
                data.push(nueva);
                save_templates(path, &data)?;
            }
        } else if let Some(stripped) = op.strip_suffix('+') {
            if let Ok(n) = stripped.parse::<usize>() {
                if n > 0 && n <= data.len() {
                    let mut dup = data[n - 1].clone();
                    dup.nombre = format!("{} (copia)", dup.nombre);
                    let duplicada = editar(&dup);
                    if validar(&duplicada) {
                        data.push(duplicada);
                        save_templates(path, &data)?;
                    }
                }
            }
        } else if let Ok(n) = op.parse::<i32>() {
            if n > 0 {
                let idx = (n - 1) as usize;
                if idx < data.len() {
                    let edited = editar(&data[idx]);
                    if validar(&edited) {
                        data[idx] = edited;
                        save_templates(path, &data)?;
                    }
                }
            } else if n < 0 {
                let idx = (n.abs() - 1) as usize;
                if idx < data.len() {
                    data.remove(idx);
                    save_templates(path, &data)?;
                }
            }
        } else {
            println!("Opción no válida.");
        }
    }
    Ok(())
}

pub fn export_csv(path: &Path, ids: &[String]) -> Result<()> {
    let mut file = std::fs::File::create(path)?;
    for id in ids {
        writeln!(file, "{}", id)?;
    }
    Ok(())
}
