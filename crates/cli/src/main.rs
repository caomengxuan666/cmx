use anyhow::Context;
mod input;
mod i18n;
use atty::Stream;
use clap::{Parser, Subcommand};
use cmx_core::{CommandResult, Config, GpuInfo, Model, ModelDownloadConfig, ModelDownloader, ModelServer, PerformanceStats, SafetyChecker, SafetyResult, Session, SessionManager, Timer};
use colored::Colorize;
use dialoguer::Select;
use rustyline::DefaultEditor;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;
use tokio::runtime::Runtime;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Natural language query (for single mode)
    #[arg(trailing_var_arg = true)]
    query: Vec<String>,

    /// Connect to remote server (format: host:port, e.g., 192.168.1.100:9888)
    #[arg(long, global = true)]
    connect: Option<String>,

    /// Connect to running server instead of loading model
    #[arg(long, global = true)]
    server: bool,

    /// Server port (for server mode or client connection)
    #[arg(long, default_value_t = 9888, global = true)]
    port: u16,

    /// Show performance statistics
    #[arg(long, global = true)]
    timing: bool,

    /// Explain the generated command
    #[arg(long, global = true)]
    explain: bool,

    /// Teach mode: show command with usage examples
    #[arg(long, global = true)]
    teach: bool,

    /// Interactive mode: choose from multiple command suggestions (alias for --suggestions 3)
    #[arg(long, global = true)]
    choose: bool,

    /// Stream output (show tokens as they are generated)
    #[arg(long, global = true)]
    stream: bool,

    /// Number of suggestions to generate (0 means no suggestions, just show command)
    #[arg(long, default_value_t = 0, global = true)]
    suggestions: usize,

    /// Language for UI (zh or en)
    #[arg(long, default_value = "zh", global = true)]
    language: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Enter interactive talk mode (automatically creates a session)
    Talk,
    /// List all sessions
    ListSessions,
    /// Delete a session
    DeleteSession {
        /// Session name
        name: String,
    },
    /// Dry run: show command without executing
    DryRun {
        /// Natural language query
        #[arg(trailing_var_arg = true)]
        query: Vec<String>,
    },
    /// Model management
    Model {
        #[command(subcommand)]
        action: ModelCommands,
    },
    /// Prompt management
    Prompt {
        #[command(subcommand)]
        action: PromptCommands,
    },
    /// Start CMX TCP server (model stays in memory)
    Server {
        /// Port to listen on
        #[arg(short, long, default_value_t = 9888)]
        port: u16,
    },
    /// Start CMX HTTP API server
    Serve {
        /// Host to listen on
        #[arg(short, long, default_value = "127.0.0.1")]
        host: String,
        /// Port to listen on
        #[arg(short, long, default_value_t = 9888)]
        port: u16,
    },
    /// MCP (Model Context Protocol) service
    Mcp {
        #[command(subcommand)]
        action: McpCommands,
    },
}

#[derive(Subcommand)]
enum ModelCommands {
    /// Download a model
    Download {
        /// Model URL or preset name
        #[arg(short, long)]
        url: Option<String>,
        /// Preset model name (qwen-0.5b, qwen-1.5b, qwen-3b)
        #[arg(short, long)]
        preset: Option<String>,
    },
    /// List downloaded models
    List,
    /// Set current model
    Set {
        /// Model name
        name: String,
    },
}

#[derive(Subcommand)]
enum PromptCommands {
    /// Show current prompt
    Show,
    /// Set prompt from file
    Set {
        /// Prompt file path
        path: PathBuf,
    },
    /// Reset to default prompt
    Reset,
}

#[derive(Subcommand)]
enum McpCommands {
    /// Run MCP server in stdio mode (for Claude Desktop, etc.)
    Stdio,
    /// Run MCP server in HTTP+SSE mode
    Http {
        /// Host to listen on
        #[arg(short, long, default_value = "127.0.0.1")]
        host: String,
        /// Port to listen on
        #[arg(short, long, default_value_t = 3000)]
        port: u16,
    },
}

// Helper function: error output
fn print_error(msg: &str) {
    eprintln!("{} {}", "❌".red(), msg.bright_red());
}

fn print_warning(msg: &str) {
    eprintln!("{} {}", "⚠️ ".yellow(), msg.bright_yellow());
}

fn print_info(msg: &str) {
    println!("{} {}", "ℹ️ ".blue(), msg.bright_blue());
}

