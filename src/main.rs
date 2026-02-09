mod args;
mod chat;
mod model;
mod settings;
mod tools;
mod ui;
mod api;

use api::config::Config;

use axum::http::{
    header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
    HeaderValue, Method,
};
use dotenv::dotenv;
use crate::api::route::create_router;
use tower_http::cors::CorsLayer;
use sqlx::{postgres::PgPoolOptions, Pool, Postgres};

pub struct AppState {
    settings: Arc<tokio::sync::Mutex<SettingsManager>>,
    tools: Arc<tokio::sync::Mutex<ToolManager>>,
    db: Pool<Postgres>,
    env: Config,
}

use ollama_rs::generation::chat::ChatMessage;

use crate::{chat::OllamaChat, settings::SettingsManager, tools::ToolManager};
use std::{
    path::PathBuf,
    process::exit,
    sync::{Arc, Mutex},
};

pub type AppResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub enum ConfigFile {
    Settings,
    MCPServers,
}


impl ConfigFile {
    pub fn file_name(&self) -> &'static str {
        match self {
            ConfigFile::Settings => "settings.json",
            ConfigFile::MCPServers => "mcp_servers.json",
        }
    }
}

pub fn get_config_path(file: ConfigFile) -> PathBuf {
    let crate_name = env!("CARGO_PKG_NAME");
    let mut config_path = dirs::config_dir()
        .expect("Failed to get config directory")
        .join(crate_name);
    if !config_path.exists() {
        std::fs::create_dir_all(&config_path).expect("Failed to create config directory");
    }
    config_path.push(file.file_name());
    config_path
}

#[tokio::main]
async fn main() -> AppResult<()> {
    let args = args::Args::parse();

    let json_config_path = if let Some(config_path) = args.config.clone() {
        PathBuf::from(&config_path)
    } else {
        get_config_path(ConfigFile::Settings)
    };

    eprintln!("Config path: {:?}", json_config_path);
    eprintln!("Config exists: {}", json_config_path.exists());

    let settings_manager = match SettingsManager::load_from_file(&json_config_path) {
        Ok(settings) => Arc::new(tokio::sync::Mutex::new(settings)),
        Err(_) => {
            eprintln!("Failed to load settings from config file. Loading default config",);
            Arc::new(tokio::sync::Mutex::new(SettingsManager::default()))
        }
    };

    {
        let mut settings_manager_lock = settings_manager.lock().await;

        settings_manager_lock.config_file_path = json_config_path;

        if args.model.is_some() {
            if let Some(model) = args.model.clone() {
                settings_manager_lock.model_name = model;
            }
        }

        if settings_manager_lock.auto_save_config {
            settings_manager_lock
                .save_to_file(&settings_manager_lock.config_file_path)
                .expect("Failed to save settings to config file");
        }
    }

    let tool_manager = Arc::new(tokio::sync::Mutex::new(ToolManager::new(
        ToolManager::load_mcp_server_from_args(args.clone())?,
    )));

    tool_manager.lock().await.initialize().await?;

    let ollama_chat = OllamaChat::new(
        Arc::clone(&tool_manager),
        Arc::clone(&settings_manager),
        args.ollama_host.clone(),
    );

    if args.prompt.is_some() {
        settings_manager.lock().await.verbose_tool_calls = false;
        settings_manager.lock().await.tool_confirmation = false;

        let prompt = args.prompt.unwrap_or_else(|| {
            eprintln!("No prompt provided. Exiting.");
            exit(1);
        });

        let mut output = String::new();
        let mut stream = ollama_chat.chat(vec![ChatMessage::user(prompt)]).await?;

        while let Some(chunk) = stream.recv().await {
            output.push_str(&chunk.message.content);
        }

        println!("{}", output);

        return Ok(());
    }


    ////
    dotenv().ok();

    let config = Config::init();

    let pool = match PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
    {
        Ok(pool) => {
            println!("✅Connection to the database is successful!");
            pool
        }
        Err(err) => {
            println!("🔥 Failed to connect to the database: {:?}", err);
            std::process::exit(1);
        }
    };

    let cors = CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_credentials(true)
        .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE]);

    // Build shared state
    let app_state = Arc::new(AppState {
        settings: Arc::clone(&settings_manager),
        tools: Arc::clone(&tool_manager),
        db: pool.clone(),
        env: config.clone(),
    });

    // Build API router
    let api_router = create_router(app_state.clone()).layer(cors);

    // Run HTTP server
    println!("🚀 Server started successfully");
    let server_handle = tokio::spawn(async move {
        let listener = tokio::net::TcpListener::bind("0.0.0.0:8000")
            .await
            .unwrap();
        
        println!("🚀 Server started successfully at http://0.0.0.0:8000");
        
        axum::serve(listener, api_router)
            .await
            .unwrap();
    });


    let mut app_ui = ui::AppUI::new(ollama_chat, tool_manager, settings_manager);
    app_ui.run().await?;

    Ok(())
}