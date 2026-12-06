use rayon::prelude::*;
use std::collections::HashMap;
use std::fs::{read_dir, File};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use crate::errors::ProcessError;
use crate::killers::KillerInfo;
use crate::weapons::WeaponInfo;

type ProcessResult =
    Result<(HashMap<String, WeaponInfo>, HashMap<String, KillerInfo>), ProcessError>;

/// Esta funcion se encarga de leer el directorio de archivos de entrada y procesar cada uno de los archivos, aplicando la paralelizacion entre los archivos y las linea de
/// cada archivo. Lee cada linea de cada archivo, y obtiene la informacion de armas y asesinos de cada linea. Luego, reduce la informacion obtenida de cada linea en un unico
/// hashmap para las armas y otro para los asesinos.
///
/// # Argumentos
/// * `input_path` - Path del directorio de archivos de entrada
///
/// # Retorno
/// Retorna una tupla con dos HashMaps, uno para las armas y otro para los asesinos. En el caso de las armas, el hashmap tiene como clave el nombre del arma y como valor
/// un WeaponInfo con la informacion de la cantidad total de kills del arma, la cantidad de kills a distancia valida y la distancia total recorrida. En el caso de los asesinos,
/// el hashmap tiene como clave el nombre del asesino y como valor un KillerInfo con la informacion de la cantidad total de kills del asesino y un hashmap con las armas y la
/// cantidad de kills que realizo con cada una.
///
/// # Notas
/// * Se utiliza la libreria rayon para paralelizar la lectura de los archivos y las lineas de cada archivo.
pub fn process_files(input_path: &str) -> ProcessResult {
    let paths: Vec<PathBuf> = match read_dir(input_path) {
        Ok(entries) => entries.flatten().map(|entry| entry.path()).collect(),
        Err(e) => {
            return Err(ProcessError::DirectoryReadError(e.to_string()));
        }
    };

    let (weapon_map, killer_map) = paths
        .par_iter()
        .flat_map(|path| {
            let file = File::open(path).unwrap();
            let reader = BufReader::new(file);
            reader.lines().skip(1).par_bridge()
        })
        .filter_map(Result::ok)
        .map(get_maps_from_line)
        .reduce(
            || (HashMap::new(), HashMap::new()),
            |(mut acc_weapon, mut acc_killer), (line_weapon_map, line_killer_map)| {
                // Proceso de armas
                for (weapon, line_weapon_info) in line_weapon_map {
                    let entry = acc_weapon.entry(weapon).or_insert(WeaponInfo::default());
                    entry.total_kills_count += line_weapon_info.total_kills_count;
                    entry.kills_valid_distance_count += line_weapon_info.kills_valid_distance_count;
                    entry.total_distance += line_weapon_info.total_distance;
                }

                // Proceso de asesinos
                for (killer, line_killer_info) in line_killer_map {
                    let killer_entry = acc_killer.entry(killer).or_insert(KillerInfo::default());
                    killer_entry.total_kills_count += line_killer_info.total_kills_count;
                    for (weapon, count) in line_killer_info.weapon_stats {
                        let weapon_entry = killer_entry.weapon_stats.entry(weapon).or_insert(0);
                        *weapon_entry += count;
                    }
                }

                (acc_weapon, acc_killer)
            },
        );

    Ok((weapon_map, killer_map))
}

/// Esta funcion se encarga de obtener la informacion de armas y asesinos de una linea de un archivo. Se encarga de parsear los campos de la linea y obtener la informacion
/// de la distancia entre el asesino y la victima. Luego, crea un hashmap con la informacion de las armas y otro con la informacion de los asesinos.
///
/// # Argumentos
/// * `line` - Linea a procesar
///
/// # Retorno
/// Retorna una tupla con los dos HashMaps, uno para las armas y otro para los asesinos.
fn get_maps_from_line(line: String) -> (HashMap<String, WeaponInfo>, HashMap<String, KillerInfo>) {
    let fields: Vec<&str> = line.split(',').collect();
    let killed_by = fields[0].to_string();
    let killer_name = fields[1].to_string();

    let (valid_distances_count, distance) = calculate_distance(&fields);

    let mut weapon_map = HashMap::new();
    let weapon_info = WeaponInfo {
        total_kills_count: 1,
        kills_valid_distance_count: valid_distances_count,
        total_distance: distance,
    };
    weapon_map.insert(killed_by.clone(), weapon_info);

    let mut killer_map = HashMap::new();
    if !killer_name.is_empty() {
        let mut killer_info = KillerInfo::default();
        let mut weapon_count = HashMap::new();
        weapon_count.insert(killed_by.clone(), 1);
        killer_info.total_kills_count = 1;
        killer_info.weapon_stats = weapon_count;
        killer_map.insert(killer_name.clone(), killer_info);
    }

    (weapon_map, killer_map)
}

