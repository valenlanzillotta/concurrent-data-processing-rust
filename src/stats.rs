use std::collections::HashMap;

use crate::killers::KillerInfo;
use crate::weapons::WeaponInfo;

type KillerStats = Vec<(String, usize, Vec<(String, f64)>)>;

/// Obtiene las 10 armas con mayor cantidad de kills, junto con el porcentaje de kills y la distancia promedio de cada una.
///
/// # Argumentos
/// * weapon_stats - HashMap con la informacion de las armas. La clave es el nombre del arma y el valor es un WeaponInfo.
///
/// # Retorno
/// Retorna un vector de tuplas con el nombre del arma, el porcentaje de kills y la distancia promedio. El vector esta ordenado de mayor a menor porcentaje de kills.
/// Se toman las primeras 10 armas del vector.
pub fn get_top_10_weapons(weapon_stats: &HashMap<String, WeaponInfo>) -> Vec<(String, f64, f64)> {
    let total_kills: usize = weapon_stats
        .values()
        .map(|info| info.total_kills_count)
        .sum();

    let mut weapons_vec: Vec<(String, f64, f64)> = weapon_stats
        .iter()
        .map(|(weapon, weapon_info)| {
            let deaths_percentage =
                (weapon_info.total_kills_count as f64 / total_kills as f64 * 10000f64).round()
                    / 100f64;
            let avg_distance = if weapon_info.kills_valid_distance_count > 0 {
                let distance =
                    weapon_info.total_distance / weapon_info.kills_valid_distance_count as f64;
                (distance * 100.0).round() / 100.0
            } else {
                0.0
            };
            (weapon.clone(), deaths_percentage, avg_distance)
        })
        .collect();

    weapons_vec.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0)) // Desempate alfabético por el nombre del arma
    });
    weapons_vec.into_iter().take(10).collect()
}

/// Obtiene los 10 asesinos con mayor cantidad de kills, junto con las 3 armas con mayor cantidad de kills y el porcentaje de kills de cada una.
///
/// # Argumentos
/// * killer_stats - HashMap con la informacion de los asesinos. La clave es el nombre del asesino y el valor es un KillerInfo.
///
/// # Retorno
/// Retorna un vector de tuplas con el nombre del asesino, la cantidad total de kills, y un vector de tuplas con el nombre del arma y el porcentaje de kills con esa arma.
/// El vector esta ordenado de mayor a menor cantidad de kills. Se toman los primeros 10 asesinos del vector.
pub fn get_top_10_killers(killer_stats: &HashMap<String, KillerInfo>) -> KillerStats {
    let mut killer_totals: Vec<(String, usize, HashMap<String, usize>)> = killer_stats
        .iter()
        .map(|(killer, info)| {
            (
                killer.clone(),
                info.total_kills_count,
                info.weapon_stats.clone(),
            )
        })
        .collect();

    killer_totals.sort_by(|a, b| {
        b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)) // Desempate alfabético por el nombre del asesino
    });

    killer_totals
        .into_iter()
        .take(10)
        .map(|(killer, total_kills, weapon_map)| {
            let mut weapons_vec: Vec<(String, usize)> = weapon_map.into_iter().collect();

            // Ordenar por kills, y desempatar alfabéticamente por el nombre del arma
            weapons_vec.sort_by(|a, b| {
                b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)) // Desempate alfabético por el nombre del arma
            });

            let top_3_weapons = weapons_vec
                .into_iter()
                .take(3)
                .map(|(weapon, kills)| {
                    let weapon_percentage =
                        (kills as f64 / total_kills as f64 * 10000.0).round() / 100.0;
                    (weapon, weapon_percentage)
                })
                .collect();
            (killer, total_kills, top_3_weapons)
        })
        .collect()
}
