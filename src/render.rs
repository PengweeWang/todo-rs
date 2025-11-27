// render.rs
use chrono::{Local, NaiveDateTime};
use std::collections::HashMap;

use crate::data::TodoItem;

// 颜色常量（模拟colorama）
pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const WHITE: &str = "\x1b[37m";
pub const RED: &str = "\x1b[31m";
pub const GREEN: &str = "\x1b[32m";
pub const YELLOW: &str = "\x1b[33m";
pub const BLUE: &str = "\x1b[34m";
pub const MAGENTA: &str = "\x1b[35m";
pub const CYAN: &str = "\x1b[36m";
pub const LIGHT_BLACK: &str = "\x1b[90m";

pub struct TodoRenderer<'a> {
    pub todos: &'a [TodoItem],
}

#[derive(Debug, Clone)]
pub struct CategorizedTodo {
    pub todo: TodoItem,
    pub emoji: String,
    pub color: &'static str,
    pub original_index: usize,
}

impl<'a> TodoRenderer<'a> {
    pub fn new(todos: &'a [TodoItem]) -> Self {
        Self { todos }
    }

    pub fn get_status_emoji(&self, status: &str, deadline: &str, complete_time: &str) -> (String, &'static str) {
        // 如果已完成且有完成时间
        if complete_time != "null" && !complete_time.is_empty() {
            return ("✅".to_string(), GREEN);
        }

        // 解析截止时间
        if deadline != "null" && !deadline.is_empty() {
            if let Ok(deadline_dt) = NaiveDateTime::parse_from_str(deadline, "%Y-%m-%d %H:%M") {
                let current_time = Local::now().naive_local();
                
                if status == "待处理" || status == "待办" {
                    if current_time > deadline_dt {
                        return ("❌".to_string(), RED); // 已超时未完成
                    } else {
                        return ("⏩".to_string(), BLUE); // 进行中
                    }
                }
            }
        }

        // 已完成状态
        if status == "已完成" {
            return ("✅".to_string(), GREEN);
        }

        // 默认情况
        ("⏩".to_string(), BLUE)
    }

    pub fn categorize_todos(&self) -> HashMap<String, Vec<CategorizedTodo>> {
        let mut categories = HashMap::new();
        categories.insert("ToDo".to_string(), Vec::new());
        categories.insert("Finished".to_string(), Vec::new());
        categories.insert("Unfinished".to_string(), Vec::new());

        for (i, todo) in self.todos.iter().enumerate() {
            let (emoji, color) = self.get_status_emoji(&todo.status, &todo.deadline, &todo.complete_time);
            
            let categorized_todo = CategorizedTodo {
                todo: todo.clone(),
                emoji: emoji.clone(),
                color,
                original_index: i,
            };

            if emoji == "✅" {
                categories.get_mut("Finished").unwrap().push(categorized_todo);
            } else if emoji == "❌" {
                categories.get_mut("Unfinished").unwrap().push(categorized_todo);
            } else {
                categories.get_mut("ToDo").unwrap().push(categorized_todo);
            }
        }

        categories
    }

    pub fn format_time(&self, time_str: &str) -> String {
        if time_str == "null" || time_str.is_empty() {
            return "未设置".to_string();
        }
        
        match NaiveDateTime::parse_from_str(time_str, "%Y-%m-%d %H:%M") {
            Ok(dt) => dt.format("%m-%d %H:%M").to_string(),
            Err(_) => time_str.to_string(),
        }
    }

    pub fn render_todo_item(&self, categorized_todo: &CategorizedTodo) -> String {
        let todo = &categorized_todo.todo;
        let emoji = &categorized_todo.emoji;
        let color = categorized_todo.color;
        
        let title = &todo.title;
        let tags = if todo.tags != "null" { &todo.tags } else { "" };
        let location = if todo.location != "null" { &todo.location } else { "" };
        let deadline = self.format_time(&todo.deadline);

        let mut parts = Vec::new();
        
        // 标题部分
        parts.push(format!("{}{} {}{}{}{}", 
            color, emoji, BOLD, WHITE, title, RESET));
        
        // 标签
        if !tags.is_empty() {
            parts.push(format!("{}@{}{}{}", YELLOW, tags, RESET, WHITE));
        }
        
        // 截止时间
        parts.push(format!("{}@end: {}{}", CYAN, deadline, RESET));
        
        // 地点
        if !location.is_empty() {
            parts.push(format!("{}📍 {}{}", MAGENTA, location, RESET));
        }

        format!("{}{}", color, parts.join(" "))
    }

