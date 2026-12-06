use serde_json::json;

type TopKillerStats = Vec<(String, usize, Vec<(String, f64)>)>;
type TopWeaponStats = Vec<(String, f64, f64)>;

/// Genera el output en formato JSON con la informacion de las armas y los asesinos.
///
/// # Argumentos
/// * `top_10_weapons` - Vector de tuplas con el nombre del arma, el porcentaje de kills y la distancia promedio.
/// * `top_10_killers` - Vector de tuplas con el nombre del asesino, la cantidad total de kills, y un vector de tuplas con el nombre del arma y el porcentaje de kills con esa arma.
/// * `padron` - usize con el padron del estudiante.
///
/// # Retorno
/// Retorna un serde_json::Value con la informacion de las armas y los asesinos en formato JSON.
pub fn generate_json_output(
    top_10_weapons: TopWeaponStats,
    top_10_killers: TopKillerStats,
    padron: usize,
) -> serde_json::Value {
    let top_killers_json = top_10_killers
        .into_iter()
        .map(|(killer_name, deaths, weapons)| {
            let weapons_percentage = weapons
                .into_iter()
                .map(|(weapon, percentage)| (weapon, json!(percentage))) // Convert f64 to serde_json::Value
                .collect::<serde_json::Map<String, serde_json::Value>>();
            (
                killer_name,
                json!({
                    "deaths": deaths,
                    "weapons_percentage": weapons_percentage
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();

    let top_weapons_json = top_10_weapons
        .into_iter()
        .map(|(weapon_name, deaths_percentage, avg_distance)| {
            (
                weapon_name,
                json!({
                    "deaths_percentage": deaths_percentage,
                    "average_distance": avg_distance
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();

    json!({
        "padron": padron,
        "top_killers": top_killers_json,
        "top_weapons": top_weapons_json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_json_diff::assert_json_eq;
    use serde_json::json;

    #[test]
    fn test_generate_json_output() {
        let top_weapons = vec![
            ("AKM".to_string(), 35.5, 120.3),
            ("M416".to_string(), 25.0, 100.5),
        ];

        let top_killers = vec![
            (
                "Player1".to_string(),
                20,
                vec![("AKM".to_string(), 60.0), ("M416".to_string(), 40.0)],
            ),
            ("Player2".to_string(), 15, vec![("M416".to_string(), 100.0)]),
        ];

        let padron = 108257;

        let result = generate_json_output(top_weapons, top_killers, padron);

        // JSON esperado
        let expected = json!({
            "padron": 108257,
            "top_weapons": {
                "AKM": {
                    "deaths_percentage": 35.5,
                    "average_distance": 120.3
                },
                "M416": {
                    "deaths_percentage": 25.0,
                    "average_distance": 100.5
                }
            },
            "top_killers": {
                "Player1": {
                    "deaths": 20,
                    "weapons_percentage": {
                        "AKM": 60.0,
                        "M416": 40.0
                    }
                },
                "Player2": {
                    "deaths": 15,
                    "weapons_percentage": {
                        "M416": 100.0
                    }
                }
            }
        });

        assert_json_eq!(result, expected);
    }
}
