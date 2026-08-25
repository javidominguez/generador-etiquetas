use crate::templates::Template;

// Constante para la conversión de milímetros a puntos PDF.
// ReportLab utiliza puntos donde 1 pulgada = 72 puntos,
// y 1 pulgada = 25.4 mm.
pub fn get_label_position(fila: u32, columna: u32, plantilla: &Template) -> (f64, f64) {
    let x = plantilla.margin_left + (columna as f64) * plantilla.horizontal_pitch;

    let y_desde_arriba = plantilla.margin_top + (fila as f64) * plantilla.vertical_pitch;

    let y = plantilla.page_height - y_desde_arriba - plantilla.label_height;

    (x, y)
}

/// Calcula el área útil dentro de una etiqueta aplicando el margen de seguridad.
/// Devuelve (ancho_util, alto_util) en mm.
pub fn get_printable_area(plantilla: &Template, margen_seguridad: f64) -> (f64, f64) {
    let ancho_util = (plantilla.label_width - 2.0 * margen_seguridad).max(0.0);
    let alto_util = (plantilla.label_height - 2.0 * margen_seguridad).max(0.0);
    (ancho_util, alto_util)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::templates::Template;

    #[test]
    fn test_label_position() {
        let plantilla = Template {
            nombre: "Test".to_string(),
            page_width: 210.0,
            page_height: 297.0,
            label_width: 38.1,
            label_height: 21.2,
            rows: 10,
            cols: 5,
            margin_left: 10.0,
            margin_right: 10.0,
            margin_top: 10.0,
            margin_bottom: 10.0,
            horizontal_pitch: 40.0,
            vertical_pitch: 25.0,
        };

        // Fila 0, Columna 0
        let (x, y) = get_label_position(0, 0, &plantilla);
        // x = 10 + 0 * 40 = 10.0
        // y = 297 - (10 + 0 * 25) - 21.2 = 265.8
        assert!((x - 10.0).abs() < 0.001);
        assert!((y - 265.8).abs() < 0.001);
    }

    #[test]
    fn test_printable_area() {
        let plantilla = Template {
            nombre: "Test".to_string(),
            page_width: 100.0,
            page_height: 100.0,
            label_width: 50.0,
            label_height: 30.0,
            rows: 1,
            cols: 1,
            margin_left: 0.0,
            margin_right: 0.0,
            margin_top: 0.0,
            margin_bottom: 0.0,
            horizontal_pitch: 50.0,
            vertical_pitch: 30.0,
        };

        let (w, h) = get_printable_area(&plantilla, 2.0); // 2mm margen
        assert_eq!(w, 46.0);
        assert_eq!(h, 26.0);
    }
}
