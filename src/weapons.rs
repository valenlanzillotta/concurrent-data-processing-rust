use serde::Serialize;

/// Estructura que representa la informacion de un arma. Contiene la cantidad total de kills del arma, la cantidad de kills a distancia valida y la distancia total recorrida.
/// Implementa el trait Serialize para poder serializar la informacion en formato JSON.
///
/// # Atributos
/// * `total_kills_count` - Cantidad total de kills del arma
/// * `kills_valid_distance_count` - Cantidad de kills a distancia valida
/// * `total_distance` - Distancia total recorrida
#[derive(Debug, Serialize, Default)]
pub struct WeaponInfo {
    pub total_kills_count: usize,
    pub kills_valid_distance_count: usize,
    pub total_distance: f64,
}
