// 第 8 天：作用域与所有权
// 阅读 lessons/day08.md 后完成 todo!。不要修改已有验收测试。
fn owned_message() -> String {
    let message = String::from("owned");
    message
}

fn main() {
    println!("第 8 天：作用域与所有权。请完成函数，并运行 cargo test --bin day08");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(owned_message(), "owned");
    }
}
