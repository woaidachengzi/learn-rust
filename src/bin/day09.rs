// 第 9 天：move
// 阅读 lessons/day09.md 后完成 todo!。不要修改已有验收测试。
fn move_message() -> String {
    let message = String::from("moved");
    message
}

fn main() {
    println!("第 9 天：move。请完成函数，并运行 cargo test --bin day09");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(move_message(), "moved");
    }
}
