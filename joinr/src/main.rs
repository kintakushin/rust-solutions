fn main() {
    if let Err(e) = joinr::get_args().and_then(joinr::run) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
