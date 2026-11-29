// 第 15 天：结构体
// 阅读 lessons/day15.md 后完成 todo!。不要修改已有验收测试。
#[derive(Debug, PartialEq)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}
fn new_task(id: u32, title: &str) -> Task {
    Task {
        id,
        title: title.to_string(),
        done: false,
    }
}

fn main() {
    println!("第 15 天：结构体。请完成函数，并运行 cargo test --bin day15");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        let t = new_task(7, "learn");
        assert_eq!(t.id, 7);
        assert_eq!(t.title, "learn");
        assert!(!t.done);
    }
}
