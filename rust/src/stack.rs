use crate::container::Container;
use std::any::Any;

pub struct Stack {
    pub data: Vec<String>,
}

impl Stack {
    pub fn new() -> Self { Stack { data: Vec::new() } }
    pub fn push(&mut self, v: String) { self.data.push(v); }
    pub fn pop(&mut self) -> Option<String> { self.data.pop() }
    pub fn print(&self) { for x in self.data.iter().rev() { print!("{} ", x); } println!(); }
    pub fn peek(&self) -> Option<&String> { self.data.last() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }
    pub fn find(&self, v: &str) -> bool { self.data.iter().any(|x| x == v) }

    pub fn validate_xml(s: &str) -> bool {
        let mut st = Stack::new();
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] != b'<' { return false; }
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] != b'>' { j += 1; }
            if j == bytes.len() { return false; }
            let body = &s[i+1..j];
            
            if body.starts_with('/') {
                let name = &body[1..];
                if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase()) { return false; }
                if st.is_empty() { return false; }
                if st.peek().unwrap() != name { return false; }
                st.pop();
            } else {
                if body.is_empty() || !body.chars().all(|c| c.is_ascii_lowercase()) { return false; }
                st.push(body.to_string());
            }
            i = j + 1;
        }
        st.is_empty()
    }

    pub fn fix_xml(broken: &str) -> String {
        if Stack::validate_xml(broken) { return broken.to_string(); }
        let alphabet = b"abcdefghijklmnopqrstuvwxyz<>/";
        let mut answer = String::new();
        let mut found = 0;
        let bytes = broken.as_bytes();

        for pos in 0..bytes.len() {
            for &c in alphabet {
                if c == bytes[pos] { continue; }
                let mut t = bytes.to_vec();
                t[pos] = c;
                let t_str = String::from_utf8(t).unwrap();
                if Stack::validate_xml(&t_str) {
                    if found == 0 { answer = t_str; }
                    found += 1;
                }
            }
        }
        if found > 0 { answer } else { "Incorrect".to_string() }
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
        Stack { data }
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
        if buf.len() < 8 { return Stack { data }; }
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
        Stack { data }
    }
}

impl Container for Stack {
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
}
