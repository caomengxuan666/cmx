#include "cmd_gen.h"
#include "llama.h"
#include <fstream>
#include <sstream>

#include <cstring>
#include <string>
#include <cstdlib>
#include <cstdio>
#include <vector>

// Custom log callback - completely disable all logs
static void log_callback_nothing(ggml_log_level level, const char * text, void * user_data) {
    // Do nothing, completely ignore all logs
}

// Define Model internal structure
struct ModelInternal {
    std::string custom_system_prompt;
    llama_model* model;
    llama_context* ctx;
    llama_sampler* sampler;
    const llama_vocab* vocab;
};

// Load model
extern "C" cmd_model_t* cmd_model_load(const char* model_path, const cmd_model_config_t* config) {
    // Set custom log callback at the very beginning to disable all logs
    llama_log_set(log_callback_nothing, nullptr);
    
    // Ensure environment variables are set
    setenv("LLAMA_LOG_LEVEL", "0", 1);  // 0 = completely disable
    setenv("GGML_CUDA_NO_CUDA_GRAPH", "1", 1);  // Disable CUDA Graph warnings
    setenv("GGML_LOG_LEVEL", "0", 1);  // Disable ggml logs
    
    auto* internal = new ModelInternal();

    // Initialize llama backend
    llama_backend_init();
    ggml_numa_init(GGML_NUMA_STRATEGY_DISABLED);

    // Load model
    llama_model_params model_params = llama_model_default_params();
    model_params.n_gpu_layers = config ? config->n_gpu_layers : 99;  // Read from config, default 99
    internal->model = llama_load_model_from_file(model_path, model_params);
    if (!internal->model) {
        delete internal;
        return nullptr;
    }

    // Create context
    llama_context_params ctx_params = llama_context_default_params();
    ctx_params.n_ctx = config ? config->n_ctx : 2048;  // Read from config, default 2048
    ctx_params.n_batch = config ? config->n_batch : 1024;  // Read from config, default 1024
    ctx_params.n_ubatch = config ? config->n_ubatch : 1024;  // Read from config, default 1024
    internal->ctx = llama_new_context_with_model(internal->model, ctx_params);
    if (!internal->ctx) {
        llama_free_model(internal->model);
        delete internal;
        return nullptr;
    }

    // Get vocab
    internal->vocab = llama_model_get_vocab(internal->model);

    // Create sampler
    internal->sampler = llama_sampler_chain_init(llama_sampler_chain_default_params());
    llama_sampler_chain_add(internal->sampler, llama_sampler_init_top_k(config ? config->top_k : 40));
    llama_sampler_chain_add(internal->sampler, llama_sampler_init_top_p(config ? config->top_p : 0.95f, 1));
    llama_sampler_chain_add(internal->sampler, llama_sampler_init_temp(config ? config->temperature : 0.7f));
    llama_sampler_chain_add(internal->sampler, llama_sampler_init_dist(LLAMA_DEFAULT_SEED));

    // Create return structure
    cmd_model_t* model = (cmd_model_t*)malloc(sizeof(cmd_model_t));
    model->internal = internal;

    return model;
}

// Load custom prompt
std::string load_custom_prompt() {
    const char* home = std::getenv("HOME");
    if (!home) return "";
    
    std::string prompt_path = std::string(home) + "/.cmx/prompt.txt";
    std::ifstream file(prompt_path);
    
    if (!file.is_open()) {
        return "";
    }
    
    std::stringstream buffer;
    buffer << file.rdbuf();
    std::string custom_prompt = buffer.str();
    
    // Check if starts with <|im_start|>system
    if (custom_prompt.find("<|im_start|>system") != std::string::npos) {
        // Is complete prompt, use directly
        return custom_prompt;
    } else {
        // Only system part, needs wrapping
        return "<|im_start|>system\n" + custom_prompt + "\n<|im_end|>\n";
    }
}

