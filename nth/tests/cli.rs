use anyhow::Result;
use assert_cmd::Command;
use predicates::prelude::*;
use pretty_assertions::assert_eq;
use rand::{distributions::Alphanumeric, Rng};
use std::fs::{self, File};
use std::io::prelude::*;

const PRG: &str = "nth";
const EMPTY: &str = "tests/inputs/empty.txt";
const ONE: &str = "tests/inputs/one.txt";
const TWO: &str = "tests/inputs/two.txt";
const THREE: &str = "tests/inputs/three.txt";
const TWELVE: &str = "tests/inputs/twelve.txt";

// --------------------------------------------------
fn random_string() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(7)
        .map(char::from)
        .collect()
}

// --------------------------------------------------
fn gen_bad_file() -> String {
    loop {
        let filename = random_string();
        if fs::metadata(&filename).is_err() {
            return filename;
        }
    }
}

// --------------------------------------------------
#[test] // 存在しないファイルを与えた場合
fn skips_bad_file() -> Result<()> {
    let bad = gen_bad_file();
    let expected = format!("{bad}: .* [(]os error 2[)]");
    Command::cargo_bin(PRG)?
        .args([EMPTY, &bad, ONE])
        .assert()
        .stderr(predicate::str::is_match(expected)?);

    Ok(())
}

// --------------------------------------------------
fn run(args: &[&str], expected_file: &str) -> Result<()> {
    // Extra work here due to lossy UTF
    let mut file = File::open(expected_file)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    let expected = String::from_utf8_lossy(&buffer);

    let output = Command::cargo_bin(PRG)?.args(args).output().expect("fail");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    Ok(())
}

// --------------------------------------------------
fn run_stdin(
    args: &[&str],
    input_file: &str,
    expected_file: &str,
) -> Result<()> {
    // Extra work here due to lossy UTF
    let mut file = File::open(expected_file)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    let expected = String::from_utf8_lossy(&buffer);
    let input = fs::read_to_string(input_file)?;

    let output = Command::cargo_bin(PRG)?
        .write_stdin(input)
        .args(args)
        .output()
        .expect("fail");
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    Ok(())
}

// --------------------------------------------------
#[test] //表示範囲を与えていない場合
fn empty() -> Result<()> {
    run(&[EMPTY], "tests/expected/empty.txt.out")
}

// --------------------------------------------------
#[test]
fn empty_s1e1() -> Result<()> {
    run(&[EMPTY, "-s", "1", "-e", "1"], "tests/expected/empty.txt.s1e1.out")
}

#[test]
fn empty_s1e10() -> Result<()> {
    run(&[EMPTY, "-s", "1", "-e", "10"], "tests/expected/empty.txt.s1e10.out")
}

// --------------------------------------------------
#[test] //表示範囲を与えていない場合
fn one() -> Result<()> {
    run(&[ONE], "tests/expected/one.txt.out")
}

#[test]
fn one_s1e1() -> Result<()> {
    run(&[ONE, "-s", "1", "-e", "1"], "tests/expected/one.txt.s1e1.out")
}

#[test]
fn one_s1e2() -> Result<()> {
    run(&[ONE, "-s", "1", "-e", "2"], "tests/expected/one.txt.s1e2.out")
}

#[test]
fn one_s2e2() -> Result<()> {
    run(&[ONE, "-s", "2", "-e", "2"], "tests/expected/one.txt.s2e2.out")
}

#[test]
fn one_s2e3() -> Result<()> {
    run(&[ONE, "-s", "2", "-e", "3"], "tests/expected/one.txt.s2e3.out")
}

#[test] // 標準入力を与えた場合
fn one_stdin() -> Result<()> {
    run_stdin(&[], ONE, "tests/expected/one.txt.out")
}

// --------------------------------------------------
#[test]
fn two() -> Result<()> {
    run(&[TWO], "tests/expected/two.txt.out")
}

#[test]
fn two_s1e1() -> Result<()> {
    run(&[TWO, "-s", "1", "-e", "1"], "tests/expected/two.txt.s1e1.out")
}

#[test]
fn two_s1e2() -> Result<()> {
    run(&[TWO, "-s", "1", "-e", "2"], "tests/expected/two.txt.s1e2.out")
}

#[test]
fn two_s2e2() -> Result<()> {
    run(&[TWO, "-s", "2", "-e", "2"], "tests/expected/two.txt.s2e2.out")
}

#[test]
fn two_s2e3() -> Result<()> {
    run(&[TWO, "-s", "2", "-e", "3"], "tests/expected/two.txt.s2e3.out")
}

#[test]
fn two_s3e3() -> Result<()> {
    run(&[TWO, "-s", "3", "-e", "3"], "tests/expected/two.txt.s3e3.out")
}

#[test] // 標準入力を与えた場合
fn two_stdin() -> Result<()> {
    run_stdin(&[], TWO, "tests/expected/two.txt.out")
}

// --------------------------------------------------
#[test] // 表示範囲を与えていない場合
fn three() -> Result<()> {
    run(&[THREE], "tests/expected/three.txt.out")
}

#[test]
fn three_s1e1() -> Result<()> {
    run(&[THREE, "-s", "1", "-e", "1"], "tests/expected/three.txt.s1e1.out")
}

#[test]
fn three_s1e2() -> Result<()> {
    run(&[THREE, "-s", "1", "-e", "2"], "tests/expected/three.txt.s1e2.out")
}

#[test]
fn three_s2e2() -> Result<()> {
    run(&[THREE, "-s", "2", "-e", "2"], "tests/expected/three.txt.s2e2.out")
}

