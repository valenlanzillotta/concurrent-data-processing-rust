# Procesamiento concurrente de datos en Rust

Programa en Rust que procesa en paralelo un dataset grande de partidas de PUBG (millones de filas en varios CSV) y genera estadísticas en JSON. Es el TP1 de **Programación Concurrente** (FIUBA, 2.º cuatrimestre de 2024).

## Qué hace

Lee todos los CSV de un directorio con el registro de muertes de cada partida y calcula:

- **Top 10 de jugadores con más kills**: para cada uno, la cantidad total y el porcentaje de uso de sus 3 armas más usadas.
- **Top 10 de armas más letales**: para cada una, el porcentaje sobre el total de muertes y la distancia promedio entre asesino y víctima.

El procesamiento se paraleliza con [rayon](https://github.com/rayon-rs/rayon) en dos niveles, entre archivos y entre líneas de cada archivo, con un esquema map-reduce: cada línea produce mapas parciales que después se combinan con `reduce`. La cantidad de threads se pasa por parámetro.

## Cómo correrlo

1. Bajar el dataset [PUBG Match Deaths and Statistics](https://www.kaggle.com/datasets/skihikingkevin/pubg-match-deaths) de Kaggle y descomprimir la carpeta `deaths` (5 CSV).
2. Ejecutar:

```bash
cargo run --release -- <directorio-con-los-csv> <cantidad-de-threads> <archivo-de-salida>

# ejemplo
cargo run --release -- ~/datasets/deaths 4 output.json
```

### Formato de salida

```json
{
  "padron": 12345,
  "top_killers": {
    "<jugador>": {
      "deaths": 1381,
      "weapons_percentage": { "M416": 14.12, "SCAR-L": 10.64, "Down and Out": 23.39 }
    }
  },
  "top_weapons": {
    "<arma>": { "deaths_percentage": 12.3, "average_distance": 45.6 }
  }
}
```

## Tests

Hay tests unitarios (en `file_processing.rs` y `json_generation.rs`), un test de integración que compara contra `tests/expected_json_test.json` y un test que compara los tiempos con 1 y con 3 threads.

Los tests de integración y de performance usan una versión reducida del dataset (las primeras 100.000 líneas de cada CSV). No está en el repo por el tamaño, así que hay que generarla antes de correr los tests:

```bash
mkdir -p tests/deaths_test_dataset
i=0
for f in ~/datasets/deaths/*.csv; do
  head -n 100000 "$f" > "tests/deaths_test_dataset/kill_stats_reducido$i.csv"
  i=$((i+1))
done

cargo test
```

## Tecnologías

- Rust
- `rayon` para el paralelismo de datos
- `serde` y `serde_json` para generar la salida
- `assert-json-diff` en los tests

## Créditos

El enunciado y el dataset elegido son de la cátedra de Programación Concurrente de FIUBA. El código es mío.
