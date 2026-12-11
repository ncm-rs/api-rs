# 常用任务；与 CI 的检查命令保持一致。
#
#   just           列出任务
#   just check     提交前完整检查
#   just site      构建 rustdoc 与站点（target/site）
#   just serve     本地预览 http://127.0.0.1:8000/

default:
    @just --list

# 重新生成 Rust 与 OpenAPI
gen:
    cargo run --locked -p ncm-gen

# 检查生成物是否过期
gen-check:
    cargo run --locked -p ncm-gen -- --check

# 格式化
fmt:
    cargo fmt --all

# 检查格式
fmt-check:
    cargo fmt --all --check

# workspace clippy
clippy:
    cargo clippy --locked --workspace --all-targets -- -D warnings

# workspace 测试
test:
    cargo test --locked --workspace

# 提交前完整检查：生成物、格式、clippy、测试
check: gen-check fmt-check clippy test

# 构建 rustdoc
doc:
    cargo doc --locked --no-deps --all-features -p ncm-api -p ncm-core -p ncm-flows -p ncm-crypto -p ncm-transport-reqwest

# 构建站点；base 默认 "/"，项目页用 `just site /api-rs/`
site base="/": doc
    cargo run --locked -p ncm-gen -- site --out target/site --rustdoc-dir target/doc --base {{base}}

# GitHub Pages 形态
site-pages: (site "/api-rs/")

# 本地预览（强制 base "/"）
serve port="8000": (site "/")
    python3 -m http.server {{port}} --directory target/site
