# CMX - Command Model Expert

[English](README.md) | 简体中文

## 项目概述

CMX (Command Model Expert) 是一个轻量、本地部署、跨平台的终端命令生成专用工具。

### 核心目标

输入自然语言，输出精准、安全的终端命令，并支持多种集成方式（CLI、HTTP API、MCP）。

### 主要特点

- ✅ **完全本地运行**：无网络依赖，模型内置
- 🌐 **跨平台支持**：自动适配 Windows/Linux/macOS/ARM
- 💬 **多模式交互**：支持单次查询、多轮对话、持久会话
- 🔌 **丰富集成方式**：提供 HTTP API 供其他工具调用，支持 MCP 协议接入 AI 生态
- 🏢 **团队自托管**：可作为团队内部服务部署

---

## 核心功能

### 1. CLI 模式

#### 单次模式
```bash
cmx "列出所有隐藏文件"
```
输出：生成对应的终端命令

#### 对话模式
```bash
cmx --talk
```
进入临时对话，保持上下文

#### 会话模式
```bash
cmx --chat project
```
命名会话，历史保存在 `~/.cmx/sessions/`

### 2. HTTP API 服务

#### 本地服务
```bash
cmx serve --port 8080
```
提供 REST API，供本机工具调用

#### 远程服务
```bash
cmx serve --host 0.0.0.0 --port 8080
```
可自托管，支持认证、限流

### 3. MCP 服务

#### stdio 模式
```bash
cmx mcp stdio
```
供 Claude Desktop 等桌面 AI 集成

#### HTTP 模式
```bash
cmx mcp http --port 8080
```
远程 MCP 服务

### 4. 辅助功能

- **命令执行**：`--exec` 直接执行生成的命令，并提示风险确认；`--dry-run` 模拟执行
- **多建议**：`--choose` 或 `--num-suggestions N` 生成多条命令供选择
- **解释模式**：`--explain` 输出命令 + 逐段解释
- **教学模式**：`--teach` 输出命令 + 用法示例
- **配置系统**：`~/.cmx/config.toml` 管理模型路径、默认 shell、HTTP 认证等
- **模型自动下载**：首次运行自动下载默认模型（FunctionGemma-270M）

---

## 技术架构

### 整体分层

```
cmx/
├── cpp/                   # C++ 核心库（仅推理）
│   ├── include/cmd_gen.h  # 纯 C 接口
│   ├── src/model.cpp      # 封装 llama.cpp，加载模型，推理
│   └── CMakeLists.txt
├── crates/                # Rust 工作区
│   ├── core/              # 封装 C++ 核心 + 下载/执行/安全
│   ├── cli/               # CLI 前端
│   ├── http/              # HTTP API 服务
│   └── mcp/               # MCP 服务
├── Cargo.toml             # 工作区定义
└── build.rs               # 编译 C++ 静态库并生成 bindings
```

### 核心模块职责

#### C++ 核心 (cpp/)
只做两件事：
- `cmd_model_load(path)`：加载 GGUF 模型
- `cmd_generate_json(model, query)`：执行推理，返回 JSON 字符串（包含 response, command, risk_level 等）

**不涉及网络、文件操作、命令执行。**

#### Rust core 库
- 提供安全的 `Model` 类型包装 C++ 指针
- 模型下载：reqwest + indicatif 进度条，支持断点续传
- 命令执行：std::process 跨平台调用 Shell，返回输出
- 安全规则：正则匹配极危险命令（如 rm -rf /）
- 配置管理：读取 `~/.cmx/config.toml`

#### Rust cli 前端
- 解析命令行参数（clap）
- 实现单次、对话、会话模式
- 调用 `core::Model::generate` 获取 JSON，提取 command 显示或执行
- 对话模式维护内存历史；会话模式读写磁盘文件

#### Rust http 服务
- 基于 axum 提供 REST API
- 端点：`POST /api/generate`（接收 `{query, shell, num_suggestions}`，返回 JSON 数组）
- 支持可选的认证中间件（API Key）、限流、日志
- 启动命令：`cmx serve [--host] [--port] [--auth-token]`

