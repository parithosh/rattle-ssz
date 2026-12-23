//! The native structs over custom presets against the run-time codec: tools/check-presets.sh compiles this with the
//! packaged crate. The run-time schemas come from the same preset file by another way: `eval` reads each bound's
//! expression from consensus-specs with the file's constants (shapes.rs), where the structs use `Preset`.
use rattle_ssz::expr::{deneb_block, deneb_constants, deneb_state, eval, load_preset};
use rattle_ssz::preset::{NoPreset, Preset};
use rattle_ssz::structs::{altair, bellatrix, capella, deneb, electra, fulu, gloas, phase0};
use rattle_ssz::{Schema, Value};
use std::io::Write;

#[macro_use]
mod shapes;

type Constants = Vec<(Vec<u8>, u64)>;
type Root = [u8; 32];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545f4914f6cdd1d)
    }

    fn below(&mut self, n: usize) -> usize { (self.next() >> 11) as usize % n.max(1) }

    fn coin(&mut self) -> bool { self.next() >> 63 == 1 }
}

/// What a struct makes of some bytes: its own bytes and root, and what another preset makes of the value.
struct Outcome {
    bytes: Vec<u8>,
    root: Root,
    other: Option<(Vec<u8>, Root)>,
}

struct Type {
    fork: &'static str,
    name: &'static str,
    run: fn(&[u8], &Preset, &Preset) -> Option<Outcome>,
    /// The method that takes `minimal`, where the type has one, by preset: whether it agrees with `run`.
    known: fn(&[u8], bool) -> Option<(Vec<u8>, Root)>,
}

macro_rules! run {
    ($fork:ident, $name:ident, $($threads:ident)?) => {
        |bytes, preset, other| {
            let v = $fork::$name::ssz_decode_with(bytes, preset).ok()?;
            let out = v.ssz_encode_with(preset).expect("a decoded value encodes");
            let root = v.hash_tree_root_with(preset).expect("a decoded value has a root");
            let mut more = vec![1, 2, 3];
            v.ssz_append_with(preset, &mut more).unwrap();
            assert!(more[..3] == [1, 2, 3] && more[3..] == out[..], "append");
            $(assert_eq!(v.hash_tree_root_threads_with(preset, 3).unwrap(), root, stringify!($threads));)?
            let there = v.ssz_encode_with(other).ok();
            let there_root = v.hash_tree_root_with(other).ok();
            assert_eq!(there.is_some(), there_root.is_some(), "encode and root refuse alike");
            let mut kept = vec![9];
            if v.ssz_append_with(other, &mut kept).is_err() { assert_eq!(kept, [9], "a refused append"); }
            Some(Outcome { bytes: out, root, other: there.zip(there_root) })
        }
    };
}

macro_rules! table {
    ($(($fork:ident, $name:ident $(, $threads:ident)?))*) => {
        vec![$(Type { fork: stringify!($fork), name: stringify!($name), run: run!($fork, $name, $($threads)?), known: known!($fork, $name) }),*]
    };
}

/// The methods with `minimal`, or without: a type whose schema mainnet and the minimal preset share takes no argument.
macro_rules! known {
    ($fork:ident, $name:ident) => {
        |bytes, minimal| {
            use generic::*;
            let decode = (&Codec($fork::$name::ssz_decode)).decode(bytes, minimal)?;
            let out = (&Codec($fork::$name::ssz_encode)).give(&decode, minimal)?;
            let root = (&Codec($fork::$name::hash_tree_root)).give(&decode, minimal)?;
            Some((out, root))
        }
    };
}