fn main() -> anyhow::Result<()> {
    // Set environment variables at the very beginning to ensure they take effect before loading the C++ model
    // Disable all llama.cpp log output
    std::env::set_var("LLAMA_LOG_LEVEL", "0");  // 0 = completely disabled
    std::env::set_var("GGML_CUDA_NO_CUDA_GRAPH", "1");  // Disable CUDA Graph warnings
    std::env::set_var("LLAMA_DISABLE_LOGS", "1");  // Disable logs

    let cli = Cli::parse();

    // Initialize i18n
    i18n::init_i18n(cli.language.clone());

    // Load configuration and apply logging settings
    let config = cmx_core::Config::load().context("Failed to load config")?;
    config.apply_logging_config();

    // Check if connecting to remote server
    if let Some(ref addr) = cli.connect {
        // Client mode: connect to remote server
        run_client_mode(addr, &cli)?;
        return Ok(());
    }

    match cli.command {
        Some(Commands::Server { port }) => {
            // Server mode: persistent running
            run_server_mode(port)?;
            return Ok(());
        }
        Some(Commands::Serve { host, port }) => {
            // HTTP API service
            run_http_server_mode(host, port)?;
            return Ok(());
        }
        Some(Commands::Model { action }) => {
            handle_model_command(action)?;
            return Ok(());
        }
        Some(Commands::Prompt { action }) => {
            handle_prompt_command(action)?;
            return Ok(());
        }
        Some(Commands::ListSessions) => {
            list_sessions()?;
            return Ok(());
        }
        Some(Commands::DeleteSession { name }) => {
            delete_session(&name)?;
            return Ok(());
        }
        Some(Commands::Mcp { action }) => {
            handle_mcp_command(action)?;
            return Ok(());
        }
        _ => {}
    }

    // Load model (only show GPU info and load model when needed)
    let (model, mut stats) = load_model_with_gpu_info().expect("Failed to load model");
    let safety_checker = SafetyChecker::new();

    match cli.command {
        Some(Commands::Talk) => {
            if cli.server {
                run_talk_mode_server(cli.port)?;
            } else {
                run_talk_mode_with_stream(&model, cli.stream, cli.choose)?;
            }
        }
        Some(Commands::DryRun { query }) => {
            let query_str = query.join(" ");
            if cli.server {
                execute_command_server(cli.port, &safety_checker, &query_str, true)?;
            } else {
                execute_command(&model, &safety_checker, &query_str, true)?;
            }
        }
        None => {
            let query_str = cli.query.join(" ");
            if query_str.is_empty() {
                print_error("No query provided. Use --help for usage information.");
                std::process::exit(1);
            }

            // --choose is alias for --suggestions 2 (2 suggestions to avoid performance cost)
            let num_suggestions = if cli.choose { 2 } else { cli.suggestions };

            // Unified handling: suggestions mode handles separately, other modes support combinations
            if num_suggestions > 0 {
                // Suggestions mode handles independently, will generate multiple suggestions itself
                if cli.server {
                    choose_command_server(cli.port, &query_str, num_suggestions)?;
                } else {
                    choose_command(&model, &query_str, num_suggestions)?;
                }
            } else {
                // Other modes: generate once, then display various information
                let result_json = if cli.server {
                    query_from_server(cli.port, &query_str)?
                } else {
                    model.generate(&query_str).ok_or_else(|| anyhow::anyhow!("Failed to generate command"))?
                };
                
                let json = if cli.server {
                    parse_server_response(&result_json)?
                } else {
                    result_json
                };
                
                // Display special mode content
                if cli.explain {
                    if let Some(result) = CommandResult::from_json(&json) {
                        println!("📝 Command Explanation");
                        println!("{}\n", result.response);
                        println!("💻 Generated Command:");
                        println!("{}", result.format_code());
                        println!("⚠️  Risk Level: {}", result.risk_level);
                        println!();
                    }
                }
                
                if cli.teach {
                    render_teach_mode(&json)?;
                    println!();
                }
                
                // Default behavior: display command and ask whether to execute
                handle_query_result(&json, false, &safety_checker)?;
            }
        }
        _ => {
            unreachable!();
        }
    }

    Ok(())
}