#### Rust mcp 服务
- 使用 rmcp 库实现 MCP 协议
- 注册工具 `generate_command`，内部调用 `core::Model::generate`
- 支持 stdio 和 HTTP+SSE 传输
- 启动命令：`cmx mcp stdio` 或 `cmx mcp http --port 8080`

### 构建与依赖

#### C++ 部分
- 依赖：llama.cpp（作为子模块或 FetchContent）
- 编译为静态库 `libcmd_gen_core.a`（或 `.lib`）
- CMake 配置：只编译核心，不编译示例，静态链接
- **工具链**：使用 LLVM/Clang 编译（clang, clang++）

#### Rust 部分
- 依赖：bindgen（生成 FFI）、cmake（编译 C++）、libc
- 其他依赖：clap, serde, toml, reqwest, indicatif, axum, tokio, rmcp 等
- 构建脚本 `build.rs` 负责编译 C++ 并链接

---

## 实现路线图

### Phase 0：基础框架 ✅
- [x] 创建 GitHub 仓库 cmx，初始化 Rust 工作区
- [x] 设置 cpp/ 目录，编写简单的 C++ 核心（mock 实现，返回固定命令）
- [x] 配置 build.rs 编译 C++ 静态库并生成 bindings
- [x] 在 rust/core 中实现 Model 结构体，调用 mock 函数
- [x] 在 rust/cli 中实现单次模式，能输出 mock 命令

### Phase 1：核心功能 ✅
- [x] 集成 llama.cpp，实现真实推理（加载模型，生成 JSON）
- [x] 添加模型下载功能（rust/core/download.rs），支持自动下载默认模型
- [x] 实现约束解码（GBNF 语法），强制输出 JSON 格式
- [x] 在 rust/cli 中增加 `--talk` 对话模式（内存历史）
- [x] 增加 `--chat` 会话模式（读写 `~/.cmx/sessions/`）
- [x] 添加命令执行功能（`--exec`、`--dry-run`）和危险命令硬规则
- [x] 自定义提示词系统（`~/.cmx/prompt.txt`）
- [x] GPU 检测和自动加速
- [x] TCP 服务器模式（模型常驻内存）

### Phase 2：扩展功能 ✅
- [x] 实现 HTTP API 服务（rust/http），支持本地调用
- [x] 实现 MCP stdio 服务（rust/mcp），支持 Claude Desktop 等工具
- [x] 实现 MCP HTTP 服务（基础框架）
- [x] 增加配置系统（`~/.cmx/config.toml`），支持模型路径、默认 shell、HTTP 认证等
- [x] 实现多建议生成（`--num-suggestions`）和交互式选择（使用 dialoguer）
- [x] 增加 `--explain` 和 `--teach` 模式
- [x] 彩色输出和改进的错误处理

### Phase 3：优化与分发
- [ ] 完善错误处理、日志（tracing 或 log）
- [ ] 编写安装脚本（install.sh / install.ps1），支持一键下载安装
- [ ] 配置 GitHub Actions 自动构建跨平台二进制
- [ ] 编写详细文档（README、配置说明、示例）

---

## 快速开始

### 安装

#### 方法 1: 快速测试（推荐用于开发）

```bash
# 1. 编译项目
cargo build --release

# 2. 使用快速测试脚本（自动设置库路径）
./run.sh --help

# 3. 测试命令
./run.sh "列出当前目录"
```

#### 方法 2: 安装到系统（推荐用于生产）

```bash
# 运行安装脚本
./install.sh

# 重新加载 shell 配置
source ~/.bashrc  # 或 source ~/.zshrc

# 验证安装
cmx --version
```

详细安装说明请查看 [SETUP.md](SETUP.md)。

### 基本使用

#### 从源码编译
```bash
# 克隆仓库
git clone https://github.com/caomengxuan666/cmx.git
cd cmx

# 编译（需要 Rust 和 CMake）
cargo build --release

# 安装到系统
cargo install --path .
```

#### 一键安装（脚本方式）
```bash
# Linux/macOS
curl -fsSL https://raw.githubusercontent.com/caomengxuan666/cmx/main/install.sh | sh

# Windows (PowerShell)
irm https://raw.githubusercontent.com/caomengxuan666/cmx/main/install.ps1 | iex
```

