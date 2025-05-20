use std::error::Error;
use clap::{App, Arg};
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Debug)]
pub struct Config {
    files: Vec<String>,
    number_lines: bool,
    number_nonblank_lines: bool,
    double_spaces: bool,
    triple_spaces: bool,
}

type MyResult<T> = Result<T, Box<dyn Error>>;

pub fn run(config: Config) -> MyResult<()> {
    for filename in config.files {
        match open(&filename) {
            Err(err) => eprintln!("Failed to open {}: {}", filename, err),
            Ok(file) => {
                let mut last_num = 0;

                for (line_num, line) in file.lines().enumerate() {
                    let line = line?;
                    let output = if config.number_lines { // -nフラグ
                        format!("{:>6}\t{}", line_num + 1, line) // プリントせずに埋め込み付きの文字列を返す
                    } else if config.number_nonblank_lines { // -bフラグ
                        if !line.is_empty() {
                            last_num += 1;
                            format!("{:>6}\t{}", last_num, line)
                        } else { // それ以外のフラグ or フラグ無し
                            String::new()
                        }
                    } else {
                        line
                    };

                    if config.double_spaces { // -2フラグ
                        if output.is_empty() {
                            println!();
                        } else {
                            println!("{}\n", output);
                        }
                    } else if config.triple_spaces { // -3フラグ
                        if output.is_empty() {
                            println!("\n");
                        } else {
                            println!("{}\n\n", output);
                        }
                    } else {
                        println!("{}", output);
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn get_args() -> MyResult<Config> {
    let matches = App::new("catx")
        .version("0.1.0")
        .author("Shin SERIZAWA <m23090@g.metro-cit.ac.jp>")
        .about("Rust cat")
        .version_short("v")
        .arg( // ファイル名を受け取る引数
            Arg::with_name("files")
                .value_name("FILE")
                .help("Input file(s)")
                .default_value("-") // ここで，引数が何も与えられなかった場合，標準入力を受け付けるようにデフォルトを設定．
                .required(true)
                .min_values(1),
        )
        .arg( // -nフラグ
            Arg::with_name("number_lines")
                .short("n")
                .long("number")
                .help("Number all output lines")
                .takes_value(false)
                .conflicts_with("number_nonblank_lines"), // -bフラグと衝突しないように設定
        )
        .arg( // -bフラグ
            Arg::with_name("number_nonblank_lines")
                .short("b")
                .long("number-nonblank")
                .help("Number nonempty output lines")
                .takes_value(false),
        )
        .arg( // -2フラグ
            Arg::with_name("double_space")
                .short("2")
                .help("Double-spaced output")
                .takes_value(false)
                .conflicts_with("triple_space"),
        )
        .arg( // -3フラグ
            Arg::with_name("triple_space")
                .short("3")
                .help("Triple-spaced output")
                .takes_value(false),
        )
        .get_matches();

Ok(Config {
    files: matches.values_of_lossy("files").unwrap(),
    number_lines: matches.is_present("number_lines"),
    number_nonblank_lines: matches.is_present("number_nonblank_lines"),
    double_spaces: matches.is_present("double_space"),
    triple_spaces: matches.is_present("triple_space"),
})
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?)))
    }
}
