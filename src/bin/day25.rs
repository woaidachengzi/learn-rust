// 第 25 天：模块与可见性
// 阅读 lessons/day25.md 后完成 todo!。不要修改已有验收测试。
mod math {
    pub fn square(n: i32) -> i32 {
        todo!()
    }
}

fn main() {
    println!("第 25 天：模块与可见性。请完成函数，并运行 cargo test --bin day25");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(math::square(4), 16);
        assert_eq!(math::square(-3), 9);
    }
}
