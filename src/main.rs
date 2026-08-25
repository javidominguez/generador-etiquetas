mod barcodes;
mod geometry;
mod identifiers;
mod pdf_generator;
mod template_manager;
mod templates;

use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;
use std::process::Command;

fn print_pdf(file_path: &str) -> anyhow::Result<()> {
    let path = std::fs::canonicalize(file_path)?;
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!("Start-Process -FilePath '{}' -Verb Print", path.display()),
        ])
        .status()?;
    Ok(())
}

fn open_pdf(file_path: &str) -> anyhow::Result<()> {
    let path = std::fs::canonicalize(file_path)?;
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!("Start-Process -FilePath '{}'", path.display()),
        ])
        .status()?;
    Ok(())
}

fn parse_cantidad(cantidad_str: &str, etiquetas_por_hoja: usize) -> anyhow::Result<(usize, usize)> {
    let upper = cantidad_str.to_uppercase();
    if upper.ends_with('P') {
        let num_str = &upper[..upper.len() - 1];
        if num_str.is_empty() {
            return Err(anyhow::anyhow!(
                "Especificación de páginas inválida. Use un número seguido de 'P' (ej. '2P')."
            ));
        }
        let num_paginas: usize = num_str.parse().map_err(|_| {
            anyhow::anyhow!("El número de páginas '{}' no es un número entero válido (debe ser un valor como '2P').", num_str)
        })?;
        Ok((num_paginas * etiquetas_por_hoja, num_paginas))
    } else {
        let total: usize = cantidad_str.parse().map_err(|_| {
            anyhow::anyhow!("La cantidad '{}' no es un formato válido. Debe ser un número entero (ej. '10') o páginas (ej. '2P').", cantidad_str)
        })?;
        if total == 0 {
            return Err(anyhow::anyhow!(
                "La cantidad de etiquetas debe ser mayor que cero."
            ));
        }
        let paginas = (total + etiquetas_por_hoja - 1) / etiquetas_por_hoja;
        Ok((total, paginas))
    }
}

#[derive(Parser, Debug)]
#[command(author, version, about = "Generador de etiquetas de código de barras.")]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(long, global = true, hide = true)]
    debug: bool,
}

#[derive(Args, Debug)]
struct GenerationArgs {
    #[arg(
        short = 'f',
        long = "templates-file",
        help = "Archivo JSON con la definición de plantillas (por defecto: plantillas.json)."
    )]
    templates_file: Option<PathBuf>,
    #[arg(
        short = 't',
        long = "template",
        help = "Nombre o número de la plantilla a utilizar."
    )]
    template: Option<String>,
    #[arg(
        short = 'o',
        long = "output",
        default_value = "etiquetas.pdf",
        help = "Nombre del archivo PDF de salida."
    )]
    output: String,
    #[arg(
        long = "csv",
        help = "Archivo CSV de salida con los identificadores generados."
    )]
    csv: Option<PathBuf>,
    #[arg(
        long = "print",
        help = "Imprime el archivo PDF generado directamente en la impresora predeterminada.",
        conflicts_with = "open"
    )]
    print: bool,
    #[arg(
        long = "open",
        help = "Abre el archivo PDF generado en la aplicación predeterminada del sistema.",
        conflicts_with = "print"
    )]
    open: bool,
}

#[derive(Args, Debug)]
struct CalibracionArgs {
    #[arg(
        short = 'f',
        long = "templates-file",
        help = "Archivo JSON con la definición de plantillas (por defecto: plantillas.json)."
    )]
    templates_file: Option<PathBuf>,
    #[arg(
        short = 't',
        long = "template",
        help = "Nombre o número de la plantilla a utilizar."
    )]
    template: Option<String>,
    #[arg(
        short = 'o',
        long = "output",
        help = "Nombre del archivo PDF de salida (por defecto: calibracion_{plantilla}.pdf)."
    )]
    output: Option<String>,
    #[arg(
        long = "print",
        help = "Imprime el archivo PDF generado directamente en la impresora predeterminada.",
        conflicts_with = "open"
    )]
    print: bool,
    #[arg(
        long = "open",
        help = "Abre el archivo PDF generado en la aplicación predeterminada del sistema.",
        conflicts_with = "print"
    )]
    open: bool,
}

