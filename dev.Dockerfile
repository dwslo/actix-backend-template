# 1. 使用官方 Rust 镜像作为基础
FROM rust:latest AS dev

# 2. 安装必要工具（cargo-watch 用于热重载）
RUN apt-get update && \
    apt-get install -y pkg-config libssl-dev && \
    cargo install cargo-watch

# 3. 创建并设置工作目录
WORKDIR /app

# 4. 将 Cargo.toml 和 Cargo.lock 拷贝，提前构建依赖缓存
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build

# 5. 拷贝项目源码
COPY . .

# 6. 设置容器启动命令，自动监测文件变更并重新编译运行
CMD ["cargo", "watch", "-x", "run"]

