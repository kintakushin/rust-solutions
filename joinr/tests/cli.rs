use assert_cmd::cargo;
use std::fs;
use std::error::Error;

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn test_join_default() -> TestResult {
    // 標準的な結合テスト
    // tests/fruits と tests/color が存在することを前提とします
    let mut cmd = cargo::cargo_bin_cmd!("joinr");

    // キー(1, 2, 3)ですべて結合される
    let expected = "1 apple red\n2 orange orange\n3 banana yellow\n";

    cmd.arg("tests/fruits")
       .arg("tests/color")
       .assert()
       .success()
       .stdout(expected);

    Ok(())
}

#[test]
fn test_join_reverse_files() -> TestResult {
    // 引数の順序を変えた場合 (file1=color, file2=fruits)
    let mut cmd = cargo::cargo_bin_cmd!("joinr");
    // 出力順序: Key Color Fruit
    let expected = "1 red apple\n2 orange orange\n3 yellow banana\n";

    cmd.arg("tests/color")
       .arg("tests/fruits")
       .assert()
       .success()
       .stdout(expected);

    Ok(())
}

#[test]
fn test_join_option_o() -> TestResult {
    // -o オプション: 出力フォーマットの指定
    let mut cmd = cargo::cargo_bin_cmd!("joinr");

    // 期待値: 1 apple red
    let expected = "1 apple red\n2 orange orange\n3 banana yellow\n";

    cmd.arg("-o").arg("0,1.2,2.2")
       .arg("tests/fruits")
       .arg("tests/color")
       .assert()
       .success()
       .stdout(expected);

    Ok(())
}

#[test]
fn test_join_option_o_reorder() -> TestResult {
    // -o オプション: フィールドの並べ替え (Keyなし)
    let mut cmd = cargo::cargo_bin_cmd!("joinr");
    let expected = "apple red\norange orange\nbanana yellow\n";

    cmd.arg("-o").arg("1.2,2.2")
       .arg("tests/fruits")
       .arg("tests/color")
       .assert()
       .success()
       .stdout(expected);

    Ok(())
}

#[test]
fn test_join_option_e_with_o() -> TestResult {
    // -e と -o の組み合わせテスト
    // 存在しないフィールド(1.3)を指定 -> "EMPTY" に置換
    let mut cmd = cargo::cargo_bin_cmd!("joinr");

    let expected = "1 apple EMPTY red\n2 orange EMPTY orange\n3 banana EMPTY yellow\n";

    cmd.arg("-e").arg("EMPTY")
       .arg("-o").arg("0,1.2,1.3,2.2")
       .arg("tests/fruits")
       .arg("tests/color")
       .assert()
       .success()
       .stdout(expected);

    Ok(())
}

#[test]
fn test_join_option_v_no_mismatch() -> TestResult {
    // -v オプション: ペアにならなかった行を出力
    // fruits と color は全てのキーが一致するため、出力は空になるはず
    let mut cmd = cargo::cargo_bin_cmd!("joinr");

    cmd.arg("-v").arg("1")
       .arg("tests/fruits")
       .arg("tests/color")
       .assert()
       .success()
       .stdout(""); // 空出力を期待

    Ok(())
}

#[test]
fn test_join_option_a_match_all() -> TestResult {
    // -a オプション: ペアにならなかった行「も」出力
    // 全て一致するので、通常の join と同じ結果になる
    let mut cmd = cargo::cargo_bin_cmd!("joinr");
    let expected = "1 apple red\n2 orange orange\n3 banana yellow\n";

    cmd.arg("-a").arg("1")
       .arg("tests/fruits")
       .arg("tests/color")
       .assert()
       .success()
       .stdout(expected);

    Ok(())
}

// -----------------------------------------------------------------------------
// 不一致データを用いたテスト (-a, -v の詳細動作確認用)
// -----------------------------------------------------------------------------
// fruits と color は完全一致データのため、仕様書の「不一致行の処理」を確認できません。
// 以下のテストのみ、一時的に不一致データを作成して検証します。

#[test]
fn test_join_mismatch_behavior() -> TestResult {
    // テスト用の一時ファイル名
    let f1_name = "tests/temp_mismatch_f1";
    let f2_name = "tests/temp_mismatch_f2";

    // file1: 1, 2
    fs::write(f1_name, "1 apple\n2 orange\n")?;
    // file2: 2, 3
    fs::write(f2_name, "2 orange\n3 yellow\n")?;

    // 1. -a 1 (共通 + file1の残り: キー1が出力されるべき)
    let mut cmd_a1 = cargo::cargo_bin_cmd!("joinr");
    cmd_a1.arg("-a").arg("1")
          .arg(f1_name).arg(f2_name)
          .assert().success()
          // 1(unpaired), 2(paired)
          .stdout("1 apple\n2 orange orange\n");

    // 2. -v 1 (file1のペアにならなかった行のみ: キー1)
    let mut cmd_v1 = cargo::cargo_bin_cmd!("joinr");
    cmd_v1.arg("-v").arg("1")
          .arg(f1_name).arg(f2_name)
          .assert().success()
          .stdout("1 apple\n");

    // 3. -v 2 (file2のペアにならなかった行のみ: キー3)
    let mut cmd_v2 = cargo::cargo_bin_cmd!("joinr");
    cmd_v2.arg("-v").arg("2")
          .arg(f1_name).arg(f2_name)
          .assert().success()
          .stdout("3 yellow\n");

    // クリーンアップ
    let _ = fs::remove_file(f1_name);
    let _ = fs::remove_file(f2_name);
    Ok(())
}