mod generic {
    use rattle_ssz::Error;
    pub struct Codec<F>(pub F);
    pub trait Decode<T, A> { fn decode(&self, bytes: &[u8], minimal: bool) -> Option<T>; }
    impl<T, F: Fn(&[u8], bool) -> Result<T, Error>> Decode<T, bool> for &Codec<F> {
        fn decode(&self, bytes: &[u8], minimal: bool) -> Option<T> { (self.0)(bytes, minimal).ok() }
    }
    impl<T, F: Fn(&[u8]) -> Result<T, Error>> Decode<T, ()> for &Codec<F> {
        fn decode(&self, bytes: &[u8], _: bool) -> Option<T> { (self.0)(bytes).ok() }
    }
    pub trait Give<T, R, A> { fn give(&self, value: &T, minimal: bool) -> Option<R>; }
    impl<T, R, F: Fn(&T, bool) -> Result<R, Error>> Give<T, R, bool> for &Codec<F> {
        fn give(&self, value: &T, minimal: bool) -> Option<R> { (self.0)(value, minimal).ok() }
    }
    impl<T, R, F: Fn(&T) -> Result<R, Error>> Give<T, R, ()> for &Codec<F> {
        fn give(&self, value: &T, _: bool) -> Option<R> { (self.0)(value).ok() }
    }
}

fn constants(files: &[&str]) -> Constants {
    let mut out = Constants::new();
    for f in files {
        let text = std::fs::read(f).unwrap_or_else(|e| panic!("{f}: {e}"));
        assert_eq!(load_preset(&text, &mut out), 0, "{f} has lines that don't load");
    }
    out
}

fn schema(t: &Type, constants: &Constants) -> Schema {
    // The numbers that consensus-specs fixes for every preset.
    let mut all = constants.clone();
    all.push((b"SYNC_COMMITTEE_SUBNET_COUNT".to_vec(), 4));
    shapes::schema(t.fork, t.name, &|e| eval(e.as_bytes(), &all).unwrap_or_else(|| panic!("no value for {e}")) as usize)
}

/// The features of a value: in a case, each is on with probability one half.
#[derive(Clone, Copy, Debug)]
struct Features {
    empty: bool,
    few: bool,
    full: bool,
    ones: bool,
    zeros: bool,
}

/// The most items that a list gets here when it is to be full: a longer limit is not reached.
const REACH: usize = 200;

fn sample(s: &Schema, f: Features, r: &mut Rng) -> Value {
    let byte = |r: &mut Rng| match (f.ones, f.zeros) {
        (true, false) => 0xff,
        (false, true) => 0,
        _ => r.next() as u8,
    };
    let count = |limit: usize, r: &mut Rng| {
        let mut ways = vec![];
        if f.empty { ways.push(0) }
        if f.few || !(f.empty || f.full) { ways.push(1 + r.below(limit.min(5))) }
        if f.full { ways.push(if limit <= REACH { limit } else { r.below(20) }) }
        ways[r.below(ways.len())].min(limit)
    };
    match s {
        Schema::Bool => Value::Bool(byte(r) & 1 == 1),
        Schema::Uint8 => Value::Uint8(byte(r)),
        Schema::Uint64 => Value::Uint64(u64::from_le_bytes(std::array::from_fn(|_| byte(r)))),
        Schema::Uint256 => Value::Uint256(std::array::from_fn(|_| byte(r))),
        Schema::ByteVector(n) => Value::Bytes((0..*n).map(|_| byte(r)).collect()),
        Schema::ByteList(n) => Value::Bytes((0..count(*n, r)).map(|_| byte(r)).collect()),
        Schema::BitVector(n) => Value::Bits((0..*n).map(|_| byte(r) & 1 == 1).collect()),
        Schema::BitList(n) => Value::Bits((0..count(*n, r)).map(|_| byte(r) & 1 == 1).collect()),
        Schema::Vector(t, n) => Value::Sequence((0..*n).map(|_| sample(t, f, r)).collect()),
        Schema::List(t, n) => Value::Sequence((0..count(*n, r)).map(|_| sample(t, f, r)).collect()),
        Schema::Container(fields) => Value::Sequence(fields.iter().map(|t| sample(t, f, r)).collect()),
        Schema::Progressive(t, _) => sample(t, f, r),
        _ => panic!("no such type in a beacon container"),
    }
}

