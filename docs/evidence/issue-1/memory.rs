use rattle_ssz::{borrowed::fulu::ExecutionPayloadView, cached, forks, structs::fulu::*};
fn hex(r: &[u8; 32]) -> String { r[..6].iter().map(|b| format!("{b:02x}")).collect() }
fn payload(n: usize, each: usize) -> Vec<u8> {
    let schema = forks::fulu_execution_payload(false);
    let empty = schema.encode(&schema.default_value().unwrap()).unwrap();
    let mut b = empty.clone(); let end = (empty.len() + (4 + each) * n) as u32;
    b[508..512].copy_from_slice(&end.to_le_bytes());
    for i in 0..n { b.extend(((4 * n + each * i) as u32).to_le_bytes()); }
    b.resize(end as usize, 7); b
}
fn main() {
    let a: Vec<String> = std::env::args().collect(); let n: usize = a[2].parse().unwrap();
    let mb = |k: &str| { let s = std::fs::read_to_string("/proc/self/status").unwrap(); s.lines().find(|l| l.starts_with(k)).unwrap().split_whitespace().nth(1).unwrap().parse::<u64>().unwrap() / 1024 };
    let root;
    let mut before = 0;
    let t;
    match a[1].as_str() {
        "view" | "struct" => {
            let b = payload(n, 1); before = mb("VmHWM"); t = std::time::Instant::now();
            root = if a[1] == "view" { ExecutionPayloadView::check(&b, false).unwrap().hash_tree_root() } else { ExecutionPayload::ssz_decode(&b, false).unwrap().hash_tree_root(false).unwrap() };
        }
        "look" | "keep" => {
            let items = (0..n as u64).map(|i| { let mut r = [0; 32]; r[..8].copy_from_slice(&i.to_le_bytes()); r }).collect();
            let mut l = cached::List::from_vec(items, 1 << 40).unwrap(); before = mb("VmHWM"); t = std::time::Instant::now();
            root = if a[1] == "look" { l.root() } else { l.hash_tree_root() };
        }
        "vlook" | "vkeep" => {
            let items: Vec<Validator> = (0..n as u64).map(|i| { let mut p = [0; 48]; p[..8].copy_from_slice(&(i + 1).to_le_bytes()); Validator { pubkey: p, withdrawal_credentials: [1; 32], effective_balance: i, slashed: false, activation_eligibility_epoch: 1, activation_epoch: 2, exit_epoch: u64::MAX, withdrawable_epoch: u64::MAX } }).collect();
            let mut l = cached::List::from_vec(items, 1 << 40).unwrap(); before = mb("VmHWM"); t = std::time::Instant::now();
            root = if a[1] == "vlook" { l.root() } else { l.hash_tree_root() };
        }
        "withdrawals" => {
            let schema = forks::fulu_beacon_state(false); let mut s = BeaconState::ssz_decode(&schema.encode(&schema.default_value().unwrap()).unwrap(), false).unwrap();
            s.pending_partial_withdrawals = (0..n as u64).map(|i| PendingPartialWithdrawal { validator_index: i, amount: i, withdrawable_epoch: 5 }).collect();
            before = mb("VmHWM"); t = std::time::Instant::now(); root = s.hash_tree_root(false).unwrap();
        }
        _ => panic!(),
    }
    let ms = t.elapsed().as_millis();
    println!("{} {} {} root {} peak {} MB, before {} MB, {} ms", a[1], n, a.get(3).map_or("", |s| s), hex(&root), mb("VmHWM"), before, ms);
}
