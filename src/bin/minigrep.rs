//! 第 36～42 天共用的项目。按天完成，不要一次填完。
use std::{error::Error, fs};

#[derive(Debug, PartialEq)]
struct Config {
    query: String,
    file_path: String,
}
impl Config {
    // 第 36 天：args 包括程序名，要求恰好 3 项。
    fn parse(args: &[String]) -> Result<Self, String> {
        todo!("校验参数并构造 Config")
    }
}

// 第 37 天：输出引用来自 contents，query 不需要相同生命周期。
fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    todo!("按行搜索")
}

// 第 38 天：返回拥有所有权的结果，因为局部文件内容将被释放。
fn run(config: &Config) -> Result<Vec<String>, Box<dyn Error>> {
    todo!("读取文件并搜索；可使用 fs::read_to_string")
}

fn main() {
    // 第 39～40 天：连接参数解析、run 和输出，错误写 stderr 并退出 1。
    todo!("完成命令行入口")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn args_valid() {
        let args = vec!["minigrep".into(), "rust".into(), "sample.txt".into()];
        assert_eq!(
            Config::parse(&args).unwrap(),
            Config {
                query: "rust".into(),
                file_path: "sample.txt".into()
            }
        );
    }
    #[test]
    fn args_invalid() {
        assert!(Config::parse(&[]).is_err());
        assert!(Config::parse(&["app".into(), "q".into()]).is_err());
        assert!(Config::parse(&["app".into(), "q".into(), "f".into(), "extra".into()]).is_err());
    }
    #[test]
    fn search_matches() {
        assert_eq!(
            search("rust", "rust is fun\nJava\nI learn rust"),
            vec!["rust is fun", "I learn rust"]
        );
        assert!(search("RUST", "rust").is_empty());
        assert_eq!(search("学习", "学习 Rust\nhello"), vec!["学习 Rust"]);
    }
    #[test]
    fn search_empty_query() {
        assert_eq!(search("", "a\nb"), vec!["a", "b"]);
        assert!(search("x", "").is_empty());
    }
    #[test]
    fn file_reading() {
        let path =
            std::env::temp_dir().join(format!("learn-rust-minigrep-{}.txt", std::process::id()));
        fs::write(&path, "rust\njava\n").unwrap();
        let config = Config {
            query: "rust".into(),
            file_path: path.to_str().unwrap().into(),
        };
        let result = run(&config);
        fs::remove_file(&path).unwrap();
        assert_eq!(result.unwrap(), vec!["rust"]);
        assert!(run(&config).is_err());
    }
}
