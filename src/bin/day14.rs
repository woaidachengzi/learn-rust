// 第 14 天：借用复习
// 阅读 lessons/day14.md 后完成 todo!。不要修改已有验收测试。
fn longest_title(titles: &[String]) -> Option<&str> {
    let mut longest = "";
    for title in titles {
        if title.len() > longest.len() {
            longest = title;
        }
    }
    if longest.is_empty() {
        None
    } else {
        Some(longest)
    }
}

fn main() {
    println!("第 14 天：借用复习。请完成函数，并运行 cargo test --bin day14");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        let v = vec!["a".into(), "rust".into(), "java".into()];
        assert_eq!(longest_title(&v), Some("rust"));
        assert_eq!(longest_title(&[]), None);
    }
}
