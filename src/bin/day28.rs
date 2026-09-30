// 第 28 天：错误处理复习
// 阅读 lessons/day28.md 后完成 todo!。不要修改已有验收测试。
fn parse_list(text: &str) -> Result<Vec<i32>, std::num::ParseIntError> {
    todo!()
}

fn main() {
    println!("第 28 天：错误处理复习。请完成函数，并运行 cargo test --bin day28");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(parse_list("1, 2,-3").unwrap(), vec![1, 2, -3]);
        assert!(parse_list("1,x").is_err());
        assert!(parse_list("").unwrap().is_empty());
    }
}
