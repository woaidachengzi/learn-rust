// 第 33 天：闭包
// 阅读 lessons/day33.md 后完成 todo!。不要修改已有验收测试。
fn above(values: &[i32], threshold: i32) -> Vec<i32> {
    todo!()
}

fn main() {
    println!("第 33 天：闭包。请完成函数，并运行 cargo test --bin day33");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(above(&[1, 3, 5], 3), vec![5]);
        assert!(above(&[], 3).is_empty());
    }
}
