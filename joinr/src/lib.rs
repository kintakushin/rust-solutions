use clap::{App, Arg};
use std::cmp::Ordering;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

type MyResult<T> = Result<T, Box<dyn Error>>;

#[derive(Debug)]
pub struct Config {
    file1: String,
    file2: String,
    a: Vec<usize>,       // [オプション -a] ペアにならなかった行を出力するファイル番号リスト
    v: Option<usize>,    // [オプション -v] ペアにならなかった行「のみ」出力するファイル番号
    e: Option<String>,   // [オプション -e] 空フィールドを埋める文字列
    o: Option<Vec<String>>, // [オプション -o] 出力フォーマットのリスト
    t: Option<char>,     // [オプション -t] 区切り文字
    field1: usize,       // [オプション -1] ファイル1の結合フィールド番号
    field2: usize,       // [オプション -2] ファイル2の結合フィールド番号
}

pub fn get_args() -> MyResult<Config> {
    let matches = App::new("joinr")
        .version("0.1.0")
        .author("Student")
        .about("Rust version of join")
        .arg(
            Arg::with_name("file1")
                .value_name("FILE1")
                .help("Input file 1")
                .required(true),
        )
        .arg(
            Arg::with_name("file2")
                .value_name("FILE2")
                .help("Input file 2")
                .required(true),
        )
        .arg(
            Arg::with_name("a") // [オプション -a] 定義
                .short("a")
                .value_name("FILENUM")
                .help("print unpairable lines coming from file FILENUM")
                .takes_value(true)
                .multiple(true)
                .number_of_values(1)
                .validator(|v| {
                    if v == "1" || v == "2" {
                        Ok(())
                    } else {
                        Err(format!("invalid file number: {}", v))
                    }
                })
                .conflicts_with("v"), // [仕様] -aと-vは排他
        )
        .arg(
            Arg::with_name("v") // [オプション -v] 定義
                .short("v")
                .value_name("FILENUM")
                .help("print unpairable lines coming from file FILENUM, suppress joined lines")
                .takes_value(true)
                .number_of_values(1)
                .validator(|v| {
                    if v == "1" || v == "2" {
                        Ok(())
                    } else {
                        Err(format!("invalid file number: {}", v))
                    }
                })
                .conflicts_with("a"),
        )
        .arg(
            Arg::with_name("e") // [オプション -e] 定義
                .short("e")
                .value_name("EMPTY")
                .help("replace missing input fields with EMPTY")
                .takes_value(true)
                .number_of_values(1),
        )
        .arg(
            Arg::with_name("o") // [オプション -o] 定義
                .short("o")
                .value_name("FORMAT")
                .help("obey FORMAT while constructing output line")
                .takes_value(true)
                .multiple(true)
                .number_of_values(1),
        )
        .arg(
            Arg::with_name("t") // [オプション -t] 定義
                .short("t")
                .value_name("CHAR")
                .help("use CHAR as input and output field separator")
                .takes_value(true)
                .number_of_values(1),
        )
        .arg(
            Arg::with_name("1") // [オプション -1] 定義
                .short("1")
                .value_name("FIELD")
                .help("join on this FIELD of file 1")
                .takes_value(true)
                .number_of_values(1),
        )
        .arg(
            Arg::with_name("2") // [オプション -2] 定義
                .short("2")
                .value_name("FIELD")
                .help("join on this FIELD of file 2")
                .takes_value(true)
                .number_of_values(1),
        )
        .get_matches();

    // [オプション -a] 解析: 複数指定可能なのでベクタに格納
    let mut a = Vec::new();
    if let Some(values) = matches.values_of("a") {
        for val in values {
            a.push(val.parse::<usize>().unwrap());
        }
    }

    // [オプション -v] 解析
    let v = matches.value_of("v").map(|v| v.parse::<usize>().unwrap());

    // [オプション -o] 解析: "1.1, 2.2" のようなコンマ区切りやスペース区切りを分解
    let o = matches.values_of("o").map(|values| {
        let mut list = Vec::new();
        for val in values {
            for part in val.split(|c| c == ',' || c == ' ') {
                if !part.is_empty() {
                    list.push(part.to_string());
                }
            }
        }
        list
    });

    // [オプション -t] 解析: 文字列から最初の1文字を取得
    let t = matches.value_of("t").and_then(|t| t.chars().next());

    // [オプション -1, -2] 解析: 指定がなければデフォルト1
    let field1 = matches
        .value_of("1")
        .map(|f| f.parse::<usize>().unwrap_or(1))
        .unwrap_or(1);
    let field2 = matches
        .value_of("2")
        .map(|f| f.parse::<usize>().unwrap_or(1))
        .unwrap_or(1);

    Ok(Config {
        file1: matches.value_of("file1").unwrap().to_string(),
        file2: matches.value_of("file2").unwrap().to_string(),
        a,
        v,
        e: matches.value_of("e").map(|e| e.to_string()),
        o,
        t,
        field1,
        field2,
    })
}

