# Larger Models Introduction Plan

## Currently Available Models

### Small Models (Disabled)

- ❌ 0.5B (469MB) - Disabled, poor reasoning capability

### Medium Models (Installed)

- **1.5B** - Good reasoning, fast load (~0.6s), recommended for daily use
- **3B** - Strong reasoning, recommended for complex tasks
- **Stable 3B** - Strong code generation, recommended for programming tasks

## Larger Models to Introduce

### Qwen2.5 Coder Series (Recommended)

#### 7B Model

- Strong reasoning capability
- Suitable for complex programming tasks
- Load time ~1-2s
- Recommended for production environment

#### 14B Model

- Very strong reasoning capability
- Suitable for complex business logic
- Load time ~2-3s
- Requires more GPU memory

#### 32B Model (Flagship)

- Top-tier reasoning capability
- Suitable for enterprise applications
- Load time ~3-5s
- Requires large GPU memory

### CodeLlama Series

- Strong code generation capability
- Suitable for large projects

### DeepSeek Coder Series

- New generation code model
- Strong reasoning capability

## Recommended Configuration

### 1. Development Environment (Recommended)

- **1.5B** or **3B** - Daily development
- High cost-performance, fast speed

### 2. Production Environment

- **7B** - Standard configuration
- Balanced performance and resources

### 3. Enterprise Applications

- **14B** or **32B** - High performance
- Suitable for complex business logic

## GPU Memory Requirements

| Model Size | Minimum GPU Memory | Recommended GPU Memory |
|------------|-------------------|------------------------|
| 0.5B | 2GB | 4GB |
| 1.5B | 3GB | 6GB |
| 3B | 4GB | 8GB |
| 7B | 8GB | 12GB |
| 14B | 16GB | 24GB |
| 32B | 32GB | 48GB |

## Current GPU

- Supported: 1.5B, 3B models
- Possibly: 7B model (requires optimization)
- Not supported: 14B, 32B models

## Download Commands

### 7B Model

```bash
# Need to update download module first to support 7B model
cmx models download qwen2.5-coder-7b-instruct-q4_k_m.gguf
```

## Recommendations

Based on your GPU (GTX 1060 6GB), I recommend:

1. **Current use of 1.5B** - Already good enough
2. **If you need stronger capability** - Switch to 3B
3. **If you need larger models** - Upgrade GPU or use cloud services

## Next Steps

Please let me know:
1. How large a model do you need? (7B, 14B, 32B)
2. Can your GPU be upgraded?
3. Do you consider using cloud services to run larger models?