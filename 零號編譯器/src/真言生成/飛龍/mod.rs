use super::真言生成器;
use crate::剖析::抽象語法樹節點::Ｏ語法樹;
use std::io;

pub struct Ｏ生成器;

impl 真言生成器 for Ｏ生成器 {
    fn new(_源碼檔名: &str) -> io::Result<Self> {
        Ok(Self)
    }

    fn 生成(&mut self, _語法樹: &Ｏ語法樹) -> io::Result<()> {
        unimplemented!("飛龍後端尚未實作")
    }
}
