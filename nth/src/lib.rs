use std::error::Error;
use clap::{App, Arg};
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Debug)]
pub struct Config {
    files: Vec<String>,
    start_line: usize,
    end_line: usize,
}

type MyResult<T> = Result<T, Box<dyn Error>>;

pub fn run(config: Config) -> MyResult<()> {
    let num_files = config.files.len();

    for (file_num, filename) in config.files.iter().enumerate() {
        match open(&filename) {
            Err(err) => eprintln!("{}: {}", filename, err),
            Ok(mut file) => {
                if num_files > 1 {
                    println!(
                        "{}==> {} <==",
                        if file_num > 0 { "\n" } else { "" },
                        filename
                    );
                }

                let mut line = String::new();
                let mut line_num = 1;
                for _ in 0.. {
                    let bytes = file.read_line(&mut line)?;
                    if bytes == 0 {
                        break;
                    }
                    if line_num >= config.start_line && line_num <= config.end_line {
                        print!("{}", line);
                    }
                    if line_num > config.end_line {
                        break;
                    }
                    line.clear();
                    line_num += 1;
                }
            }
        }
    }
    Ok(())
}

fn parse_positive_int(val: &str) -> MyResult<usize> {
    match val.parse::<usize>() {
        Ok(n) if n > 0 => Ok(n),
        _ => Err(From::from(val)),
    }
}

#[test]
fn test_parse_positive_int() {
    // 3は正の整数なのでOK
    let res = parse_positive_int("3");
    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 3);

    // 数字でない文字列の場合はエラー
    let res = parse_positive_int("foo");
    assert!(res.is_err());
    assert_eq!(res.unwrap_err().to_string(), "foo".to_string());

    // 0の場合もエラー
    let res = parse_positive_int("0");
    assert!(res.is_err());
    assert_eq!(res.unwrap_err().to_string(), "0".to_string());
}

pub fn get_args() -> MyResult<Config> {
    let matches = App::new("catr")
        .version("0.1.0")
        .author("Shin SERIZAWA <m23090@g.metro-cit.ac.jp>")
        .about("Rust cat")
        .arg(
            Arg::with_name("files")
                .value_name("FILE")
                .help("Input file(s)")
                .default_value("-")
                .required(true)
                .min_values(1),
        )
        .arg(
            Arg::with_name("start_line")
                .short("s")
                .long("startl")
                .value_name("STARTL")
                .takes_value(true)
                .help("Decide start line")
                .default_value("1"),
        )
        .arg(
            Arg::with_name("end_line")
                .short("e")
                .long("endl")
                .value_name("ENDL")
                .takes_value(true)
                .help("Decide end line")
                .default_value("10"),
        )
        .get_matches();

    let start_line = matches
        .value_of("start_line")
        .map(parse_positive_int)
        .transpose()
        .map_err(|e| format!("illegal start line -- {}", e))?;

    let end_line = matches
        .value_of("end_line")
        .map(parse_positive_int)
        .transpose()
        .map_err(|e| format!("illegal end line -- {}", e))?;

    let (start_line, end_line) = if start_line > end_line {
            (end_line, start_line)
        } else {
            (start_line, end_line)
        };

    Ok(Config {
        files: matches.values_of_lossy("files").unwrap(),
        start_line: start_line.unwrap(),
        end_line: end_line.unwrap(),
    })
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?)))
    }
}
