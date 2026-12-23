use crate::剖析::抽象語法樹節點::Ｏ語法樹;
use std::io;

#[path = "自研/mod.rs"]
pub mod 自研;
#[path = "飛龍/mod.rs"]
pub mod 飛龍;

pub trait 真言生成器 {
    fn new(源碼檔名: &str) -> io::Result<Self>
    where
        Self: Sized;

    fn 生成(&mut self, 語法樹: &Ｏ語法樹) -> io::Result<()>;
}
