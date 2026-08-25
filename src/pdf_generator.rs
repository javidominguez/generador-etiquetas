use crate::barcodes::{
    AztecData, BarcodeData, QrData, generate_aztec_matrix, generate_code128_data, generate_qr_data,
};
use crate::geometry::{get_label_position, get_printable_area};
use crate::templates::Template;
use anyhow::{Result, anyhow};
use printpdf::path::{PaintMode, WindingOrder};
use printpdf::{Line, Mm, PdfDocumentReference, PdfLayerReference, Point, Rect};

pub struct CodeDebugInfo {
    pub tipo: String,
    pub modulos_x: usize,
    pub modulos_y: usize,
    pub width_mm: f64,
    pub height_mm: f64,
}

pub fn render_code128(layer: &PdfLayerReference, x: f64, y: f64, data: &BarcodeData) -> CodeDebugInfo {
    let module_width = data.layout.module_width as f32;
    let module_height = data.layout.module_height as f32;

    let debug_info = CodeDebugInfo {
        tipo: "Code128".to_string(),
        modulos_x: data.logical.width,
        modulos_y: data.logical.height,
        width_mm: data.logical.width as f64 * data.layout.module_width + 2.0 * data.layout.quiet_zone,
        height_mm: data.layout.module_height,
    };

    let mut current_x = (x + data.layout.quiet_zone) as f32;

    for &module in &data.logical.modules {
        if module == 1 {
            let rect = Rect {
                ll: Point {
                    x: Mm(current_x).into(),
                    y: Mm(y as f32).into(),
                },
                ur: Point {
                    x: Mm(current_x + module_width).into(),
                    y: Mm(y as f32 + module_height).into(),
                },
                mode: PaintMode::Fill,
                winding: WindingOrder::NonZero,
            };
            layer.add_rect(rect);
        }
        current_x += module_width;
    }
    debug_info
}

pub fn render_qr(
    layer: &PdfLayerReference,
    x: f64,
    y: f64,
    data: &QrData,
    physical_w: f64,
    _physical_h: f64,
) -> CodeDebugInfo {
    let size = data.matrix_size();
    let module_size = (physical_w / size as f64) as f32;

    let debug_info = CodeDebugInfo {
        tipo: "QR".to_string(),
        modulos_x: size,
        modulos_y: size,
        width_mm: physical_w,
        height_mm: physical_w,
    };

    for row in 0..size {
        for col in 0..size {
            if data.matrix.get(col as u32, (size - 1 - row) as u32) {
                let rect = Rect {
                    ll: Point {
                        x: Mm(x as f32 + col as f32 * module_size).into(),
                        y: Mm(y as f32 + row as f32 * module_size).into(),
                    },
                    ur: Point {
                        x: Mm(x as f32 + (col + 1) as f32 * module_size).into(),
                        y: Mm(y as f32 + (row + 1) as f32 * module_size).into(),
                    },
                    mode: PaintMode::Fill,
                    winding: WindingOrder::NonZero,
                };
                layer.add_rect(rect);
            }
        }
    }
    debug_info
}

pub fn render_aztec(
    layer: &PdfLayerReference,
    x: f64,
    y: f64,
    data: &AztecData,
    physical_w: f64,
    _physical_h: f64,
    quiet_zone: f64,
) -> CodeDebugInfo {
    let size = data.matrix_size();

    let debug_info = CodeDebugInfo {
        tipo: "Aztec".to_string(),
        modulos_x: size,
        modulos_y: size,
        width_mm: physical_w,
        height_mm: physical_w,
    };

    let module_size = (physical_w - 2.0 * quiet_zone) / size as f64;
    let module_size_f32 = module_size as f32;
    let quiet_zone_f32 = quiet_zone as f32;

    for row in 0..size {
        for col in 0..size {
            if data.matrix.get(col as u32, (size - 1 - row) as u32) {
                let rect = Rect {
                    ll: Point {
                        x: Mm(x as f32 + quiet_zone_f32 + col as f32 * module_size_f32).into(),
                        y: Mm(y as f32 + quiet_zone_f32 + row as f32 * module_size_f32).into(),
                    },
                    ur: Point {
                        x: Mm(x as f32 + quiet_zone_f32 + (col + 1) as f32 * module_size_f32)
                            .into(),
                        y: Mm(y as f32 + quiet_zone_f32 + (row + 1) as f32 * module_size_f32)
                            .into(),
                    },
                    mode: PaintMode::Fill,
                    winding: WindingOrder::NonZero,
                };
                layer.add_rect(rect);
            }
        }
    }
    debug_info
}

pub fn generate_calibration_pdf(plantilla: Template, salida: &str) -> Result<()> {
    let (doc, page_index, layer_index) = printpdf::PdfDocument::new(
        "Calibración",
        Mm(plantilla.page_width as f32),
        Mm(plantilla.page_height as f32),
        "Calibración",
    );

    let layer = doc.get_page(page_index).get_layer(layer_index);
    render_calibration_sheet(&doc, &layer, &plantilla)?;

    doc.save(&mut std::io::BufWriter::new(std::fs::File::create(salida)?))?;
    Ok(())
}