/// The schema with no limit on its progressive lists.
fn open(s: Schema) -> Schema {
    match s {
        Schema::Container(fields) => Schema::Container(fields.into_iter().map(open).collect()),
        Schema::List(t, n) => Schema::List(Box::new(open(*t)), n),
        Schema::Vector(t, n) => Schema::Vector(Box::new(open(*t)), n),
        Schema::Progressive(t, mask) => Schema::Progressive(Box::new(match *t {
            Schema::List(t, _) => Schema::List(Box::new(open(*t)), usize::MAX),
            Schema::ByteList(_) => Schema::ByteList(usize::MAX),
            Schema::BitList(_) => Schema::BitList(usize::MAX),
            t => open(t),
        }), mask),
        s => s,
    }
}

/// How many bounds a schema has.
fn bounds(s: &Schema) -> usize {
    match s {
        Schema::ByteList(_) | Schema::BitVector(_) | Schema::BitList(_) => 1,
        Schema::Vector(t, _) | Schema::List(t, _) => 1 + bounds(t),
        Schema::Container(fields) => fields.iter().map(bounds).sum(),
        Schema::Progressive(t, _) => bounds(t),
        _ => 0,
    }
}

/// The schema with its `at`th bound one more or one less: its full values are just past the boundary, or at it.
fn bump(s: &Schema, at: &mut isize, by: isize) -> Schema {
    let mut n = |n: usize| {
        *at -= 1;
        if *at == -1 { (n as isize).saturating_add(by).max(1) as usize } else { n }
    };
    match s {
        Schema::ByteList(k) => Schema::ByteList(n(*k)),
        Schema::BitVector(k) => Schema::BitVector(n(*k)),
        Schema::BitList(k) => Schema::BitList(n(*k)),
        Schema::Vector(t, k) => { let k = n(*k); Schema::Vector(Box::new(bump(t, at, by)), k) }
        Schema::List(t, k) => { let k = n(*k); Schema::List(Box::new(bump(t, at, by)), k) }
        Schema::Container(fields) => Schema::Container(fields.iter().map(|t| bump(t, at, by)).collect()),
        Schema::Progressive(t, mask) => Schema::Progressive(Box::new(bump(t, at, by)), mask.clone()),
        Schema::Bool => Schema::Bool,
        Schema::Uint8 => Schema::Uint8,
        Schema::Uint64 => Schema::Uint64,
        Schema::Uint256 => Schema::Uint256,
        Schema::ByteVector(k) => Schema::ByteVector(*k),
        _ => panic!("no such type in a beacon container"),
    }
}

const MUTATIONS: [&str; 6] = ["flip a bit", "set a byte", "move an offset", "cut the end", "add bytes", "copy a run"];

fn mutate(bytes: &mut Vec<u8>, kinds: &[&str], r: &mut Rng) {
    for _ in 0..1 + r.below(3) {
        if kinds.is_empty() || bytes.is_empty() { return }
        let at = r.below(bytes.len());
        match kinds[r.below(kinds.len())] {
            "flip a bit" => bytes[at] ^= 1 << r.below(8),
            "set a byte" => bytes[at] = [0, 1, 0x7f, 0x80, 0xff][r.below(5)],
            // A little-endian word near the front, as offsets are, by a small step.
            "move an offset" => if bytes.len() >= 4 {
                let at = r.below((bytes.len() - 3).min(3000));
                let word = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
                let step = [1, 4, 8, 48, 100][r.below(5)];
                let word = if r.coin() { word.wrapping_add(step) } else { word.wrapping_sub(step) };
                bytes[at..at + 4].copy_from_slice(&word.to_le_bytes());
            },
            "cut the end" => { let k = 1 + r.below(bytes.len().min(9)); bytes.truncate(bytes.len() - k) }
            "add bytes" => bytes.extend((0..1 + r.below(9)).map(|_| r.next() as u8)),
            _ => { let to = r.below(bytes.len()); let k = r.below((bytes.len() - at.max(to)).min(40)); let run = bytes[at..at + k].to_vec(); bytes[to..to + k].copy_from_slice(&run) }
        }
    }
}

