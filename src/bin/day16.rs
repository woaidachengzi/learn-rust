// 第 16 天：impl 方法
// 阅读 lessons/day16.md 后完成 todo!。不要修改已有验收测试。
struct Task {
    done: bool,
}
impl Task {
    fn finish(&mut self) {
        self.done = true;
    }
}

fn main() {
    println!("第 16 天：impl 方法。请完成函数，并运行 cargo test --bin day16");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        let mut t = Task { done: false };
        t.finish();
        assert!(t.done);
        t.finish();
        assert!(t.done);
    }
}
