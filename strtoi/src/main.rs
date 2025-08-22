fn main() {
    if let Err(e) = strtoi::get_args().and_then(strtoi::run) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
