# Generador de etiquetas

Aplicación para generar e imprimir hojas de etiquetas con **códigos QR, Code 128 y Aztec**.

El programa permite generar rápidamente identificadores únicos aleatorios, colocarlos en etiquetas y obtener un PDF preparado para su impresión.

## Características principales

* Generación de identificadores únicos aleatorios.
* Generación de etiquetas con:

  * **QR**
  * **Code 128**
  * **Aztec**
* Selección de diferentes plantillas de etiquetas.
* Generación de documentos PDF preparados para imprimir.
* Exportación de los identificadores generados a CSV.
* Apertura automática del PDF generado.
* Impresión directa en la impresora predeterminada.
* Herramienta de calibración para comprobar la posición y dimensiones de las etiquetas.
* Gestión de plantillas desde la propia aplicación.

## Uso básico

El programa se ejecuta desde una terminal de Windows.

La estructura general es:

```text
generador-etiquetas.exe <comando> [opciones]
```

Los comandos disponibles son:

| Comando       | Función                                         |
| ------------- | ----------------------------------------------- |
| `qr`          | Genera etiquetas con códigos QR                 |
| `code128`     | Genera etiquetas con códigos de barras Code 128 |
| `aztec`       | Genera etiquetas con códigos Aztec              |
| `calibracion` | Genera una hoja para calibrar una plantilla     |
| `templates`   | Consulta y gestiona las plantillas              |

También están disponibles:

```text
-h, --help
```

Muestra la ayuda.

```text
-V, --version
```

Muestra la versión instalada del programa.

---

# Generación de etiquetas

Los comandos `qr`, `code128` y `aztec` tienen un funcionamiento similar.

Por ejemplo:

```text
generador-etiquetas.exe qr 100
```

genera 100 etiquetas con códigos QR.

La cantidad de etiquetas es un argumento obligatorio.

También puede expresarse mediante una cantidad de páginas. Por ejemplo:

```text
generador-etiquetas.exe qr 2P
```

genera las etiquetas necesarias para llenar dos páginas completas utilizando la plantilla seleccionada.

## Identificadores

Las etiquetas no contienen texto arbitrario introducido por el usuario. Cada etiqueta contiene un **identificador único generado aleatoriamente**.

De forma predeterminada, el programa genera identificadores utilizando el formato establecido para cada tipo de código.

Opcionalmente, se puede utilizar `--id-format` para definir el formato que tendrán los identificadores.

Por ejemplo:

```text
generador-etiquetas.exe qr 100 --id-format "%A{8}"
```

genera identificadores alfanuméricos de ocho caracteres.

## Máscaras de identificadores

Las máscaras permiten definir qué caracteres pueden aparecer en cada posición del identificador.

La sintaxis utiliza `%` como carácter de control.

### `%d` — Dígitos

Genera un carácter numérico entre `0` y `9`.

Por ejemplo:

```text
%d{8}
```

genera identificadores de ocho dígitos, como:

```text
58310472
```

### `%h` — Hexadecimal

Genera un carácter hexadecimal.

Los caracteres posibles son:

```text
0-9
a-f
```

Por ejemplo:

```text
%h{12}
```

genera un identificador hexadecimal de 12 caracteres.

### `%a` — Alfanumérico en minúsculas

Genera un carácter alfanumérico utilizando:

```text
a-z
0-9
```

Por ejemplo:

```text
%a{10}
```

genera un identificador de diez caracteres en minúsculas.

### `%A` — Alfanumérico

Genera un carácter alfanumérico utilizando letras mayúsculas, letras minúsculas y números:

```text
a-z
A-Z
0-9
```

Por ejemplo:

```text
%A{12}
```

genera un identificador alfanumérico de doce caracteres.

## Texto fijo en las máscaras

Las máscaras también pueden combinar texto fijo con caracteres generados.

Por ejemplo:

```text
BOX-%A{8}
```

puede generar identificadores como:

```text
BOX-7kP2a91X
BOX-f82Lm4Qz
BOX-1aX7P0bc
```

Esto permite establecer prefijos o formatos reconocibles para los identificadores.

## Longitud y límites

La longitud indicada en una máscara determina el número de caracteres generados para ese elemento.

La máscara debe ser válida y respetar las restricciones del tipo de código utilizado.

