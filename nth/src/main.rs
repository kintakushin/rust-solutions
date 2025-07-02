fn main() {
    if let Err(e) = nth::get_args().and_then(nth::run) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
