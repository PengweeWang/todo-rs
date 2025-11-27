// data.rs
use serde::{Deserialize, Serialize};
use serde_json;
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write, Error, ErrorKind};
use std::path::{Path, PathBuf};

// 待办事项结构体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoItem {
    pub title: String,
    pub description: String,
    pub status: String,
    pub created_at: String,
    pub deadline: String,
    pub complete_time: String,
    pub tags: String,
    pub location: String,
}

impl TodoItem {
    pub fn new(title: String) -> Self {
        Self {
            title,
            description: "null".to_string(),
            status: "待办".to_string(),
            created_at: "null".to_string(),
            deadline: "null".to_string(),
            complete_time: "null".to_string(),
            tags: "null".to_string(),
            location: "null".to_string(),
        }
    }
}

// 待办事项数据管理器
pub struct TodoDataManager {
    file_path: PathBuf,
    archive_path: Option<PathBuf>,
    data: Vec<TodoItem>,
}

impl TodoDataManager {
    pub fn new(file_path: &str, archive_path: Option<&str>) -> Result<Self, Box<dyn std::error::Error>> {
        let path = PathBuf::from(file_path);
        let archive = archive_path.map(PathBuf::from);
        
        let data = Self::load_todos(&path)?;
        
        Ok(Self {
            file_path: path,
            archive_path: archive,
            data,
        })
    }
    
    fn load_todos(file_path: &Path) -> Result<Vec<TodoItem>, Box<dyn std::error::Error>> {
        if !file_path.exists() {
            println!("文件 {} 不存在", file_path.display());
            return Ok(Vec::new());
        }
        
        let file = File::open(file_path)?;
        if file.metadata()?.len() == 0 {
            return Ok(Vec::new());
        }
        
        let reader = BufReader::new(file);
        let todos: Vec<TodoItem> = serde_json::from_reader(reader)?;
        Ok(todos)
    }
    
    pub fn save_todos(&self) -> Result<(), Box<dyn std::error::Error>> {
        let file = File::create(&self.file_path)?;
        let writer = BufWriter::new(file);
        serde_json::to_writer_pretty(writer, &self.data)?;
        Ok(())
    }
    
    pub fn add_todo(&mut self, todo_item: TodoItem) -> Result<(), Box<dyn std::error::Error>> {
        self.data.push(todo_item);
        self.save_todos()?;
        Ok(())
    }
    
    pub fn set_todo(&mut self, index: usize, updated_item: TodoItem) -> Result<(), Box<dyn std::error::Error>> {
        if index < self.data.len() {
            self.data[index] = updated_item;
            self.save_todos()?;
            Ok(())
        } else {
            Err(Box::new(Error::new(ErrorKind::InvalidInput, format!("索引 {} 超出范围", index))))
        }
    }
    
    pub fn get_todo(&self, index: usize) -> Option<&TodoItem> {
        self.data.get(index)
    }
    
    pub fn get_all_todos(&self) -> &Vec<TodoItem> {
        &self.data
    }
    
    pub fn remove_todo(&mut self, index: usize) -> Result<TodoItem, Box<dyn std::error::Error>> {
        if index < self.data.len() {
            let removed_item = self.data.remove(index);
            self.save_todos()?;
            Ok(removed_item)
        } else {
            Err(Box::new(Error::new(ErrorKind::InvalidInput, format!("索引 {} 超出范围", index))))
        }
    }
    
    pub fn archive_todo(&mut self) -> Result<usize, Box<dyn std::error::Error>> {
        let archived_items: Vec<TodoItem> = self.data
            .iter()
            .filter(|item| item.status == "已完成")
            .cloned()
            .collect();
            
        if archived_items.is_empty() {
            println!("没有已完成的事项可归档");
            return Ok(0);
        }
        
        // 保存到归档文件
        if let Some(ref archive_path) = self.archive_path {
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(archive_path)?;
                
            let mut writer = BufWriter::new(file);
            for item in &archived_items {
                let json_line = serde_json::to_string(item)? + "\n";
                writer.write_all(json_line.as_bytes())?;
            }
            writer.flush()?;
        } else {
            return Err(Box::new(Error::new(ErrorKind::InvalidInput, "未设置归档文件路径")));
        }
        
        // 从当前数据中移除已归档事项
        let original_len = self.data.len();
        self.data.retain(|item| item.status != "已完成");
        let archived_count = original_len - self.data.len();
        
        self.save_todos()?;
        println!("已归档 {} 项待办事项到 {}", archived_count, self.archive_path.as_ref().unwrap().display());
        
        Ok(archived_count)
    }
    
