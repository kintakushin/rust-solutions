fn main() {
    if let Err(e) = jfmtr::get_args().and_then(jfmtr::run) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
