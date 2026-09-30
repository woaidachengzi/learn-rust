# 第 38 天：文件读取与错误传播

预计 30 分钟：阅读 8 分钟、编码 17 分钟、记录 5 分钟。

[本地项目教程](/Users/jerry/temp/app/rust-course/src/basic-practice/intro.md)

## 今日任务

完成 run：读取 Config 中的文件，将匹配结果转换成 Vec<String>；通过 ? 传播 IO 错误。

在同一份 [项目代码](../src/bin/minigrep.rs) 上继续修改。

```sh
cargo test --bin minigrep file
```

前几天只运行对应测试；尚未完成的其他测试失败是预期的。第 39 天后再运行程序入口。

## 记录

- 已完成：
- 错误及解决方式：
- 为什么这里需要拥有数据或借用数据：
