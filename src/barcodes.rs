use anyhow::{Result, anyhow};
use rxing::{BarcodeFormat, EncodeHints, MultiFormatWriter, Writer, common::BitMatrix};

/// Representación lógica de un código de barras.
pub struct BarcodeLogicalData {
    /// Secuencia lógica de módulos (1 = negro, 0 = blanco).
    pub modules: Vec<u8>,
    /// Número de módulos en horizontal.
    pub width: usize,
    /// Número de módulos en vertical.
    pub height: usize,
}

/// Representación física calculada de un código de barras.
pub struct BarcodePhysicalLayout {
    pub width_mm: f64,
    pub height_mm: f64,
    pub module_width: f64,
    pub module_height: f64,
    pub quiet_zone: f64,
}

/// Representación geométrica exacta de un código de barras (mantiene compatibilidad).
pub struct BarcodeData {
    pub logical: BarcodeLogicalData,
    pub layout: BarcodePhysicalLayout,
}

impl BarcodeData {
    /// Calcula el ancho físico total del código de barras en mm, incluyendo quiet zones.
    pub fn physical_width(&self) -> f64 {
        (self.logical.width as f64 * self.layout.module_width) + (2.0 * self.layout.quiet_zone)
    }
}

/// Representación de un código QR.
pub struct QrData {
    /// Matriz completa (símbolo + quiet zone incluidos).
    pub matrix: BitMatrix,
}

impl QrData {
    pub fn matrix_size(&self) -> usize {
        self.matrix.width() as usize
    }
}

pub struct AztecData {
    pub matrix: BitMatrix,
}

impl AztecData {
    pub fn matrix_size(&self) -> usize {
        self.matrix.width() as usize
    }
}

// Constantes para dimensionamiento
const CODE128_MIN_MODULE_WIDTH: f64 = 0.2; // mm
const CODE128_MIN_MODULE_HEIGHT: f64 = 10.0; // mm
const CODE128_NOMINAL_MODULE_WIDTH: f64 = 0.32; // mm

/// Calcula el tamaño del módulo y el tamaño físico total para un código QR o Aztec que encaje en el área disponible.
pub fn calculate_fitting_dimensions(
    matrix_size: usize,
    available_width: f64,
    available_height: f64,
) -> (f64, f64, f64) {
    let module_size =
        (available_width / matrix_size as f64).min(available_height / matrix_size as f64);
    let physical_w = matrix_size as f64 * module_size;
    let physical_h = matrix_size as f64 * module_size;
    (module_size, physical_w, physical_h)
}

/// Ajusta las dimensiones físicas de un código Code 128 para que encaje en el área disponible.
pub fn fit_code128(
    data: &mut BarcodeData,
    available_width: f64,
    available_height: f64,
) -> Result<()> {
    // 1. Ajuste de Altura (con margen de 2mm arriba/abajo)
    let altura_barras = (available_height - 4.0).max(CODE128_MIN_MODULE_HEIGHT);

    if altura_barras < CODE128_MIN_MODULE_HEIGHT {
        return Err(anyhow!(
            "La etiqueta ({}mm) es demasiado baja para la altura mínima del código.",
            available_height
        ));
    }

    // 2. Ajuste de Anchura (escala descendente)
    let ancho_maximo = available_width - 2.0 * data.layout.quiet_zone;
    if ancho_maximo <= 0.0 {
        return Err(anyhow!(
            "No hay suficiente espacio para la zona de silencio."
        ));
    }

    let ancho_requerido_nominal = data.logical.width as f64 * CODE128_NOMINAL_MODULE_WIDTH;

    let final_module_width = if ancho_requerido_nominal <= ancho_maximo {
        CODE128_NOMINAL_MODULE_WIDTH
    } else {
        let ancho_reducido = ancho_maximo / data.logical.width as f64;

        if ancho_reducido < CODE128_MIN_MODULE_WIDTH {
            return Err(anyhow!(
                "El código es demasiado ancho para la etiqueta (módulo mínimo de {}mm no alcanzable).",
                CODE128_MIN_MODULE_WIDTH
            ));
        }
        ancho_reducido
    };

    data.layout.module_width = final_module_width;
    data.layout.module_height = altura_barras;
    data.layout.width_mm =
        (data.logical.width as f64 * final_module_width) + (2.0 * data.layout.quiet_zone);
    data.layout.height_mm = altura_barras;

    Ok(())
}