// Client mode: connect to remote server
fn run_client_mode(addr: &str, cli: &Cli) -> anyhow::Result<()> {
    println!("🔗 Connecting to remote server: {}", addr);
    
    let mut client = cmx_core::ModelClient::new(addr)?;
    client.connect()?;

    let safety_checker = SafetyChecker::new();

    match cli.command {
        Some(Commands::Talk) => {
            // Talk mode
            println!("Enter talk mode (remote). Type 'exit' or 'quit' to exit.");
            println!("Hint: Chinese input supported, use up/down arrows for history\n");

            let mut rl = DefaultEditor::new()?;

            loop {
                let input: String = match rl.readline("cmx> ") {
                    Ok(line) => line,
                    Err(rustyline::error::ReadlineError::Interrupted) => {
                        println!("^C");
                        continue;
                    }
                    Err(rustyline::error::ReadlineError::Eof) => {
                        println!("Exiting talk mode");
                        break;
                    }
                    Err(err) => {
                        eprintln!("Error: {}", err);
                        break;
                    }
                };

                let input = input.trim();

                if input.is_empty() {
                    continue;
                }

                if input == "exit" || input == "quit" {
                    println!("Exiting talk mode");
                    break;
                }

                rl.add_history_entry(input)?;

                // Send request to server
                match client.send_request(input) {
                    Ok(response) => {
                        if response.success {
                            if let Some(result_json) = response.result {
                                if let Some(result) = CommandResult::from_json(&result_json) {
                                    println!("\n{}", result.format());

                                    let confirm = input::confirm("\nExecute this command? (y/n)");
                                    if confirm {
                                        println!("\nExecuting...");
                                        match execute_shell_command(&result.command) {
                                            Ok(_) => println!("✅ Execution complete"),
                                            Err(e) => eprintln!("❌ Execution failed: {}", e),
                                        }
                                    }
                                    println!();
                                } else {
                                    eprintln!("❌ Unable to parse result");
                                }
                            }
                        } else {
                            eprintln!("❌ Server Error: {}", response.error.unwrap_or_else(|| "Unknown error".to_string()));
                        }
                    }
                    Err(e) => {
                        eprintln!("❌ Connection Error: {}", e);
                        println!("Attempting to reconnect...");
                        if let Err(reconnect_err) = client.connect() {
                            eprintln!("❌ Reconnection failed: {}", reconnect_err);
                            break;
                        }
                    }
                }
            }
        }
        _ => {
            // Single query mode
            let query_str = cli.query.join(" ");
            if query_str.is_empty() {
                print_error("No query provided. Use --help for usage information.");
                std::process::exit(1);
            }

            let num_suggestions = if cli.choose { 2 } else { cli.suggestions };

            if num_suggestions > 0 {
                // Selection mode
                println!("🎯 Generating {} command suggestions...\n", num_suggestions);

                let mut suggestions = Vec::new();
                let mut attempts = 0;
                let max_attempts = num_suggestions * 2;

                while suggestions.len() < num_suggestions && attempts < max_attempts {
                    attempts += 1;
                    match client.send_request(&query_str) {
                        Ok(response) => {
                            if response.success {
                                if let Some(result_json) = response.result {
                                    if let Some(result) = CommandResult::from_json(&result_json) {
                                        if !suggestions.iter().any(|s: &CommandResult| s.command == result.command) {
                                            suggestions.push(result);
                                            eprintln!("Generated suggestion {}/{} (collected: {})...", attempts, num_suggestions, suggestions.len());
                                        }
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("❌ Request failed: {}", e);
                        }
                    }
                }

                if suggestions.is_empty() {
                    eprintln!("⚠️  Unable to generate any suggestions");
                    return Ok(());
                }

                if suggestions.len() < num_suggestions {
                    eprintln!("⚠️  Only generated {} distinct suggestions (required {})", suggestions.len(), num_suggestions);
                }

                // Display options
                let items: Vec<String> = suggestions.iter()
                    .map(|s| format!("{} - {} [Risk: {}]", s.command, s.response, s.risk_level))
                    .collect();

                let selection = Select::new()
                    .with_prompt("\nSelect a command")
                    .items(&items)
                    .default(0)
                    .interact_opt();

                match selection {
                    Ok(Some(idx)) => {
                        let selected = &suggestions[idx];
                        println!("\n✅ You selected:\n");
                        println!("{}", selected.format());

                        let confirm = input::confirm("\nExecute this command? (y/n)");
                        if confirm {
                            println!("\nExecuting...");
                            match execute_shell_command(&selected.command) {
                                Ok(_) => println!("✅ Execution complete"),
                                Err(e) => eprintln!("❌ Execution failed: {}", e),
                            }
                        }
                    }
                    Ok(None) => {
                        println!("Skipped");
                    }
                    Err(_) => {
                        println!("❌ Selection failed");
                    }
                }
            } else {
                // Single command mode
                match client.send_request(&query_str) {
                    Ok(response) => {
                        if response.success {
                            if let Some(result_json) = response.result {
                                if let Some(result) = CommandResult::from_json(&result_json) {
                                    println!("\n{}", result.format());

                                    let confirm = input::confirm("\nExecute this command? (y/n)");
                                    if confirm {
                                        println!("\nExecuting...");
                                        match execute_shell_command(&result.command) {
                                            Ok(_) => println!("✅ Execution complete"),
                                            Err(e) => eprintln!("❌ Execution failed: {}", e),
                                        }
                                    }
                                } else {
                                    eprintln!("❌ Unable to parse result");
                                }
                            }
                        } else {
                            eprintln!("❌ Server Error: {}", response.error.unwrap_or_else(|| "Unknown error".to_string()));
                        }
                    }
                    Err(e) => {
                        eprintln!("❌ Connection Error: {}", e);
                    }
                }
            }
        }
    }

    client.disconnect();
    Ok(())
}

// Server mode
fn run_server_mode(port: u16) -> anyhow::Result<()> {
    let (model, _stats) = load_model_with_gpu_info()?;
    let server = ModelServer::new(model, port);
    server.run().context("Failed to run server")?;
    Ok(())
}

// HTTP API service mode
fn run_http_server_mode(host: String, port: u16) -> anyhow::Result<()> {
    let (model, _stats) = load_model_with_gpu_info()?;
    let server = cmx_http::HttpServer::new(model, host, port);

    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    // Create runtime
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(server.run())?;
    Ok(())
}

// Query from server
fn query_from_server(port: u16, query: &str) -> anyhow::Result<String> {
    use serde_json::json;
    use std::net::TcpStream;

    let mut stream = TcpStream::connect(format!("127.0.0.1:{}", port))?;

    let request = json!({"query": query});
    stream.write_all(request.to_string().as_bytes())?;
    stream.write_all(b"\n")?;
    stream.flush()?;

    let mut reader = BufReader::new(&stream);
    let mut response_line = String::new();
    reader.read_line(&mut response_line)?;

    Ok(response_line)
}

fn parse_server_response(response: &str) -> anyhow::Result<String> {
    if let Ok(server_response) = serde_json::from_str::<serde_json::Value>(response) {
        if let Some(result_str) = server_response.get("result").and_then(|v| v.as_str()) {
            Ok(result_str.to_string())
        } else {
            Err(anyhow::anyhow!("No result field in server response"))
        }
    } else {
        Err(anyhow::anyhow!("Failed to parse server response"))
    }
}

fn single_query_server(port: u16, query: &str) -> anyhow::Result<()> {
    let response = query_from_server(port, query)?;
    
    // Parse server response
    if let Ok(server_response) = serde_json::from_str::<serde_json::Value>(&response) {
        // Extract result field
        if let Some(result_str) = server_response.get("result").and_then(|v| v.as_str()) {
            // Try to parse result string
            if let Some(result) = CommandResult::from_json(result_str) {
                println!("{}", result.format());
            } else {
                // If parsing fails, display original result
                println!("{}", result_str);
            }
        } else if let Some(error) = server_response.get("error").and_then(|v| v.as_str()) {
            eprintln!("❌ Server Error: {}", error);
        } else {
            println!("{}", response.trim());
        }
    } else {
        println!("{}", response.trim());
    }
    
    Ok(())
}

fn execute_command_server(
    port: u16,
    safety_checker: &SafetyChecker,
    query: &str,
    dry_run: bool,
) -> anyhow::Result<()> {
    let response = query_from_server(port, query)?;

    if let Ok(server_response) = serde_json::from_str::<serde_json::Value>(&response) {
        if let Some(result_str) = server_response.get("result").and_then(|v| v.as_str()) {
            handle_query_result(result_str, dry_run, safety_checker)?;
        } else if let Some(error) = server_response.get("error").and_then(|v| v.as_str()) {
            eprintln!("❌ Server Error: {}", error);
        }
    }
    Ok(())
}

fn run_talk_mode_server(port: u16) -> anyhow::Result<()> {
    println!(
        "Enter talk mode (connected to server 127.0.0.1:{}). Type 'exit' or 'quit' to exit.",
        port
    );
    println!("Hint: Model is on server side, faster response! Chinese input supported\n");

    let mut rl = DefaultEditor::new()?;
    
    loop {
        let input = match rl.readline("cmx> ") {
            Ok(line) => line,
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("^C");
                continue;
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                println!("Exiting talk mode");
                break;
            }
            Err(err) => {
                eprintln!("Error: {}", err);
                break;
            }
        };

        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        if input == "exit" || input == "quit" {
            println!("Exiting talk mode");
            break;
        }

        rl.add_history_entry(input)?;

        match query_from_server(port, input) {
            Ok(response) => {
                if let Some(result) = CommandResult::from_json(&response.trim()) {
                    println!("\n{}", result.format());
                    
                    // Ask whether to execute
                    let confirm = input::confirm("\nExecute this command? (y/n)");
                    if confirm {
                        println!("\nExecuting...");
                        match execute_shell_command(&result.command) {
                            Ok(_) => println!("✅ Execution complete"),
                            Err(e) => eprintln!("❌ Execution failed: {}", e),
                        }
                    }
                    println!();
                } else {
                    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&response.trim()) {
                        let pretty = serde_json::to_string_pretty(&parsed).unwrap_or_else(|_| response.trim().to_string());
                        println!("\n{}", pretty);
                    } else {
                        println!("\n{}", response.trim());
                    }
                    println!();
                }
            }
            Err(e) => {
                eprintln!("❌ Query failed: {}", e);
            }
        }
    }

    Ok(())
}

fn ensure_model_exists() -> anyhow::Result<String> {
    let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));

    let model_name = match Config::load() {
        Ok(config) => config.model_name.unwrap_or_else(|| "qwen2.5-coder-3b-instruct-q4_k_m.gguf".to_string()),
        Err(_) => "qwen2.5-coder-3b-instruct-q4_k_m.gguf".to_string(),
    };

    let models_dir = home_dir.join(".cmx").join("models");
    let model_path = models_dir.join(&model_name);

    if model_path.exists() {
        return Ok(model_path.to_string_lossy().to_string());
    }

    println!("Configured model does not exist, using default model");
    let config = ModelDownloadConfig::default();
    let model_path = config.output_dir.join(&config.model_name);

    if !model_path.exists() {
        println!("Model file does not exist, starting download...");
        let downloader = ModelDownloader::new();
        let rt = Runtime::new()?;
        let downloaded_path = rt.block_on(downloader.download_model(&config))?;
        Ok(downloaded_path.to_string_lossy().to_string())
    } else {
        Ok(model_path.to_string_lossy().to_string())
    }
}

