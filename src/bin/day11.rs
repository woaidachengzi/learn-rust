// 第 11 天：不可变借用
// 阅读 lessons/day11.md 后完成 todo!。不要修改已有验收测试。
fn byte_length(text: &str) -> usize {
    text.len()
}

fn main() {
    println!("第 11 天：不可变借用。请完成函数，并运行 cargo test --bin day11");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        let s = String::from("你好");
        assert_eq!(byte_length(&s), 6);
        assert_eq!(s, "你好");
    }
}