pub fn render_calibration_sheet(
    doc: &PdfDocumentReference,
    layer: &PdfLayerReference,
    plantilla: &Template,
) -> Result<()> {
    let helvetica = doc.add_builtin_font(printpdf::BuiltinFont::Helvetica)?;
    let ancho = plantilla.label_width;
    let alto = plantilla.label_height;

    for fila in 0..plantilla.rows {
        for columna in 0..plantilla.cols {
            let (x, y) = get_label_position(fila, columna, plantilla);

            let rect = Rect {
                ll: Point {
                    x: Mm(x as f32).into(),
                    y: Mm(y as f32).into(),
                },
                ur: Point {
                    x: Mm(x as f32 + ancho as f32).into(),
                    y: Mm(y as f32 + alto as f32).into(),
                },
                mode: PaintMode::Stroke,
                winding: WindingOrder::NonZero,
            };
            layer.add_rect(rect);

            let cx = x + ancho / 2.0;
            let cy = y + alto / 2.0;
            let lon = 2.0;

            layer.add_line(Line {
                points: vec![
                    (
                        Point {
                            x: Mm(cx as f32 - lon).into(),
                            y: Mm(cy as f32).into(),
                        },
                        false,
                    ),
                    (
                        Point {
                            x: Mm(cx as f32 + lon).into(),
                            y: Mm(cy as f32).into(),
                        },
                        false,
                    ),
                ],
                is_closed: false,
            });
            layer.add_line(Line {
                points: vec![
                    (
                        Point {
                            x: Mm(cx as f32).into(),
                            y: Mm(cy as f32 - lon).into(),
                        },
                        false,
                    ),
                    (
                        Point {
                            x: Mm(cx as f32).into(),
                            y: Mm(cy as f32 + lon).into(),
                        },
                        false,
                    ),
                ],
                is_closed: false,
            });

            layer.use_text(
                format!("{},{}", fila + 1, columna + 1),
                4.0,
                Mm(cx as f32),
                Mm(cy as f32 - 1.5),
                &helvetica,
            );
        }
    }
    Ok(())
}

pub fn generate_pdf(
    ids: Vec<String>,
    plantilla: Template,
    salida: &str,
    tipo: &str,
    debug: bool,
) -> Result<Vec<CodeDebugInfo>> {
    let (doc, page_index, layer_index) = printpdf::PdfDocument::new(
        "Etiquetas",
        Mm(plantilla.page_width as f32),
        Mm(plantilla.page_height as f32),
        "Layer 1",
    );
    let mut current_page = page_index;
    let mut current_layer = layer_index;
    let mut debug_infos = Vec::new();

    let por_pagina = (plantilla.rows * plantilla.cols) as usize;

    for (idx, id) in ids.iter().enumerate() {
        if idx > 0 && idx % por_pagina == 0 {
            let (page, layer) = doc.add_page(
                Mm(plantilla.page_width as f32),
                Mm(plantilla.page_height as f32),
                "Layer 1",
            );
            current_page = page;
            current_layer = layer;
        }

        let fila = (idx % por_pagina) as u32 / plantilla.cols;
        let columna = (idx % por_pagina) as u32 % plantilla.cols;

        let (x, y) = get_label_position(fila, columna, &plantilla);
        let layer = doc.get_page(current_page).get_layer(current_layer);

        let (margen, tipo_render) = match tipo {
            "aztec" => (2.0, "aztec"),
            "code128" => (1.0, "code128"),
            _ => (0.0, "qr"),
        };

        let (util_w, util_h) = get_printable_area(&plantilla, margen);

        let info = match tipo_render {
            "aztec" => {
                let matrix = generate_aztec_matrix(id)?;
                let data = AztecData { matrix };
                let (_, phys_w, phys_h) = crate::barcodes::calculate_fitting_dimensions(
                    data.matrix_size(),
                    util_w,
                    util_h,
                );
                if phys_w > util_w || phys_h > util_h {
                    return Err(anyhow!("El código no cabe en la etiqueta"));
                }
                render_aztec(
                    &layer,
                    x + margen + (util_w - phys_w) / 2.0,
                    y + margen + (util_h - phys_h) / 2.0,
                    &data,
                    phys_w,
                    phys_h,
                    0.0,
                )
            }
            "code128" => {
                let mut data = generate_code128_data(id)?;
                crate::barcodes::fit_code128(&mut data, util_w, util_h)?;
                let phys_w = data.physical_width();
                let phys_h = data.layout.module_height;
                // No es necesario volver a comprobar si cabe, fit_code128 ya lo garantiza
                render_code128(
                    &layer,
                    x + margen + (util_w - phys_w) / 2.0,
                    y + margen + (util_h - phys_h) / 2.0,
                    &data,
                )
            }
            _ => {
                // qr
                let data = generate_qr_data(id)?;
                let (_, phys_w, phys_h) = crate::barcodes::calculate_fitting_dimensions(
                    data.matrix_size(),
                    util_w,
                    util_h,
                );
                if phys_w > util_w || phys_h > util_h {
                    return Err(anyhow!("El código no cabe en la etiqueta"));
                }
                render_qr(
                    &layer,
                    x + margen + (util_w - phys_w) / 2.0,
                    y + margen + (util_h - phys_h) / 2.0,
                    &data,
                    phys_w,
                    phys_h,
                )
            }
        };
        if debug {
            debug_infos.push(info);
        }
    }

    doc.save(&mut std::io::BufWriter::new(std::fs::File::create(salida)?))?;
    Ok(debug_infos)
}