fn load_model_with_gpu_info() -> anyhow::Result<(Model, PerformanceStats)> {
    // Display GPU info
    let gpu_info = GpuInfo::detect();
    gpu_info.print_info();
    println!();

    // Load configuration
    let config = cmx_core::Config::load().context("Failed to load config")?;

    let model_path = ensure_model_exists()?;

    // Display model name
    let model_name = PathBuf::from(&model_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();
    println!("🤖 Model: {}", model_name);
    println!();

    // Time model loading
    let timer = Timer::new("Model Loading");
    let model = Model::load_with_config(&model_path, &config).context("Failed to load model")?;
    let load_time = timer.elapsed();

    timer.print_elapsed();

    let mut stats = PerformanceStats::new();
    stats.model_load_ms = load_time.as_millis() as u64;

    Ok((model, stats))
}

// Unified command generation and execution handling
fn handle_query_result(result_json: &str, dry_run: bool, safety_checker: &SafetyChecker) -> anyhow::Result<()> {
    if let Some(result) = CommandResult::from_json(result_json) {
        println!("{}", result.format());
        
        if !dry_run {
            // Check risk level
            if result.risk_level == "safe" || result.risk_level == "low" {
                let confirm = input::confirm("\nExecute this command? (y/n)");
                if confirm {
                    println!("\nExecuting...");
                    match execute_shell_command(&result.command) {
                        Ok(_) => println!("✅ Execution complete"),
                        Err(e) => eprintln!("❌ Execution failed: {}", e),
                    }
                } else {
                    println!("Execution cancelled");
                }
            } else {
                println!("\n⚠️  This command is risky, please execute manually:");
                println!("{}", result.format_code());
            }
        }
    } else {
        eprintln!("❌ Unable to parse generated result");
        return Err(anyhow::anyhow!("Failed to parse JSON"));
    }
    Ok(())
}

fn single_query(model: &Model, query: &str, show_timing: bool) -> anyhow::Result<()> {
    // Time inference
    let timer = Timer::new("Inference");
    
    match model.generate(query) {
        Some(json) => {
            // Use unified handling
            handle_query_result(&json, false, &SafetyChecker::new())?;
            
            // Display performance statistics
            if show_timing {
                timer.print_elapsed();
            }
            
            Ok(())
        }
        None => {
            eprintln!("Failed to generate command");
            std::process::exit(1);
        }
    }
}

fn explain_command(model: &Model, query: &str) -> anyhow::Result<()> {
    let json = model.generate(query).ok_or_else(|| anyhow::anyhow!("Failed to generate command"))?;
    
    if let Some(result) = CommandResult::from_json(&json) {
        println!("📝 Command Explanation");
        println!("{}\n", result.response);
        println!("💻 Generated Command:");
        println!("{}", result.format_code());
        println!("⚠️  Risk Level: {}", result.risk_level);
    } else {
        println!("{}", json);
    }
    Ok(())
}

fn explain_command_server(port: u16, query: &str) -> anyhow::Result<()> {
    let response = query_from_server(port, query)?;
    let json = parse_server_response(&response)?;
    
    if let Some(result) = CommandResult::from_json(&json) {
        println!("📝 Command Explanation");
        println!("{}\n", result.response);
        println!("💻 Generated Command:");
        println!("{}", result.format_code());
        println!("⚠️  Risk Level: {}", result.risk_level);
    } else {
        println!("{}", json);
    }
    Ok(())
}

fn teach_command(model: &Model, query: &str) -> anyhow::Result<()> {
    let json = model.generate(query).ok_or_else(|| anyhow::anyhow!("Failed to generate command"))?;
    render_teach_mode(&json)?;
    Ok(())
}

fn teach_command_server(port: u16, query: &str) -> anyhow::Result<()> {
    let response = query_from_server(port, query)?;
    let json = parse_server_response(&response)?;
    render_teach_mode(&json)?;
    Ok(())
}

fn render_teach_mode(json: &str) -> anyhow::Result<()> {
    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(json) {
        let response = parsed.get("response").and_then(|v| v.as_str()).unwrap_or("");
        let command = parsed.get("command").and_then(|v| v.as_str()).unwrap_or("");
        let shell = parsed.get("shell").and_then(|v| v.as_str()).unwrap_or("bash");
        let risk_level = parsed.get("risk_level").and_then(|v| v.as_str()).unwrap_or("unknown");

        println!("🎓 Teaching Mode");
        println!("{}\n", response);
        println!("💻 Command:");
        println!("```{}```", shell);
        println!("{}", command);
        println!("```");
        println!("\n📚 Usage Examples:");

        let parts: Vec<&str> = command.split_whitespace().collect();
        if !parts.is_empty() {
            let cmd_name = parts[0];
            println!("```{}```", shell);
            println!("# Basic Usage");
            println!("{}", command);
            println!("\n# View Help");
            println!("{} --help", cmd_name);
            println!("\n# View Manual Page");
            println!("man {}", cmd_name);
            println!("```");
        }

        println!("\n⚠️  Risk Level: {}", risk_level);
        println!("\n💡 Hint: Use --dry-run to preview command without executing");
    } else {
        println!("{}", json);
    }
    Ok(())
}

fn choose_command(model: &Model, query: &str, num_suggestions: usize) -> anyhow::Result<()> {
    use dialoguer::Select;
    use std::io::{self, Write};
    use std::collections::HashSet;

    println!("🎯 Generating {} command suggestions...\n", num_suggestions);
    io::stdout().flush()?;

    let mut suggestions = Vec::new();
    let mut seen_commands = HashSet::new();
    let mut consecutive_duplicates = 0;
    let max_consecutive_duplicates = 3; // Stop after 3 consecutive duplicates

    // Generate multiple suggestions, stop if consecutive duplicates
    for i in 0..num_suggestions * 3 {
        eprint!("\rGenerated suggestion {}/{} (collected: {})...", i + 1, num_suggestions, suggestions.len());
        io::stderr().flush()?;
        
        match model.generate(query) {
            Some(json) => {
                if let Some(result) = CommandResult::from_json(&json) {
                    if !result.command.is_empty() {
                        if !seen_commands.contains(&result.command) {
                            seen_commands.insert(result.command.clone());
                            suggestions.push(result);
                            consecutive_duplicates = 0; // Reset duplicate count
                        } else {
                            consecutive_duplicates += 1;
                            if consecutive_duplicates >= max_consecutive_duplicates {
                                eprintln!("\n⚠️  Model generated consecutive duplicate commands, stopping");
                                break;
                            }
                        }
                    }
                }
            }
            None => {}
        }
        
        // If enough suggestions collected, stop
        if suggestions.len() >= num_suggestions {
            break;
        }
    }
    
    eprint!("\r                          \r"); // Clear progress line
    io::stderr().flush()?;

    if suggestions.is_empty() {
        eprintln!("❌ No valid command suggestions generated");
        std::process::exit(1);
    }

    // If insufficient suggestions collected, display warning
    if suggestions.len() < num_suggestions {
        eprintln!("⚠️  Only generated {} distinct suggestions (required {})", suggestions.len(), num_suggestions);
    }
    
    eprint!("\r                          \r"); // Clear progress line
    io::stderr().flush()?;

    if suggestions.is_empty() {
        eprintln!("❌ No valid command suggestions generated");
        std::process::exit(1);
    }

    // Create selection menu
    let items: Vec<String> = suggestions
        .iter()
        .enumerate()
        .map(|(i, result)| {
            format!("{}. {} - {} [Risk: {}]", i + 1, result.command, result.response, result.risk_level)
        })
        .collect();

    // Add cancel option
    let mut items_with_cancel = items.clone();
    items_with_cancel.push("0. Cancel Execution".to_string());

    // Check if it's an interactive terminal
    let is_interactive = {
        let stdin_is_tty = unsafe { libc::isatty(libc::STDIN_FILENO) != 0 };
        let stdout_is_tty = unsafe { libc::isatty(libc::STDOUT_FILENO) != 0 };
        stdin_is_tty && stdout_is_tty
    };
    
    let selection = if is_interactive {
        // Interactive terminal: display selection menu
        match Select::new()
            .with_prompt("Select a command:")
            .items(&items_with_cancel)
            .default(0)
            .interact_opt() {
                Ok(sel) => sel,
                Err(_) => Some(0)
            }
    } else {
        // Non-interactive terminal: use first command directly
        Some(0)
    };

    match selection {
        Some(idx) if idx < suggestions.len() => {
            let result = &suggestions[idx];
            
            println!("\n✅ You selected:");
            println!("{}", result.format());
            io::stdout().flush()?;
            
            // Ask whether to execute (only in interactive environment)
            if is_interactive && (result.risk_level == "safe" || result.risk_level == "low") {
                if cmx_core::confirm("Execute this command?") {
                    println!("\nExecute command: {}", result.command);
                    io::stdout().flush()?;
                    
                    let output = std::process::Command::new("bash")
                        .arg("-c")
                        .arg(&result.command)
                        .output();
                    
                    match output {
                        Ok(output) => {
                            if output.stdout.is_empty() {
                                println!("Command execution complete (no output)");
                            } else {
                                println!("{}", String::from_utf8_lossy(&output.stdout));
                            }
                            if !output.stderr.is_empty() {
                                eprintln!("{}", String::from_utf8_lossy(&output.stderr));
                            }
                        }
                        Err(e) => {
                            eprintln!("Execution failed: {}", e);
                        }
                    }
                } else {
                    println!("Execution cancelled");
                }
            } else {
                println!("\n⚠️  This command is risky or in non-interactive mode, please execute manually:");
                println!("{}", result.format_code());
                io::stdout().flush()?;
            }
        }
        Some(_) => {
            println!("Cancelled");
        }
        None => {
            println!("Cancelled");
        }
    }

    Ok(())
}

fn run_talk_mode(model: &Model) -> anyhow::Result<()> {
    run_talk_mode_with_stream(model, false, false)
}

fn choose_command_server(port: u16, query: &str, num_suggestions: usize) -> anyhow::Result<()> {
    use dialoguer::Select;
    use std::io::{self, Write};
    use std::collections::HashSet;

    println!("🎯 Generating {} command suggestions...\n", num_suggestions);
    io::stdout().flush()?;

    let mut suggestions = Vec::new();
    let mut seen_commands = HashSet::new();
    let mut consecutive_duplicates = 0;
    let max_consecutive_duplicates = 3; // Stop after 3 consecutive duplicates

    // Generate multiple suggestions from server, stop if consecutive duplicates
    for i in 0..num_suggestions * 3 {
        eprint!("\rGenerated suggestion {}/{} (collected: {})...", i + 1, num_suggestions, suggestions.len());
        io::stderr().flush()?;
        
        match query_from_server(port, query) {
            Ok(response) => {
                let json = parse_server_response(&response)?;
                if let Some(result) = CommandResult::from_json(&json) {
                    if !result.command.is_empty() {
                        if !seen_commands.contains(&result.command) {
                            seen_commands.insert(result.command.clone());
                            suggestions.push(result);
                            consecutive_duplicates = 0; // Reset duplicate count
                        } else {
                            consecutive_duplicates += 1;
                            if consecutive_duplicates >= max_consecutive_duplicates {
                                eprintln!("\n⚠️  Model generated consecutive duplicate commands, stopping");
                                break;
                            }
                        }
                    }
                }
            }
            Err(_) => {}
        }
        
        // If enough suggestions collected, stop
        if suggestions.len() >= num_suggestions {
            break;
        }
    }
    
    eprint!("\r                          \r"); // Clear progress line
    io::stderr().flush()?;

    if suggestions.is_empty() {
        eprintln!("❌ No valid command suggestions generated");
        std::process::exit(1);
    }

    // If insufficient suggestions collected, display warning
    if suggestions.len() < num_suggestions {
        eprintln!("⚠️  Only generated {} distinct suggestions (required {})", suggestions.len(), num_suggestions);
    }
    
    eprint!("\r                          \r"); // Clear progress line
    io::stderr().flush()?;

    if suggestions.is_empty() {
        eprintln!("❌ No valid command suggestions generated");
        std::process::exit(1);
    }

    // Create selection menu
    let items: Vec<String> = suggestions
        .iter()
        .enumerate()
        .map(|(i, result)| {
            format!("{}. {} - {} [Risk: {}]", i + 1, result.command, result.response, result.risk_level)
        })
        .collect();

    // Add cancel option
    let mut items_with_cancel = items.clone();
    items_with_cancel.push("0. Cancel Execution".to_string());

    // Check if it's an interactive terminal
    let is_interactive = {
        let stdin_is_tty = unsafe { libc::isatty(libc::STDIN_FILENO) != 0 };
        let stdout_is_tty = unsafe { libc::isatty(libc::STDOUT_FILENO) != 0 };
        stdin_is_tty && stdout_is_tty
    };
    
    let selection = if is_interactive {
        match Select::new()
            .with_prompt("Select a command:")
            .items(&items_with_cancel)
            .default(0)
            .interact_opt() {
                Ok(sel) => sel,
                Err(_) => Some(0)
            }
    } else {
        Some(0)
    };

    match selection {
        Some(idx) if idx < suggestions.len() => {
            let result = &suggestions[idx];
            
            println!("\n✅ You selected:");
            println!("{}", result.format());
            io::stdout().flush()?;
            
            if is_interactive && (result.risk_level == "safe" || result.risk_level == "low") {
                if cmx_core::confirm("Execute this command?") {
                    println!("\nExecute command: {}", result.command);
                    io::stdout().flush()?;
                    
                    let output = std::process::Command::new("bash")
                        .arg("-c")
                        .arg(&result.command)
                        .output();
                    
                    match output {
                        Ok(output) => {
                            if output.stdout.is_empty() {
                                println!("Command execution complete (no output)");
                            } else {
                                println!("{}", String::from_utf8_lossy(&output.stdout));
                            }
                            if !output.stderr.is_empty() {
                                eprintln!("{}", String::from_utf8_lossy(&output.stderr));
                            }
                        }
                        Err(e) => {
                            eprintln!("Execution failed: {}", e);
                        }
                    }
                } else {
                    println!("Execution cancelled");
                }
            } else {
                println!("\n⚠️  This command is risky or in non-interactive mode, please execute manually:");
                println!("{}", result.format_code());
            }
        }
        Some(_) => {
            println!("Cancelled");
        }
        None => {
            println!("Cancelled");
        }
    }

    Ok(())
}

fn run_talk_mode_with_stream(model: &Model, stream: bool, choose: bool) -> anyhow::Result<()> {
    println!("Enter talk mode. Type 'exit' or 'quit' to exit.");
    println!("Hint: Chinese input supported, use up/down arrows for history");
    println!("Hint: Reload prompt after editing by typing '.reload'");
    if stream {
        println!("Hint: Stream output enabled\n");
    } else {
        println!();
    }

    let mut rl = DefaultEditor::new()?;

    loop {
        let input: String = match rl.readline("cmx> ") {
            Ok(line) => line,
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("^C");
                continue;
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                println!("Exiting talk mode");
                break;
            }
            Err(err) => {
                eprintln!("Error: {}", err);
                break;
            }
        };

        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        if input == "exit" || input == "quit" {
            println!("Exiting talk mode");
            break;
        }

        if input == ".reload" {
            println!("Prompt will be reloaded in next conversation");
            continue;
        }

        // Add to history
        rl.add_history_entry(input)?;

        if choose {
            // Selection mode: generate multiple suggestions
            let num_suggestions = 2;
            println!("🎯 Generating {} command suggestions...\n", num_suggestions);

            let mut suggestions = Vec::new();
            let mut attempts = 0;
            let max_attempts = num_suggestions * 2;

            while suggestions.len() < num_suggestions && attempts < max_attempts {
                attempts += 1;
                if let Some(json) = model.generate(&input) {
                    if let Some(result) = CommandResult::from_json(&json) {
                        // Check for duplicates
                        if !suggestions.iter().any(|s: &CommandResult| s.command == result.command) {
                            suggestions.push(result);
                            eprintln!("Generated suggestion {}/{} (collected: {})...", attempts, num_suggestions, suggestions.len());
                        }
                    }
                }
            }

            if suggestions.is_empty() {
                eprintln!("⚠️  Unable to generate any suggestions");
                continue;
            }

            if suggestions.len() < num_suggestions {
                eprintln!("⚠️  Only generated {} distinct suggestions (required {})", suggestions.len(), num_suggestions);
            }

            // Display options
            println!("\nSelect a command:");
            for (i, sugg) in suggestions.iter().enumerate() {
                println!("  {}. {} - {} [Risk: {}]",
                    i + 1,
                    sugg.command,
                    sugg.response,
                    sugg.risk_level
                );
            }

            // User selection (using dialoguer's interactive selection)
            let items: Vec<String> = suggestions.iter()
                .map(|s| format!("{} - {} [Risk: {}]", s.command, s.response, s.risk_level))
                .collect();

            let selection = Select::new()
                .with_prompt("\nSelect a command")
                .items(&items)
                .default(0)
                .interact_opt();

            match selection {
                Ok(Some(idx)) => {
                    let selected = &suggestions[idx];
                    println!("\n✅ You selected:\n");
                    println!("{}", selected.format());

                    let confirm = input::confirm("\nExecute this command? (y/n)");
                    if confirm {
                        println!("\nExecuting...");
                        match execute_shell_command(&selected.command) {
                            Ok(_) => println!("✅ Execution complete"),
                            Err(e) => eprintln!("❌ Execution failed: {}", e),
                        }
                    }
                }
                Ok(None) => {
                    println!("Skipped");
                }
                Err(_) => {
                    println!("❌ Selection failed");
                }
            }
            println!();
        } else if stream {
            // Stream output mode
            use std::sync::{Arc, Mutex};
            use std::io::{self, Write};

            let result_json = Arc::new(Mutex::new(String::new()));
            let stdout = io::stdout();

            println!("📝 ");
            
            model.generate_stream(&input, {
                let result_json = result_json.clone();
                move |token| {
                    // Clean special characters
                    let cleaned = token
                        .chars()
                        .filter(|c| c.is_ascii() || *c == ' ')
                        .collect::<String>();
                    
                    if !cleaned.is_empty() {
                        // Force flush stdout
                        let _ = stdout.lock().write_all(cleaned.as_bytes());
                        let _ = stdout.lock().flush();
                        
                        // Save for parsing
                        result_json.lock().unwrap().push_str(&cleaned);
                    }
                }
            });
            println!();

            let json = result_json.lock().unwrap().clone();
            if let Some(result) = CommandResult::from_json(&json) {
                println!("\n{}", result.format());

                // Ask whether to execute
                let confirm = input::confirm("\nExecute this command? (y/n)");
                if confirm {
                    println!("\nExecuting...");
                    match execute_shell_command(&result.command) {
                        Ok(_) => println!("✅ Execution complete"),
                        Err(e) => eprintln!("❌ Execution failed: {}", e),
                    }
                }
                println!();
            } else {
                // Parse failed, display original JSON
                eprintln!("❌ Unable to parse result, original output:");
                println!("{}", json);
                println!();
            }
        } else {
            // Non-stream output mode
            match model.generate(input) {
                Some(json) => {
                    if let Some(result) = CommandResult::from_json(&json) {
                        // Use formatted output
                        println!("\n{}", result.format());

                        // Ask whether to execute
                        let confirm = input::confirm("\nExecute this command? (y/n)");
                        if confirm {
                            println!("\nExecuting...");
                            match execute_shell_command(&result.command) {
                                Ok(_) => println!("✅ Execution complete"),
                                Err(e) => eprintln!("❌ Execution failed: {}", e),
                            }
                        }
                        println!();
                    } else {
                        // Parse failed, try to beautify original JSON
                        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&json) {
                            let pretty = serde_json::to_string_pretty(&parsed).unwrap_or_else(|_| json.clone());
                            println!("\n{}", pretty);
                        } else {
                            println!("\n{}", json);
                        }
                        println!();
                    }
                }
                None => {
                    eprintln!("❌ Generation failed, please try again");
                }
            }
        }
    }

    Ok(())
}

