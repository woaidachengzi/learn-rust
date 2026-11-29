// 第 13 天：字符串切片
// 阅读 lessons/day13.md 后完成 todo!。不要修改已有验收测试。
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

fn main() {
    println!("第 13 天：字符串切片。请完成函数，并运行 cargo test --bin day13");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(first_word("hello rust"), "hello");
        assert_eq!(first_word("你好 世界"), "你好");
        assert_eq!(first_word("  "), "");
    }
}
