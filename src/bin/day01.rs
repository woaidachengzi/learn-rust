// 第 1 天：Hello 与 Cargo
// 阅读 lessons/day01.md 后完成 todo!。不要修改已有验收测试。
fn greeting() -> String {
    "Hello, Rust!".to_string()
}

fn main() {
    println!("第 1 天：Hello 与 Cargo。请完成函数，并运行 cargo test --bin day01");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(greeting(), "Hello, Rust!");
    }
}
