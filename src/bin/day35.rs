// 第 35 天：第五周复习
// 阅读 lessons/day35.md 后完成 todo!。不要修改已有验收测试。
struct Task {
    title: String,
    done: bool,
}
fn next_task(tasks: &[Task]) -> Option<&str> {
    todo!()
}

fn main() {
    println!("第 35 天：第五周复习。请完成函数，并运行 cargo test --bin day35");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        let tasks = vec![
            Task {
                title: "a".into(),
                done: true,
            },
            Task {
                title: "b".into(),
                done: false,
            },
        ];
        assert_eq!(next_task(&tasks), Some("b"));
        assert_eq!(next_task(&[]), None);
    }
}
