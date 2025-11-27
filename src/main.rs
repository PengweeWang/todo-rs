// main.rs
mod prompt;
mod api;
mod data;
mod render;
mod utils;
mod agent;
mod cli;

use cli::execute_from_args;

#[tokio::main]
async fn main() {
    execute_from_args().await;
}