// Generate JSON response
extern "C" char* cmd_generate_json(cmd_model_t* model, const char* query) {
    if (!model || !model->internal || !query) {
        return nullptr;
    }

    ModelInternal* internal = static_cast<ModelInternal*>(model->internal);
    llama_model* llama_model = internal->model;
    llama_context* ctx = internal->ctx;
    llama_sampler* sampler = internal->sampler;
    const llama_vocab* vocab = internal->vocab;
    
    // Try to load custom prompt
    std::string custom_system_prompt = load_custom_prompt();
    std::string prompt;
    
    if (!custom_system_prompt.empty()) {
        // Use custom prompt
        prompt = custom_system_prompt;
        prompt += "<|im_start|>user\n";
        prompt += query;
        prompt += R"(<|im_end|>
<|im_start|>assistant
)";
    } else {
        // Use default prompt
        prompt = R"DELIM(<|im_start|>system
You are a helpful AI assistant that converts natural language to terminal commands. 
IMPORTANT: Always return a valid JSON object with proper formatting.

Return your answer as a JSON object with the following format:
{
  "response": "A brief explanation of what the command does",
  "command": "the exact terminal command (use '.' for current directory, not placeholders)",
  "shell": "bash|zsh|fish",
  "risk_level": "safe|low|medium|high|critical"
}

RULES:
1. Always use valid JSON format
2. Use '.' for current directory, never use placeholders like /path/to/directory
3. Keep the command simple and practical
4. The response should be clear and concise

EXAMPLES:
User: "list all hidden files"
Assistant: {"response": "List all hidden files in the current directory.", "command": "ls -a", "shell": "bash", "risk_level": "safe"}

User: "find files larger than 10MB"
Assistant: {"response": "Find files larger than 10MB in the current directory.", "command": "find . -size +10M", "shell": "bash", "risk_level": "low"}

User: "show current directory"
Assistant: {"response": "Show the current working directory path.", "command": "pwd", "shell": "bash", "risk_level": "safe"}

User: "find all Python files recursively"
Assistant: {"response": "Find all Python files recursively from the current directory.", "command": "find . -name '*.py'", "shell": "bash", "risk_level": "safe"}

User: "count .rs files recursively"
Assistant: {"response": "Count all Rust source files recursively.", "command": "find . -name '*.rs' | wc -l", "shell": "bash", "risk_level": "safe"}
<|im_end|>
<|im_start|>user
)DELIM";
        prompt += query;
        prompt += R"DELIM(<|im_end|>
<|im_start|>assistant
)DELIM";
    }

    // Tokenize prompt
    std::vector<llama_token> tokens(8192);
    int n_tokens = llama_tokenize(vocab, prompt.c_str(), prompt.size(), tokens.data(), tokens.capacity(), true, false);
    if (n_tokens < 0) {
        return nullptr;
    }
    tokens.resize(n_tokens);

    // Clear KV cache
    llama_kv_cache_clear(ctx);

    // Create batch
    llama_batch batch = llama_batch_init(tokens.size(), 0, 1);
    for (int i = 0; i < n_tokens; i++) {
        batch.token[i] = tokens[i];
        batch.pos[i] = i;
        batch.n_seq_id[i] = 1;
        batch.seq_id[i][0] = 0;
    }
    batch.n_tokens = n_tokens;
    batch.logits[batch.n_tokens - 1] = true;

    // Evaluate prompt
    if (llama_decode(ctx, batch) != 0) {
        llama_batch_free(batch);
        return nullptr;
    }
    llama_batch_free(batch);

    // Generation parameters
    int n_max = 1024;  // Increase generation length
    int n_cur = n_tokens;

    // Generate result
    std::string result;
    int brace_count = 0;  // Track brace nesting
    for (int i = 0; i < n_max; i++) {
        // Sample (use -1 for last token)
        llama_token token = llama_sampler_sample(sampler, ctx, -1);
        
        // Check if sampling succeeded
        if (token < 0) {
            break;
        }

        // Check if finished
        if (token == llama_token_eos(vocab)) {
            break;
        }

        // Add token to result
        const char* token_str = llama_vocab_get_text(vocab, token);
        if (token_str) {
            result += token_str;
            
            // Track braces to detect JSON end
            for (const char* p = token_str; *p; p++) {
                if (*p == '{') brace_count++;
                else if (*p == '}') brace_count--;
            }
            
            // If braces are balanced and there's content, JSON might be complete
            if (brace_count == 0 && result.length() > 100) {
                break;
            }
        }

        // Prepare next token
        llama_batch batch_single = llama_batch_init(1, 0, 1);
        batch_single.token[0] = token;
        batch_single.pos[0] = n_cur;
        batch_single.n_seq_id[0] = 1;
        batch_single.seq_id[0][0] = 0;
        batch_single.n_tokens = 1;
        batch_single.logits[0] = true;

        if (llama_decode(ctx, batch_single) != 0) {
            llama_batch_free(batch_single);
            break;
        }
        llama_batch_free(batch_single);

        n_cur++;
        llama_sampler_accept(sampler, token);
        
        // If result is too long, also stop
        if (result.length() > 4096) {
            break;
        }
    }

    // Copy result to C string
    char* c_result = (char*)malloc(result.length() + 1);
    if (c_result) {
        memcpy(c_result, result.c_str(), result.length());
        c_result[result.length()] = '\0';
    }
    
    return c_result;
}

// Free model
extern "C" void cmd_model_free(cmd_model_t* model) {
    if (!model) return;

    if (model->internal) {
        ModelInternal* internal = static_cast<ModelInternal*>(model->internal);
        if (internal->sampler) {
            llama_sampler_free(internal->sampler);
        }
        if (internal->ctx) {
            llama_free(internal->ctx);
        }
        if (internal->model) {
            llama_free_model(internal->model);
        }
        delete internal;
    }

    free(model);

    // Free backend
    llama_backend_free();
}

