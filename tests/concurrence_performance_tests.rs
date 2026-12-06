use rayon::ThreadPoolBuilder;
use std::fs;
use std::time::Instant;
use tp1_valenlanzillotta::file_processing::process_files;

// Función para medir el tiempo de ejecución
fn measure_execution_time<F>(_input_path: &str, f: F) -> u128
where
    F: FnOnce() -> (),
{
    let start = Instant::now();
    f();
    start.elapsed().as_millis()
}

#[test]
fn test_performance_comparison() {
    // Medir tiempo con 1 hilo y escribirlo en un archivo
    let pool_1 = ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("Error building thread pool");

    let input_path = "tests/deaths_test_dataset";

    pool_1.install(|| {
        let elapsed_time_1_thread = measure_execution_time(input_path, || {
            let _ = process_files(input_path);
        });
        println!("1 thread time: {}", elapsed_time_1_thread);

        fs::write("tests/1_thread_time.txt", elapsed_time_1_thread.to_string())
            .expect("Error writing 1 thread time to file");
    });

    // Medir tiempo con 5 hilos y escribirlo en un archivo
    let pool_3 = ThreadPoolBuilder::new()
        .num_threads(3)
        .build()
        .expect("Error building thread pool");

    pool_3.install(|| {
        let elapsed_time_3_threads = measure_execution_time(input_path, || {
            let _ = process_files(input_path);
        });
        println!("3 threads time: {}", elapsed_time_3_threads);

        fs::write(
            "tests/3_threads_time.txt",
            elapsed_time_3_threads.to_string(),
        )
        .expect("Error writing 3 threads time to file");
    });

    let one_thread_time =
        fs::read_to_string("tests/1_thread_time.txt").expect("Error reading 1 thread time file");
    let three_thread_time =
        fs::read_to_string("tests/3_threads_time.txt").expect("Error reading 3 thread time file");

    // El tiempo con 1 hilo deberia ser mayor que con 5 hilos
    assert!(
        one_thread_time.trim() > three_thread_time.trim(),
        "1 thread should take longer than 3 threads"
    );

    fs::remove_file("tests/1_thread_time.txt").expect("Error removing 1 thread time file");
    fs::remove_file("tests/3_threads_time.txt").expect("Error removing 3 thread time file");
}
