use crate::container::Container;
use std::any::Any;
use std::collections::VecDeque;

struct TNode {
    data: String,
    left: Option<Box<TNode>>,
    right: Option<Box<TNode>>,
    height: i32,
}

impl TNode {
    fn new(data: String) -> Self {
        TNode {
            data,
            left: None,
            right: None,
            height: 1,
        }
    }

    fn update_height(&mut self) {
        let lh = self.left.as_ref().map_or(0, |n| n.height);
        let rh = self.right.as_ref().map_or(0, |n| n.height);
        self.height = 1 + lh.max(rh);
    }

    fn balance_factor(&self) -> i32 {
        let lh = self.left.as_ref().map_or(0, |n| n.height);
        let rh = self.right.as_ref().map_or(0, |n| n.height);
        lh - rh
    }
}

pub struct AVLTree {
    root: Option<Box<TNode>>,
}

pub type BST = AVLTree;

impl AVLTree {
    pub fn new() -> Self {
        AVLTree { root: None }
    }

    fn rotate_right(mut y: Box<TNode>) -> Box<TNode> {
        let mut x = y.left.take().expect("rotate_right requires left child");
        y.left = x.right.take();
        y.update_height();
        x.right = Some(y);
        x.update_height();
        x
    }

    fn rotate_left(mut x: Box<TNode>) -> Box<TNode> {
        let mut y = x.right.take().expect("rotate_left requires right child");
        x.right = y.left.take();
        x.update_height();
        y.left = Some(x);
        y.update_height();
        y
    }

    fn rebalance(mut node: Box<TNode>) -> Box<TNode> {
        node.update_height();
        let bf = node.balance_factor();

        if bf > 1 {
            if node.left.as_ref().map_or(0, |l| l.balance_factor()) < 0 {
                let left = node.left.take().unwrap();
                node.left = Some(Self::rotate_left(left));
            }
            return Self::rotate_right(node);
        }

        if bf < -1 {
            if node.right.as_ref().map_or(0, |r| r.balance_factor()) > 0 {
                let right = node.right.take().unwrap();
                node.right = Some(Self::rotate_right(right));
            }
            return Self::rotate_left(node);
        }

        node
    }

    pub fn insert(&mut self, val: String) {
        fn ins(n: Option<Box<TNode>>, v: String) -> Option<Box<TNode>> {
            let mut node = match n {
                None => return Some(Box::new(TNode::new(v))),
                Some(existing) => existing,
            };

            if v < node.data {
                node.left = ins(node.left.take(), v);
            } else if v > node.data {
                node.right = ins(node.right.take(), v);
            } else {
                return Some(node);
            }

            Some(AVLTree::rebalance(node))
        }

        self.root = ins(self.root.take(), val);
    }

    fn take_min(node: &mut Box<TNode>) -> Box<TNode> {
        if node.left.is_none() {
            let mut right = node.right.take();
            let min_node = Box::new(TNode {
                data: std::mem::take(&mut node.data),
                left: None,
                right: None,
                height: 1,
            });
            if let Some(r) = right.take() {
                **node = *r;
            }
            min_node
        } else {
            let left = node.left.as_mut().unwrap();
            let res = if left.left.is_none() {
                let mut removed = node.left.take().unwrap();
                node.left = removed.right.take();
                removed
            } else {
                Self::take_min(left)
            };
            let current = node.left.take().map(Self::rebalance);
            node.left = current;
            res
        }
    }

