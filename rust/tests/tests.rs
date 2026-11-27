use rust::stack::Stack;
use rust::array::Array;
use rust::forward_list::ForwardList;
use rust::queue::Queue;
use rust::hash_table::HashTable;
use rust::tree::BST;
use rust::doubly_list::DoublyList;
use rust::dbms::DBMS;
use rust::container::Container;

#[test]
fn test_array_push_and_find() {
    let mut a = Array::new();
    assert!(a.is_empty());
    assert_eq!(a.len(), 0);
    a.push("apple".to_string());
    a.push("banana".to_string());
    assert_eq!(a.len(), 2);
    assert!(!a.is_empty());
    assert!(a.find("apple"));
    assert!(!a.find("orange"));
}

#[test]
fn test_array_index_operations() {
    let mut a = Array::new();
    assert!(a.insert(0, "a".to_string()));
    assert!(a.insert(1, "c".to_string()));
    assert!(a.insert(1, "b".to_string()));
    assert!(!a.insert(99, "bad".to_string()));
    assert_eq!(a.len(), 3);

    assert_eq!(a.get(0).map(String::as_str), Some("a"));
    assert_eq!(a.get(1).map(String::as_str), Some("b"));
    assert_eq!(a.get(2).map(String::as_str), Some("c"));
    assert_eq!(a.get(99), None);

    assert!(a.set(1, "B".to_string()));
    assert!(!a.set(99, "Z".to_string()));
    assert_eq!(a.get(1).map(String::as_str), Some("B"));

    assert_eq!(a.remove(1).as_deref(), Some("B"));
    assert_eq!(a.remove(99), None);
    assert_eq!(a.len(), 2);
    assert_eq!(a.data, vec!["a", "c"]);
}

#[test]
fn test_array_full() {
    let mut a = Array::new();
    a.push("x".to_string());
    a.push("y".to_string());
    a.print();
    a.print_subarrays();
    a.save_text("tmp_arr.txt");
    let loaded = Array::load_text("tmp_arr.txt");
    assert_eq!(loaded.len(), 2);
    std::fs::remove_file("tmp_arr.txt").unwrap();
}

#[test]
fn test_array_binary_serialization() {
    let mut a = Array::new();
    a.push("x".to_string());
    a.push("y".to_string());
    a.save_binary("tmp_arr.bin");
    let loaded = Array::load_binary("tmp_arr.bin");
    assert_eq!(loaded.len(), 2);
    assert!(loaded.find("x"));
    assert!(loaded.find("y"));
    std::fs::remove_file("tmp_arr.bin").unwrap();
}

#[test]
fn test_forward_list_all_operations() {
    let mut f = ForwardList::new();
    assert_eq!(f.pop_head(), None);
    assert_eq!(f.pop_tail(), None);
    assert_eq!(f.pop_before("none"), None);
    assert_eq!(f.pop_after("none"), None);
    assert_eq!(f.pop_value("none"), None);

    f.push_head("B".to_string());
    f.push_tail("D".to_string());
    f.push_before("D", "C".to_string());
    f.push_after("B", "B2".to_string());
    f.push_head("A".to_string());
    assert_eq!(f.get_all(), vec!["A", "B", "B2", "C", "D"]);

    f.print();
    f.print_reverse();
    f.print_every_second();

    assert!(f.find("B2"));
    assert!(!f.find("Z"));

    assert_eq!(f.pop_value("B2").as_deref(), Some("B2"));
    assert_eq!(f.pop_head().as_deref(), Some("A"));
    assert_eq!(f.pop_tail().as_deref(), Some("D"));
    assert_eq!(f.pop_before("C").as_deref(), Some("B"));
    f.push_tail("E".to_string());
    assert_eq!(f.pop_after("C").as_deref(), Some("E"));
    assert_eq!(f.get_all(), vec!["C"]);

    f.save_text("tmp_fl.txt");
    let loaded = ForwardList::load_text("tmp_fl.txt");
    assert!(loaded.find("C"));
    std::fs::remove_file("tmp_fl.txt").unwrap();
}

#[test]
fn test_forward_list_binary_serialization() {
    let mut f = ForwardList::new();
    f.push_tail("A".to_string());
    f.push_tail("B".to_string());
    f.save_binary("tmp_fl.bin");
    let loaded = ForwardList::load_binary("tmp_fl.bin");
    assert!(loaded.find("A"));
    assert!(loaded.find("B"));
    std::fs::remove_file("tmp_fl.bin").unwrap();
}