    pub fn render_section_header(&self, title: &str, emoji: &str, color: &str) {
        println!("{}{}{} {}", BOLD, color, emoji, title);
    }

    pub fn render(&self, category: &str) {
        let categories = self.categorize_todos();
        
        println!();

        // 渲染 ToDo 部分
        if let Some(todo_list) = categories.get("ToDo") {
            if !todo_list.is_empty() {
                self.render_section_header("ToDo", "📝", BLUE);
                for categorized_todo in todo_list {
                    let original_num = categorized_todo.original_index + 1;
                    println!("  {}{:2}.{} {}", 
                        WHITE, original_num, RESET, 
                        self.render_todo_item(categorized_todo));
                }
                println!();
            } else if category == "all" {
                println!("  {}🎉 暂无进行中的任务{}", GREEN, RESET);
                println!();
            }
        }

        // 渲染 Finished 部分
        if let Some(finished_list) = categories.get("Finished") {
            if !finished_list.is_empty() {
                self.render_section_header("Finished", "✅", GREEN);
                for categorized_todo in finished_list {
                    let original_num = categorized_todo.original_index + 1;
                    println!("  {}{:2}.{} {}", 
                        WHITE, original_num, RESET, 
                        self.render_todo_item(categorized_todo));
                }
                println!();
            }
        }

        // 渲染 Unfinished 部分
        if let Some(unfinished_list) = categories.get("Unfinished") {
            if !unfinished_list.is_empty() {
                self.render_section_header("Unfinished", "❌", RED);
                for categorized_todo in unfinished_list {
                    let original_num = categorized_todo.original_index + 1;
                    println!("  {}{:2}.{} {}", 
                        WHITE, original_num, RESET, 
                        self.render_todo_item(categorized_todo));
                }
                println!();
            }
        }
    }

    pub fn render_todo_detail(&self, todo: &TodoItem) {
        println!("{}{}📋 任务详情{}", CYAN, BOLD, RESET);
        println!();

        // 标题
        println!("📝 {}标题：{}{}", GREEN, WHITE, todo.title);

        // 描述
        println!("📝 {}描述：{}{}", GREEN, WHITE, todo.description);

        // 状态（颜色区分）
        let status_color = if todo.status == "已完成" { GREEN } else { YELLOW };
        println!("⏳ {}状态：{}{}", GREEN, status_color, todo.status);

        // 创建时间
        let created_at_display = if todo.created_at != "null" { 
            &todo.created_at 
        } else { 
            "未设置" 
        };
        println!("🕒 {}创建时间：{}{}", GREEN, BLUE, created_at_display);

        // 截止日期
        let deadline_color = if todo.deadline != "null" { RED } else { LIGHT_BLACK };
        let deadline_display = if todo.deadline != "null" { 
            &todo.deadline 
        } else { 
            "未设置" 
        };
        println!("⏰ {}截止日期：{}{}", GREEN, deadline_color, deadline_display);

        // 完成时间
        let complete_text = if todo.complete_time != "null" { 
            &todo.complete_time 
        } else { 
            "未完成" 
        };
        let complete_color = if todo.complete_time != "null" { GREEN } else { LIGHT_BLACK };
        println!("✅ {}完成时间：{}{}", GREEN, complete_color, complete_text);

        // 标签
        let tags_display = if todo.tags != "null" { 
            &todo.tags 
        } else { 
            "无" 
        };
        println!("🏷️ {}标签：{}{}", GREEN, WHITE, tags_display);

        // 地点
        let loc_text = if todo.location != "null" { 
            &todo.location 
        } else { 
            "未指定" 
        };
        let loc_color = if todo.location != "null" { CYAN } else { LIGHT_BLACK };
        println!("📍 {}地点：{}{}", GREEN, loc_color, loc_text);
    }
}

// 便捷函数
pub fn render_todo_item_detail(todo: &TodoItem) {
    let renderer = TodoRenderer { todos: &[] };
    renderer.render_todo_detail(todo);
}