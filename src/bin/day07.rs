// 第 7 天：第一周复习
// 阅读 lessons/day07.md 后完成 todo!。不要修改已有验收测试。
fn double_input(text: &str) -> Result<i32, std::num::ParseIntError> {
    let number: i32 = text.parse()?;
    Ok(number * 2)
}

fn main() {
    println!("第 7 天：第一周复习。请完成函数，并运行 cargo test --bin day07");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(double_input("12").unwrap(), 24);
        assert!(double_input("abc").is_err());
    }
}
