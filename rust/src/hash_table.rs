use crate::container::Container;
use std::any::Any;

pub struct HashTable {
    table: Vec<Option<String>>,
    capacity: usize,
    size: usize,
    method: i32,
}

impl HashTable {
    pub fn new(cap: usize, m: i32) -> Self {
        HashTable { table: vec![None; cap], capacity: cap, size: 0, method: m }
    }

    fn hash1(&self, key: &str) -> usize {
        let mut h: usize = 0;
        for c in key.bytes() {
            h = h.wrapping_mul(31).wrapping_add(c as usize);
        }
        h % self.capacity
    }

    fn hash2(&self, key: &str) -> usize {
        let mut h: usize = 0;
        for c in key.bytes() {
            h = h.wrapping_mul(37).wrapping_add(c as usize);
        }
        let step = (self.capacity - 1) - (h % (self.capacity - 1));
        if step == 0 { 1 } else { step }
    }

    pub fn add(&mut self, key: String) {
        if self.size >= self.capacity { return; }
        let mut idx = self.hash1(&key);
        let step = if self.method == 2 { self.hash2(&key) } else { 1 };
        let start_idx = idx;

        while let Some(ref k) = self.table[idx] {
            if k == &key { return; }
            idx = (idx + step) % self.capacity;
            if idx == start_idx { return; }
        }

        self.table[idx] = Some(key);
        self.size += 1;
    }

    pub fn contains(&self, key: &str) -> bool {
        let mut idx = self.hash1(key);
        let step = if self.method == 2 { self.hash2(key) } else { 1 };
        let start_idx = idx;

        while let Some(ref k) = self.table[idx] {
            if k == key { return true; }
            idx = (idx + step) % self.capacity;
            if idx == start_idx { break; }
        }
        false
    }

    pub fn remove(&mut self, key: &str) {
        let mut idx = self.hash1(key);
        let step = if self.method == 2 { self.hash2(key) } else { 1 };
        let start_idx = idx;

        while let Some(ref k) = self.table[idx] {
            if k == key {
                self.table[idx] = None;
                self.size -= 1;
                return;
            }
            idx = (idx + step) % self.capacity;
            if idx == start_idx { break; }
        }
    }

    pub fn print(&self) {
        for k in &self.table {
            if let Some(s) = k {
                print!("{} ", s);
            }
        }
        println!();
    }

    pub fn length_of_longest_substring(&mut self, s: &str) -> usize {
        self.table = vec![None; self.capacity];
        self.size = 0;
        let mut max_len = 0;
        let mut left = 0;
        let chars: Vec<char> = s.chars().collect();

        for right in 0..chars.len() {
            let c_str = chars[right].to_string();
            while self.contains(&c_str) {
                let l_str = chars[left].to_string();
                self.remove(&l_str);
                left += 1;
            }
            self.add(c_str);
            if right - left + 1 > max_len {
                max_len = right - left + 1;
            }
        }
        max_len
    }

    pub fn save_text(&self, path: &str) {
        let mut out = String::new();
        out.push_str(&format!("{}\n", self.size));
        for k in &self.table {
            if let Some(s) = k {
                out.push_str(&format!("{}\n", s));
            }
        }
        std::fs::write(path, out).unwrap();
    }

    pub fn load_text(path: &str) -> Self {
        let content = std::fs::read_to_string(path).unwrap_or_default();
        let mut lines = content.lines();
        let n: usize = lines.next().unwrap_or("0").parse().unwrap_or(0);
        let mut h = HashTable::new(10007, 1);
        for _ in 0..n {
            if let Some(line) = lines.next() {
                h.add(line.to_string());
            }
        }
        h
    }

    pub fn save_binary(&self, path: &str) {
        let mut buf: Vec<u8> = Vec::new();
        buf.extend_from_slice(&self.method.to_le_bytes());
        buf.extend_from_slice(&(self.size as u64).to_le_bytes());
        for k in &self.table {
            if let Some(s) = k {
                buf.extend_from_slice(&(s.len() as u64).to_le_bytes());
                buf.extend_from_slice(s.as_bytes());
            }
        }
        std::fs::write(path, buf).unwrap();
    }

    pub fn load_binary(path: &str) -> Self {
        let buf = std::fs::read(path).unwrap_or_default();
        if buf.len() < 12 { return HashTable::new(10007, 1); }
        let mut a4 = [0u8; 4];
        a4.copy_from_slice(&buf[0..4]);
        let method = i32::from_le_bytes(a4);
        let mut a8 = [0u8; 8];
        a8.copy_from_slice(&buf[4..12]);
        let n = u64::from_le_bytes(a8) as usize;
        let cap = std::cmp::max(10007, n * 2 + 1);
        let mut h = HashTable::new(cap, method);
        let mut off = 12usize;
        for _ in 0..n {
            if off + 8 > buf.len() { break; }
            a8.copy_from_slice(&buf[off..off + 8]);
            let len = u64::from_le_bytes(a8) as usize;
            off += 8;
            if off + len > buf.len() { break; }
            h.add(String::from_utf8_lossy(&buf[off..off + len]).to_string());
            off += len;
        }
        h
    }
}

impl Container for HashTable {
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
}
