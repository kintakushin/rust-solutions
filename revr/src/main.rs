fn main() {
    if let Err(e) = revr::get_args().and_then(revr::run) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
