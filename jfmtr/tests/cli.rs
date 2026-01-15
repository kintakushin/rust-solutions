use assert_cmd::cargo;
use predicates::prelude::*;

// 仕様 1, 2, 10: プログラム名、ファイル入力、デフォルトのインデント(全角スペース)
#[test]
fn test_file_input_with_default_indent() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = cargo::cargo_bin_cmd!("jfmtr");

    // tests/neko が存在することを前提としています
    cmd.arg("tests/neko");

    cmd.assert()
        .success()
        // インデント（全角スペース）が含まれているか確認
        .stdout(predicate::str::contains("\u{3000}吾輩は猫である"));

    Ok(())
}

// 仕様 3, 4: 標準入力、段落処理（空行区切り）
#[test]
fn test_stdin_and_paragraphs() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = cargo::cargo_bin_cmd!("jfmtr");

    // 2つの段落を入力
    let input = "Paragraph1\n\nParagraph2";

    cmd.write_stdin(input)
        .assert()
        .success()
        // インデント付きで2つの段落が出力されるか
        .stdout(predicate::str::contains("\u{3000}Paragraph1"))
        .stdout(predicate::str::contains("\u{3000}Paragraph2"));

    Ok(())
}

// 仕様 5, 6, 7, 8, 11: 横幅指定、文字幅処理、禁則処理、インデント無効化
#[test]
fn test_width_kinsoku_and_no_indent() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = cargo::cargo_bin_cmd!("jfmtr");

    // テストケース:
    // 幅10コマ（全角5文字分）。
    // 入力: "あいうえお。" (全角6文字)
    // 通常なら「あいうえお」で10コマ埋まり、「。」は次行だが、
    // 禁則処理により「。」は前の行に残るはず。

    let input = "あいうえお。";
    let expected = "あいうえお。\n"; // 改行されず1行で出力されるはず

    cmd.arg("-w")
        .arg("10")
        .arg("-i")
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicate::str::diff(expected));

    Ok(())
}

// 禁則処理が適用されないケース（比較用）
#[test]
fn test_width_break_normal() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = cargo::cargo_bin_cmd!("jfmtr");

    // テストケース:
    // 幅10コマ。
    // 入力: "あいうえおか" (全角6文字)
    // 「か」は禁則文字ではないため、改行されるはず。

    let input = "あいうえおか";
    let expected = "あいうえお\nか\n"; // 改行される

    cmd.arg("-w")
        .arg("10")
        .arg("-i")
        .write_stdin(input)
        .assert()
        .success()
        .stdout(predicate::str::diff(expected));

    Ok(())
}

// 仕様 9: 文字数ガイド (厳密チェック版)
#[test]
fn test_guide_flag() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = cargo::cargo_bin_cmd!("jfmtr");

    // ガイドの仕様確認:
    // 1行目: #の後にスペースが続き、10コマ目に '1' が出る (#         1...)
    // 2行目: #の後に '2' から数字が始まる (#234567890...)
    cmd.arg("-g")
        .write_stdin("test")
        .assert()
        .success()
        .stdout(predicate::str::contains("#         1"))
        .stdout(predicate::str::contains("#234567890"));

    Ok(())
}
