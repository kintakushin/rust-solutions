use std::error::Error;
use clap::{App, Arg};
use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(Debug)]
pub struct Config {
    files: Vec<String>,
    number_lines: bool,
    number_nonblank_lines: bool,
    original_rev: bool,
}

type MyResult<T> = Result<T, Box<dyn Error>>;

pub fn run(config: Config) -> MyResult<()> {
    for filename in config.files {
        match open(&filename) {
            Err(err) => eprintln!("Failed to open {}: {}", filename, err),
            Ok(file) => {
                let mut last_num = 0;
                for (line_num, line) in file.lines().enumerate() {
                    let reversed: String = if config.original_rev {original_rev(line?)} else {line?.chars().rev().collect::<String>()};
                    if config.number_lines {
                        println!("{:>6}\t{}", line_num + 1, reversed);
                    } else if config.number_nonblank_lines {
                        if !reversed.is_empty() {
                            last_num += 1;
                            println!("{:>6}\t{}", last_num, reversed);
                        } else {
                            println!();
                        }
                    } else {
                        println!("{}", reversed);
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn get_args() -> MyResult<Config> {
    let matches = App::new("revr")
        .version("0.1.0")
        .author("Shin SERIZAWA <m23090@g.metro-cit.ac.jp>")
        .about("Rust rev")
        .arg(
            Arg::with_name("files")
                .value_name("FILE")
                .help("Input file(s)")
                .default_value("-")
                .required(true)
                .min_values(1),
        )
        .arg(
            Arg::with_name("number_lines")
                .short("n")
                .long("number")
                .help("Number all output lines")
                .takes_value(false)
                .conflicts_with("number_nonblank_lines"),
        )
        .arg(
            Arg::with_name("number_nonblank_lines")
                .short("b")
                .long("number-nonblank")
                .help("Number nonempty output lines")
                .takes_value(false),
        )
        .arg(
            Arg::with_name("original_rev")
                .short("o")
                .long("original-rev")
                .help("Use original_rev()")
                .takes_value(false),
        )
        .get_matches();

    Ok(Config {
        files: matches.values_of_lossy("files").unwrap(),
        number_lines: matches.is_present("number_lines"),
        number_nonblank_lines: matches.is_present("number_nonblank_lines"),
        original_rev: matches.is_present("original_rev"),
    })
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?)))
    }
}

fn original_rev(lines: String) -> String {
    let c: Vec<&str> = lines
        .split("")
        .filter(|s| !s.is_empty())
        .collect();

    let mut result = String::new();
    let mut idx = c.len();
    while idx > 0 {
        idx -= 1;
        result.push_str(c[idx]);
    }
    result
}
