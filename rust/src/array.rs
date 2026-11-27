use crate::container::Container;
use std::any::Any;

pub struct Array {
    pub data: Vec<String>,
}

impl Array {
    pub fn new() -> Self { Array { data: Vec::new() } }
    pub fn push(&mut self, v: String) { self.data.push(v); }

    pub fn insert(&mut self, index: usize, v: String) -> bool {
        if index > self.data.len() {
            println!("Индекс вне диапазона");
            return false;
        }
        self.data.insert(index, v);
        true
    }

    pub fn get(&self, index: usize) -> Option<&String> {
        self.data.get(index)
    }

    pub fn remove(&mut self, index: usize) -> Option<String> {
        if index >= self.data.len() {
            println!("Индекс вне диапазона");
            return None;
        }
        Some(self.data.remove(index))
    }

    pub fn set(&mut self, index: usize, v: String) -> bool {
        if index >= self.data.len() {
            println!("Индекс вне диапазона");
            return false;
        }
        self.data[index] = v;
        true
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn print(&self) { for x in &self.data { print!("{} ", x); } println!(); }
    pub fn find(&self, v: &str) -> bool { self.data.iter().any(|x| x == v) }

    pub fn print_subarrays(&self) {
        let n = self.data.len();
        print!("[");
        let mut first_global = true;
        for len in 0..=n {
            for mask in 0..(1 << n) {
                let mut count = 0;
                for i in 0..n { if (mask & (1 << i)) != 0 { count += 1; } }
                if count == len {
                    if !first_global { print!(", "); }
                    first_global = false;
                    print!("{{");
                    let mut first_inner = true;
                    for i in 0..n {
                        if (mask & (1 << i)) != 0 {
                            if !first_inner { print!(", "); }
                            print!("{}", self.data[i]);
                            first_inner = false;
                        }
                    }
                    print!("}}");
                }
            }
        }
        println!("]");
    }

    pub fn save_text(&self, path: &str) {
        let mut out = String::new();
        out.push_str(&format!("{}\n", self.data.len()));
        for x in &self.data { out.push_str(&format!("{}\n", x)); }
        std::fs::write(path, out).unwrap();
    }

    pub fn load_text(path: &str) -> Self {
        let content = std::fs::read_to_string(path).unwrap_or_default();
        let mut lines = content.lines();
        let n: usize = lines.next().unwrap_or("0").parse().unwrap_or(0);
        let mut data = Vec::new();
        for _ in 0..n { if let Some(line) = lines.next() { data.push(line.to_string()); } }
        Array { data }
    }

    pub fn save_binary(&self, path: &str) {
        let mut buf: Vec<u8> = Vec::new();
        buf.extend_from_slice(&(self.data.len() as u64).to_le_bytes());
        for x in &self.data {
            buf.extend_from_slice(&(x.len() as u64).to_le_bytes());
            buf.extend_from_slice(x.as_bytes());
        }
        std::fs::write(path, buf).unwrap();
    }

    pub fn load_binary(path: &str) -> Self {
        let buf = std::fs::read(path).unwrap_or_default();
        let mut data = Vec::new();
        if buf.len() < 8 { return Array { data }; }
        let mut a8 = [0u8; 8];
        a8.copy_from_slice(&buf[0..8]);
        let n = u64::from_le_bytes(a8) as usize;
        let mut off = 8usize;
        for _ in 0..n {
            if off + 8 > buf.len() { break; }
            a8.copy_from_slice(&buf[off..off + 8]);
            let len = u64::from_le_bytes(a8) as usize;
            off += 8;
            if off + len > buf.len() { break; }
            data.push(String::from_utf8_lossy(&buf[off..off + len]).to_string());
            off += len;
        }
        Array { data }
    }
}

impl Container for Array {
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
}