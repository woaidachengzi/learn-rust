// 第 22 天：Result
// 阅读 lessons/day22.md 后完成 todo!。不要修改已有验收测试。
fn parse_number(text: &str) -> Result<u32, String> {
    todo!()
}

fn main() {
    println!("第 22 天：Result。请完成函数，并运行 cargo test --bin day22");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(parse_number("42"), Ok(42));
        assert_eq!(parse_number("-1"), Err("invalid number".into()));
    }
}