fn execute_command(
    model: &Model,
    safety_checker: &SafetyChecker,
    query: &str,
    dry_run: bool,
) -> anyhow::Result<()> {
    match model.generate(query) {
        Some(json) => {
            handle_query_result(&json, dry_run, safety_checker)?;
            Ok(())
        }
        None => {
            eprintln!("❌ Command generation failed");
            std::process::exit(1);
        }
    }
}

fn execute_shell_command(command: &str) -> anyhow::Result<()> {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());

    println!("\nExecuting...");
    println!("Press Ctrl+C to interrupt execution\n");

    let output = std::process::Command::new(shell)
        .arg("-c")
        .arg(command)
        .output()?;

    // Print stdout
    if !output.stdout.is_empty() {
        println!("{}", String::from_utf8_lossy(&output.stdout));
    }

    // Print stderr (many tools like gcc --version output to stderr)
    if !output.stderr.is_empty() {
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
    }

    if output.status.success() {
        Ok(())
    } else {
        eprintln!("\n❌ Command execution failed (exit code: {:?})", output.status.code());
        Err(anyhow::anyhow!("Command failed with exit code {:?}", output.status.code()))
    }
}

fn handle_model_command(action: ModelCommands) -> anyhow::Result<()> {
    use cmx_core::{DownloadError, ModelDownloadConfig, ModelDownloader};
    use dirs;
    use std::path::PathBuf;
    use tokio::runtime::Runtime;

    let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let models_dir = home_dir.join(".cmx").join("models");

    match action {
        ModelCommands::Download { url, preset } => {
            let url = if let Some(preset) = preset {
                get_preset_model_url(&preset)?
            } else if let Some(u) = url {
                u
            } else {
                return Err(anyhow::anyhow!("Please provide --url or --preset parameter"));
            };

            let model_name = url.split('/').last().unwrap_or("model.gguf");
            let config = ModelDownloadConfig {
                url: url.clone(),
                model_name: model_name.to_string(),
                output_dir: models_dir,
            };

            println!("Downloading model: {}", model_name);
            let downloader = ModelDownloader::new();
            let rt = Runtime::new()?;
            let path = rt.block_on(downloader.download_model(&config))?;
            println!("Download complete: {}", path.display());
        }
        ModelCommands::List => {
            println!("Downloaded models:");
            if let Ok(entries) = std::fs::read_dir(&models_dir) {
                for entry in entries.flatten() {
                    if let Ok(metadata) = entry.metadata() {
                        let size_mb = metadata.len() / (1024 * 1024);
                        println!(
                            "  - {} ({} MB)",
                            entry.file_name().to_string_lossy(),
                            size_mb
                        );
                    }
                }
            }
        }
        ModelCommands::Set { name } => {
            use std::fs;

            let config_dir = home_dir.join(".cmx");
            fs::create_dir_all(&config_dir)?;
            let config_file = config_dir.join("config.toml");

            // Check if name is a preset, convert to full filename
            let model_name = if name.contains('.') {
                // Already a filename
                name.clone()
            } else {
                // Convert preset to filename
                match name.as_str() {
                    "qwen-0.5b" => "qwen2.5-coder-0.5b-instruct-q4_k_m.gguf".to_string(),
                    "qwen-1.5b" => "qwen2.5-coder-1.5b-instruct-q4_k_m.gguf".to_string(),
                    "qwen-3b" => "qwen2.5-coder-3b-instruct-q4_k_m.gguf".to_string(),
                    _ => name.clone(),
                }
            };

            let content = format!("model_name = \"{}\"\n", model_name);
            fs::write(&config_file, content)?;

            println!("Model set to: {}", model_name);
        }
    }

    Ok(())
}

