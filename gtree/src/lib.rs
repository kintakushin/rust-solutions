use clap::{App, Arg};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

// --- データ構造定義 (仕様書準拠) ---


/// ファイルシステムのノードを表す構造体
#[derive(Debug)]
struct Node {
    /// DOT言語出力時に一意な識別子として使用
    nid: u64,
    name: String,
    children: Vec<Box<Node>>,
}

/// プログラムの設定を保持する構造体
pub struct Config {
    path: PathBuf,
    show_hidden: bool,
    is_dot_format: bool,
}

/// ノードIDを生成するためのグローバルなアトミックカウンタ
static GLOBAL_ID_COUNTER: AtomicU64 = AtomicU64::new(0);

/// 一意なノードIDをインクリメンタルに生成する
fn next_id() -> u64 {
    GLOBAL_ID_COUNTER.fetch_add(1, Ordering::Relaxed)
}

// --- 公開関数 ---

/// コマンドライン引数を解析し、Config構造体を生成する
pub fn get_args() -> Result<Config, Box<dyn Error>> {
    let matches = App::new("gtree")
        .version("0.1.0")
        .author("Gemini")
        .about("Displays directory structure as a tree (text or DOT format)")
        .arg(
            Arg::with_name("path")
                .value_name("PATH")
                .help("Directory to scan")
                .required(true)
                .index(1),
        )
        .arg(
            Arg::with_name("all")
                .short("a")
                .help("Show hidden files")
                .takes_value(false),
        )
        .arg(
            Arg::with_name("dot")
                .long("dot")
                .help("Output in DOT format for Graphviz")
                .takes_value(false),
        )
        .get_matches();

    let path_str = matches.value_of("path").unwrap();
    let path = PathBuf::from(path_str);

    // 指定されたパスがディレクトリでない場合はエラー
    if !path.is_dir() {
        return Err(From::from(format!("\"{}\" is not a directory.", path_str)));
    }

    Ok(Config {
        path,
        show_hidden: matches.is_present("all"),
        is_dot_format: matches.is_present("dot"),
    })
}

/// プログラムの主処理を実行する
pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let mut dir_count = 0;
    let mut file_count = 0;

    // 指定されたパスを再帰的にスキャンして木構造を構築
    let root_node = scan_directory(
        &config.path,
        config.show_hidden,
        &mut dir_count,
        &mut file_count,
    )?;

    if config.is_dot_format {
        // --- プログラム2: DOT形式出力 ---
        print_dot_tree(&root_node);
    } else {
        // --- プログラム1: テキスト形式出力 ---
        println!("{}", config.path.display());
        print_text_tree(&root_node.children, String::new());
        // 空行を挟んでファイルとディレクトリの総数を表示
        println!("\n{} directories, {} files", dir_count, file_count);
    }

    Ok(())
}


// --- 内部ヘルパー関数 ---

/// 指定されたディレクトリを再帰的にスキャンし、Nodeの木構造を返す
fn scan_directory(
    path: &Path,
    show_hidden: bool,
    dir_count: &mut u32,
    file_count: &mut u32,
) -> Result<Box<Node>, Box<dyn Error>> {
    // 現在のディレクトリ自身のNodeを作成
    let node_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();

    let mut node = Box::new(Node {
        nid: next_id(),
        name: node_name,
        children: vec![],
    });

    // ディレクトリエントリを読み込み、アルファベット順にソート
    let mut entries: Vec<_> = fs::read_dir(path)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let entry_path = entry.path();
        let file_name_os = entry.file_name();
        let file_name = file_name_os.to_string_lossy();

        // -a オプションがない場合、隠しファイルはスキップ
        if !show_hidden && file_name.starts_with('.') {
            continue;
        }

        let metadata = entry.metadata()?;
        if metadata.is_dir() {
            *dir_count += 1;
            // サブディレクトリを再帰的にスキャン
            let child_node = scan_directory(&entry_path, show_hidden, dir_count, file_count)?;
            node.children.push(child_node);
        } else {
            *file_count += 1;
            // ファイルのNodeを作成
            let child_node = Box::new(Node {
                nid: next_id(),
                name: file_name.to_string(),
                children: vec![],
            });
            node.children.push(child_node);
        }
    }
    Ok(node)
}

/// Nodeの木構造をテキスト形式で再帰的に表示する (プログラム1)
fn print_text_tree(children: &[Box<Node>], prefix: String) {
    let last_pos = children.len().saturating_sub(1);
    for (i, node) in children.iter().enumerate() {
        let is_last = i == last_pos;
        // 最後の要素かどうかで罫線文字を切り替える
        let leader = if is_last { "└── " } else { "├── " };
        println!("{}{}{}", prefix, leader, node.name);

        if !node.children.is_empty() {
            // 次の階層に渡すプレフィックスを生成
            let next_prefix = if is_last {
                format!("{}    ", prefix)
            } else {
                format!("{}│   ", prefix)
            };
            print_text_tree(&node.children, next_prefix);
        }
    }
}

/// Nodeの木構造をDOT言語形式で標準出力する (プログラム2)
fn print_dot_tree(root_node: &Node) {
    println!("digraph G {{");
    println!("  rankdir=LR;"); // 左から右へのレイアウト
    print_dot_recursive(root_node);
    println!("}}");
}

/// DOT言語のノードとエッジを再帰的に生成する
fn print_dot_recursive(node: &Node) {
    // DOT言語ではラベル内のダブルクォートをエスケープする必要がある
    let label = node.name.replace('"', "\\\"");
    println!("  n{} [label=\"{}\"];", node.nid, label);

    // 子ノードへのエッジを定義し、再帰呼び出し
    for child in &node.children {
        println!("  n{} -> n{};", node.nid, child.nid);
        print_dot_recursive(child);
    }
}
