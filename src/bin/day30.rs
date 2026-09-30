// 第 30 天：trait
// 阅读 lessons/day30.md 后完成 todo!。不要修改已有验收测试。
trait Summary {
    fn summary(&self) -> String;
}
struct Task {
    title: String,
}
impl Summary for Task {
    fn summary(&self) -> String {
        todo!()
    }
}

fn main() {
    println!("第 30 天：trait。请完成函数，并运行 cargo test --bin day30");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(
            Task {
                title: "read".into()
            }
            .summary(),
            "Task: read"
        );
    }
}