### 基本使用

#### 单次生成
```bash
cmx "查看磁盘空间"
```

#### 对话模式
```bash
cmx --talk
> 列出所有隐藏文件
> 不对，只要 .md 文件
> 执行
```

#### 会话模式
```bash
cmx --chat project
> 打包前端
> 退出

# 下次继续
cmx --chat project
```

#### 解释模式
```bash
cmx --explain "查看磁盘空间"
```
输出命令 + 详细解释 + 风险等级

#### 教学模式
```bash
cmx --teach "查找大于10MB的文件"
```
输出命令 + 用法示例 + 帮助信息

## 模式详解

### 1. 单次模式（默认）
```bash
cmx "列出文件"
```
- **用途**：一次性生成一个命令
- **特点**：不保存历史，每次查询独立
- **输出**：JSON 格式的命令结果
- **适用场景**：快速查询单个命令

### 2. 对话模式
```bash
cmx talk
```
- **用途**：临时对话，多轮交互
- **特点**：
  - 保持内存中的对话历史
  - 可以连续提问，上下文相关
  - 输入 `exit` 或 `quit` 退出
- **存储**：历史保存在内存中，关闭后丢失
- **适用场景**：临时多轮对话

### 3. 会话模式
```bash
cmx chat project
cmx chat work
```
- **用途**：持久化会话，长期保存
- **特点**：
  - 给会话命名（如 project、work）
  - 历史保存到磁盘 `~/.cmx/sessions/{name}.json`
  - 下次可以继续之前的会话
- **存储**：持久化到磁盘，可随时恢复
- **适用场景**：长期项目对话

### 4. 解释模式
```bash
cmx --explain "查看磁盘空间"
```
- **用途**：学习命令，了解作用
- **输出**：命令 + 详细解释 + 风险等级
- **适用场景**：学习新命令

### 5. 教学模式
```bash
cmx --teach "查找文件"
```
- **用途**：学习命令用法
- **输出**：命令 + 用法示例 + 帮助信息
- **适用场景**：学习命令用法

### 6. 交互式选择模式
```bash
cmx --choose "压缩文件"
cmx --choose --num-suggestions 5 "列出文件"
```
- **用途**：从多个建议中选择
- **特点**：
  - 生成多个命令建议（默认 3 个）
  - 用户交互式选择
  - 可以选择执行
- **参数**：`--num-suggestions` 控制建议数量
- **适用场景**：多方案对比

### 7. 命令执行模式
```bash
cmx exec "删除临时文件"
```
- **用途**：直接执行生成的命令
- **特点**：
  - 自动执行命令
  - 有安全检查，会提示危险命令
  - 适合信任的命令
- **适用场景**：快速执行命令

### 8. 模拟执行模式
```bash
cmx dry-run "删除文件"
```
- **用途**：预览命令但不执行
- **特点**：
  - 显示会执行的命令
  - 不会真正执行
  - 用于检查和确认
- **适用场景**：预览检查

### 9. TCP 服务器模式
```bash
# 启动服务器
cmx server --port 8888

# 客户端连接
cmx --server --port 8888 "列出文件"
```
- **用途**：模型常驻内存，多次查询无需重新加载
- **特点**：
  - 模型加载一次，响应更快
  - 多个客户端可连接
  - 适合频繁使用场景
- **适用场景**：频繁查询，高性能需求

### 10. HTTP API 服务器
```bash
cmx serve --port 8080
```
- **用途**：提供 REST API 给其他程序调用
- **特点**：
  - HTTP 接口
  - 支持 POST `/api/generate`
  - 支持 GET `/health`
- **适用场景**：集成到其他应用

### 11. MCP 服务
```bash
# stdio 模式（推荐）
cmx mcp stdio

# HTTP 模式
cmx mcp http --port 3000
```
- **用途**：AI 工具集成（Claude Desktop 等）
- **特点**：
  - 标准 MCP 协议
  - 支持 Claude Desktop 集成
  - 提供 `generate_command` 工具
- **适用场景**：AI 工具集成

## 模式对比

