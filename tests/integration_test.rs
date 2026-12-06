use assert_json_diff::assert_json_include;
use tp1_valenlanzillotta::file_processing::process_files;
use tp1_valenlanzillotta::json_generation::generate_json_output;
use tp1_valenlanzillotta::stats::get_top_10_killers;
use tp1_valenlanzillotta::stats::get_top_10_weapons;

#[test]
fn same_json_test() {
    let input_path = "tests/deaths_test_dataset";
    let num_threads = 8;
    let output_path = "tests/output_test";
    let expected_output_path = "tests/expected_json_test.json";

    // Lo corro con 8 hilos
    rayon::ThreadPoolBuilder::new()
        .num_threads(num_threads)
        .build_global()
        .expect("Error building thread pool");

    let (weapon_stats, killer_stats) = process_files(input_path).unwrap();
    let top_10_weapons = get_top_10_weapons(&weapon_stats);
    let top_10_killers = get_top_10_killers(&killer_stats);
    let padron = 12345;
    let json_output = generate_json_output(top_10_weapons, top_10_killers, padron);
    let output_file = std::fs::File::create(output_path).expect("Error creating output file");
    serde_json::to_writer_pretty(output_file, &json_output).expect("Error writing JSON output");

    let expected_json_file =
        std::fs::File::open(expected_output_path).expect("Error opening expected JSON file");
    let expected_json: serde_json::Value =
        serde_json::from_reader(expected_json_file).expect("Error reading expected JSON file");
    let output_json_file =
        std::fs::File::open(output_path).expect("Error opening output JSON file");
    let output_json: serde_json::Value =
        serde_json::from_reader(output_json_file).expect("Error reading output JSON file");

    assert_json_include!(actual: output_json, expected: expected_json);
}