struct JoinInput {
    reader: Box<dyn BufRead>,
    field_idx: usize,
    separator: Option<char>,
    current_line: Option<String>,
}

impl JoinInput {
    fn new(filename: &str, field_idx: usize, separator: Option<char>) -> MyResult<Self> {
        let reader: Box<dyn BufRead> = if filename == "-" {
            Box::new(BufReader::new(io::stdin()))
        } else {
            Box::new(BufReader::new(File::open(filename)?))
        };

        let mut input = Self {
            reader,
            // [オプション -1, -2] 内部処理: 1始まりの入力を0始まりのインデックスに変換
            field_idx: if field_idx > 0 { field_idx - 1 } else { 0 },
            separator,
            current_line: None,
        };

        input.read_next_line()?;
        Ok(input)
    }

    fn read_next_line(&mut self) -> MyResult<()> {
        let mut buf = String::new();
        if self.reader.read_line(&mut buf)? > 0 {
            self.current_line = Some(buf);
        } else {
            self.current_line = None;
        }
        Ok(())
    }

    // [オプション -t, -1, -2] キー取得ロジック
    fn get_key(&self, line: &str) -> String {
        // [オプション -t] 指定された区切り文字で分割
        let parts = split_fields(line, self.separator);
        // [オプション -1, -2] 指定されたフィールド番号を使用
        if self.field_idx < parts.len() {
            parts[self.field_idx].to_string()
        } else {
            "".to_string()
        }
    }

