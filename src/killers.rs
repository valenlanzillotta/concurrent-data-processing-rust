use serde::Serialize;
use std::collections::HashMap;

/// Estructura que representa la informacion de un asesino. Contiene la cantidad total de kills del asesino y un hashmap con las armas y la cantidad de kills que realizo
/// con cada una. Implementa el trait Serialize para poder serializar la informacion en formato JSON.
///
/// # Atributos
/// * `total_kills_count` - Cantidad total de kills del asesino
/// * `weapon_stats` - HashMap con las armas y la cantidad de kills que realizo con cada una
#[derive(Debug, Serialize, Default)]
pub struct KillerInfo {
    pub total_kills_count: usize,
    pub weapon_stats: HashMap<String, usize>,
}
