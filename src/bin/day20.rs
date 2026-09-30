// 第 20 天：Vec 与 HashMap
// 阅读 lessons/day20.md 后完成 todo!。不要修改已有验收测试。
use std::collections::HashMap;
fn frequencies(words: &[&str]) -> HashMap<String, usize> {
    todo!()
}

fn main() {
    println!("第 20 天：Vec 与 HashMap。请完成函数，并运行 cargo test --bin day20");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        let m = frequencies(&["rust", "java", "rust"]);
        assert_eq!(m.get("rust"), Some(&2));
        assert_eq!(m.get("java"), Some(&1));
        assert!(frequencies(&[]).is_empty());
    }
}