El programa valida la máscara antes de comenzar la generación. Si contiene una sintaxis incorrecta, un especificador no válido o una combinación que no puede utilizarse, la operación se detiene y se muestra el correspondiente error en lugar de generar una hoja parcialmente válida.

Además, el identificador generado debe poder codificarse correctamente en el tipo de código seleccionado.

En particular, **Code 128 utiliza únicamente `%d` como máscara**, por lo que los identificadores para este formato deben estar compuestos por dígitos.

---

# Opciones comunes

Los tres comandos de generación disponen de las siguientes opciones.

### `--id-format`

Define la máscara utilizada para generar los identificadores.

Ejemplo:

```text
generador-etiquetas.exe qr 50 --id-format "QR-%A{10}"
```

### `-f, --templates-file`

Permite utilizar un archivo JSON diferente para las plantillas.

Por defecto:

```text
plantillas.json
```

Ejemplo:

```text
generador-etiquetas.exe qr 50 --templates-file mis-plantillas.json
```

### `-t, --template`

Selecciona la plantilla que se utilizará.

Puede indicarse mediante su **nombre o número**.

Ejemplo:

```text
generador-etiquetas.exe qr 50 --template Apli
```

o:

```text
generador-etiquetas.exe qr 50 --template 1
```

Si no se especifica, se utiliza la plantilla predeterminada.

### `-o, --output`

Permite establecer el nombre del PDF generado.

Por defecto:

```text
etiquetas.pdf
```

Ejemplo:

```text
generador-etiquetas.exe qr 50 --output cajas.pdf
```

### `--csv`

Guarda en un archivo CSV los identificadores generados.

Esto resulta especialmente útil para conservar un registro de las etiquetas creadas.

Ejemplo:

```text
generador-etiquetas.exe qr 100 --csv identificadores.csv
```

### `--print`

Envía directamente el PDF generado a la impresora predeterminada del sistema.

Ejemplo:

```text
generador-etiquetas.exe qr 100 --print
```

### `--open`

Abre automáticamente el PDF generado con la aplicación predeterminada del sistema.

Ejemplo:

```text
generador-etiquetas.exe qr 100 --open
```

Las opciones `--print` y `--open` no pueden utilizarse conjuntamente.

---

# Códigos QR

El comando:

```text
generador-etiquetas.exe qr <CANTIDAD>
```

genera una hoja o conjunto de hojas de etiquetas con códigos QR.

Ejemplo:

```text
generador-etiquetas.exe qr 100
```

Con una máscara:

```text
generador-etiquetas.exe qr 100 --id-format "QR-%A{10}"
```

Con una plantilla concreta:

```text
generador-etiquetas.exe qr 100 --template 2
```

---

# Códigos Code 128

El comando:

```text
generador-etiquetas.exe code128 <CANTIDAD>
```

genera etiquetas con códigos de barras Code 128.

Ejemplo:

```text
generador-etiquetas.exe code128 50
```

Code 128 tiene una limitación adicional: la máscara solo admite `%d`.

Por ejemplo:

```text
generador-etiquetas.exe code128 50 --id-format "123-%d{8}"
```

genera identificadores numéricos con un prefijo fijo.

El tamaño físico necesario para un Code 128 depende de la longitud del identificador. Por ello, un identificador puede ser válido pero no caber en una determinada plantilla.

---

# Códigos Aztec

El comando:

```text
generador-etiquetas.exe aztec <CANTIDAD>
```

genera etiquetas con códigos Aztec.

Ejemplo:

```text
generador-etiquetas.exe aztec 100
```

También permite utilizar máscaras, plantillas, exportación CSV, apertura del PDF e impresión directa.

Por ejemplo:

```text
generador-etiquetas.exe aztec 100 --id-format "AZ-%A{12}" --template 1 --csv aztec.csv
```

---

# Calibración

La calibración permite comprobar que una plantilla está correctamente definida y que la impresora reproduce las dimensiones y posiciones esperadas.

Se ejecuta mediante:

```text
generador-etiquetas.exe calibracion
```

El programa genera una hoja PDF de calibración correspondiente a la plantilla seleccionada.

La finalidad de esta hoja es comprobar:

* La posición de las etiquetas.
* Los márgenes.
* La separación entre etiquetas.
* Las dimensiones físicas.
* La correspondencia entre el PDF y la hoja real de etiquetas.

## Seleccionar una plantilla

Puede utilizarse:

```text
generador-etiquetas.exe calibracion --template 1
```

o:

