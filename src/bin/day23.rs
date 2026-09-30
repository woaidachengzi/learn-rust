// 第 23 天：问号传播错误
// 阅读 lessons/day23.md 后完成 todo!。不要修改已有验收测试。
fn parse_sum(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
    todo!()
}

fn main() {
    println!("第 23 天：问号传播错误。请完成函数，并运行 cargo test --bin day23");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(parse_sum("3", "4").unwrap(), 7);
        assert!(parse_sum("x", "4").is_err());
        assert!(parse_sum("3", "x").is_err());
    }
}
