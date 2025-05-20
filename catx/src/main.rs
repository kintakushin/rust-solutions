fn main() {
    if let Err(e) = catx::get_args().and_then(catx::run) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