    pub fn get_archived_todos(&self) -> Result<Vec<TodoItem>, Box<dyn std::error::Error>> {
        if let Some(ref archive_path) = self.archive_path {
            if !archive_path.exists() {
                println!("归档文件 {} 不存在", archive_path.display());
                return Ok(Vec::new());
            }
            
            let file = File::open(archive_path)?;
            let reader = BufReader::new(file);
            let mut archived_items = Vec::new();
            
            for line in reader.lines() {
                let line = line?;
                if !line.trim().is_empty() {
                    let item: TodoItem = serde_json::from_str(&line)?;
                    archived_items.push(item);
                }
            }
            
            Ok(archived_items)
        } else {
            Err(Box::new(Error::new(ErrorKind::InvalidInput, "未设置归档文件路径")))
        }
    }
}

// 配置管理器
pub struct ConfigManager {
    config_path: PathBuf,
    config_data: HashMap<String, HashMap<String, String>>,
}

impl ConfigManager {
    pub fn new(config_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let path = PathBuf::from(config_path);
        let config_data = Self::load_config(&path)?;
        
        Ok(Self {
            config_path: path,
            config_data,
        })
    }
    
    fn load_config(config_path: &Path) -> Result<HashMap<String, HashMap<String, String>>, Box<dyn std::error::Error>> {
        let mut config = HashMap::new();
        
        if !config_path.exists() {
            return Ok(config);
        }
        
        let content = fs::read_to_string(config_path)?;
        let mut current_section = "default".to_string();
        
        for line in content.lines() {
            let line = line.trim();
            
            if line.is_empty() {
                continue;
            }
            
            // 处理节 [section]
            if line.starts_with('[') && line.ends_with(']') {
                current_section = line[1..line.len()-1].to_string();
                continue;
            }
            
            // 处理键值对
            if let Some(sep_pos) = line.find('=') {
                let key = line[..sep_pos].trim().to_string();
                let value = line[sep_pos+1..].trim().to_string();
                
                config.entry(current_section.clone())
                    .or_insert_with(HashMap::new)
                    .insert(key, value);
            }
        }
        
        Ok(config)
    }
    
    pub fn get_config(&self, option: &str, section: Option<&str>) -> Option<&str> {
        let section_name = section.unwrap_or("default");
        self.config_data
            .get(section_name)
            .and_then(|section_map| section_map.get(option))
            .map(|s| s.as_str())
    }
    
    pub fn set_config(&mut self, option: &str, value: &str, section: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
        let section_name = section.unwrap_or("default").to_string();
        
        let section_map = self.config_data.entry(section_name.clone()).or_insert_with(HashMap::new);
        section_map.insert(option.to_string(), value.to_string());
        
        self.save_config()?;
        Ok(())
    }
    
    fn save_config(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut content = String::new();
        
        for (section, options) in &self.config_data {
            content.push_str(&format!("[{}]\n", section));
            
            for (key, value) in options {
                content.push_str(&format!("{} = {}\n", key, value));
            }
            
            content.push('\n');
        }
        
        fs::write(&self.config_path, content)?;
        Ok(())
    }
    
    // 便捷方法
    pub fn api_key(&self) -> Option<&str> {
        self.get_config("api_key", None)
    }
    
    pub fn base_url(&self) -> Option<&str> {
        self.get_config("base_url", None)
    }
    
    pub fn model_id(&self) -> Option<&str> {
        self.get_config("model_id", None)
    }
}