| 模式 | 持久化 | 多轮交互 | 历史保存 | 适用场景 |
|------|--------|----------|----------|----------|
| 单次模式 | ❌ | ❌ | ❌ | 快速查询单个命令 |
| 对话模式 | ❌ | ✅ | 内存 | 临时多轮对话 |
| 会话模式 | ✅ | ✅ | 磁盘 | 长期项目对话 |
| 解释模式 | ❌ | ❌ | ❌ | 学习命令 |
| 教学模式 | ❌ | ❌ | ❌ | 学习用法 |
| 选择模式 | ❌ | ❌ | ❌ | 多方案对比 |
| 执行模式 | ❌ | ❌ | ❌ | 直接执行 |
| 模拟模式 | ❌ | ❌ | ❌ | 预览检查 |
| TCP 服务器 | ✅ | ✅ | 无 | 频繁查询，高性能 |
| HTTP 服务 | ✅ | ✅ | 无 | API 集成 |
| MCP 服务 | ✅ | ✅ | 无 | AI 工具集成 |

## 使用建议

- **日常快速查询**：单次模式 `cmx "命令"`
- **学习新命令**：`--explain` 或 `--teach`
- **复杂任务多轮对话**：会话模式 `cmx chat myproject`
- **不确定安全时**：`--dry-run` 先预览
- **需要对比多个方案**：`--choose` 模式
- **频繁使用**：TCP 服务器模式
- **开发集成**：HTTP API 模式

#### 交互式选择
```bash
cmx --choose --num-suggestions 3 "压缩文件夹"
```
生成3个建议，用户可选择执行

#### TCP 服务器模式
```bash
# 启动服务器（模型常驻内存）
cmx server --port 8888

# 客户端连接（无需重新加载模型）
cmx --server --port 8888 "列出文件"
```

#### HTTP 服务
```bash
# 启动服务
cmx serve --port 8080

# 调用 API
curl -X POST http://localhost:8080/api/generate \
  -H "Content-Type: application/json" \
  -d '{"query":"压缩文件夹","num_suggestions":2}'

# 健康检查
curl http://localhost:8080/health
```

#### MCP 服务（AI 工具集成）
```bash
# stdio 模式（推荐用于 Claude Desktop）
cmx mcp stdio

# HTTP 模式
cmx mcp http --port 3000
```

#### MCP 配置（Claude Desktop）
在 `claude_desktop_config.json` 中添加：
```json
{
  "mcpServers": {
    "cmx": {
      "command": "/path/to/cmx",
      "args": ["mcp", "stdio"]
    }
  }
}
```

#### 提示词管理
```bash
# 查看当前提示词
cmx prompt show

# 从文件设置提示词
cmx prompt set /path/to/prompt.txt

# 重置为默认提示词
cmx prompt reset
```

#### 模型管理
```bash
# 下载模型
cmx model download --preset qwen-0.5b

# 列出已下载的模型
cmx model list

# 设置当前模型
cmx model set qwen2.5-coder-0.5b-instruct-q4_k_m.gguf
```

---

## 配置说明

配置文件位置：`~/.cmx/config.toml`

```toml
# 默认模型路径（支持相对路径或绝对路径）
model_path = "~/.cmx/models/qwen2.5-coder-0.5b-instruct-q4_k_m.gguf"

# 默认 shell（自动检测可用）
default_shell = "bash"

# HTTP 服务配置
[http]
host = "127.0.0.1"
port = 8080
auth_token = "可选"

# 生成参数
[generation]
temperature = 0.1
max_tokens = 256
num_suggestions = 1
```

## 提示词自定义

CMX 支持自定义系统提示词，位于 `~/.cmx/prompt.txt`。

### 示例提示词

**简单版本（仅 system 部分）：**
```
你是一个中文AI助手。请用中文回答。
```

**完整版本（包含格式要求）：**
```
<|im_start|>system
你是一个中文AI助手。请用中文回答。
Return your answer as a JSON object with the following format:
{
  "response": "简短的解释",
  "command": "确切的终端命令",
  "shell": "bash|zsh|fish",
  "risk_level": "safe|low|medium|high|critical"
}
<|im_end|>
```

### 管理提示词

