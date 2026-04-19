mod test_programs;

use std::process::Command;
use std::io::Write;
use test_programs::get_test_cases;

fn get_drift_binary() -> std::path::PathBuf {
    let mut path = std::env::current_exe().unwrap();
    // Navigate from test binary to the drift binary in the same target directory
    path.pop(); // remove test binary name
    path.pop(); // remove 'deps'
    path.push("drift");
    path
}

fn run_drift_source(source: &str) -> String {
    let dir = std::env::temp_dir();
    let file_path = dir.join("drift_test_temp.drf");

    // Write source to a temp .drf file
    let mut file = std::fs::File::create(&file_path).expect("Failed to create temp .drf file");
    file.write_all(source.as_bytes()).expect("Failed to write temp .drf file");
    drop(file);

    // Run the drift binary against it
    let output = Command::new(get_drift_binary())
        .arg(&file_path)
        .output()
        .expect("Failed to execute drift binary");

    // Clean up
    let _ = std::fs::remove_file(&file_path);

    assert!(
        output.status.success(),
        "Drift exited with error.\nstderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8(output.stdout).expect("Output is not valid UTF-8")
}

#[test]
fn run_all_test_cases() {
    let test_cases = get_test_cases();

    for test in &test_cases {
        println!("Running test: {}", test.name);

        let output = run_drift_source(test.source);
        let actual_lines: Vec<&str> = output.lines().collect();

        assert_eq!(
            actual_lines, test.expected_output,
            "\nTest '{}' failed.\n  Expected: {:?}\n  Actual:   {:?}",
            test.name, test.expected_output, actual_lines
        );

        println!("  PASSED");
    }
}

/// Test the two-phase compile-then-run workflow via .drfc bytecode files.
#[test]
fn compile_then_run_all_test_cases() {
    let test_cases = get_test_cases();
    let dir = std::env::temp_dir();
    let drift = get_drift_binary();

    for test in &test_cases {
        println!("Compile+Run test: {}", test.name);

        let src_path = dir.join("drift_compile_test.drf");
        let drfc_path = dir.join("drift_compile_test.drfc");

        // Write source to temp .drf file
        let mut file = std::fs::File::create(&src_path).expect("Failed to create temp .drf file");
        file.write_all(test.source.as_bytes()).expect("Failed to write temp .drf file");
        drop(file);

        // Phase 1: Compile .drf -> .drfc
        let compile_output = Command::new(&drift)
            .args(&["compile", src_path.to_str().unwrap(), "-o", drfc_path.to_str().unwrap()])
            .output()
            .expect("Failed to execute drift compile");

        assert!(
            compile_output.status.success(),
            "Compile failed for '{}'.\nstderr: {}",
            test.name,
            String::from_utf8_lossy(&compile_output.stderr)
        );

        // Phase 2: Run .drfc
        let run_output = Command::new(&drift)
            .args(&["run", drfc_path.to_str().unwrap()])
            .output()
            .expect("Failed to execute drift run");

        assert!(
            run_output.status.success(),
            "Run failed for '{}'.\nstderr: {}",
            test.name,
            String::from_utf8_lossy(&run_output.stderr)
        );

        let output = String::from_utf8(run_output.stdout).expect("Output is not valid UTF-8");
        let actual_lines: Vec<&str> = output.lines().collect();

        assert_eq!(
            actual_lines, test.expected_output,
            "\nCompile+Run test '{}' failed.\n  Expected: {:?}\n  Actual:   {:?}",
            test.name, test.expected_output, actual_lines
        );

        // Clean up
        let _ = std::fs::remove_file(&src_path);
        let _ = std::fs::remove_file(&drfc_path);

        println!("  PASSED");
    }
}
