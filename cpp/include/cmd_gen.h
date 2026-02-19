#ifndef CMD_GEN_H
#define CMD_GEN_H

#ifdef __cplusplus
extern "C" {
#endif

// Stream output callback function type
typedef void (*stream_callback_t)(const char* token, void* user_data);

// Model configuration parameters
typedef struct cmd_model_config_t {
    float temperature;
    int top_k;
    float top_p;
    int n_ctx;
    int n_batch;
    int n_ubatch;
    int n_gpu_layers;
} cmd_model_config_t;

// Opaque structure definition
typedef struct cmd_model_t {
    void* internal;  // Internal implementation details, invisible to C
} cmd_model_t;

// Load model
cmd_model_t* cmd_model_load(const char* model_path, const cmd_model_config_t* config);

// Generate command: input natural language, return JSON string (caller must free)
char* cmd_generate_json(cmd_model_t* model, const char* query);

// Stream generate command: input natural language, return tokens in real-time via callback
void cmd_generate_json_stream(cmd_model_t* model, const char* query, stream_callback_t callback, void* user_data);

// Free model
void cmd_model_free(cmd_model_t* model);

// Free generated string
void cmd_free_string(char* s);

#ifdef __cplusplus
}
#endif

#endif // CMD_GEN_H