    // 仕様書 B.1 行塊の読み込みの実装
    fn read_chunk(&mut self) -> MyResult<(Option<String>, Vec<String>)> {
        if self.current_line.is_none() {
            return Ok((None, Vec::new()));
        }

        let first_line = self.current_line.as_ref().unwrap().clone();
        let key = self.get_key(&first_line);
        let mut lines = vec![first_line];

        loop {
            self.read_next_line()?;
            if let Some(ref line) = self.current_line {
                let next_key = self.get_key(line);
                if next_key == key {
                    lines.push(line.clone());
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        Ok((Some(key), lines))
    }
}

// ヘルパー: 行をフィールドに分割する
fn split_fields<'a>(line: &'a str, sep: Option<char>) -> Vec<&'a str> {
    // 改行コードのみを除去してから分割する
    let line_content = line.trim_end_matches(&['\r', '\n'][..]);
    match sep {
        // [オプション -t] あり: 指定文字で分割
        Some(s) => line_content.split(s).collect(),
        // [オプション -t] なし: 空白文字で分割（連続する空白は1つとみなす）
        None => line_content.split_whitespace().collect(),
    }
}

pub fn run(config: Config) -> MyResult<()> {
    // [オプション -t, -1, -2] を渡して初期化
    let mut input1 = JoinInput::new(&config.file1, config.field1, config.t)?;
    let mut input2 = JoinInput::new(&config.file2, config.field2, config.t)?;

    let (mut key1, mut chunk1) = input1.read_chunk()?;
    let (mut key2, mut chunk2) = input2.read_chunk()?;

    // 仕様書 図4 疑似コードの実装ループ
    loop {
        if key1.is_none() && key2.is_none() {
            break;
        }

        let ordering = match (&key1, &key2) {
            (Some(k1), Some(k2)) => k1.cmp(k2),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => break,
        };

        match ordering {
            Ordering::Equal => {
                // [オプション -v] 指定がある場合（config.v != None）、結合行は出力しない（抑制）
                if config.v.is_none() {
                    for line1 in &chunk1 {
                        for line2 in &chunk2 {
                            print_joined(&config, key1.as_ref().unwrap(), line1, line2)?;
                        }
                    }
                }
                let next1 = input1.read_chunk()?;
                key1 = next1.0;
                chunk1 = next1.1;
                let next2 = input2.read_chunk()?;
                key2 = next2.0;
                chunk2 = next2.1;
            }
            Ordering::Less => {
                // [オプション -a, -v] ペアにならなかった行を出力するか判定
                if should_print_unpaired(&config, 1) {
                    for line in &chunk1 {
                        print_unpaired(&config, line, 1)?;
                    }
                }
                let next1 = input1.read_chunk()?;
                key1 = next1.0;
                chunk1 = next1.1;
            }
            Ordering::Greater => {
                // [オプション -a, -v] ペアにならなかった行を出力するか判定
                if should_print_unpaired(&config, 2) {
                    for line in &chunk2 {
                        print_unpaired(&config, line, 2)?;
                    }
                }
                let next2 = input2.read_chunk()?;
                key2 = next2.0;
                chunk2 = next2.1;
            }
        }
    }
    Ok(())
}

fn should_print_unpaired(config: &Config, file_num: usize) -> bool {
    // [オプション -v] が指定されていれば、そのファイル番号と一致するか確認
    if let Some(v_num) = config.v {
        return v_num == file_num;
    }
    // [オプション -a] が指定されていれば、リストに含まれているか確認
    config.a.contains(&file_num)
}

fn format_output(config: &Config, key: &str, fields1: &[&str], fields2: &[&str]) -> String {
    // [オプション -t] 出力時の区切り文字（指定がなければ空白）
    let sep = config.t.map(|c| c.to_string()).unwrap_or_else(|| " ".to_string());

    // [オプション -o] フォーマット指定がある場合の処理
    if let Some(format_list) = &config.o {
        let mut out_fields = Vec::new();
        for fmt in format_list {
            let val = if fmt == "0" {
                key.to_string()
            } else if fmt.starts_with("1.") {
                let idx = fmt[2..].parse::<usize>().unwrap_or(0);
                if idx > 0 && idx <= fields1.len() {
                    fields1[idx - 1].to_string()
                } else {
                    // [オプション -e] フィールドが存在しない場合の置換文字列
                    config.e.clone().unwrap_or_default()
                }
            } else if fmt.starts_with("2.") {
                let idx = fmt[2..].parse::<usize>().unwrap_or(0);
                if idx > 0 && idx <= fields2.len() {
                    fields2[idx - 1].to_string()
                } else {
                    // [オプション -e]
                    config.e.clone().unwrap_or_default()
                }
            } else {
                "".to_string()
            };
            out_fields.push(val);
        }
        return out_fields.join(&sep);
    }

    // デフォルト出力（-o なし）
    let mut out = String::new();
    out.push_str(key);

    let f1_idx = if config.field1 > 0 { config.field1 - 1 } else { 0 };
    for (i, f) in fields1.iter().enumerate() {
        if i != f1_idx {
            out.push_str(&sep);
            out.push_str(f);
        }
    }

    let f2_idx = if config.field2 > 0 { config.field2 - 1 } else { 0 };
    for (i, f) in fields2.iter().enumerate() {
        if i != f2_idx {
            out.push_str(&sep);
            out.push_str(f);
        }
    }

    out
}

fn print_joined(config: &Config, key: &str, line1: &str, line2: &str) -> MyResult<()> {
    // [オプション -t] 指定された区切り文字で分割してformat_outputへ
    let fields1 = split_fields(line1, config.t);
    let fields2 = split_fields(line2, config.t);
    let output = format_output(config, key, &fields1, &fields2);
    println!("{}", output);
    Ok(())
}

fn print_unpaired(config: &Config, line: &str, file_num: usize) -> MyResult<()> {
    let fields = split_fields(line, config.t);
    // 該当するファイルのフィールドからキーを取得
    let key = if file_num == 1 {
        let idx = if config.field1 > 0 { config.field1 - 1 } else { 0 };
        if idx < fields.len() { fields[idx] } else { "" }
    } else {
        let idx = if config.field2 > 0 { config.field2 - 1 } else { 0 };
        if idx < fields.len() { fields[idx] } else { "" }
    };

    // [オプション -o] がある場合は、unpairedな行でもフォーマットに従う必要がある
    if config.o.is_some() {
        let empty_fields: Vec<&str> = Vec::new();
        // 片方のフィールドリストを空にして format_output を呼ぶことで -e の置換処理を行う
        let output = if file_num == 1 {
            format_output(config, key, &fields, &empty_fields)
        } else {
            format_output(config, key, &empty_fields, &fields)
        };
        println!("{}", output);
    } else {
        // [デフォルト] unpairedな行は、行をそのまま出力する
        println!("{}", line.trim_end_matches(&['\r', '\n'][..]));
    }
    Ok(())
}