#[test]
fn test_doubly_list_push_and_pop() {
    let mut dl = DoublyList::new();
    dl.push("A".to_string());
    dl.push_tail("B".to_string());
    assert!(dl.find("A"));
    assert!(dl.find("B"));
    dl.pop_tail();
    assert!(!dl.find("B"));
}

#[test]
fn test_doubly_list_full() {
    let mut d = DoublyList::new();
    assert_eq!(d.pop(), None);
    assert_eq!(d.pop_tail(), None);
    assert_eq!(d.pop_before("none"), None);
    assert_eq!(d.pop_after("none"), None);
    assert_eq!(d.pop_value("none"), None);

    d.push("A".to_string());
    d.push_tail("C".to_string());
    d.push_before("C", "B".to_string());
    d.push_after("A", "A2".to_string());
    assert_eq!(d.get_all(), vec!["A", "A2", "B", "C"]);

    d.print();
    d.print_reverse();
    d.print_every_second();

    assert_eq!(d.pop_value("B").as_deref(), Some("B"));
    assert_eq!(d.pop_before("A2").as_deref(), Some("A"));
    assert_eq!(d.pop_after("A2").as_deref(), Some("C"));
    assert_eq!(d.get_all(), vec!["A2"]);

    assert_eq!(d.pop().as_deref(), Some("A2"));
    assert_eq!(d.pop_tail(), None);

    d.save_text("tmp_dl.txt");
    let loaded = DoublyList::load_text("tmp_dl.txt");
    assert!(!loaded.find("A"));
    assert!(!loaded.find("C"));
    assert!(!loaded.find("B"));
    std::fs::remove_file("tmp_dl.txt").unwrap();
}

#[test]
fn test_pop_value_edges() {
    let mut d = DoublyList::new();
    d.push_tail("A".to_string());
    assert_eq!(d.pop_value("A").as_deref(), Some("A"));
    d.push_tail("B".to_string());
    d.push_tail("C".to_string());
    assert_eq!(d.pop_value("C").as_deref(), Some("C"));
    assert_eq!(d.pop_value("none"), None);
}

#[test]
fn test_doubly_list_binary_serialization() {
    let mut d = DoublyList::new();
    d.push_tail("A".to_string());
    d.push_tail("B".to_string());
    d.save_binary("tmp_dl.bin");
    let loaded = DoublyList::load_binary("tmp_dl.bin");
    assert!(loaded.find("A"));
    assert!(loaded.find("B"));
    std::fs::remove_file("tmp_dl.bin").unwrap();
}

#[test]
fn test_add_and_contains() {
    let mut h = HashTable::new(10007, 1);
    h.add("apple".to_string());
    assert!(h.contains("apple"));
    h.remove("apple");
    assert!(!h.contains("apple"));
}

#[test]
fn test_longest_substring() {
    let mut h = HashTable::new(10007, 1);
    assert_eq!(h.length_of_longest_substring("abcabcbb"), 3);
}

#[test]
fn test_hash_table_full() {
    let mut h = HashTable::new(10007, 1);
    h.add("a".to_string());
    h.add("a".to_string());
    h.print();
    h.save_text("tmp_ht.txt");
    let loaded = HashTable::load_text("tmp_ht.txt");
    assert!(loaded.contains("a"));
    std::fs::remove_file("tmp_ht.txt").unwrap();

    let mut h2 = HashTable::new(10007, 2);
    h2.add("apple".to_string());
    h2.add("banana".to_string());
    assert!(h2.contains("apple"));
    assert!(!h2.contains("orange"));
    h2.remove("apple");
    h2.remove("none");
    assert!(!h2.contains("apple"));
}

#[test]
fn test_hash_table_binary_serialization() {
    let mut h = HashTable::new(10007, 1);
    h.add("apple".to_string());
    h.add("banana".to_string());
    h.save_binary("tmp_ht.bin");
    let loaded = HashTable::load_binary("tmp_ht.bin");
    assert!(loaded.contains("apple"));
    assert!(loaded.contains("banana"));
    std::fs::remove_file("tmp_ht.bin").unwrap();
}

#[test]
fn test_hash_table_container_trait() {
    let h = HashTable::new(10007, 1);
    let _any_ref = h.as_any();

    let mut h_mut = HashTable::new(10007, 1);
    let _any_mut_ref = h_mut.as_any_mut();
}

#[test]
fn test_push_and_pop() {
    let mut q = Queue::new();
    q.push("1".to_string());
    q.push("2".to_string());
    assert!(q.find("1"));
    q.pop();
    assert!(!q.find("1"));
}