    pub fn remove(&mut self, val: &str) -> bool {
        fn del(n: Option<Box<TNode>>, target: &str, deleted: &mut bool) -> Option<Box<TNode>> {
            let mut node = n?;

            if target < node.data.as_str() {
                node.left = del(node.left.take(), target, deleted);
            } else if target > node.data.as_str() {
                node.right = del(node.right.take(), target, deleted);
            } else {
                *deleted = true;
                match (node.left.take(), node.right.take()) {
                    (None, None) => return None,
                    (Some(l), None) => return Some(l),
                    (None, Some(r)) => return Some(r),
                    (Some(l), Some(mut r)) => {
                        node.left = Some(l);
                        if r.left.is_none() {
                            r.left = node.left.take();
                            return Some(AVLTree::rebalance(r));
                        } else {
                            let min_node = AVLTree::take_min(&mut r);
                            let mut replacement = Box::new(TNode::new(min_node.data));
                            replacement.left = node.left.take();
                            replacement.right = Some(AVLTree::rebalance(r));
                            return Some(AVLTree::rebalance(replacement));
                        }
                    }
                }
            }

            Some(AVLTree::rebalance(node))
        }

        let mut deleted = false;
        self.root = del(self.root.take(), val, &mut deleted);
        deleted
    }

    pub fn find(&self, val: &str) -> bool {
        let mut cur = self.root.as_ref();
        while let Some(node) = cur {
            if val == node.data.as_str() {
                return true;
            } else if val < node.data.as_str() {
                cur = node.left.as_ref();
            } else {
                cur = node.right.as_ref();
            }
        }
        false
    }

    pub fn height(&self) -> i32 {
        self.root.as_ref().map_or(0, |n| n.height)
    }

    pub fn print(&self) {
        self.print_inorder();
    }

    pub fn print_inorder(&self) {
        fn walk(n: &Option<Box<TNode>>) {
            if let Some(node) = n {
                walk(&node.left);
                print!("{} ", node.data);
                walk(&node.right);
            }
        }
        walk(&self.root);
        println!();
    }

    pub fn print_preorder(&self) {
        fn walk(n: &Option<Box<TNode>>) {
            if let Some(node) = n {
                print!("{} ", node.data);
                walk(&node.left);
                walk(&node.right);
            }
        }
        walk(&self.root);
        println!();
    }

    pub fn print_postorder(&self) {
        fn walk(n: &Option<Box<TNode>>) {
            if let Some(node) = n {
                walk(&node.left);
                walk(&node.right);
                print!("{} ", node.data);
            }
        }
        walk(&self.root);
        println!();
    }

    pub fn print_bfs(&self) {
        let mut q = VecDeque::new();
        if let Some(ref r) = self.root {
            q.push_back(r.as_ref());
        }
        while let Some(node) = q.pop_front() {
            print!("{} ", node.data);
            if let Some(ref l) = node.left {
                q.push_back(l.as_ref());
            }
            if let Some(ref r) = node.right {
                q.push_back(r.as_ref());
            }
        }
        println!();
    }

    pub fn save_text(&self, path: &str) {
        let mut items = Vec::new();
        fn collect(n: &Option<Box<TNode>>, items: &mut Vec<String>) {
            if let Some(node) = n {
                items.push(node.data.clone());
                collect(&node.left, items);
                collect(&node.right, items);
            }
        }
        collect(&self.root, &mut items);
        let mut out = String::new();
        out.push_str(&format!("{}\n", items.len()));
        for x in items { out.push_str(&format!("{}\n", x)); }
        std::fs::write(path, out).unwrap();
    }

    pub fn load_text(path: &str) -> Self {
        let content = std::fs::read_to_string(path).unwrap_or_default();
        let mut lines = content.lines();
        let n: usize = lines.next().unwrap_or("0").parse().unwrap_or(0);
        let mut t = AVLTree::new();
        for _ in 0..n { if let Some(line) = lines.next() { t.insert(line.to_string()); } }
        t
    }

    pub fn save_binary(&self, path: &str) {
        let mut items = Vec::new();
        fn collect(n: &Option<Box<TNode>>, items: &mut Vec<String>) {
            if let Some(node) = n {
                items.push(node.data.clone());
                collect(&node.left, items);
                collect(&node.right, items);
            }
        }
        collect(&self.root, &mut items);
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
        let mut t = AVLTree::new();
        if buf.len() < 8 { return t; }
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
            t.insert(String::from_utf8_lossy(&buf[off..off + len]).to_string());
            off += len;
        }
        t
    }
}

impl Container for AVLTree {
    fn as_any(&self) -> &dyn Any { self }
    fn as_any_mut(&mut self) -> &mut dyn Any { self }
}