/// Esta funcion se encarga de calcular la distancia entre el asesino y la victima. Se encarga de parsear los campos de la linea y obtener las coordenadas de ambos jugadores.
/// Luego, calcula la distancia entre ambos jugadores usando la formula de la distancia euclidiana.
///
/// # Argumentos
/// * `fields` - Campos de la linea a procesar
///
/// # Retorno
/// Retorna una tupla con un entero y un flotante. El entero indica si se pudo calcular la distancia o no, y el flotante indica la distancia calculada.
/// Si alguno de los campos de las coordenadas esta vacio o no se puede parsear, se retorna (0, 0.0). En caso contrario, se retorna (1, distancia).
fn calculate_distance(fields: &[&str]) -> (usize, f64) {
    if fields[3].is_empty()
        || fields[4].is_empty()
        || fields[10].is_empty()
        || fields[11].is_empty()
    {
        (0, 0.0)
    } else {
        let x1 = fields[3].parse::<f64>();
        let y1 = fields[4].parse::<f64>();
        let x2 = fields[10].parse::<f64>();
        let y2 = fields[11].parse::<f64>();

        match (x1, y1, x2, y2) {
            (Ok(x1), Ok(y1), Ok(x2), Ok(y2)) => {
                let distance = ((x1 - x2).powi(2) + (y1 - y2).powi(2)).sqrt();
                (1, distance)
            }
            _ => (0, 0.0), // En caso de error en el parseo
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_distance_valid() {
        let fields = vec![
            "SCAR-L",
            "nide2Bxiaojiejie",
            "31.0",
            "93091.37",
            "722236.4",
            "MIRAMAR",
            "2U4GBNA0YmnLSqvEycnTjo-KT000vfUnhSA2vfVhVPe1QBwCTNTBJ5B_1Ocel6nY",
            "194",
            "X3evolution",
            "33.0",
            "92238.68",
            "723375.1",
        ];
        let (valid_distances_count, distance) = calculate_distance(&fields);
        // distance = sqrt((93091.37 - 92238.68)^2 + (722236.4 - 723375.1)^2) = 1422.5744009013722
        assert_eq!(valid_distances_count, 1);
        assert_eq!(distance, 1422.5744009013722);

        let fields = vec![
            "AKM",
            "pdfjkkvjk",
            "12.0",
            "376333.8",
            "317858.9",
            "MIRAMAR",
            "2U4GBNA0YmnLSqvEycnTjo-KT000vfUnhSA2vfVhVPe1QBwCTNTBJ5B_1Ocel6nY",
            "886",
            "JoeyJoeman",
            "15.0",
            "372808.3",
            "297124.2",
        ];
        let (valid_distances_count, distance) = calculate_distance(&fields);
        // distance = sqrt((376333.8 - 372808.3)^2 + (317858.9 - 297124.2)^2) = 21032.283146154165
        assert_eq!(valid_distances_count, 1);
        assert_eq!(distance, 21032.283146154165);
    }

    #[test]
    fn test_calculate_distance_invalid() {
        let fields = vec![
            "SCAR-L",
            "nide2Bxiaojiejie",
            "31.0",
            "93091.37",
            "722236.4",
            "MIRAMAR",
            "2U4GBNA0YmnLSqvEycnTjo-KT000vfUnhSA2vfVhVPe1QBwCTNTBJ5B_1Ocel6nY",
            "194",
            "X3evolution",
            "33.0",
            "92238.68",
            "",
        ];
        let (valid_distances_count, distance) = calculate_distance(&fields);
        assert_eq!(valid_distances_count, 0);
        assert_eq!(distance, 0.0);

        let fields = vec![
            "AKM",
            "pdfjkkvjk",
            "12.0",
            "a",
            "317858.9",
            "MIRAMAR",
            "2U4GBNA0YmnLSqvEycnTjo-KT000vfUnhSA2vfVhVPe1QBwCTNTBJ5B_1Ocel6nY",
            "886",
            "JoeyJoeman",
            "15.0",
            "372808.3",
            "297124.2",
        ];
        let (valid_distances_count, distance) = calculate_distance(&fields);
        assert_eq!(valid_distances_count, 0);
        assert_eq!(distance, 0.0);
    }

    #[test]
    fn test_get_maps_from_line_distance_valid() {
        let line = "SCAR-L,nide2Bxiaojiejie,31.0,93091.37,722236.4,MIRAMAR,2U4GBNA0YmnLSqvEycnTjo-KT000vfUnhSA2vfVhVPe1QBwCTNTBJ5B_1Ocel6nY,194,X3evolution,33.0,92238.68,723375.1".to_string();
        let (weapon_map, killer_map) = get_maps_from_line(line);
        assert_eq!(weapon_map.len(), 1);
        assert_eq!(killer_map.len(), 1);

        let weapon_info = weapon_map.get("SCAR-L").unwrap();
        assert_eq!(weapon_info.total_kills_count, 1);
        assert_eq!(weapon_info.kills_valid_distance_count, 1);
        assert_eq!(weapon_info.total_distance, 1422.5744009013722);

        let killer_info = killer_map.get("nide2Bxiaojiejie").unwrap();
        assert_eq!(killer_info.total_kills_count, 1);
        assert_eq!(killer_info.weapon_stats.len(), 1);
        assert_eq!(killer_info.weapon_stats.get("SCAR-L").unwrap(), &1);
    }

    #[test]
    fn test_get_maps_from_line_distance_invalid() {
        let line = "SCAR-L,nide2Bxiaojiejie,31.0,93091.37,722236.4,MIRAMAR,2U4GBNA0YmnLSqvEycnTjo-KT000vfUnhSA2vfVhVPe1QBwCTNTBJ5B_1Ocel6nY,194,X3evolution,33.0,92238.68,''".to_string();
        let (weapon_map, killer_map) = get_maps_from_line(line);
        assert_eq!(weapon_map.len(), 1);
        assert_eq!(killer_map.len(), 1);

        let weapon_info = weapon_map.get("SCAR-L").unwrap();
        assert_eq!(weapon_info.total_kills_count, 1);
        assert_eq!(weapon_info.kills_valid_distance_count, 0);
        assert_eq!(weapon_info.total_distance, 0.0);

        let killer_info = killer_map.get("nide2Bxiaojiejie").unwrap();
        assert_eq!(killer_info.total_kills_count, 1);
        assert_eq!(killer_info.weapon_stats.len(), 1);
        assert_eq!(killer_info.weapon_stats.get("SCAR-L").unwrap(), &1);
    }
}
