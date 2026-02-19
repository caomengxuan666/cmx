use cmx_core::Config;

fn main() -> anyhow::Result<()> {
    println!("Loading config...");
    let config = Config::load()?;

    println!("Config loaded successfully!");
    println!("Model path: {:?}", config.get_model_path());
    println!("Default shell: {}", config.get_default_shell());
    println!("HTTP host: {}", config.get_http_host());
    println!("HTTP port: {}", config.get_http_port());
    println!("Num suggestions: {}", config.get_num_suggestions());

    Ok(())
}
