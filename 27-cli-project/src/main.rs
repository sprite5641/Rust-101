use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "todo", about = "Todo CLI ตัวเล็ก ๆ สำหรับเรียน Rust")]
struct Cli {
    #[arg(long, default_value = "todos.json")]
    file: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Add {
        text: String,
    },
    List,
    Done {
        id: usize,
    },
    Remove {
        id: usize,
    },
}

#[derive(Debug, Serialize, Deserialize)]
struct Todo {
    id: usize,
    text: String,
    done: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct TodoList {
    items: Vec<Todo>,
    next_id: usize,
}

impl TodoList {
    fn load(path: &PathBuf) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let data = fs::read_to_string(path)
            .with_context(|| format!("อ่านไฟล์ {} ไม่สำเร็จ", path.display()))?;
        let list = serde_json::from_str(&data).context("parse JSON ไม่สำเร็จ")?;
        Ok(list)
    }

    fn save(&self, path: &PathBuf) -> Result<()> {
        let data = serde_json::to_string_pretty(self)?;
        fs::write(path, data)
            .with_context(|| format!("เขียนไฟล์ {} ไม่สำเร็จ", path.display()))?;
        Ok(())
    }

    fn add(&mut self, text: String) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(Todo {
            id,
            text,
            done: false,
        });
        id
    }

    fn mark_done(&mut self, id: usize) -> Result<()> {
        let todo = self
            .items
            .iter_mut()
            .find(|t| t.id == id)
            .with_context(|| format!("ไม่พบ todo id {}", id))?;
        todo.done = true;
        Ok(())
    }

    fn remove(&mut self, id: usize) -> Result<()> {
        let pos = self
            .items
            .iter()
            .position(|t| t.id == id)
            .with_context(|| format!("ไม่พบ todo id {}", id))?;
        self.items.remove(pos);
        Ok(())
    }

    fn print(&self) {
        if self.items.is_empty() {
            println!("(ว่าง — ยังไม่มี todo)");
            return;
        }
        for todo in &self.items {
            let mark = if todo.done { "[x]" } else { "[ ]" };
            println!("{} {} - {}", mark, todo.id, todo.text);
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut list = TodoList::load(&cli.file)?;

    match cli.command {
        Command::Add { text } => {
            let id = list.add(text);
            list.save(&cli.file)?;
            println!("เพิ่มแล้ว id = {}", id);
        }
        Command::List => list.print(),
        Command::Done { id } => {
            list.mark_done(id)?;
            list.save(&cli.file)?;
            println!("ทำเสร็จแล้ว id = {}", id);
        }
        Command::Remove { id } => {
            list.remove(id)?;
            list.save(&cli.file)?;
            println!("ลบแล้ว id = {}", id);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_increments_next_id() {
        let mut list = TodoList::default();
        let a = list.add("เรียน Rust".into());
        let b = list.add("ฝึกเขียนโค้ด".into());
        assert_eq!(a, 0);
        assert_eq!(b, 1);
        assert_eq!(list.items.len(), 2);
    }

    #[test]
    fn mark_done_changes_status() {
        let mut list = TodoList::default();
        let id = list.add("ทำการบ้าน".into());
        list.mark_done(id).unwrap();
        assert!(list.items[0].done);
    }

    #[test]
    fn remove_deletes_item() {
        let mut list = TodoList::default();
        let id = list.add("ทำการบ้าน".into());
        list.remove(id).unwrap();
        assert!(list.items.is_empty());
    }

    #[test]
    fn done_unknown_id_errors() {
        let mut list = TodoList::default();
        assert!(list.mark_done(999).is_err());
    }
}