#[test]
fn test_queue_full() {
    let mut q = Queue::new();
    assert_eq!(q.pop(), None);
    q.push("1".to_string());
    q.push("2".to_string());
    q.print();
    q.save_text("tmp_q.txt");
    let loaded = Queue::load_text("tmp_q.txt");
    assert!(loaded.find("1"));
    std::fs::remove_file("tmp_q.txt").unwrap();
}

#[test]
fn test_queue_binary_serialization() {
    let mut q = Queue::new();
    q.push("1".to_string());
    q.push("2".to_string());
    q.save_binary("tmp_q.bin");
    let loaded = Queue::load_binary("tmp_q.bin");
    assert!(loaded.find("1"));
    assert!(loaded.find("2"));
    std::fs::remove_file("tmp_q.bin").unwrap();
}

#[test]
fn test_queue_container_trait() {
    let q = Queue::new();
    let _any_ref = q.as_any();

    let mut q_mut = Queue::new();
    let _any_mut_ref = q_mut.as_any_mut();
}

#[test]
fn test_stack_push_and_pop() {
    let mut s = Stack::new();
    s.push("A".to_string());
    s.push("B".to_string());
    assert!(s.find("A"));
    s.pop();
    assert!(!s.find("B"));
}

#[test]
fn test_validate_xml() {
    assert!(Stack::validate_xml("<a><b></b></a>"));
    assert!(!Stack::validate_xml("<a><b></a></b>"));
}

#[test]
fn test_stack_full() {
    let mut s = Stack::new();
    assert!(s.is_empty());
    s.push("A".to_string());
    s.push("B".to_string());
    assert!(!s.is_empty());
    assert_eq!(s.peek(), Some(&"B".to_string()));
    s.print();
    s.save_text("tmp_stack.txt");
    let loaded = Stack::load_text("tmp_stack.txt");
    assert_eq!(loaded.data.len(), 2);
    std::fs::remove_file("tmp_stack.txt").unwrap();
    assert_eq!(Stack::fix_xml("<a><b></x></a>"), "<a><x></x></a>");
    assert_eq!(Stack::fix_xml("invalid"), "Incorrect");
}

#[test]
fn test_stack_binary_serialization() {
    let mut s = Stack::new();
    s.push("A".to_string());
    s.push("B".to_string());
    s.save_binary("tmp_stack.bin");
    let loaded = Stack::load_binary("tmp_stack.bin");
    assert_eq!(loaded.data.len(), 2);
    assert!(loaded.find("A"));
    assert!(loaded.find("B"));
    std::fs::remove_file("tmp_stack.bin").unwrap();
}

#[test]
fn test_avl_insert_and_height() {
    let mut t = BST::new();
    t.insert("10".to_string());
    t.insert("5".to_string());
    t.insert("15".to_string());
    assert_eq!(t.height(), 2);
    assert!(t.find("10"));
    assert!(t.find("5"));
    assert!(t.find("15"));
    assert!(!t.find("99"));
}

#[test]
fn test_avl_tree_full() {
    let mut t = BST::new();
    for v in ["30", "20", "40", "10", "25", "5"] {
        t.insert(v.to_string());
    }
    t.insert("10".to_string());
    assert!(t.height() <= 4);

    t.print();
    t.print_inorder();
    t.print_preorder();
    t.print_postorder();
    t.print_bfs();

    assert!(t.remove("20"));
    assert!(!t.find("20"));
    assert!(t.find("25"));
    assert!(!t.remove("99"));

    t.save_text("tmp_tree.txt");
    let loaded = BST::load_text("tmp_tree.txt");
    assert!(loaded.find("25"));
    std::fs::remove_file("tmp_tree.txt").unwrap();
}

#[test]
fn test_avl_tree_binary_serialization() {
    let mut t = BST::new();
    t.insert("10".to_string());
    t.insert("5".to_string());
    t.insert("15".to_string());
    t.save_binary("tmp_tree.bin");
    let loaded = BST::load_binary("tmp_tree.bin");
    assert!(loaded.find("10"));
    assert!(loaded.find("5"));
    assert!(loaded.find("15"));
    std::fs::remove_file("tmp_tree.bin").unwrap();
}

