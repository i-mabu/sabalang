// 📌 SabaLang Rust単体バイナリ入口
// 💡 実接続側（../discord/src/main.rs、VM本体 ../main.rs を
// 💡 includeする）をそのまま取り込み、コンパイラとCLIを足す
// 🔐 トークンは環境変数 DISCORD_TOKEN を実接続ランタイム
// 🔐 だけが読む。check/compile/dry-runでは読まない
#![allow(dead_code)]
include!("../../discord/src/main.rs");

// 📌 コンパイラ（Python版の生成変換＋動的値基盤）
#[allow(dead_code)]
mod compiler {
    include!("compiler_runtime.rs");
    include!("compiler_builtins.rs");
    include!("compiler_gen_01_errors.rs");
    include!("compiler_gen_02_lexer.rs");
    include!("compiler_gen_03_env_config.rs");
    include!("compiler_gen_04_commands.rs");
    include!("compiler_gen_05_parser.rs");
    include!("compiler_gen_06_checker.rs");
    include!("compiler_gen_07_ir.rs");

    // 💡 全モジュールの初期化（クラス登録と定数）を依存順に行う
    pub fn py_init_all() {
        py_init_errors();
        py_init_lexer();
        py_init_env_config();
        py_init_commands();
        py_init_parser();
        py_init_checker();
        py_init_ir();
    }
}

include!("cli.rs");
