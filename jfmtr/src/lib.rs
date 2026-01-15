use clap::{App, Arg};
use std::error::Error;
use std::fs;
use std::io::{self, Read};
use unicode_width::UnicodeWidthChar;

// 仕様8: 禁則処理対象の文字
const IGBREAK: &[char] = &['、', '。'];

pub struct Config {
    pub files: Vec<String>,
    pub width: usize,
    pub use_indent: bool,
    pub guide: bool,
}

pub fn get_args() -> Result<Config, Box<dyn Error>> {
    let matches = App::new("jfmtr")
        .version("0.1.0")
        .author("Rust Programmer")
        .about("Japanese Formatter")
        // 仕様9: 文字数ガイド (-g)
        .arg(
            Arg::with_name("guide")
                .short("g")
                .help("Show guide")
                .takes_value(false),
        )
        // 仕様11: 字下げ停止 (-i)
        .arg(
            Arg::with_name("no_indent")
                .short("i")
                .help("Disable indentation")
                .takes_value(false),
        )
        // 仕様6: 横幅指定 (-w), デフォルト40
        .arg(
            Arg::with_name("width")
                .short("w")
                .help("Set width")
                .takes_value(true)
                .default_value("40"),
        )
        // 仕様2: 対象ファイル名（複数可）
        .arg(
            Arg::with_name("files")
                .help("Input files")
                .multiple(true)
                .index(1),
        )
        .get_matches();

    let width = matches.value_of("width").unwrap().parse::<usize>()?;
    let guide = matches.is_present("guide");
    // 仕様10, 11: デフォルトはインデントあり、-iで無効化
    let use_indent = !matches.is_present("no_indent");

    let files = match matches.values_of("files") {
        Some(values) => values.map(|s| s.to_string()).collect(),
        None => Vec::new(),
    };

    Ok(Config {
        files,
        width,
        use_indent,
        guide,
    })
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    // 仕様9: 文字数ガイドの出力（実行時の最初）
    if config.guide {
        print_guide(config.width);
    }

    if config.files.is_empty() {
        // 仕様3: ファイル名がない場合は標準入力
        let mut content = String::new();
        io::stdin().read_to_string(&mut content)?;
        process_content(&content, &config);
    } else {
        // 仕様2: 複数ファイルの場合は順に処理
        for filename in &config.files {
            let content = fs::read_to_string(filename)?;
            process_content(&content, &config);
        }
    }

    Ok(())
}

fn print_guide(width: usize) {
    let mut line1 = String::from("#");
    let mut line2 = String::from("#");

    // 1行目: 10コマ目、20コマ目などに10の位の数字を表示
    // i=1から開始して、i % 10 == 0の時に i / 10 を出力
    for i in 1..=width {
        if i % 10 == 0 {
            line1.push_str(&(i / 10).to_string());
        } else {
            line1.push(' ');
        }
    }

    // 2行目: 各コマに1の位の数字を表示
    // i=2から開始して、i % 10 を出力（2,3,4,...）
    for i in 2..=width {
        line2.push_str(&(i % 10).to_string());
    }

    println!("{}", line1);
    println!("{}", line2);
}

fn process_content(content: &str, config: &Config) {
    // Windowsの改行コード対応
    let content = content.replace("\r\n", "\n");

    // 仕様4: 段落区切りは空行（\n\n）
    for (i, para) in content.split("\n\n").enumerate() {
        // 各段落内の改行を除去して1行にする
        let clean_para = para.replace('\n', "");

        // 空の段落はスキップ
        if clean_para.is_empty() {
            continue;
        }

        // 段落間の区切り（最初の段落以外）
        if i > 0 {
            println!();
        }

        let formatted = format_paragraph(&clean_para, config.width, config.use_indent);
        println!("{}", formatted);
    }
}

fn format_paragraph(text: &str, width: usize, use_indent: bool) -> String {
    let mut result = String::new();
    let mut current_len = 0;

    // 仕様10: 段落はじめの字下げ（全角空白）
    if use_indent {
        result.push('\u{3000}');
        current_len += 2;
    }

    for ch in text.chars() {
        // 仕様5: ASCIIは1コマ、それ以外は2コマ
        let w = match UnicodeWidthChar::width(ch) {
            Some(2) => 2,
            _ => 1,
        };

        let mut dobreak = false;

        // 仕様7: 横幅を超えると次の行へ
        if current_len + w > width {
            // 仕様8: 禁則処理（句読点は次の行に移らずその行に詰める）
            if IGBREAK.contains(&ch) {
                dobreak = false;
            } else {
                dobreak = true;
            }
        }

        if dobreak {
            result.push('\n');
            current_len = 0;
        }

        result.push(ch);
        current_len += w;
    }

    result
}