/// Genera la matriz de bits de un código Aztec.
pub fn generate_aztec_matrix(text: &str) -> Result<BitMatrix> {
    let writer = MultiFormatWriter::default();

    // Generar la matriz
    let matrix = writer
        .encode(
            text,
            &BarcodeFormat::AZTEC,
            0, // Ancho 0 para que rxing calcule el tamaño mínimo necesario
            0, // Alto 0
        )
        .map_err(|e| anyhow!("Error al generar Aztec: {}", e))?;

    Ok(matrix)
}

/// Genera la estructura de datos para un código Code 128 con parámetros de referencia.
pub fn generate_code128_data(text: &str) -> Result<BarcodeData> {
    let writer = MultiFormatWriter::default();

    // Generar la matriz usando rxing, que también soporta CODE_128
    let matrix = writer
        .encode(text, &BarcodeFormat::CODE_128, 0, 0)
        .map_err(|e| anyhow!("Error al generar Code 128 (datos: '{}'): {}", text, e))?;

    // Convertir BitMatrix a Vec<u8> (1=negro, 0=blanco)
    let mut modules = Vec::new();
    for y in 0..matrix.height() {
        for x in 0..matrix.width() {
            modules.push(if matrix.get(x, y) { 1 } else { 0 });
        }
    }

    let logical = BarcodeLogicalData {
        width: matrix.width() as usize,
        height: matrix.height() as usize,
        modules,
    };

    let layout = BarcodePhysicalLayout {
        width_mm: 0.0, // Se calculará después
        height_mm: 18.0,
        module_width: 0.32,
        module_height: 18.0,
        quiet_zone: 2.0,
    };

    Ok(BarcodeData { logical, layout })
}
/// Genera la estructura QR.
pub fn generate_qr_data(text: &str) -> Result<QrData> {
    let writer = MultiFormatWriter::default();

    let mut hints = EncodeHints::default();
    hints.ErrorCorrection = Some("L".to_string());
    hints.Margin = Some("4".to_string());

    // Generar la matriz QR con autoselección de versión (0, 0)
    let matrix = writer
        .encode_with_hints(text, &BarcodeFormat::QR_CODE, 0, 0, &hints)
        .map_err(|e| anyhow!("Error al generar QR: {}", e))?;

    Ok(QrData { matrix })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::templates::Template;

    #[test]
    fn test_code128_physical_constraints() {
        // IDs representativos
        let test_cases = vec!["ABC", "01234567890123456789012345678901", "ABC1234567890"];

        // Plantilla válida
        let valid_template = Template {
            nombre: "Valid".to_string(),
            page_width: 210.0,
            page_height: 297.0,
            label_width: 100.0,
            label_height: 20.0,
            rows: 1,
            cols: 1,
            margin_left: 0.0,
            margin_right: 0.0,
            margin_top: 0.0,
            margin_bottom: 0.0,
            horizontal_pitch: 100.0,
            vertical_pitch: 20.0,
        };

        // Plantilla inválida
        let small_template = Template {
            nombre: "Small".to_string(),
            page_width: 210.0,
            page_height: 297.0,
            label_width: 10.0,
            label_height: 20.0,
            rows: 1,
            cols: 1,
            margin_left: 0.0,
            margin_right: 0.0,
            margin_top: 0.0,
            margin_bottom: 0.0,
            horizontal_pitch: 10.0,
            vertical_pitch: 20.0,
        };

        for t in test_cases {
            let barcode_data = generate_code128_data(t).expect("Debería generar Code 128");
            let width_mm = barcode_data.physical_width();

            // Comprobación: debe caber en la plantilla válida
            assert!(
                width_mm <= valid_template.label_width,
                "El código debería caber en la etiqueta válida"
            );

            // Comprobación: debe ser rechazado por la plantilla pequeña
            assert!(
                width_mm > small_template.label_width,
                "El código debería ser rechazado por la etiqueta pequeña"
            );
        }
    }

    #[test]
    fn test_qr_generation_equivalence() {
        let test_cases = vec![
            ("012345678901", 21),
            ("01234567890123456789012345678901", 21),
            (
                "0123456789012345678901234567890101234567890123456789012345678901",
                25,
            ),
        ];

        for (text, min_data_size) in test_cases {
            let qr_data = generate_qr_data(text).expect("Debería generar QR");
            let expected_total_size = min_data_size + 8;
            assert!(qr_data.matrix.width() >= expected_total_size);
            assert_eq!(qr_data.matrix.width(), qr_data.matrix.height());
            let size = qr_data.matrix.width();
            for i in 0..4 {
                let i = i as u32;
                for j in 0..size {
                    assert!(!qr_data.matrix.get(i, j));
                    assert!(!qr_data.matrix.get(size - 1 - i, j));
                    assert!(!qr_data.matrix.get(j, i));
                    assert!(!qr_data.matrix.get(j, size - 1 - i));
                }
            }
        }
    }
}