#[derive(Args, Debug)]
struct TemplatesArgs {
    #[arg(
        short = 'f',
        long = "templates-file",
        help = "Archivo JSON con la definición de plantillas (por defecto: plantillas.json)."
    )]
    templates_file: Option<PathBuf>,

    #[arg(
        short = 'l',
        long = "list",
        help = "Lista las plantillas disponibles.",
        conflicts_with = "manage"
    )]
    list: bool,

    #[arg(
        short = 'm',
        long = "manage",
        help = "Abre el menú interactivo de gestión.",
        conflicts_with = "list"
    )]
    manage: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    #[command(about = "Genera un archivo PDF de etiquetas con códigos QR.")]
    Qr {
        #[arg(
            help = "Cantidad de etiquetas a generar. También puede especificarse mediante la sintaxis de páginas (ej. 10, 2P)."
        )]
        cantidad: String,
        #[arg(long, help = "Máscara de formato para el ID.")]
        id_format: Option<String>,
        #[command(flatten)]
        gen_args: GenerationArgs,
    },
    #[command(about = "Genera un archivo PDF de etiquetas con códigos de barras Code 128.")]
    Code128 {
        #[arg(
            help = "Cantidad de etiquetas a generar. También puede especificarse mediante la sintaxis de páginas (ej. 10, 2P)."
        )]
        cantidad: String,
        #[arg(long, help = "Máscara de formato para el ID (solo %d).")]
        id_format: Option<String>,
        #[command(flatten)]
        gen_args: GenerationArgs,
    },
    #[command(about = "Genera un archivo PDF de etiquetas con códigos Aztec.")]
    Aztec {
        #[arg(
            help = "Cantidad de etiquetas a generar. También puede especificarse mediante la sintaxis de páginas (ej. 10, 2P)."
        )]
        cantidad: String,
        #[arg(long, help = "Máscara de formato para el ID.")]
        id_format: Option<String>,
        #[command(flatten)]
        gen_args: GenerationArgs,
    },
    #[command(
        about = "Genera una hoja PDF de calibración para comprobar la posición y dimensiones."
    )]
    Calibracion {
        #[command(flatten)]
        cal_args: CalibracionArgs,
    },
    #[command(about = "Gestiona las plantillas de etiquetas.")]
    Templates(TemplatesArgs),
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Qr {
            cantidad,
            id_format,
            gen_args,
        } => {
            let path = gen_args
                .templates_file
                .unwrap_or_else(|| PathBuf::from("plantillas.json"));
            let tpls = templates::load_templates(&path)?;
            let plantilla = if let Some(ref nombre) = gen_args.template {
                templates::select_template(&tpls, nombre)?
            } else {
                tpls.get(0)
                    .ok_or_else(|| anyhow::anyhow!("No hay plantillas disponibles"))?
                    .clone()
            };

            let etiquetas_por_hoja = (plantilla.rows * plantilla.cols) as usize;
            let (total_etiquetas, num_paginas) = parse_cantidad(&cantidad, etiquetas_por_hoja)?;

            let ids =
                identifiers::generate_ids_by_type(total_etiquetas, "qr", id_format.as_deref())?;
            let debug_infos = pdf_generator::generate_pdf(
                ids.clone(),
                plantilla.clone(),
                &gen_args.output,
                "qr",
                cli.debug,
            )?;

            if gen_args.print {
                print_pdf(&gen_args.output)?;
            } else if gen_args.open {
                open_pdf(&gen_args.output)?;
            }

            println!("QR generado con éxito.");
            println!("- Plantilla: {}", plantilla.nombre);
            println!("- Etiquetas: {} ({} páginas)", total_etiquetas, num_paginas);
            println!("- Archivo PDF: {}", gen_args.output);
            if let Some(ref csv_path) = gen_args.csv {
                template_manager::export_csv(csv_path, &ids)?;
                println!("- Archivo CSV: {}", csv_path.display());
            }
            if cli.debug {
                println!("\n--- DEPURACIÓN DE DIMENSIONES ---");
                for info in debug_infos {
                    println!(
                        "[{}] Modulos: {}x{} | Tamaño final: {:.2}x{:.2} mm",
                        info.tipo, info.modulos_x, info.modulos_y, info.width_mm, info.height_mm
                    );
                }
            }

        }
        Commands::Code128 {
            cantidad,
            id_format,
            gen_args,
        } => {
            let path = gen_args
                .templates_file
                .unwrap_or_else(|| PathBuf::from("plantillas.json"));
            let tpls = templates::load_templates(&path)?;
            let plantilla = if let Some(ref nombre) = gen_args.template {
                templates::select_template(&tpls, nombre)?
            } else {
                tpls.get(0)
                    .ok_or_else(|| anyhow::anyhow!("No hay plantillas disponibles"))?
                    .clone()
            };

            let etiquetas_por_hoja = (plantilla.rows * plantilla.cols) as usize;
            let (total_etiquetas, num_paginas) = parse_cantidad(&cantidad, etiquetas_por_hoja)?;

            let ids = identifiers::generate_ids_by_type(
                total_etiquetas,
                "code128",
                id_format.as_deref(),
            )?;
            let debug_infos = pdf_generator::generate_pdf(
                ids.clone(),
                plantilla.clone(),
                &gen_args.output,
                "code128",
                cli.debug,
            )?;

            if gen_args.print {
                print_pdf(&gen_args.output)?;
            } else if gen_args.open {
                open_pdf(&gen_args.output)?;
            }

            println!("Code128 generado con éxito.");
            println!("- Plantilla: {}", plantilla.nombre);
            println!("- Etiquetas: {} ({} páginas)", total_etiquetas, num_paginas);
            println!("- Archivo PDF: {}", gen_args.output);
            if let Some(ref csv_path) = gen_args.csv {
                template_manager::export_csv(csv_path, &ids)?;
                println!("- Archivo CSV: {}", csv_path.display());
            }
            if cli.debug {
                println!("\n--- DEPURACIÓN DE DIMENSIONES ---");
                for info in debug_infos {
                    println!(
                        "[{}] Modulos: {}x{} | Tamaño final: {:.2}x{:.2} mm",
                        info.tipo, info.modulos_x, info.modulos_y, info.width_mm, info.height_mm
                    );
                }
            }
        }
        Commands::Aztec {
            cantidad,
            id_format,
            gen_args,
        } => {
            let path = gen_args
                .templates_file
                .unwrap_or_else(|| PathBuf::from("plantillas.json"));
            let tpls = templates::load_templates(&path)?;
            let plantilla = if let Some(ref nombre) = gen_args.template {
                templates::select_template(&tpls, nombre)?
            } else {
                tpls.get(0)
                    .ok_or_else(|| anyhow::anyhow!("No hay plantillas disponibles"))?
                    .clone()
            };

            let etiquetas_por_hoja = (plantilla.rows * plantilla.cols) as usize;
            let (total_etiquetas, num_paginas) = parse_cantidad(&cantidad, etiquetas_por_hoja)?;

            let ids =
                identifiers::generate_ids_by_type(total_etiquetas, "aztec", id_format.as_deref())?;
            let debug_infos = pdf_generator::generate_pdf(
                ids.clone(),
                plantilla.clone(),
                &gen_args.output,
                "aztec",
                cli.debug,
            )?;

            if gen_args.print {
                print_pdf(&gen_args.output)?;
            } else if gen_args.open {
                open_pdf(&gen_args.output)?;
            }

            println!("Aztec generado con éxito.");
            println!("- Plantilla: {}", plantilla.nombre);
            println!("- Etiquetas: {} ({} páginas)", total_etiquetas, num_paginas);
            println!("- Archivo PDF: {}", gen_args.output);
            if let Some(ref csv_path) = gen_args.csv {
                template_manager::export_csv(csv_path, &ids)?;
                println!("- Archivo CSV: {}", csv_path.display());
            }
            if cli.debug {
                println!("\n--- DEPURACIÓN DE DIMENSIONES ---");
                for info in debug_infos {
                    println!(
                        "[{}] Modulos: {}x{} | Tamaño final: {:.2}x{:.2} mm",
                        info.tipo, info.modulos_x, info.modulos_y, info.width_mm, info.height_mm
                    );
                }
            }
        }
        Commands::Calibracion { cal_args } => {
            let path = cal_args
                .templates_file
                .unwrap_or_else(|| PathBuf::from("plantillas.json"));
            let tpls = templates::load_templates(&path)?;
            let plantilla = if let Some(ref nombre) = cal_args.template {
                templates::select_template(&tpls, nombre)?
            } else {
                tpls.get(0)
                    .ok_or_else(|| anyhow::anyhow!("No hay plantillas disponibles"))?
                    .clone()
            };

            let output = cal_args.output.unwrap_or_else(|| {
                let sanitized_name: String = plantilla
                    .nombre
                    .chars()
                    .map(|c| {
                        if c.is_alphanumeric() || c == '_' {
                            c
                        } else {
                            '_'
                        }
                    })
                    .collect();
                format!("calibracion_{}.pdf", sanitized_name)
            });

            pdf_generator::generate_calibration_pdf(plantilla.clone(), &output)?;

            if cal_args.print {
                print_pdf(&output)?;
            } else if cal_args.open {
                open_pdf(&output)?;
            }

            println!("Hoja de calibración generada con éxito.");
            println!("- Plantilla: {}", plantilla.nombre);
            println!(
                "- Etiquetas por hoja: {} ({} × {})",
                plantilla.rows * plantilla.cols,
                plantilla.rows,
                plantilla.cols
            );
            println!("- Archivo PDF: {}", output);
        }
        Commands::Templates(args) => {
            if !args.list && !args.manage {
                println!("Error: Debes especificar --list o --manage.");
                // Mostrar ayuda es complicado con clap::Command sin acceso directo,
                // por lo que imprimimos una guía rápida.
                println!("Uso: generador-etiquetas.exe templates --list | --manage");
                return Ok(());
            }

            let path = args
                .templates_file
                .unwrap_or_else(|| PathBuf::from("plantillas.json"));
            let tpls = templates::load_templates(&path)?;

            if args.list {
                println!("\nPLANTILLAS\n==========");
                for (i, p) in tpls.iter().enumerate() {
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
            } else if args.manage {
                template_manager::manage(&path)?;
            }
        }
    }

    Ok(())
}
