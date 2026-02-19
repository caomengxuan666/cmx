# CMX - Command Model Expert

[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org)
[![C++](https://img.shields.io/badge/C++-17-blue.svg)](https://isocpp.org)

**CMX** is a command-line tool that uses AI to generate shell commands from natural language queries. It translates your natural language descriptions into accurate, safe, and ready-to-execute commands.

## 🚀 Features

- **Natural Language to Commands**: Simply describe what you want to do in plain English or Chinese
- **AI-Powered**: Built on Qwen2.5 Coder LLM for accurate command generation
- **GPU Acceleration**: Optional CUDA support for faster inference
- **Safety First**: Built-in safety checks to detect and warn about dangerous commands
- **Multiple Modes**: Single query, interactive talk mode, and multiple suggestions
- **Session Management**: Save and restore command generation sessions
- **TCP Server**: Run as a server for remote command generation
- **HTTP API**: RESTful API for integration with other tools
- **MCP Protocol**: Model Context Protocol support for AI tool integration
- **I18n Support**: English and Chinese language support

## 📦 Installation

### Prerequisites

- Rust 1.70+
- CMake 3.26+
- CUDA 12.6+ (optional, for GPU acceleration)
- Linux/macOS/Windows

### Quick Install

1. **Clone the repository**
   ```bash
   git clone https://github.com/caomengxuan666/cmx.git
   cd cmx
   ```

2. **Install CUDA (optional, for GPU acceleration)**
   ```bash
   # Ubuntu 24.04
   ./install_cuda.sh
   source ~/.bashrc  # or ~/.zshrc
   ```

3. **Build and install**
   ```bash
   cargo build --release
   ./install.sh
   ```

4. **Verify installation**
   ```bash
   cmx --version
   cmx "list files"
   ```

## 🎯 Usage

### Basic Usage

Generate a single command:
```bash
cmx "list all files in the current directory"
```

Interactive selection mode:
```bash
cmx --choose "find the largest file"
```

### Talk Mode

Enter interactive conversation mode:
```bash
cmx talk
```

### Server Mode

Run as a TCP server (model stays in memory):
```bash
cmx server
```

Connect to a remote server:
```bash
cmx --connect 192.168.1.100:9888 "list files"
```

### HTTP API

Start HTTP API server:
```bash
cmx serve
```

Query the API:
```bash
curl -X POST http://127.0.0.1:9888/api/generate \
  -H "Content-Type: application/json" \
  -d '{"query": "list files"}'
```

### Language Support

Switch language:
```bash
cmx --language en "list files"
cmx --language en "list files"
```

## 📚 Documentation

- [Installation Guide](docs/INSTALL_GUIDE.md)
- [GPU Acceleration Setup](docs/GPU_SETUP.md)
- [Model Switching Guide](docs/MODEL_SWITCHING.md)
- [Prompt Customization](docs/PROMPT_CUSTOMIZATION.md)
- [Talk Mode Improvements](docs/TALK_MODE_IMPROVEMENTS.md)

## 🏗️ Architecture

CMX consists of three main components:

- **C++ Core**: LLM inference engine wrapping llama.cpp
- **Rust Core**: Configuration, session management, and utilities
- **Rust CLI**: Command-line interface and HTTP API
- **Rust MCP**: Model Context Protocol server

```
cmx/
├── cpp/                   # C++ inference engine
├── crates/
│   ├── core/            # Rust core library
│   ├── cli/             # Command-line interface
│   ├── http/            # HTTP API server
│   └── mcp/             # MCP protocol server
└── docs/                # Documentation
```

## 🤝 Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## 📄 License

This project is licensed under the Apache License 2.0 - see the [LICENSE](LICENSE) file for details.

## 👥 Authors

- [@caomengxuan666](https://github.com/caomengxuan666)

## 🙏 Acknowledgments

- [llama.cpp](https://github.com/ggerganov/llama.cpp) - C++ LLM inference library
- [Qwen2.5 Coder](https://huggingface.co/Qwen/Qwen2.5-Coder) - Base LLM model
- All contributors and users who provide feedback