```bash
# 查看当前提示词
cmx prompt show

# 从文件设置提示词
cmx prompt set /path/to/prompt.txt

# 重置为默认提示词
cmx prompt reset
```

## 高级功能

### GPU 加速

CMX 会自动检测可用的 GPU 并启用加速。启动时会显示 GPU 信息：

```
🎮 GPU加速: CUDA (detected)
   模型层offload: 99
```

### 服务器模式

**TCP 服务器（模型常驻内存）：**
```bash
# 启动服务器
cmx server --port 8888

# 客户端连接（无需重新加载模型）
cmx --server --port 8888 "列出文件"
```

**HTTP API 服务器：**
```bash
# 启动服务
cmx serve --host 0.0.0.0 --port 8080

# API 端点
GET  /health           # 健康检查
POST /api/generate     # 生成命令
```

**HTTP API 示例：**
```bash
# 生成单个命令
curl -X POST http://localhost:8080/api/generate \
  -H "Content-Type: application/json" \
  -d '{"query":"列出文件","shell":"bash","num_suggestions":1}'

# 生成多个建议
curl -X POST http://localhost:8080/api/generate \
  -H "Content-Type: application/json" \
  -d '{"query":"压缩文件夹","num_suggestions":3}'
```

### MCP 集成

CMX 支持 Model Context Protocol (MCP)，可以与 Claude Desktop 等 AI 工具集成。

**stdio 模式（推荐）：**
```bash
cmx mcp stdio
```

**HTTP 模式：**
```bash
cmx mcp http --host 127.0.0.1 --port 3000
```

**Claude Desktop 配置：**
```json
{
  "mcpServers": {
    "cmx": {
      "command": "/usr/local/bin/cmx",
      "args": ["mcp", "stdio"]
    }
  }
}
```

### 安全功能

CMX 内置安全检查，会拦截危险命令：

```bash
cmx "删除根目录"
# ⚠️  危险命令检测！
# 风险级别: Critical
# 原因: 尝试删除系统根目录
# 此命令已被阻止执行。
```

### 会话管理

```bash
# 创建会话
cmx --chat myproject

# 列出所有会话
cmx list-sessions

# 删除会话
cmx delete-session myproject
```

---

## 开发指南

### 构建要求

- **Rust**：1.70+（建议使用 rustup 安装）
- **CMake**：3.15+
- **LLVM/Clang**：最新版本（用于 C++ 编译）
- **系统依赖**：
  - Linux: `build-essential`, `cmake`, `clang`
  - macOS: Xcode Command Line Tools
  - Windows: Visual Studio Build Tools 或 MinGW-w64

### 构建步骤

```bash
# 1. 克隆仓库
git clone https://github.com/caomengxuan666/cmx.git
cd cmx

# 2. 安装 Rust 工具链
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 3. 构建项目
cargo build --release

# 4. 运行测试
cargo test

# 5. 运行示例
cargo run -p cmx-cli -- "列出所有隐藏文件"
```

### 项目结构说明

```
cmx/
├── cpp/                   # C++ 核心推理库
│   ├── include/           # C 头文件
│   │   └── cmd_gen.h      # FFI 接口定义
│   └── src/               # C++ 源码
│       └── model.cpp      # llama.cpp 封装 + 推理逻辑
├── crates/                # Rust crates
│   ├── core/              # 核心功能库
│   │   ├── src/
│   │   │   ├── lib.rs     # 模块导出
│   │   │   ├── ffi.rs     # C++ FFI 绑定
│   │   │   ├── download.rs # 模型下载
│   │   │   ├── safety.rs  # 安全检查
│   │   │   ├── session.rs # 会话管理
│   │   │   ├── server.rs  # TCP 服务器
│   │   │   ├── gpu.rs     # GPU 检测
│   │   │   └── config.rs  # 配置管理
│   ├── cli/               # 命令行工具
│   │   └── src/
│   │       └── main.rs    # CLI 实现
│   ├── http/              # HTTP API 服务
│   │   └── src/
│   │       ├── lib.rs     # 模块导出
│   │       ├── server.rs  # HTTP 服务器
│   │       └── handlers.rs # API 处理器
│   └── mcp/               # MCP 协议支持
│       └── src/
│           ├── lib.rs     # 模块导出
│           ├── tools.rs   # MCP 工具定义
│           └── server.rs  # MCP 服务器
├── examples/              # 示例代码
├── target/                # 编译输出目录
├── Cargo.toml             # 工作区配置
└── build.rs               # 构建脚本
```