#[test]
fn test_dbms_full_coverage() {
    let mut db = DBMS::new();
    db.execute("MPUSH arr1 x");
    db.execute("MPUSH arr1 y");
    db.execute("MINSERT arr1 1 mid");
    db.execute("MGET arr1 1");
    db.execute("MSET arr1 1 MID");
    db.execute("MFIND arr1 MID");
    db.execute("MLEN arr1");
    db.execute("MDEL arr1 0");
    db.execute("MPRINT arr1");
    db.execute("MSUBARRAYS arr1");
    db.execute("MSAVE arr1 tmp_demo.txt");
    db.execute("MLOAD M_arr2 tmp_demo.txt");
    db.execute("MSAVEBIN arr1 tmp_demo.bin");
    db.execute("MLOADBIN M_arr3 tmp_demo.bin");
    db.execute("MLOAD unknown_type path");

    db.execute("SPUSH s1 A");
    db.execute("SPRINT s1");
    db.execute("SPOP s1");
    db.execute("SVALIDATE <a></a>");
    db.execute("SFIXXML <a><b></x></a>");

    db.execute("FPUSHHEAD f1 A");
    db.execute("FPUSHTAIL f1 C");
    db.execute("FPUSHBEFORE f1 C B");
    db.execute("FPUSHAFTER f1 A A2");
    db.execute("FPRINT f1");
    db.execute("FPRINTREV f1");
    db.execute("FPRINTEVERY2 f1");
    db.execute("FFIND f1 B");
    db.execute("FPOPVAL f1 A2");
    db.execute("FPOPBEFORE f1 C");
    db.execute("FPOPAFTER f1 A");
    db.execute("FPOPHEAD f1");
    db.execute("FPOPTAIL f1");

    db.execute("LPUSHHEAD l1 A");
    db.execute("LPUSHTAIL l1 C");
    db.execute("LPUSHBEFORE l1 C B");
    db.execute("LPUSHAFTER l1 A A2");
    db.execute("LPRINT l1");
    db.execute("LPRINTREV l1");
    db.execute("LPRINTEVERY2 l1");
    db.execute("LFIND l1 B");
    db.execute("LPOPVAL l1 A2");
    db.execute("LPOPBEFORE l1 C");
    db.execute("LPOPAFTER l1 A");
    db.execute("LPOPHEAD l1");
    db.execute("LPOPTAIL l1");

    db.execute("QPUSH q1 1");
    db.execute("QPUSH q1 2");
    db.execute("QPRINT q1");
    db.execute("QPOP q1");

    db.execute("TINSERT t1 10");
    db.execute("TINSERT t1 5");
    db.execute("TINSERT t1 15");
    db.execute("TFIND t1 10");
    db.execute("THEIGHT t1");
    db.execute("TPRINT t1");
    db.execute("TPRINTPRE t1");
    db.execute("TPRINTPOST t1");
    db.execute("TPRINTBFS t1");
    db.execute("TDEL t1 10");

    db.execute("HTADD h1 1 apple");
    db.execute("HTGET h1 apple");
    db.execute("HTLONGEST abcabcbb");
    db.execute("UNKNOWN_CMD");

    std::fs::remove_file("tmp_demo.txt").unwrap_or(());
    std::fs::remove_file("tmp_demo.bin").unwrap_or(());
}

#[test]
fn test_avl_take_min_branches() {
    let mut t = BST::new();
    for v in ["20", "10", "30", "40"] {
        t.insert(v.to_string());
    }
    assert!(t.remove("20"));
    assert!(!t.find("20"));

    let mut t2 = BST::new();
    for v in ["50", "20", "80", "60", "90", "55", "70", "52"] {
        t2.insert(v.to_string());
    }
    assert!(t2.remove("50"));
    assert!(!t2.find("50"));
    assert!(t2.find("52"));
}

#[test]
fn test_remove_before_target() {
    let mut list = ForwardList::new();
    for v in ["1", "2", "3", "4"] {
        list.push_tail(v.to_string());
    }
    assert_eq!(list.pop_before("3").as_deref(), Some("2"));
    assert_eq!(list.get_all(), vec!["1", "3", "4"]);

    let mut list = ForwardList::new();
    for v in ["1", "2", "3"] {
        list.push_tail(v.to_string());
    }
    assert_eq!(list.pop_before("99"), None);
    assert_eq!(list.get_all(), vec!["1", "2", "3"]);

    let mut list = ForwardList::new();
    for v in ["1", "2", "3"] {
        list.push_tail(v.to_string());
    }
    assert_eq!(list.pop_before("2").as_deref(), Some("1"));
    assert_eq!(list.get_all(), vec!["2", "3"]);

    let mut list = ForwardList::new();
    assert_eq!(list.pop_before("x"), None);
    assert_eq!(list.get_all(), Vec::<String>::new());

    let mut list = ForwardList::new();
    list.push_tail("only".to_string());
    assert_eq!(list.pop_before("only"), None);
    assert_eq!(list.get_all(), vec!["only"]);

    let mut list = ForwardList::new();
    list.push_tail("1".to_string());
    list.push_tail("2".to_string());
    assert_eq!(list.pop_before("2").as_deref(), Some("1"));
    assert_eq!(list.get_all(), vec!["2"]);
}

