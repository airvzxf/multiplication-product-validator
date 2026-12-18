use std::process::{Command, Stdio};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_multiplication-product-validator"))
}

#[test]
fn prints_pairs_for_twelve() {
    let output = bin().args(["12", "--no-csv"]).output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout,
        "Found 3 multiplications for the product 12.\n\
         Prime factorization: 2^2 * 3\n\
         1 * 12 = 12\n\
         2 * 6 = 12\n\
         3 * 4 = 12\n"
    );
}

#[test]
fn rejects_zero_with_a_failure_exit_code() {
    let output = bin().arg("0").output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("positive integer"), "{stderr}");
}

#[test]
fn writes_the_csv_file() {
    let dir = std::env::temp_dir().join(format!("mpv-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let output = bin()
        .current_dir(&dir)
        .args(["36", "--name", "out"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let csv = std::fs::read_to_string(dir.join("out.csv")).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        csv,
        "Multiplier,Multiplicand,Product\n\
         1,36,36\n2,18,36\n3,12,36\n4,9,36\n6,6,36\n"
    );
}

#[test]
fn accepts_an_explicit_thread_count() {
    let output = bin()
        .args(["720720", "--no-csv", "-j", "2"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("Found 120 multiplications"), "{stdout}");
}

#[test]
fn rejects_zero_threads() {
    let output = bin().args(["12", "--no-csv", "-j", "0"]).output().unwrap();
    assert!(!output.status.success());
}

#[test]
fn rejects_more_than_1024_threads() {
    let output = bin()
        .args(["12", "--no-csv", "-j", "1025"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("1..=1024"), "{stderr}");
}

#[test]
fn writes_the_csv_when_stdout_is_closed() {
    let dir = std::env::temp_dir().join(format!("mpv-cli-closed-stdout-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut child = bin()
        .current_dir(&dir)
        .args(["720720", "--name", "out"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Close the read end before the program writes, as `| head -n 0` does:
    // the pairs and the "CSV file generated" line then both hit a broken pipe.
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    let csv = std::fs::read_to_string(dir.join("out.csv"));
    std::fs::remove_dir_all(&dir).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    let csv = csv.unwrap_or_else(|e| panic!("no CSV file: {e}"));
    // The header and the 120 pairs of 720720.
    assert_eq!(csv.lines().count(), 121);
    assert_eq!(csv.lines().last(), Some("840,858,720720"));
}

#[test]
fn both_methods_print_the_same_pairs_and_factorization() {
    let run = |number: &str, method: &str| {
        let output = bin()
            .args([number, "--no-csv", "--method", method])
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    };
    // 6720 divisors; a prime; a prime factor above the square root; two
    // close primes, one on each side of the square root; and 1.
    for number in ["963761198400", "1000000007", "2000000014", "418374431", "1"] {
        let trial = run(number, "trial");
        assert!(trial.contains("Prime factorization: "), "{trial}");
        assert_eq!(run(number, "factorize"), trial, "number={number}");
    }
}

#[test]
fn handles_u128_max() {
    let output = bin()
        .args([&u128::MAX.to_string(), "--no-csv"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Found 256 multiplications"), "{stdout}");
    assert!(
        stdout.contains("Prime factorization: 3 * 5 * 17 * 257 * 641 * 65537"),
        "{stdout}"
    );
}
