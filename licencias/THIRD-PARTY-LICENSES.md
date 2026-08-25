# Third-Party Licenses

Este archivo contiene información sobre las licencias y las dependencias de terceros utilizadas por este proyecto.

Las dependencias indicadas a continuación son bibliotecas de código abierto utilizadas directamente por la aplicación. Cada una conserva sus propios derechos de autor y condiciones de licencia. La inclusión de estas bibliotecas en el proyecto no modifica sus respectivas licencias.

## Dependencias principales

### anyhow

**Licencia:** MIT OR Apache-2.0
**Repositorio:** https://github.com/dtolnay/anyhow

Biblioteca para la gestión sencilla y flexible de errores en aplicaciones Rust. Se utiliza para representar, propagar y enriquecer errores durante la ejecución de la aplicación. Permite utilizar un tipo de error común y añadir información contextual a los errores.

### clap

**Licencia:** MIT OR Apache-2.0
**Repositorio:** https://github.com/clap-rs/clap

Biblioteca utilizada para analizar y validar los argumentos de la línea de comandos. Se encarga de los comandos, opciones, parámetros, validaciones y generación de la ayuda de la aplicación.

### printpdf

**Licencia:** MIT
**Repositorio:** https://github.com/fschutt/printpdf

Biblioteca utilizada para crear y generar documentos PDF. En este proyecto se utiliza para construir los documentos que contienen las etiquetas y posicionar en ellos los elementos gráficos y códigos generados.

### rand

**Licencia:** MIT OR Apache-2.0
**Repositorio:** https://github.com/rust-random/rand

Biblioteca para generación de números y datos pseudoaleatorios. Se utiliza para las funcionalidades que requieren generación de valores aleatorios dentro de la aplicación.

### regex

**Licencia:** MIT OR Apache-2.0
**Repositorio:** https://github.com/rust-lang/regex

Biblioteca de expresiones regulares para Rust. Se utiliza para analizar, validar y procesar patrones de texto, incluyendo la validación de máscaras y formatos de datos utilizados por la aplicación.

**Nota:** determinadas tablas de datos Unicode incluidas en el proyecto `regex` están sujetas además a la Unicode License Agreement.

### rxing

**Licencia:** Apache-2.0
**Repositorio:** https://github.com/rxing-core/rxing

Biblioteca de códigos de barras para Rust basada en un port de ZXing. En este proyecto se utiliza para la generación de códigos de diferentes simbologías, incluyendo QR, Aztec y Code 128.

`rxing` incorpora código derivado de ZXing, que está bajo Apache License 2.0, así como componentes portados desde `zxing-cpp`, también bajo Apache License 2.0. Los correspondientes derechos de autor permanecen con sus respectivos autores y contribuyentes.

### serde

**Licencia:** MIT OR Apache-2.0
**Repositorio:** https://github.com/serde-rs/serde

Framework de serialización y deserialización de estructuras de datos de Rust. Se utiliza para convertir las estructuras internas de la aplicación a diferentes formatos y para reconstruirlas a partir de esos formatos.

### serde_json

**Licencia:** MIT OR Apache-2.0
**Repositorio:** https://github.com/serde-rs/json

Implementación de soporte para el formato JSON basada en Serde. Se utiliza para leer, interpretar y generar datos de configuración y otros datos estructurados en formato JSON.

### thiserror

**Licencia:** MIT OR Apache-2.0
**Repositorio:** https://github.com/dtolnay/thiserror

Biblioteca que proporciona macros para definir tipos de error personalizados en Rust. Se utiliza para declarar y gestionar errores específicos de la aplicación de una forma estructurada y compatible con el sistema estándar de errores de Rust.

## Dependencias transitivas

La lista anterior contiene únicamente las dependencias de nivel superior utilizadas directamente por el proyecto. Estas bibliotecas, a su vez, pueden depender de otras bibliotecas de código abierto.

Por tanto, la distribución de la aplicación puede incluir dependencias transitivas adicionales con sus propias licencias y condiciones.

Para obtener una relación completa y actualizada de las dependencias utilizadas en una compilación concreta, así como sus licencias, puede utilizarse `cargo-license`:

```text
cargo license
```

ejecutándolo desde la raíz del proyecto.

Para fines de auditoría y cumplimiento de las condiciones de las licencias, se recomienda generar esta información a partir del estado concreto del proyecto y del archivo `Cargo.lock` utilizado para la compilación.

## Textos de las licencias

Los textos completos de las licencias de las dependencias de terceros deben conservarse de acuerdo con las condiciones de cada licencia.

Cuando una dependencia se distribuye bajo una licencia dual, como `MIT OR Apache-2.0`, sus autores permiten utilizarla bajo cualquiera de las dos licencias, de acuerdo con sus respectivos términos.

Este documento proporciona únicamente una referencia de las dependencias y sus licencias. En caso de discrepancia, prevalecerán los textos de las licencias originales incluidos por los respectivos proyectos de terceros.

## Aviso sobre componentes derivados

Algunos componentes utilizados por este proyecto incorporan o derivan código de otros proyectos de código abierto. En particular, `rxing` incorpora código procedente de ZXing y componentes portados desde zxing-cpp. Estos componentes permanecen sujetos a sus respectivas condiciones de licencia y derechos de autor.
