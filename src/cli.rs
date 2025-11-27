// cli.rs
use clap::{Parser, Subcommand};
use std::process;
use serde_json;
use crate::utils::{
    check_storage, create_todo_item, process_time, 
    get_todo_file_path, get_archive_file_path, get_config_file_path, get_current_time
};
use crate::render::{TodoRenderer, render_todo_item_detail};
use crate::data::{TodoDataManager, TodoItem, ConfigManager};
use crate::agent;

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "待办记事CLI", version = "1.0", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// 添加待办事项
    Add {
        /// 待办事件的内容
        title: String,
        
        /// 使用LLM自动提取并构建待办事件
        #[arg(short, long)]
        auto: bool,
        
        /// 指定事件的截止时间
        #[arg(short, long)]
        deadline: Option<String>,
        
        /// 设置事件所属的tag
        #[arg(short, long)]
        tags: Option<String>,
        
        /// 对事件添加附加信息
        #[arg(short = 'e', long)]
        description: Option<String>,

        /// 对事件添加位置信息
        #[arg(short, long)]
        location: Option<String>,
    },
    
    /// 查看待办事项
    Print {
        /// 查看特定事项的序号，留空则打印所有
        id: Option<usize>,
    },
    
    /// 对一项待办的具体内容进行修改
    Set {
        /// 需要修改待办事项的序号
        id: usize,
        
        /// 将待办事项标记为已完成
        #[arg(short, long)]
        finish: bool,
        
        /// 修改待办事项的标题
        #[arg(short, long)]
        title: Option<String>,
        
        /// 修改待办事项的截止时间
        #[arg(short, long)]
        deadline: Option<String>,
        
        /// 修改待办事项的描述
        #[arg(short = 'e', long)]
        description: Option<String>,
        
        /// 修改待办事项的地点
        #[arg(short, long)]
        location: Option<String>,
        
        /// 修改待办事项的标签
        #[arg(short = 'a', long)]
        tags: Option<String>,
        
        /// 删除待办事项
        #[arg(short, long)]
        remove: bool,
    },
    
    /// 对代办事项进行归档及归档查看
    Archive {
        /// 查看id归档的内容，留空则对已完成事项进行归档并简要打印所有已归档事项
        id: Option<usize>,
    },
    
    /// 设置todo的api-key，归档周期等
    Config {
        /// 设置API Key
        #[arg(short, long)]
        key: Option<String>,
        
        /// 设置使用的模型
        #[arg(short, long)]
        model: Option<String>,
        
        /// 设置API请求地址
        #[arg(short = 'u', long)]
        api_url: Option<String>,
    },
    
    /// 查看帮助文档
    Help,
}

pub struct CliHandler {
    data_manager: TodoDataManager,
    config_manager: ConfigManager,
}

impl CliHandler {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let todo_file = get_todo_file_path();
        let archive_file = get_archive_file_path();
        let config_file = get_config_file_path();
        
        let data_manager = TodoDataManager::new(
            &todo_file.to_string_lossy(),
            Some(&archive_file.to_string_lossy()),
        )?;
        
        let config_manager = ConfigManager::new(&config_file.to_string_lossy())?;
        
