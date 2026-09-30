// 第 18 天：带数据的枚举
// 阅读 lessons/day18.md 后完成 todo!。不要修改已有验收测试。
enum Command {
    Add(String),
    List,
}
fn describe(command: Command) -> String {
    todo!()
}

fn main() {
    println!("第 18 天：带数据的枚举。请完成函数，并运行 cargo test --bin day18");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(describe(Command::Add("read".into())), "read");
        assert_eq!(describe(Command::List), "list");
    }
}
