// 第 17 天：枚举
// 阅读 lessons/day17.md 后完成 todo!。不要修改已有验收测试。
enum Status {
    Todo,
    Doing,
    Done,
}
fn status_text(s: Status) -> &'static str {
    todo!()
}

fn main() {
    println!("第 17 天：枚举。请完成函数，并运行 cargo test --bin day17");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(status_text(Status::Todo), "待办");
        assert_eq!(status_text(Status::Doing), "进行中");
        assert_eq!(status_text(Status::Done), "完成");
    }
}