---

## 功能总览

### 已实现功能 ✅

#### 核心功能
- ✅ 自然语言到命令转换
- ✅ llama.cpp 集成（本地推理）
- ✅ 模型自动下载
- ✅ GPU 加速（自动检测）
- ✅ JSON 格式输出
- ✅ 危险命令检测

#### CLI 模式
- ✅ 单次查询
- ✅ 对话模式（`--talk`）
- ✅ 会话模式（`--chat`）
- ✅ 命令执行（`--exec`）
- ✅ 模拟执行（`--dry-run`）
- ✅ 解释模式（`--explain`）
- ✅ 教学模式（`--teach`）
- ✅ 交互式选择（`--choose`）

#### 服务模式
- ✅ TCP 服务器（`cmx server`）- 模型常驻内存
- ✅ HTTP API 服务器（`cmx serve`）- REST API
- ✅ MCP stdio 服务器（`cmx mcp stdio`）- AI 工具集成
- ✅ MCP HTTP 服务器（`cmx mcp http`）

#### 其他功能
- ✅ 模型管理（下载、列表、设置）
- ✅ 提示词管理（显示、设置、重置）
- ✅ 会话管理（创建、列表、删除）
- ✅ 配置管理（`~/.cmx/config.toml`）
- ✅ 多建议生成
- ✅ 彩色输出
- ✅ 错误处理改进

### 技术栈

- **C++**: llama.cpp（推理引擎）
- **Rust**: CLI、HTTP API、MCP
- **HTTP**: axum（Web 框架）
- **MCP**: JSON-RPC 2.0
- **配置**: TOML
- **构建**: CMake + Cargo

---

## 注意事项

1. **C++ 核心保持极简**：不引入任何网络或文件操作，所有 IO 在 Rust 层完成
2. **模型文件下载**：默认从 Hugging Face 或镜像站下载，需考虑国内用户（提供镜像选项）
3. **危险命令硬规则**：只拦截毁灭性操作（如 rm -rf /），其他风险由模型判断（返回 risk_level）
4. **多建议生成**：简单循环调用核心即可，无需修改 C++ 层
5. **MCP 实现**：使用 rmcp 库，注意其依赖和 tokio 运行时
6. **跨平台测试**：Windows 需注意路径、Shell 差异；macOS 可选支持

---

## 贡献指南

欢迎贡献！请遵循以下步骤：

1. Fork 本仓库
2. 创建特性分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启 Pull Request

---

## 许可证

本项目采用 MIT 许可证 - 详见 [LICENSE](LICENSE) 文件

---

## 致谢

- [llama.cpp](https://github.com/ggerganov/llama.cpp) - 底层推理引擎
- [rmcp](https://github.com/modelcontextprotocol/rust-sdk) - Rust MCP SDK
- 所有贡献者和支持者

---

## 联系方式

- 问题反馈：[GitHub Issues](https://github.com/caomengxuan666/cmx/issues)
- 功能建议：[GitHub Discussions](https://github.com/caomengxuan666/cmx/discussions)

---

**CMX - 让终端命令生成更简单、更安全！**
### 快速提示

**开发环境 - 添加别名：**
```bash
echo "alias cmx='$(pwd)/run.sh'" >> ~/.bashrc
source ~/.bashrc
```

然后就可以直接使用 `cmx` 命令了！

### GPU 加速配置

CMX 支持使用 GPU 加速推理，性能可提升 3-5 倍。

**当前状态：**
- 运行 `cmx` 会自动检测 GPU 硬件
- 如果显示"编译时未启用CUDA支持"，说明需要重新编译

**启用 GPU：**
详见 [GPU_SETUP.md](GPU_SETUP.md) - 包含完整的安装和配置指南

**验证 GPU 是否启用：**
```bash
timeout 5 ./run.sh "测试" 2>&1 | head -20
```
如果看到 `layer X assigned to device CUDA` 说明 GPU 已启用。