fn get_preset_model_url(preset: &str) -> anyhow::Result<String> {
    let url = match preset {
        "qwen-0.5b" => "https://huggingface.co/Qwen/Qwen2.5-Coder-0.5B-Instruct-GGUF/resolve/main/qwen2.5-coder-0.5b-instruct-q4_k_m.gguf",
        "qwen-1.5b" => "https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/resolve/main/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf",
        "qwen-3b" => "https://huggingface.co/Qwen/Qwen2.5-Coder-3B-Instruct-GGUF/resolve/main/qwen2.5-coder-3b-instruct-q4_k_m.gguf",
        _ => return Err(anyhow::anyhow!("Unknown preset: {}", preset)),
    };
    Ok(url.to_string())
}

fn handle_prompt_command(action: PromptCommands) -> anyhow::Result<()> {
    use dirs;
    use std::path::PathBuf;

    let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let config_dir = home_dir.join(".cmx");
    let prompt_file = config_dir.join("prompt.txt");

    match action {
        PromptCommands::Show => {
            if prompt_file.exists() {
                let content = std::fs::read_to_string(&prompt_file)?;
                println!("Current prompt:\n{}", content);
            } else {
                println!("Using default prompt");
            }
        }
        PromptCommands::Set { path } => {
            let content = std::fs::read_to_string(&path)?;
            std::fs::write(&prompt_file, content)?;
            println!("Prompt updated");
        }
        PromptCommands::Reset => {
            if prompt_file.exists() {
                std::fs::remove_file(&prompt_file)?;
            }
            println!("Prompt reset to default");
        }
    }

    Ok(())
}

