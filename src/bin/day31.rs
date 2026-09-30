// 第 31 天：trait bound
// 阅读 lessons/day31.md 后完成 todo!。不要修改已有验收测试。
fn display_value<T: std::fmt::Display>(value: T) -> String {
    todo!()
}

fn main() {
    println!("第 31 天：trait bound。请完成函数，并运行 cargo test --bin day31");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(display_value(42), "42");
        assert_eq!(display_value("rust"), "rust");
    }
}
