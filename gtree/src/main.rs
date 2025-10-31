fn main() {
    // get_argsで引数を解析し、runでプログラムを実行する
    if let Err(e) = gtree::get_args().and_then(gtree::run) {
        // エラーが発生した場合は標準エラー出力に表示して終了
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
