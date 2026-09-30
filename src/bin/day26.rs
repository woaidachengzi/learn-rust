// 第 26 天：单元测试
// 阅读 lessons/day26.md 后完成 todo!。不要修改已有验收测试。
fn is_leap(year: u32) -> bool {
    todo!()
}

fn main() {
    println!("第 26 天：单元测试。请完成函数，并运行 cargo test --bin day26");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert!(is_leap(2024));
        assert!(!is_leap(2023));
        assert!(!is_leap(1900));
        assert!(is_leap(2000));
    }
}