```text
generador-etiquetas.exe calibracion --template Apli
```

También puede especificarse otro archivo de plantillas:

```text
generador-etiquetas.exe calibracion --templates-file mis-plantillas.json
```

## Nombre del archivo

Por defecto, el PDF se genera con un nombre basado en la plantilla:

```text
calibracion_{plantilla}.pdf
```

También se puede especificar manualmente:

```text
generador-etiquetas.exe calibracion --output prueba.pdf
```

## Imprimir o abrir la calibración

Para imprimirla directamente:

```text
generador-etiquetas.exe calibracion --print
```

Para abrirla en el visor PDF predeterminado:

```text
generador-etiquetas.exe calibracion --open
```

### Procedimiento recomendado

La calibración debe imprimirse **sin ningún escalado**. En el diálogo de impresión se debe seleccionar el tamaño real, normalmente **100 % / tamaño real**.

Una vez impresa, la hoja puede utilizarse sobre una hoja de etiquetas para comprobar si las posiciones coinciden.

Si las líneas o marcas de calibración no coinciden con las etiquetas físicas, probablemente sea necesario revisar la plantilla o la configuración de impresión.

---

# Gestión de plantillas

El comando:

```text
generador-etiquetas.exe templates
```

permite consultar y gestionar las plantillas de etiquetas.

## Listar plantillas

Para mostrar las plantillas disponibles:

```text
generador-etiquetas.exe templates --list
```

La lista permite identificar las plantillas por su nombre y número.

## Menú de gestión

Para abrir el menú interactivo:

```text
generador-etiquetas.exe templates --manage
```

Desde este menú se pueden gestionar las plantillas disponibles sin tener que editar manualmente el archivo JSON.

## Archivo de plantillas

Por defecto, el programa utiliza:

```text
plantillas.json
```

También puede especificarse otro archivo:

```text
generador-etiquetas.exe templates --list --templates-file mis-plantillas.json
```

Esto permite mantener diferentes conjuntos de plantillas si se utilizan distintos tipos de papel o configuraciones.

---

# Plantillas y precisión de impresión

Cada plantilla describe la distribución física de las etiquetas sobre la hoja: tamaño, posición, márgenes, filas, columnas y separación.

La plantilla seleccionada debe corresponder al papel utilizado.

Es especialmente importante imprimir el PDF sin modificar su escala. Las opciones del visor PDF o del controlador de la impresora que ajusten automáticamente el documento al papel pueden alterar las dimensiones y provocar que las etiquetas no coincidan con el papel físico.

Se recomienda utilizar primero el comando `calibracion` cuando se incorpora una nueva plantilla o una nueva impresora.

---

# Ejemplos rápidos

### Generar 100 códigos QR

```text
generador-etiquetas.exe qr 100
```

### Generar dos páginas completas de códigos QR

```text
generador-etiquetas.exe qr 2P
```

### Generar QR con identificadores personalizados

```text
generador-etiquetas.exe qr 100 --id-format "QR-%A{10}"
```

### Generar Code 128

```text
generador-etiquetas.exe code128 50
```

### Generar Aztec y guardar los identificadores

```text
generador-etiquetas.exe aztec 100 --csv identificadores.csv
```

### Generar etiquetas y abrir el PDF

```text
generador-etiquetas.exe qr 100 --open
```

### Generar etiquetas e imprimirlas directamente

```text
generador-etiquetas.exe qr 100 --print
```

### Seleccionar una plantilla

```text
generador-etiquetas.exe qr 100 --template 2
```

### Comprobar una plantilla mediante calibración

```text
generador-etiquetas.exe calibracion --template 2 --open
```

### Consultar las plantillas disponibles

```text
generador-etiquetas.exe templates --list
```

### Gestionar las plantillas

```text
generador-etiquetas.exe templates --manage
```

---

# Licencia

El proyecto se distribuye bajo los términos establecidos en `licencias/LICENCIA.md`.

Consulte dicho archivo para conocer las condiciones de uso, modificación y redistribución del programa y de su código fuente.

El proyecto utiliza componentes de terceros que pueden estar sujetos a sus propias condiciones de licencia. Consulte `licencias/THIRD-PARTY-LICENSES.md` para más información.

# Desarrollo

Durante el desarrollo se han utilizado herramientas de inteligencia artificial, incluyendo **Gemini** y **GPT**, como herramientas de asistencia para programación, análisis y desarrollo del proyecto.
