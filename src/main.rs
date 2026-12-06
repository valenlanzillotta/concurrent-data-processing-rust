mod errors;
mod file_processing;
mod json_generation;
mod killers;
mod stats;
mod weapons;

use file_processing::process_files;
use json_generation::generate_json_output;
use stats::{get_top_10_killers, get_top_10_weapons};
use std::env;
use std::fs::File;

fn main() {
    let args: Vec<String> = env::args().collect();
    let input_path = &args[1];
    let num_threads: usize = args[2].parse().expect("Error parsing number of threads");
    let output_path = &args[3];

    rayon::ThreadPoolBuilder::new()
        .num_threads(num_threads)
        .build_global()
        .expect("Error building thread pool");

    match process_files(input_path) {
        Ok((weapon_stats, killer_stats)) => {
            let top_10_weapons = get_top_10_weapons(&weapon_stats);
            let top_10_killers = get_top_10_killers(&killer_stats);
            let padron = 12345;
            let json_output = generate_json_output(top_10_weapons, top_10_killers, padron);
            let output_file = File::create(output_path).expect("Error creating output file");
            serde_json::to_writer_pretty(output_file, &json_output)
                .expect("Error writing JSON output");
        }
        Err(e) => eprintln!("{}", e),
    }
}