// Stream generate command
extern "C" void cmd_generate_json_stream(cmd_model_t* model, const char* query, stream_callback_t callback, void* user_data) {
    if (!model || !model->internal || !query || !callback) {
        return;
    }

    ModelInternal* internal = static_cast<ModelInternal*>(model->internal);
    llama_model* llama_model = internal->model;
    llama_context* ctx = internal->ctx;
    llama_sampler* sampler = internal->sampler;
    const llama_vocab* vocab = internal->vocab;

    // Try to load custom prompt
    std::string custom_system_prompt = load_custom_prompt();
    std::string prompt;

    if (!custom_system_prompt.empty()) {
        prompt = custom_system_prompt;
        prompt += "<|im_start|>user\n";
        prompt += query;
        prompt += R"(<|im_end|>
<|im_start|>assistant
)";
    } else {
        prompt = R"DELIM(<|im_start|>system
You are a helpful AI assistant that converts natural language to terminal commands. 
IMPORTANT: Always return a valid JSON object with proper formatting.

Return your answer as a JSON object with the following format:
{
  "response": "A brief explanation of what the command does",
  "command": "the exact terminal command (use '.' for current directory, not placeholders)",
  "shell": "bash|zsh|fish",
  "risk_level": "safe|low|medium|high|critical"
}

RULES:
1. Always use valid JSON format
2. Use '.' for current directory, never use placeholders like /path/to/directory
3. Keep the command simple and practical
4. The response should be clear and concise

EXAMPLES:
User: "list all hidden files"
Assistant: {"response": "List all hidden files in the current directory.", "command": "ls -a", "shell": "bash", "risk_level": "safe"}

User: "find files larger than 10MB"
Assistant: {"response": "Find files larger than 10MB in the current directory.", "command": "find . -size +10M", "shell": "bash", "risk_level": "low"}

User: "show current directory"
Assistant: {"response": "Show the current working directory path.", "command": "pwd", "shell": "bash", "risk_level": "safe"}

User: "find all Python files recursively"
Assistant: {"response": "Find all Python files recursively from the current directory.", "command": "find . -name '*.py'", "shell": "bash", "risk_level": "safe"}

User: "count .rs files recursively"
Assistant: {"response": "Count all Rust source files recursively.", "command": "find . -name '*.rs' | wc -l", "shell": "bash", "risk_level": "safe"}
<|im_end|>
<|im_start|>user
)DELIM";
        prompt += query;
        prompt += R"DELIM(<|im_end|>
<|im_start|>assistant
)DELIM";
    }

    // Tokenize prompt
    std::vector<llama_token> tokens(8192);
    int n_tokens = llama_tokenize(vocab, prompt.c_str(), prompt.size(), tokens.data(), tokens.capacity(), true, false);
    if (n_tokens < 0) {
        return;
    }
    tokens.resize(n_tokens);

    // Clear KV cache
    llama_kv_cache_clear(ctx);

    // Create batch
    llama_batch batch = llama_batch_init(tokens.size(), 0, 1);
    for (int i = 0; i < n_tokens; i++) {
        batch.token[i] = tokens[i];
        batch.pos[i] = i;
        batch.n_seq_id[i] = 1;
        batch.seq_id[i][0] = 0;
    }
    batch.n_tokens = n_tokens;
    batch.logits[batch.n_tokens - 1] = true;

    // Evaluate prompt
    if (llama_decode(ctx, batch) != 0) {
        llama_batch_free(batch);
        return;
    }
    llama_batch_free(batch);

    // Generation parameters
    int n_max = 1024;
    int n_cur = n_tokens;
    int brace_count = 0;

    for (int i = 0; i < n_max; i++) {
        // Sampling
        llama_token token = llama_sampler_sample(sampler, ctx, -1);

        if (token < 0) {
            break;
        }

        // Check if finished
        if (token == llama_token_eos(vocab)) {
            break;
        }

        // Get token text and callback
        const char* token_str = llama_vocab_get_text(vocab, token);
        if (token_str) {
            try {
                if (callback) {
                    callback(token_str, user_data);
                }
            } catch (...) {
                // Ignore any exceptions in callback
                break;
            }

            // Track braces
            for (const char* p = token_str; *p; p++) {
                if (*p == '{') brace_count++;
                else if (*p == '}') brace_count--;
            }

            // If JSON complete
            if (brace_count == 0 && i > 10) {
                break;
            }
        }

        // Prepare next token
        llama_batch batch_single = llama_batch_init(1, 0, 1);
        batch_single.token[0] = token;
        batch_single.pos[0] = n_cur;
        batch_single.n_seq_id[0] = 1;
        batch_single.seq_id[0][0] = 0;
        batch_single.n_tokens = 1;
        batch_single.logits[0] = true;

        if (llama_decode(ctx, batch_single) != 0) {
            llama_batch_free(batch_single);
            break;
        }
        llama_batch_free(batch_single);

        n_cur++;
        llama_sampler_accept(sampler, token);
    }
}

// Free string
extern "C" void cmd_free_string(char* str) {
    if (str) {
        free(str);
    }
}