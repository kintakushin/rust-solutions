use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn ok_decimal_arg() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg("123").assert().success().stdout("123\n").stderr("");
}

#[test]
fn ok_binary_trim() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg(" 0b1100 ").assert().success().stdout("12\n").stderr("");
}

#[test]
fn ok_octal_trim() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg(" 0o127 ").assert().success().stdout("87\n").stderr("");
}

#[test]
fn ok_hex_trim() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg(" 0x1b ").assert().success().stdout("27\n").stderr("");
}

#[test]
fn ok_hex_negative_upper_digits() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg(" -0x1B ").assert().success().stdout("-27\n").stderr("");
}

#[test]
fn ok_stdin_one_line() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.write_stdin(" 567 \n").assert().success().stdout("567\n").stderr("");
}

#[test]
fn ok_zero() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg("0").assert().success().stdout("0\n").stderr("");
}

#[test]
fn ok_hex_negative() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg("-0x1B").assert().success().stdout("-27\n").stderr("");
}

#[test]
fn err_bin_with_2() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg(" 0b012 ").assert().failure().stdout("Err\n").stderr(predicate::str::is_empty());
}

#[test]
fn err_oct_with_8_9() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg(" 0o189 ").assert().failure().stdout("Err\n").stderr("");
}

#[test]
fn err_hex_with_inner_space() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg(" 0x 3 4 ").assert().failure().stdout("Err\n").stderr("");
}

#[test]
fn err_only_minus() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg("-").assert().failure().stdout("Err\n").stderr("");
}

#[test]
fn err_only_spaces() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.arg(" ").assert().failure().stdout("Err\n").stderr("");
}

#[test]
fn err_stdin_invalid_hex() {
    let mut cmd = Command::cargo_bin("strtoi").unwrap();
    cmd.write_stdin(" 0xag \n").assert().failure().stdout("Err\n").stderr("");
}
