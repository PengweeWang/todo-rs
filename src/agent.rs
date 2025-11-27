use crate::utils::get_config_file_path;
use crate::data::ConfigManager;
use crate::api::Agent;
use crate::prompt::get_todo_prompt;


pub fn get_todo_agent() -> Result<Agent, Box<dyn std::error::Error>> {
    let config_manager = ConfigManager::new(get_config_file_path().to_str().unwrap())?;
    let section = Some("default");
    let base_url = config_manager.get_config("base_url", section)
        .ok_or("未设置API地址")?
        .to_string();
    let api_key = config_manager.get_config("api_key", section)
        .ok_or("未设置API Key")?
        .to_string();
    let model_id = config_manager.get_config("model_id", section)
        .ok_or("未设置模型ID")?
        .to_string();
    Ok(Agent::new(base_url, api_key, model_id, get_todo_prompt()))
}