struct Net {
    name: String,
    constants: Constants,
    preset: Preset,
    /// The `minimal` that names it, if one does.
    known: Option<bool>,
}

#[derive(Default)]
struct Counts {
    accepted: usize,
    refused: usize,
    kept: usize,
    dropped: usize,
}

fn check(t: &Type, net: &Net, s: &Schema, other: &Net, o: &Schema, bytes: &[u8], what: &dyn Fn() -> String, counts: &mut Counts) -> Option<Root> {
    let ours = (t.run)(bytes, &net.preset, &other.preset);
    let value = s.decode(bytes);
    assert_eq!(ours.is_some(), value.is_ok(), "accepted by one of the two: {}", what());
    if let Some(minimal) = net.known {
        assert_eq!((t.known)(bytes, minimal), ours.as_ref().map(|x| (x.bytes.clone(), x.root)), "the method with `minimal`: {}", what());
    }
    let (Some(ours), Ok(value)) = (ours, value) else { counts.refused += 1; return None };
    counts.accepted += 1;
    assert!(ours.bytes == bytes, "bytes: {}", what());
    assert_eq!(ours.root, s.hash_tree_root(&value).unwrap(), "root: {}", what());
    // The value under another preset, whose limits and lengths it may break.
    let there = o.encode(&value).ok().map(|b| (b, o.hash_tree_root(&value).unwrap()));
    match there { Some(_) => counts.kept += 1, None => counts.dropped += 1 }
    assert!(ours.other == there, "under {}: {}", other.name, what());
    Some(ours.root)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, dir, runs, seed] = &args[..4] else { panic!("usage: check PRESETS RUNS SEED [CUSTOM [CASES]]") };
    let custom = args.get(4).cloned().unwrap_or(format!("{dir}/devnet.yaml"));
    let (runs, seed): (usize, u64) = (runs.parse().unwrap(), seed.parse().unwrap());
    macro_rules! each { ($($all:tt)*) => { table!($($all)*) }; }
    let types: Vec<Type> = types!(each);

    let files = |p: &str| ["phase0", "altair", "bellatrix", "capella", "deneb", "electra", "fulu", "gloas"].map(|f| format!("{dir}/{p}/{f}.yaml"));
    let net = |name: &str, constants: Constants, known| {
        let preset = Preset::from_constants(&constants).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        Net { name: name.into(), constants, preset, known }
    };
    let load = |p: &str| { let f = files(p); constants(&f.iter().map(|s| &s[..]).collect::<Vec<_>>()) };
    let mainnet = net("mainnet", load("mainnet"), Some(false));
    let minimal = net("minimal", load("minimal"), Some(true));
    assert!(mainnet.preset == Preset::MAINNET && minimal.preset == Preset::MINIMAL, "the files are not the known presets");
    // The custom file alone names every number.
    let devnet = net("devnet", constants(&[&custom]), None);
    refusals();
    deneb_shapes(&devnet);
    for (name, value) in if args.len() == 4 { devnet.preset.constants() } else { vec![] } {
        for known in [&mainnet, &minimal] {
            assert!(!known.preset.constants().contains(&(name.clone(), value)), "devnet shares {}", String::from_utf8_lossy(&name));
        }
    }

    let mut r = Rng(seed.wrapping_mul(0x9e3779b97f4a7c15) | 1);
    // The cases of the custom preset, for another library to run: the type, the root or why there is none, and the bytes.
    if let Some(path) = args.get(5) {
        let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        cases(&types, &devnet, &minimal, runs, &mut r, &mut |t, bytes, root| {
            let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
            // dynamic-ssz's Gloas types state no limit of a progressive list, so "limit" tells what only a limit refuses.
            let why = || if open(schema(t, &devnet.constants)).decode(bytes).is_ok() { "limit" } else { "-" };
            writeln!(out, "{} {} {} {}", t.fork, t.name, root.map_or_else(|| why().into(), |r| hex(&r)), hex(bytes)).unwrap();
        });
        return;
    }
    for net_ in [&devnet, &minimal, &mainnet] {
        let others = [&minimal, &devnet];
        let other = if net_.name == "minimal" { others[1] } else { others[0] };
        cases(&types, net_, other, if net_.name == "mainnet" { runs / 20 } else { runs }, &mut r, &mut |_, _, _| {});
    }
    // Presets at random: each number is drawn anew with probability one half, else the devnet's.
    let (mut held, mut refused) = (0, 0);
    let names: Vec<Vec<u8>> = devnet.preset.constants().into_iter().map(|c| c.0).collect();
    for i in 0..runs / 10 {
        let mut changed = vec![];
        for name in &names {
            if r.coin() { changed.push((name.clone(), [r.below(4), r.below(40), 8 * r.below(9), 1 << r.below(9)][r.below(4)] as u64)); }
        }
        let mut all = devnet.constants.clone();
        all.extend(changed.clone());
        let at = |e: &str| eval(e.as_bytes(), &all).unwrap();
        // What the native structs hold: no vector without an item. Every number here is short of 2^22.
        let ok = ["SYNC_COMMITTEE_SIZE / 4", "SLOTS_PER_HISTORICAL_ROOT", "EPOCHS_PER_HISTORICAL_VECTOR", "EPOCHS_PER_SLASHINGS_VECTOR",
                  "MAX_COMMITTEES_PER_SLOT", "SLOTS_PER_EPOCH", "PTC_SIZE", "KZG_COMMITMENT_INCLUSION_PROOF_DEPTH", "KZG_COMMITMENTS_INCLUSION_PROOF_DEPTH"]
            .iter().all(|e| at(e) > 0);
        assert_eq!(Preset::from_constants(&all).is_ok(), ok, "a preset: {changed:?}");
        if !ok { refused += 1; continue }
        held += 1;
        let shown = changed.iter().map(|(n, v)| format!("{}={v}", String::from_utf8_lossy(n))).collect::<Vec<_>>().join(" ");
        let random = net(&format!("random {i} [{shown}]"), all, None);
        cases(&types, &random, &devnet, 6, &mut r, &mut |_, _, _| {});
    }
    println!("random presets: {held} held, {refused} refused");
}

