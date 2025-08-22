use std::error::Error;
use std::io::{self, BufRead};
use clap::{App, Arg, ErrorKind, AppSettings};

pub struct Args {
    pub input: String,
}

pub fn get_args() -> Result<Args, Box<dyn Error>> {
    let app = App::new("strtoi")
        .setting(AppSettings::AllowLeadingHyphen)
        .version(env!("CARGO_PKG_VERSION"))
        .about("Convert a string (bin/oct/hex/dec) to signed decimal; reads stdin when no arg.")
        .arg(
            Arg::with_name("input")
                .help("入力文字列．省略時は標準入力の1行目を使用．")
                .required(false)
                .index(1)
                .allow_hyphen_values(true),
        );

    let matches = match app.get_matches_safe() {
        Ok(m) => m,
        Err(e) => {
            match e.kind {
                ErrorKind::HelpDisplayed | ErrorKind::VersionDisplayed => {
                    print!("{}", e);
                    std::process::exit(0);
                }
                _ => return Err(Box::new(e)),
            }
        }
    };

    let input = if let Some(s) = matches.value_of("input") {
        s.to_string()
    } else {
        let mut line = String::new();
                io::stdin().lock().read_line(&mut line)?;
        line
    };

    Ok(Args {
        input
    })
}

pub fn run(args: Args) -> Result<(), Box<dyn Error>> {
    match parse_strtoi(&args.input) {
        Some(n) => {
            println!("{}", n);
            std::process::exit(0);
        }
        None => {
            println!("Err");
            std::process::exit(1);
        }
    }
}

fn parse_strtoi(raw: &str) -> Option<i128> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }

    let (neg, rest) = if let Some(t) = s.strip_prefix('-') {
        (true, t)
    } else {
        (false, s)
    };
    if rest.is_empty() {
        return None;
    }

    let (radix, digits) = if let Some(t) = rest.strip_prefix("0b") {
        (2_u32, t)
    } else if let Some(t) = rest.strip_prefix("0o") {
        (8_u32, t)
    } else if let Some(t) = rest.strip_prefix("0x") {
        (16_u32, t)
    } else {
        (10_u32, rest)
    };
    if digits.is_empty() {
        return None;
    }

    let mut acc: i128 = 0;
    for ch in digits.chars() {
        let val_opt = match ch {
            '0'..='9' => {
                let v = (ch as u32) - ('0' as u32);
                if v < radix { Some(v) } else { None }
            }
            'a'..='f' => {
                if radix == 16 { Some(10 + (ch as u32) - ('a' as u32)) } else { None }
            }
            'A'..='F' => {
                if radix == 16 { Some(10 + (ch as u32) - ('A' as u32)) } else { None }
            }
            _ => None,
        };
        let v = match val_opt {
            Some(v) => v as i128,
            None => return None,
        };
        acc = acc.checked_mul(radix as i128)?
                 .checked_add(v)?;
    }

    Some(if neg { -acc } else { acc })
}