#[test]
fn three_s2e3() -> Result<()> {
    run(&[THREE, "-s", "2", "-e", "3"], "tests/expected/three.txt.s2e3.out")
}

#[test]
fn three_s3e3() -> Result<()> {
    run(&[THREE, "-s", "3", "-e", "3"], "tests/expected/three.txt.s3e3.out")
}

#[test]
fn three_s1e3() -> Result<()> {
    run(&[THREE, "-s", "1", "-e", "3"], "tests/expected/three.txt.s1e3.out")
}

#[test]
fn three_s2e4() -> Result<()> {
    run(&[THREE, "-s", "2", "-e", "4"], "tests/expected/three.txt.s2e4.out")
}

#[test]
fn three_s4e4() -> Result<()> {
    run(&[THREE, "-s", "4", "-e", "4"], "tests/expected/three.txt.s4e4.out")
}

#[test] // 標準入力を与えた場合
fn three_stdin() -> Result<()> {
    run_stdin(&[], THREE, "tests/expected/three.txt.out")
}

// --------------------------------------------------
#[test] //表示範囲を与えていない場合
fn twelve() -> Result<()> {
    run(&[TWELVE], "tests/expected/twelve.txt.out")
}

#[test]
fn twelve_s1e1() -> Result<()> {
    run(&[TWELVE, "-s", "1", "-e", "1"], "tests/expected/twelve.txt.s1e1.out")
}

#[test]
fn twelve_s2e2() -> Result<()> {
    run(&[TWELVE, "-s", "2", "-e", "2"], "tests/expected/twelve.txt.s2e2.out")
}

#[test]
fn twelve_s2e5() -> Result<()> {
    run(&[TWELVE, "-s", "2", "-e", "5"], "tests/expected/twelve.txt.s2e5.out")
}

#[test]
fn twelve_s1e12() -> Result<()> {
    run(&[TWELVE, "-s", "1", "-e", "12"], "tests/expected/twelve.txt.s1e12.out")
}

#[test]
fn twelve_s5e5() -> Result<()> {
    run(&[TWELVE, "-s", "5", "-e", "5"], "tests/expected/twelve.txt.s5e5.out")
}

#[test]
fn twelve_s10e15() -> Result<()> {
    run(&[TWELVE, "-s", "10", "-e", "15"], "tests/expected/twelve.txt.s10e15.out")
}

#[test]
fn twelve_s13e15() -> Result<()> {
    run(&[TWELVE, "-s", "13", "-e", "15"], "tests/expected/twelve.txt.s13e15.out")
}

#[test]
fn twelve_s14e20() -> Result<()> {
    run(&[TWELVE, "-s", "14", "-e", "20"], "tests/expected/twelve.txt.s14e20.out")
}

#[test]
fn twelve_s12e12() -> Result<()> {
    run(&[TWELVE, "-s", "12", "-e", "12"], "tests/expected/twelve.txt.s12e12.out")
}

#[test]
fn twelve_s11e12() -> Result<()> {
    run(&[TWELVE, "-s", "11", "-e", "12"], "tests/expected/twelve.txt.s11e12.out")
}

#[test]
fn twelve_s10e10() -> Result<()> {
    run(&[TWELVE, "-s", "10", "-e", "10"], "tests/expected/twelve.txt.s10e10.out")
}

#[test]
fn twelve_s13e13() -> Result<()> {
    run(&[TWELVE, "-s", "13", "-e", "13"], "tests/expected/twelve.txt.s13e13.out")
}

#[test]
fn twelve_s10e12() -> Result<()> {
    run(&[TWELVE, "-s", "10", "-e", "12"], "tests/expected/twelve.txt.s10e12.out")
}

#[test]
fn twelve_s1e13() -> Result<()> {
    run(&[TWELVE, "-s", "1", "-e", "13"], "tests/expected/twelve.txt.s1e13.out")
}

#[test]
fn twelve_s2e12() -> Result<()> {
    run(&[TWELVE, "-s", "2", "-e", "12"], "tests/expected/twelve.txt.s2e12.out")
}

#[test]
fn twelve_s2e13() -> Result<()> {
    run(&[TWELVE, "-s", "2", "-e", "13"], "tests/expected/twelve.txt.s2e13.out")
}

#[test]
fn twelve_s3e10() -> Result<()> {
    run(&[TWELVE, "-s", "3", "-e", "10"], "tests/expected/twelve.txt.s3e10.out")
}

#[test]
fn twelve_s5e12() -> Result<()> {
    run(&[TWELVE, "-s", "5", "-e", "12"], "tests/expected/twelve.txt.s5e12.out")
}

#[test]
fn twelve_s6e8() -> Result<()> {
    run(&[TWELVE, "-s", "6", "-e", "8"], "tests/expected/twelve.txt.s6e8.out")
}

#[test]
fn twelve_s7e7() -> Result<()> {
    run(&[TWELVE, "-s", "7", "-e", "7"], "tests/expected/twelve.txt.s7e7.out")
}

#[test]
fn twelve_s8e10() -> Result<()> {
    run(&[TWELVE, "-s", "8", "-e", "10"], "tests/expected/twelve.txt.s8e10.out")
}

#[test]
fn twelve_s9e11() -> Result<()> {
    run(&[TWELVE, "-s", "9", "-e", "11"], "tests/expected/twelve.txt.s9e11.out")
}

#[test] // 標準入力を与えた場合
fn twelve_stdin() -> Result<()> {
    run_stdin(&[], TWELVE, "tests/expected/twelve.txt.out")
}

// --------------------------------------------------
#[test]
fn multiple_files() -> Result<()> {
    run(&[EMPTY, ONE, TWO, THREE, TWELVE], "tests/expected/all.out")
}