/// Numbers that have no native struct, and files that make no preset.
fn refusals() {
    let known = Preset::MAINNET;
    assert_eq!(Preset::from_constants(&known.constants()), Ok(known));
    let NoPreset::Missing(first) = Preset::from_constants(&[]).unwrap_err() else { panic!("no constants") };
    assert_eq!(first, &known.constants()[0].0[..]);
    for (line, name) in [
        ("SYNC_COMMITTEE_SIZE: 0", "SYNC_COMMITTEE_SIZE"),
        // A quarter of it, a subcommittee, would have no member.
        ("SYNC_COMMITTEE_SIZE: 3", "SYNC_COMMITTEE_SIZE"),
        ("SLOTS_PER_HISTORICAL_ROOT: 4194304", "SLOTS_PER_HISTORICAL_ROOT"),
        ("SLOTS_PER_EPOCH: 0", "MIN_SEED_LOOKAHEAD"),
        ("MIN_SEED_LOOKAHEAD: 18446744073709551615", "MIN_SEED_LOOKAHEAD"),
        ("EPOCHS_PER_ETH1_VOTING_PERIOD: 18446744073709551615", "EPOCHS_PER_ETH1_VOTING_PERIOD"),
        ("PTC_SIZE: 65536", "PTC_SIZE"),
        ("BYTES_PER_LOGS_BLOOM: 128", "BYTES_PER_LOGS_BLOOM"),
    ] {
        assert_eq!(Preset::load(line.as_bytes(), &known), Err(NoPreset::Unsupported(name.as_bytes())));
    }
    assert_eq!(Preset::load(b"SLOTS_PER_EPOCH 8\n", &known), Err(NoPreset::Unread(1)));
    // The longest vector that the structs hold, and a number given by an expression over the file's others.
    assert!(Preset::load(b"SLOTS_PER_HISTORICAL_ROOT: 4194303", &known).is_ok());
    let nine = Preset::load(b"SLOTS_PER_EPOCH: 9\nSLOTS_PER_HISTORICAL_ROOT: 2 * SLOTS_PER_EPOCH", &known).unwrap();
    assert_eq!((nine.slots_per_historical_root(), nine.eth1_votes(), nine.proposer_lookahead()), (18, 576, 18));
}

