#![allow(uncommon_codepoints)]

#[path = "全形處理/mod.rs"] // non-ASCII 的檔名必須顯式寫出路徑
mod 全形處理;
#[path = "分詞器.rs"]
mod 分詞器;
#[path = "剖析/mod.rs"]
mod 剖析;
#[path = "外術列表.rs"]
mod 外術列表;
#[path = "真言生成/mod.rs"]
mod 真言生成;
#[path = "符號檢查.rs"]
mod 符號檢查;
#[path = "通用優化/mod.rs"]
mod 通用優化;

use clap::Parser as _; // 為了使用 clap::Parser trait 但又不想引入一個叫 Parser 的變數，讓人誤會
use std::fs::File;
use std::io::{self, Read};
use 真言生成::{真言生成器, 自研, 飛龍};

#[derive(Clone, Copy, clap::ValueEnum)]
enum Ｏ後端 {
    飛龍,
    自研,
}

#[derive(clap::Parser)]
struct Ｏ參數 {
    #[arg(value_name = "源碼.音界")]
    檔名: String,

    #[arg(long = "後端", value_enum, default_value_t = Ｏ後端::自研)]
    後端: Ｏ後端,

    /// 使用 -O2 啟用通用優化
    #[arg(short = 'O', value_parser = ["2"], value_name = "等級")]
    優化: Option<String>,
}

fn main() -> io::Result<()> {
    let 參數 = Ｏ參數::parse();
    let 檔名 = &參數.檔名;

    // 打開檔案
    let mut 檔案 = File::open(檔名)?;

    // 讀取檔案內容
    let mut 音界咒源碼 = String::new();
    檔案.read_to_string(&mut 音界咒源碼)?;

    // 分詞
    let 詞列 = 分詞器::Ｏ分詞器::new(音界咒源碼).分詞();
    let mut i = 0;
    for 詞 in &詞列 {
        println!("{} {:?}", i, 詞);
        i += 1;
    }

    // 剖析語法
    let mut 語法樹 = match 剖析::Ｏ剖析器::new(詞列).剖析() {
        None => {
            println!("剖析失敗");
            return Ok(());
        }
        Some(語法樹) => {
            println!("{:#?}", 語法樹);
            語法樹
        }
    };

    // 檢查符號
    match 符號檢查::檢查語法樹(&語法樹) {
        true => {
            println!("符號檢查通過");
        }
        false => {
            println!("符號檢查失敗");
            return Ok(());
        }
    };

    // 優化
    if 參數.優化.is_some() {
        println!("啟用優化");
        語法樹 = 通用優化::優化(語法樹);
    }

    match 參數.後端 {
        Ｏ後端::自研 => 自研::Ｏ生成器::new(檔名)?.生成(&語法樹),
        Ｏ後端::飛龍 => 飛龍::Ｏ生成器::new(檔名)?.生成(&語法樹),
    }
}
