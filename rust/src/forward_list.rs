use crate::container::Container;
use std::any::Any;

struct FNode {
    data: String,
    next: Option<Box<FNode>>,
}

pub struct ForwardList {
    head: Option<Box<FNode>>,
    pub size: usize,
}

impl ForwardList {
    pub fn new() -> Self {
        ForwardList { head: None, size: 0 }
    }

    pub fn push_head(&mut self, v: String) {
        self.head = Some(Box::new(FNode { data: v, next: self.head.take() }));
        self.size += 1;
    }

    pub fn push_tail(&mut self, v: String) {
        let n = Box::new(FNode { data: v, next: None });
        if self.head.is_none() {
            self.head = Some(n);
        } else {
            let mut cur = self.head.as_mut().unwrap();
            while cur.next.is_some() { cur = cur.next.as_mut().unwrap(); }
            cur.next = Some(n);
        }
        self.size += 1;
    }

    pub fn push_before(&mut self, target: &str, v: String) {
        if self.head.is_none() { println!("Список пуст"); return; }
        if self.head.as_ref().unwrap().data == target {
            self.push_head(v);
            return;
        }
        let mut cur = self.head.as_mut().unwrap();
        while cur.next.is_some() {
            if cur.next.as_ref().unwrap().data == target {
                cur.next = Some(Box::new(FNode { data: v, next: cur.next.take() }));
                self.size += 1;
                return;
            }
            cur = cur.next.as_mut().unwrap();
        }
        println!("Не найдено");
    }

    pub fn push_after(&mut self, target: &str, v: String) {
        let mut cur = self.head.as_mut();
        while let Some(node) = cur {
            if node.data == target {
                node.next = Some(Box::new(FNode { data: v, next: node.next.take() }));
                self.size += 1;
                return;
            }
            cur = node.next.as_mut();
        }
        println!("Не найдено");
    }

    pub fn pop_head(&mut self) -> Option<String> {
        if self.head.is_none() { println!("Список пуст"); return None; }
        let old = self.head.take().unwrap();
        self.head = old.next;
        self.size -= 1;
        Some(old.data)
    }

    pub fn pop_tail(&mut self) -> Option<String> {
        if self.head.is_none() { println!("Список пуст"); return None; }
        if self.head.as_ref().unwrap().next.is_none() {
            return self.pop_head();
        }
        let mut cur = self.head.as_mut().unwrap();
        while cur.next.as_ref().map_or(false, |n| n.next.is_some()) {
            cur = cur.next.as_mut().unwrap();
        }
        let removed = cur.next.take().unwrap();
        self.size -= 1;
        Some(removed.data)
    }

    pub fn pop_before(&mut self, target: &str) -> Option<String> {
        if self.head.is_none() { println!("Список пуст"); return None; }
        if self.head.as_ref().unwrap().data == target {
            println!("Нечего удалять");
            return None;
        }

        if self.head.as_ref().unwrap().next.as_ref().map_or(false, |n| n.data == target) {
            return self.pop_head();
        }
       
        let mut cur = self.head.as_mut().unwrap();
        while cur.next.is_some() {
            let need_remove = cur.next.as_ref().unwrap().next.as_ref()
                .map_or(false, |nn| nn.data == target);
            if need_remove {
                let removed = cur.next.take().unwrap();
                cur.next = removed.next;
                self.size -= 1;
                return Some(removed.data);
            }
            cur = cur.next.as_mut().unwrap();
        }
        println!("Не найдено");
        None
    }

    pub fn pop_after(&mut self, target: &str) -> Option<String> {
        let mut cur = self.head.as_mut();
        while let Some(node) = cur {
            if node.data == target {
                if node.next.is_none() {
                    println!("Нечего удалять");
                    return None;
                }
                let removed = node.next.take().unwrap();
                node.next = removed.next;
                self.size -= 1;
                return Some(removed.data);
            }
            cur = node.next.as_mut();
        }
        println!("Не найдено");
        None
    }

    pub fn pop_value(&mut self, v: &str) -> Option<String> {
        if self.head.is_none() { return None; }
        if self.head.as_ref().unwrap().data == v {
            return self.pop_head();
        }
        let mut cur = self.head.as_mut().unwrap();
        while cur.next.is_some() {
            if cur.next.as_ref().unwrap().data == v {
                let removed = cur.next.take().unwrap();
                cur.next = removed.next;
                self.size -= 1;
                return Some(removed.data);
            }
            cur = cur.next.as_mut().unwrap();
        }
        None
    }

    pub fn find(&self, v: &str) -> bool {
        let mut cur = self.head.as_ref();
        while let Some(n) = cur {
            if n.data == v { return true; }
            cur = n.next.as_ref();
        }
        false
    }

    pub fn print(&self) {
        let mut cur = self.head.as_ref();
        while let Some(n) = cur { print!("{} ", n.data); cur = n.next.as_ref(); }
        println!();
    }

    pub fn print_reverse(&self) {
        for x in self.get_all().iter().rev() { print!("{} ", x); }
        println!();
    }

    pub fn print_every_second(&self) {
        let mut cur = self.head.as_ref();
        let mut i = 0;
        while let Some(n) = cur {
            if i % 2 == 0 { print!("{} ", n.data); }
            cur = n.next.as_ref();
            i += 1;
        }
        println!();
    }

    pub fn get_all(&self) -> Vec<String> {
        let mut res = Vec::new();
        let mut cur = self.head.as_ref();
        while let Some(n) = cur { res.push(n.data.clone()); cur = n.next.as_ref(); }
        res
    }

    pub fn save_text(&self, path: &str) {
        let items = self.get_all();
        let mut out = String::new();
        out.push_str(&format!("{}\n", items.len()));
        for x in items { out.push_str(&format!("{}\n", x)); }
        std::fs::write(path, out).unwrap();
    }

    pub fn load_text(path: &str) -> Self {
        let content = std::fs::read_to_string(path).unwrap_or_default();
        let mut lines = content.lines();
        let n: usize = lines.next().unwrap_or("0").parse().unwrap_or(0);
        let mut f = ForwardList::new();
        for _ in 0..n { if let Some(line) = lines.next() { f.push_tail(line.to_string()); } }
        f
    }

    pub fn save_binary(&self, path: &str) {
        let items = self.get_all();
        let mut buf: Vec<u8> = Vec::new();
        buf.extend_from_slice(&(items.len() as u64).to_le_bytes());
        for x in &items {
            buf.extend_from_slice(&(x.len() as u64).to_le_bytes());
            buf.extend_from_slice(x.as_bytes());
        }
        std::fs::write(path, buf).unwrap();
    }

    pub fn load_binary(path: &str) -> Self {
        let buf = std::fs::read(path).unwrap_or_default();
        let mut f = ForwardList::new();
        if buf.len() < 8 { return f; }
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
            f.push_tail(String::from_utf8_lossy(&buf[off..off + len]).to_string());
            off += len;
        }
        f
    }
}

impl Container for ForwardList {
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
}