#[test]
fn DoublyList1() {
    let mut list = DoublyList::new();
    for v in ["1", "2", "3", "4"] {
        list.push_tail(v.to_string());
    }
    assert_eq!(list.pop_before("3").as_deref(), Some("2"));
    assert_eq!(list.get_all(), vec!["1", "3", "4"]);

    let mut list = DoublyList::new();
    for v in ["1", "2", "3"] {
        list.push_tail(v.to_string());
    }
    assert_eq!(list.pop_before("99"), None);
    assert_eq!(list.get_all(), vec!["1", "2", "3"]);

    let mut list = DoublyList::new();
    for v in ["1", "2", "3"] {
        list.push_tail(v.to_string());
    }
    assert_eq!(list.pop_before("2").as_deref(), Some("1"));
    assert_eq!(list.get_all(), vec!["2", "3"]);

    let mut list = DoublyList::new();
    assert_eq!(list.pop_before("x"), None);
    assert_eq!(list.get_all(), Vec::<String>::new());

    let mut list = DoublyList::new();
    list.push_tail("only".to_string());
    assert_eq!(list.pop_before("only"), None);
    assert_eq!(list.get_all(), vec!["only"]);

    let mut list = DoublyList::new();
    list.push_tail("1".to_string());
    list.push_tail("2".to_string());
    assert_eq!(list.pop_before("2").as_deref(), Some("1"));
    assert_eq!(list.get_all(), vec!["2"]);
}

#[test]
fn test_dbms_missing_coverage() {
    let mut db = DBMS::new();

    db.execute("MPUSH m1 a");
    db.execute("FPUSH f1 b");
    db.execute("FPRINT f1");
    db.execute("LPUSH l1 c");
    db.execute("SPUSH s1 d");
    db.execute("TINSERT t1 e");
    db.execute("QPUSH q1 f");
    db.execute("HTADD h1 1 g");

    db.execute("MSAVE m1 tmp_cov_m.txt");
    db.execute("MSAVE f1 tmp_cov_f.txt");
    db.execute("MSAVE l1 tmp_cov_l.txt");
    db.execute("MSAVE s1 tmp_cov_s.txt");
    db.execute("MSAVE t1 tmp_cov_t.txt");
    db.execute("MSAVE q1 tmp_cov_q.txt");
    db.execute("MSAVE h1 tmp_cov_h.txt");

    db.execute("MLOAD M_loaded tmp_cov_m.txt");
    db.execute("MLOAD F_loaded tmp_cov_f.txt");
    db.execute("MLOAD L_loaded tmp_cov_l.txt");
    db.execute("MLOAD S_loaded tmp_cov_s.txt");
    db.execute("MLOAD T_loaded tmp_cov_t.txt");

    db.execute("MSAVEBIN m1 tmp_cov_m.bin");
    db.execute("MSAVEBIN f1 tmp_cov_f.bin");
    db.execute("MSAVEBIN l1 tmp_cov_l.bin");
    db.execute("MSAVEBIN s1 tmp_cov_s.bin");
    db.execute("MSAVEBIN t1 tmp_cov_t.bin");
    db.execute("MSAVEBIN q1 tmp_cov_q.bin");
    db.execute("MSAVEBIN h1 tmp_cov_h.bin");

    db.execute("MLOADBIN M_bin tmp_cov_m.bin");
    db.execute("MLOADBIN F_bin tmp_cov_f.bin");
    db.execute("MLOADBIN L_bin tmp_cov_l.bin");
    db.execute("MLOADBIN S_bin tmp_cov_s.bin");
    db.execute("MLOADBIN T_bin tmp_cov_t.bin");
    db.execute("MLOADBIN Q_bin tmp_cov_q.bin");
    db.execute("MLOADBIN H_bin tmp_cov_h.bin");

    for file in [
        "tmp_cov_m.txt",
        "tmp_cov_f.txt",
        "tmp_cov_l.txt",
        "tmp_cov_s.txt",
        "tmp_cov_t.txt",
        "tmp_cov_q.txt",
        "tmp_cov_h.txt",
        "tmp_cov_m.bin",
        "tmp_cov_f.bin",
        "tmp_cov_l.bin",
        "tmp_cov_s.bin",
        "tmp_cov_t.bin",
        "tmp_cov_q.bin",
        "tmp_cov_h.bin",
    ] {
        std::fs::remove_file(file).unwrap_or(());
    }
}