        Ok(Self {
            data_manager,
            config_manager,
        })
    }
    
    pub async fn handle_command(&mut self, command: Commands) -> Result<(), Box<dyn std::error::Error>> {
        match command {
            Commands::Add { title, auto, deadline, tags, description, location} => {
                self.handle_add(title, auto, deadline, tags, description, location).await
            }
            Commands::Print { id } => {
                self.handle_print(id)
            }
            Commands::Set { id, finish, title, deadline, description, location, tags, remove } => {
                self.handle_set(id, finish, title, deadline, description, location, tags, remove)
            }
            Commands::Archive { id } => {
                self.handle_archive(id).await
            }
            Commands::Config { key, model, api_url } => {
                self.handle_config(key, model, api_url)
            }
            Commands::Help => {
                self.handle_help()
            }
        }
    }
    
    async fn handle_add(&mut self, title: String, auto: bool, deadline: Option<String>, tags: Option<String>, description: Option<String>, location: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
        if auto {
            // 使用Agent自动处理
            match agent::get_todo_agent() {
                Ok(agent) => {
                    let (status, response) = agent.ask(&title).await;
                    if status == 200 {
                        // 解析Agent返回的JSON
                        match self.parse_agent_response(&response) {
                            Ok(todo_item) => {
                                self.data_manager.add_todo(todo_item.clone())?;
                                println!("✅ 使用AI成功添加待办事项:");
                                render_todo_item_detail(&todo_item);
                            }
                            Err(e) => {
                                eprintln!("❌ 解析AI响应失败: {}", e);
                                eprintln!("AI原始响应: {}", response);
                            }
                        }
                    } else {
                        eprintln!("❌ AI处理错误 [状态码: {}]: {}", status, response);
                    }
                }
                Err(e) => {
                    eprintln!("❌ 创建Agent失败: {}", e);
                }
            }
        } else {
            self.create_manual_todo(title, deadline, tags, description, location)?;
        }
        Ok(())
    }
    
    fn create_manual_todo(&mut self, title: String, deadline: Option<String>, tags: Option<String>, description: Option<String>, location: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
        let processed_deadline = if let Some(deadline_str) = deadline {
            process_time(&deadline_str)?
        } else {
            "null".to_string()
        };
        
        let todo_item = create_todo_item(
            title,
            description,
            Some("待处理".to_string()),
            None,
            Some(processed_deadline),
            Some("null".to_string()),
            tags,
            location
        );
        
        self.data_manager.add_todo(todo_item.clone())?;
        println!("✅ 成功添加待办事项:");
        render_todo_item_detail(&todo_item);
        Ok(())
    }
    
    fn handle_print(&self, id: Option<usize>) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(id_num) = id {
            let index = id_num - 1;
            if let Some(todo) = self.data_manager.get_todo(index) {
                render_todo_item_detail(todo);
            } else {
                eprintln!("❌ 错误: 序号 {} 对应的待办事项不存在", id_num);
            }
        } else {
            let todos = self.data_manager.get_all_todos();
            let renderer = TodoRenderer::new(todos);
            renderer.render("all");
        }
        Ok(())
    }
    
    fn handle_set(&mut self, id: usize, finish: bool, title: Option<String>, deadline: Option<String>, description: Option<String>, location: Option<String>, tags: Option<String>, remove: bool) -> Result<(), Box<dyn std::error::Error>> {
        let index = id - 1;
        
        if remove {
            match self.data_manager.remove_todo(index) {
                Ok(removed_item) => {
                    println!("✅ 已删除事项: {}", removed_item.title);
                }
                Err(e) => {
                    eprintln!("❌ 错误: 序号 {} 对应的待办事项不存在 - {}", id, e);
                }
            }
            return Ok(());
        }
        
        let mut todo = match self.data_manager.get_todo(index) {
            Some(todo) => todo.clone(),
            None => {
                eprintln!("❌ 错误: 序号 {} 对应的待办事项不存在", id);
                return Ok(());
            }
        };
        
        if finish {
            todo.status = "已完成".to_string();
            todo.complete_time = get_current_time();
        }
        
        if let Some(new_title) = title {
            todo.title = new_title;
        }
        
        if let Some(new_deadline) = deadline {
            todo.deadline = process_time(&new_deadline)?;
        }
        
        if let Some(new_description) = description {
            todo.description = new_description;
        }
        
        if let Some(new_location) = location {
            todo.location = new_location;
        }
        
        if let Some(new_tags) = tags {
            todo.tags = new_tags;
        }
        
        self.data_manager.set_todo(index, todo.clone())?;
        println!("✅ 成功更新待办事项:");
        render_todo_item_detail(&todo);
        Ok(())
    }
    
    async fn handle_archive(&mut self, id: Option<usize>) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(id_num) = id {
            let index = id_num - 1;
            if let Some(todo) = self.data_manager.get_todo(index) {
                if todo.status == "已完成" {
                    println!("📦 归档内容:");
                    render_todo_item_detail(todo);
                } else {
                    eprintln!("❌ 该事项未完成或不存在，无法归档查看。");
                }
            } else {
                eprintln!("❌ 错误: 序号 {} 对应的待办事项不存在", id_num);
            }
        } else {
            // 归档所有已完成事项
            match self.data_manager.archive_todo() {
                Ok(archived_count) => {
                    if archived_count > 0 {
                        println!("✅ 已归档 {} 个事项", archived_count);
                    } else {
                        println!("ℹ️  没有需要归档的事项");
                    }
                    
                    // 显示已归档事项
                    match self.data_manager.get_archived_todos() {
                        Ok(archived_todos) => {
                            let renderer = TodoRenderer::new(&archived_todos);
                            renderer.render("archive");
                        }
                        Err(e) => {
                            eprintln!("❌ 获取归档事项失败: {}", e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("❌ 归档失败: {}", e);
                }
            }
        }
        Ok(())
    }
    
    fn handle_config(&mut self, key: Option<String>, model: Option<String>, api_url: Option<String>) -> Result<(), Box<dyn std::error::Error>> {

        
        if let Some(api_key) = key {
            self.config_manager.set_config("api_key", &api_key, None)?;
            println!("✅ API Key 已更新");
        }
        
        if let Some(model_id) = model {
            self.config_manager.set_config("model_id", &model_id, None)?;
            println!("✅ 模型已更新");
        }
        
        if let Some(base_url) = api_url {
            self.config_manager.set_config("base_url", &base_url, None)?;
            println!("✅ API请求地址已更新");
        }
        
        
        println!("\n📋 当前配置：");
        let api_key = self.config_manager.get_config("api_key", None)
            .unwrap_or("未设置");
        let model_id = self.config_manager.get_config("model_id", None)
            .unwrap_or("未设置");
        let base_url = self.config_manager.get_config("base_url", None)
            .unwrap_or("未设置");
        
        println!("   API Key: {}", api_key);
        println!("   模型: {}", model_id);
        println!("   API请求地址: {}", base_url);
        
        Ok(())
    }
    
    fn handle_help(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("待办记事CLI - 使用说明");
        println!();
        println!("可用命令:");
        println!("  add      - 添加待办事项");
        println!("  print    - 查看待办事项");
        println!("  set      - 修改待办事项");
        println!("  archive  - 归档管理");
        println!("  config   - 配置设置");
        println!("  help     - 显示此帮助信息");
        println!();
        println!("使用 'todo <命令> --help' 查看具体命令的详细用法");
        Ok(())
    }
    
    fn parse_agent_response(&self, response: &str) -> Result<TodoItem, Box<dyn std::error::Error>> {
        // 尝试解析JSON响应
        let todo_item: TodoItem = serde_json::from_str(response)
            .map_err(|e| format!("JSON解析失败: {} - 原始内容: {}", e, response))?;
        Ok(todo_item)
    }
}

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    // 检查存储
    check_storage()?;
    
    // 解析命令行参数
    let cli = Cli::parse();
    
    // 创建处理器
    let mut handler = CliHandler::new()?;
    
    // 处理命令
    handler.handle_command(cli.command).await
}

// 便捷函数，用于在main中直接运行
pub async fn execute_from_args() {
    if let Err(e) = run().await {
        eprintln!("错误: {}", e);
        process::exit(1);
    }
}