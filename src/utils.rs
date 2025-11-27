// utils.rs
use chrono::{Local, NaiveDateTime};
use std::fs;
use std::path::{PathBuf};
use dirs;

use crate::data::TodoItem;

// 文件路径常量
pub const STORAGE_FILE: &str = "todo.json";
pub const ARCHIVE_FILE: &str = "archive.json";
pub const CONFIG_FILE: &str = "config.ini";

pub fn get_storage_path() -> PathBuf {
    if let Some(mut home_dir) = dirs::home_dir() {
        home_dir.push(".local");
        home_dir.push("share");
        home_dir.push("td");
        home_dir
    } else {
        PathBuf::from(".") // 回退到当前目录
    }
}

pub fn get_todo_file_path() -> PathBuf {
    let mut path = get_storage_path();
    path.push(STORAGE_FILE);
    path
}

pub fn get_archive_file_path() -> PathBuf {
    let mut path = get_storage_path();
    path.push(ARCHIVE_FILE);
    path
}

pub fn get_config_file_path() -> PathBuf {
    let mut path = get_storage_path();
    path.push(CONFIG_FILE);
    path
}

pub fn get_current_time() -> String {
    Local::now().format("%Y-%m-%d %H:%M").to_string()
}

pub fn create_todo_item(
    title: String,
    description: Option<String>,
    status: Option<String>,
    create_time: Option<String>,
    deadline: Option<String>,
    complete_time: Option<String>,
    tags: Option<String>,
    location: Option<String>,
) -> TodoItem {
    TodoItem {
        title,
        description: description.unwrap_or_else(|| "".to_string()),
        status: status.unwrap_or_else(|| "待办".to_string()),
        created_at: create_time.unwrap_or_else(get_current_time),
        deadline: deadline.unwrap_or_else(|| "null".to_string()),
        complete_time: complete_time.unwrap_or_else(|| "null".to_string()),
        tags: tags.unwrap_or_else(|| "".to_string()),
        location: location.unwrap_or_else(|| "".to_string()),
    }
}

pub fn check_storage() -> Result<(), Box<dyn std::error::Error>> {
    let td_dir = get_storage_path();
    let todo_file = get_todo_file_path();
    let archive_file = get_archive_file_path();
    let config_file = get_config_file_path();

    // 创建主目录
    fs::create_dir_all(&td_dir)?;
    
    // 创建配置文件（如果不存在）
    if !config_file.exists() {
        fs::File::create(&config_file)?;
    }
    
    // 创建todo.json文件（如果不存在）
    if !todo_file.exists() {
        fs::File::create(&todo_file)?;
    }
    
    // 创建archive.json文件（如果不存在）
    if !archive_file.exists() {
        fs::File::create(&archive_file)?;
    }
    
    Ok(())
}

pub fn process_time(natural_time: &str) -> Result<String, Box<dyn std::error::Error>> {
    // 检查输入格式
    if !natural_time.contains('-') {
        return Err("时间格式不正确，缺少 '-' 分隔符".into());
    }

    let parts: Vec<&str> = natural_time.splitn(2, '-').collect();
    if parts.len() != 2 {
        return Err("时间格式不正确，无法分割月日和时分部分".into());
    }

    let month_day_part = parts[0];
    let hour_minute_part = parts[1];

    // 处理月日部分
    let (month, day) = format_month_day(month_day_part)?;
    
    // 处理时分部分
    let (hour, minute) = format_hour_minute(hour_minute_part)?;
    
    // 获取当前年份
    let current_year = Local::now().format("%Y").to_string();
    
    // 验证日期时间是否有效
    let datetime_str = format!("{}-{}-{} {}:{}", current_year, month, day, hour, minute);
    NaiveDateTime::parse_from_str(&datetime_str, "%Y-%m-%d %H:%M")?;
    
    Ok(datetime_str)
}

fn format_month_day(part: &str) -> Result<(String, String), Box<dyn std::error::Error>> {
    // 统一分隔符为 .
    let normalized = part.replace(':', ".")
        .replace('：', ".")
        .replace('/', ".")
        .replace('\\', ".");

    let parts: Vec<&str> = normalized.split('.').collect();
    if parts.len() != 2 {
        return Err("月日格式不正确，应为 '月.日' 格式".into());
    }

    let month = parts[0].trim();
    let day = parts[1].trim();

    // 验证月份和日期
    let month_num: u32 = month.parse()?;
    let day_num: u32 = day.parse()?;

    if month_num < 1 || month_num > 12 {
        return Err("月份必须在 1-12 之间".into());
    }
    if day_num < 1 || day_num > 31 {
        return Err("日期必须在 1-31 之间".into());
    }

    Ok((format!("{:02}", month_num), format!("{:02}", day_num)))
}

fn format_hour_minute(part: &str) -> Result<(String, String), Box<dyn std::error::Error>> {
    // 统一分隔符为 :
    let normalized = part.replace('.', ":")
        .replace('：', ":")
        .replace('/', ":")
        .replace('\\', ":");

    let parts: Vec<&str> = normalized.split(':').collect();
    if parts.len() != 2 {
        return Err("时分格式不正确，应为 '时:分' 格式".into());
    }

    let hour = parts[0].trim();
    let minute = parts[1].trim();

    // 验证小时和分钟
    let hour_num: u32 = hour.parse()?;
    let minute_num: u32 = minute.parse()?;

    if hour_num > 23 {
        return Err("小时必须在 0-23 之间".into());
    }
    if minute_num > 59 {
        return Err("分钟必须在 0-59 之间".into());
    }

    Ok((format!("{:02}", hour_num), format!("{:02}", minute_num)))
}