/// shapes.rs has the types that the library's own `Shape`s of Deneb's block and state resolve to.
fn deneb_shapes(net: &Net) {
    let mut all = net.constants.clone();
    all.extend(deneb_constants());
    all.push((b"BYTES_PER_LOGS_BLOOM".to_vec(), 256));
    for (name, shape) in [("SignedBeaconBlock", deneb_block()), ("BeaconState", deneb_state())] {
        let t = shapes::schema("deneb", name, &|e| eval(e.as_bytes(), &all).unwrap() as usize);
        let s = shape.resolve(&all).unwrap();
        let value = s.default_value().unwrap();
        assert!(t.encode(&value) == s.encode(&value) && t.hash_tree_root(&value) == s.hash_tree_root(&value), "{name}");
    }
}

fn cases(types: &[Type], net: &Net, other: &Net, runs: usize, r: &mut Rng, seen: &mut dyn FnMut(&Type, &[u8], Option<Root>)) {
    let mut total = Counts::default();
    for t in types {
        let (s, o) = (schema(t, &net.constants), schema(t, &other.constants));
        let many = bounds(&s);
        let mut counts = Counts::default();
        for run in 0..runs {
            let f = Features { empty: r.coin(), few: r.coin(), full: r.coin(), ones: r.coin(), zeros: r.coin() };
            let (bumped, crossed) = (r.coin(), r.coin());
            let kinds: Vec<&str> = MUTATIONS.into_iter().filter(|_| r.coin()).collect();
            let mutated = r.coin();
            // The value's own schema: this one, one with a bound off by one, or the other preset's.
            let (from, at) = match (bumped && many > 0, crossed && r.coin()) {
                (true, false) => { let (at, by) = (r.below(many) as isize, if r.coin() { 1 } else { -1 }); (bump(&s, &mut at.clone(), by), (at, by)) }
                (_, true) => (bump(&o, &mut -1, 0), (-1, 0)),
                _ => (bump(&s, &mut -1, 0), (-1, 0)),
            };
            let mut bytes = from.encode(&sample(&from, f, r)).unwrap();
            if mutated { mutate(&mut bytes, &kinds, r) }
            let what = || format!("{} {}, {}, run {run}: {f:?}, bound {} by {}, crossed {crossed}, mutations {:?}, {} bytes",
                t.fork, t.name, net.name, at.0, at.1, if mutated { &kinds[..] } else { &[] }, bytes.len());
            seen(t, &bytes, check(t, net, &s, other, &o, &bytes, &what, &mut counts));
        }
        if runs >= 100 { assert!(counts.accepted > 0 && counts.refused > 0, "{} {} at {}: {} accepted, {} refused", t.fork, t.name, net.name, counts.accepted, counts.refused); }
        total.accepted += counts.accepted;
        total.refused += counts.refused;
        total.kept += counts.kept;
        total.dropped += counts.dropped;
    }
    if !net.name.starts_with("random") {
        println!("{}: {} types, {} cases accepted and {} refused by both; of the accepted, {} under {} refused by both",
            net.name, types.len(), total.accepted, total.refused, total.dropped, other.name);
    }
}
