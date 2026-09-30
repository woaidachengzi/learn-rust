// 第 29 天：泛型
// 阅读 lessons/day29.md 后完成 todo!。不要修改已有验收测试。
struct Wrapper<T> {
    value: T,
}
impl<T> Wrapper<T> {
    fn new(value: T) -> Self {
        todo!()
    }
}

fn main() {
    println!("第 29 天：泛型。请完成函数，并运行 cargo test --bin day29");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(Wrapper::new(7).value, 7);
        assert_eq!(Wrapper::new("hi").value, "hi");
    }
}