fn list_sessions() -> anyhow::Result<()> {
    use dirs;
    use std::path::PathBuf;

    let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let sessions_dir = home_dir.join(".cmx").join("sessions");

    if let Ok(entries) = std::fs::read_dir(&sessions_dir) {
        let mut sessions: Vec<_> = entries
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        sessions.sort();

        if sessions.is_empty() {
            println!("No saved sessions");
        } else {
            println!("Saved sessions:");
            for session in sessions {
                println!("  - {}", session);
            }
        }
    } else {
        println!("No saved sessions");
    }

    Ok(())
}

fn delete_session(name: &str) -> anyhow::Result<()> {
    use dirs;
    use std::path::PathBuf;

    let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let session_file = home_dir
        .join(".cmx")
        .join("sessions")
        .join(format!("{}.json", name));

    if session_file.exists() {
        std::fs::remove_file(&session_file)?;
        println!("Session '{}' deleted", name);
    } else {
        println!("Session '{}' does not exist", name);
    }

    Ok(())
}

fn handle_mcp_command(action: McpCommands) -> anyhow::Result<()> {
    let model_path = ensure_model_exists()?;
    let config = cmx_core::Config::load().context("Failed to load config")?;
    let model = Model::load_with_config(&model_path, &config).expect("Failed to load model");

    match action {
        McpCommands::Stdio => {
            print_info("Starting MCP stdio server...");
            let config = cmx_mcp::McpServerConfig {
                model: std::sync::Arc::new(model),
            };
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(cmx_mcp::McpServer::run_stdio(config))?;
        }
        McpCommands::Http { host, port } => {
            print_info(&format!(
                "Starting MCP HTTP+SSE server on http://{}:{}",
                host, port
            ));
            let config = cmx_mcp::McpServerConfig {
                model: std::sync::Arc::new(model),
            };
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(cmx_mcp::McpServer::run_http(config, host, port))?;
        }
    }

    Ok(())
}
