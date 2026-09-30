// 第 19 天：Option
// 阅读 lessons/day19.md 后完成 todo!。不要修改已有验收测试。
fn first_negative(values: &[i32]) -> Option<i32> {
    todo!()
}

fn main() {
    println!("第 19 天：Option。请完成函数，并运行 cargo test --bin day19");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(first_negative(&[2, -3, -4]), Some(-3));
        assert_eq!(first_negative(&[1, 2]), None);
    }
}
