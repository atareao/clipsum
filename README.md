# clipsum

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Tests](https://img.shields.io/badge/tests-47%20passing-brightgreen.svg)](tests/)
[![Build Status](https://img.shields.io/badge/build-passing-brightgreen.svg)](https://github.com/atareao/clipsum)
[![GitHub](https://img.shields.io/badge/github-atareao%2Fclipsum-blue.svg)](https://github.com/atareao/clipsum)

Generador de texto Lorem Ipsum para la terminal, escrito en Rust.

## 📝 Descripción

**clipsum** es una herramienta de línea de comandos que genera texto Lorem Ipsum aleatorio. Ideal para diseñadores, desarrolladores y cualquiera que necesite texto de relleno de forma rápida y flexible.

## ✨ Características

- 🎲 **Generación aleatoria**: Cada ejecución produce texto diferente
- 📊 **Múltiples formatos**: Palabras, oraciones o párrafos
- ⚙️ **Personalizable**: Controla la longitud de los párrafos
- 🚀 **Rápido**: Escrito en Rust para máximo rendimiento
- 🧪 **Bien probado**: 47 tests (unitarios + integración)

## 📦 Instalación

### Desde el código fuente

```bash
git clone <repository-url>
cd clipsum
cargo build --release
cargo install --path .
```

### Requisitos

- Rust 1.70 o superior

## 🚀 Uso

### Sintaxis básica

```bash
clipsum [COMANDO] [OPTIONS]
```

### Comandos

| Comando | Abreviación | Descripción |
|---------|-------------|-------------|
| `words` | `w` | Genera palabras |
| `sentences` | `s` | Genera oraciones |
| `paragraphs` | `p` | Genera párrafos (por defecto) |

### Opciones

| Opción | Descripción | Valor por defecto |
|--------|-------------|-------------------|
| `-c, --count <COUNT>` | Número de elementos a generar | `5` |
| `--min <MIN>` | Mínimo de palabras por sentence/paragraph | `40` (o `max/2` si solo se da max) |
| `--max <MAX>` | Máximo de palabras por sentence/paragraph | `80` (o `min*2` si solo se da min) |
| `-h, --help` | Muestra ayuda | - |
| `-V, --version` | Muestra versión | - |

**Nota sobre min/max:**
- Por defecto: `min=40`, `max=80`
- Si solo especificas `--min`: `max` será `min * 2`
- Si solo especificas `--max`: `min` será `max / 2`
- Si especificas ambos: se usan los valores dados
- Solo se aplican a `sentences` y `paragraphs` (no a `words`)
- **Validaciones:**
  - `--min` no puede ser negativo
  - `--max` no puede ser negativo
  - Si min=0 y max=0, se usan los valores por defecto (40, 80)

## 💡 Ejemplos

### Generar 10 palabras

```bash
clipsum words -c 10
# o con abreviación
clipsum w -c 10
```

Salida:
```
Ullus investigandi veri, nisi inveneris, et quaerendi defatigatio turpis est.
```

### Generar 3 oraciones

```bash
clipsum sentences -c 3
# o con abreviación
clipsum s -c 3
```

Salida:

```text
Hoc facillime perspici potest: Constituamus aliquem magnis. Ut Epicuro placet, nihil dolere, primum tibi recte. Fuisse. -- Torquem detraxit hosti.
```

### Generar 2 párrafos (o sin comando, por defecto)

```bash
clipsum paragraphs -c 2
# o simplemente
clipsum -c 2
# o con abreviación
clipsum p -c 2
```

Salida:

```text
Quae ad quietem et ad eos cum suavitate afflueret et illaberetur, nec manus esse contenta posset nec ulla pars vacuitate doloris sine iucundo motu voluptatis. Sin autem summa voluptas est, ut necessariae nec opera multa nec impensa expleantur...

'chaere,' inquam, 'Tite!' lictores, turma omnis chorusque: 'chaere, Tite!' hinc hostis mi Albucius, hinc inimicus. Sed iure Mucius. Ego autem mirari satis non queo unde hoc sit tam insolens domesticarum rerum fastidium...
```

### Generar párrafos cortos (10-20 palabras)

```bash
clipsum paragraphs -c 3 --min 10 --max 20
```

Salida:

```text
Et voluptatibus maximis saepe priventur et durissimis animi doloribus torqueantur, sapientia est adhibenda.

Etiam morati melius erimus, cum didicerimus quid natura postulet non intellegunt.

Oblivione obruamus et secunda iucunde ac suaviter meminerimus. Sed cum ea.
```

### Generar párrafos largos (100-150 palabras)

```bash
clipsum paragraphs -c 1 --min 100 --max 150
```

### Generar oraciones cortas (3-5 palabras)

```bash
clipsum sentences -c 10 --min 3 --max 5
```

Salida:

```text
Autem, si maxime. Quam interrogare aut. Ut. Aequitate, quam ostendis.
```

### Generar oraciones largas (20-30 palabras)

```bash
clipsum sentences -c 3 --min 20 --max 30
```

### Usar valores automáticos

```bash
# Solo min (max será min*2)
clipsum sentences -c 5 --min 10      # min=10, max=20

# Solo max (min será max/2)
clipsum sentences -c 5 --max 30      # min=15, max=30
```

### Usar con valores por defecto

```bash
clipsum                  # Genera 5 párrafos (comando por defecto)
clipsum -c 10            # Genera 10 párrafos
```

## 🏗️ Estructura del Proyecto

```
clipsum/
├── src/
│   ├── main.rs          # Punto de entrada CLI
│   └── lib.rs           # Lógica de generación
├── tests/
│   ├── test_clipsum.rs           # Tests unitarios
│   ├── test_paragraph_length.rs  # Tests de longitud
│   └── integration_tests.rs      # Tests de integración
├── Cargo.toml
└── README.md
```

## 🧪 Testing

El proyecto incluye una suite completa de 47 tests:

```bash
# Ejecutar todos los tests
cargo test

# Ejecutar solo tests unitarios
cargo test --lib

# Ejecutar solo tests de integración
cargo test --test integration_tests

# Ejecutar con output detallado
cargo test -- --nocapture
```

### Cobertura de tests

- ✅ Tests unitarios (16 tests)
  - Generación de palabras, oraciones y párrafos
  - Validación de abreviaturas
  - Manejo de errores
  - Aleatoriedad y determinismo
  - Longitudes personalizadas

- ✅ Tests de integración (31 tests)
  - Ejecución del binario completo con subcomandos
  - Validación de argumentos CLI
  - Verificación de salida
  - Prueba de valores automáticos min/max
  - Validación de errores (valores negativos)
  - Códigos de error
  - Compatibilidad de opciones

## 🛠️ Desarrollo

### Compilar

```bash
cargo build
```

### Compilar en modo release

```bash
cargo build --release
```

### Ejecutar en desarrollo

```bash
cargo run -- -c 10 -t words
```

### Formatear código

```bash
cargo fmt
```

### Lint

```bash
cargo clippy
```

## 📚 Dependencias

- [lipsum](https://crates.io/crates/lipsum) `0.9` - Generación de texto Lorem Ipsum
- [clap](https://crates.io/crates/clap) `4.5` - Parser de argumentos CLI
- [rand](https://crates.io/crates/rand) `0.8` - Generación de números aleatorios

### Dependencias de desarrollo

- [rand_chacha](https://crates.io/crates/rand_chacha) `0.3` - RNG determinista para tests

## 📄 Licencia

Este proyecto está bajo licencia MIT.

## 🤝 Contribuciones

Las contribuciones son bienvenidas. Por favor:

1. Haz fork del proyecto
2. Crea una rama para tu feature (`git checkout -b feature/AmazingFeature`)
3. Commit tus cambios (`git commit -m 'Add some AmazingFeature'`)
4. Push a la rama (`git push origin feature/AmazingFeature`)
5. Abre un Pull Request

## 📝 Notas

- El texto generado es aleatorio en cada ejecución gracias al uso de `rand::thread_rng()`
- Los párrafos no siempre comienzan con "Lorem ipsum..." para mayor variabilidad
- Las longitudes especificadas son aproximadas debido a la naturaleza del generador

## 🔗 Enlaces

- [Documentación de Cargo](https://doc.rust-lang.org/cargo/)
- [Crate lipsum](https://docs.rs/lipsum/)
- [Crate clap](https://docs.rs/clap/)

---

Hecho con ❤️ en Rust
