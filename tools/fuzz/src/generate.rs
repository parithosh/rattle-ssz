//! Swarm generation of types, values and wire bytes. The input is a tape of choices; past its end, a generator seeded
//! by the whole tape goes on, so a short input still makes a full case and libFuzzer can still steer the start.

use crate::model::{self, T, V};

macro_rules! features {
    ($($name:ident)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy, PartialEq)]
        pub enum F { $($name),* }
        pub const FEATURES: &[(F, &str)] = &[$((F::$name, stringify!($name))),*];
    };
}

// The first word of the tape has one bit for each, so each is in a case with even odds.
features! {
    Bool Uint WideUint ByteVector ByteList BitVector BitList Vector List Container Progressive Union Compatible
    HugeLimit TightLimit Long Repeat Zeros Deep IllegalType
    Mutate RawBytes
    Packed Stream Proof Json Default Typed OtherHash WrongType
    Records
    Offsets
}

/// How much room a value takes.
fn weight(v: &V) -> usize {
    1 + match v {
        V::Seq(vs) => vs.iter().map(weight).sum(),
        V::Union(_, v) | V::Compatible(_, v) => weight(v),
        V::Bytes(b) => b.len() / 32,
        V::Bits(b) => b.len() / 256,
        _ => 0,
    }
}

/// Where the offsets of each sequence in a valid encoding lie, and where its parts at offsets start and end.
fn offsets(t: &T, bytes: &[u8], base: usize, out: &mut Vec<(Vec<usize>, usize, usize)>) {
    let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let parts: Vec<&T> = match t {
        T::Progressive(t, _) => return offsets(t, bytes, base, out),
        T::Union(ts) | T::Compatible(ts) => {
            if let Some((_, t)) = ts.iter().find(|o| o.0 == bytes[0]) { offsets(t, &bytes[1..], base + 1, out); }
            return;
        }
        T::Vector(t, n) if model::is_variable(t) => vec![&**t; *n],
        T::List(t, _) if model::is_variable(t) && !bytes.is_empty() => vec![&**t; word(0) / 4],
        T::Container(ts) if model::is_variable(t) => ts.iter().collect(),
        _ => return,
    };
    let (mut at, mut table) = (0, vec![]);
    for t in parts {
        let var = model::is_variable(t);
        if var { table.push((at, t)); }
        at += if var { 4 } else { model::size(t) as usize };
    }
    out.push((table.iter().map(|(at, _)| base + at).collect(), base + at, base + bytes.len()));
    for (i, (at, t)) in table.iter().enumerate() {
        let end = table.get(i + 1).map_or(bytes.len(), |next| word(next.0));
        offsets(t, &bytes[word(*at)..end], base + word(*at), out);
    }
}

pub struct Tape<'a> {
    data: &'a [u8],
    rng: u64,
    /// How many compatible unions the type being made is inside.
    unions: usize,
    pub features: u32,
}

impl<'a> Tape<'a> {
    pub fn new(data: &'a [u8]) -> Tape<'a> {
        let seed = data.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3));
        let mut tape = Tape { data, rng: seed | 1, unions: 0, features: 0 };
        tape.features = tape.u32();
        tape
    }

    /// No choices from the input, and the same ones each time: the packed and streaming paths, and the tree.
    pub fn plain() -> Tape<'static> {
        let features = 1 << F::Packed as u32 | 1 << F::Stream as u32 | 1 << F::Proof as u32;
        Tape { data: &[], rng: 1, unions: 0, features }
    }

    pub fn has(&self, f: F) -> bool {
        self.features >> (f as u32) & 1 == 1
    }

    /// The feature set of this case, for the log.
    pub fn features(&self) -> String {
        let on: Vec<&str> = FEATURES.iter().filter(|(f, _)| self.has(*f)).map(|(_, n)| *n).collect();
        format!("features=[{}]", on.join(","))
    }

    pub fn byte(&mut self) -> u8 {
        if let Some((b, rest)) = self.data.split_first() {
            self.data = rest;
            return *b;
        }
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng.wrapping_mul(0x2545F4914F6CDD1D) >> 56) as u8
    }

    pub fn u32(&mut self) -> u32 {
        u32::from_le_bytes([self.byte(), self.byte(), self.byte(), self.byte()])
    }

    pub fn u64(&mut self) -> u64 {
        (self.u32() as u64) << 32 | self.u32() as u64
    }

    /// A number below `n`.
    pub fn below(&mut self, n: usize) -> usize {
        if n <= 256 { self.byte() as usize % n.max(1) } else { self.u32() as usize % n }
    }

    pub fn chance(&mut self, percent: usize) -> bool {
        self.byte() as usize * 100 < percent * 256
    }

    /// What is left of the input itself.
    pub fn rest(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.data).to_vec()
    }

    pub fn pick<X: Clone>(&mut self, xs: &[X]) -> X {
        xs[self.below(xs.len())].clone()
    }

    /// A small count, near a chunk or byte boundary often.
    fn count(&mut self) -> usize {
        match self.below(4) {
            0 => self.pick(&[1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17]),
            1 => self.pick(&[31, 32, 33, 63, 64, 65]),
            2 if self.has(F::Long) => self.pick(&[127, 128, 129, 255, 256, 257, 511, 512, 513, 1023, 1025, 1280, 1281]),
            _ => 1 + self.below(12),
        }
    }

    fn limit(&mut self) -> usize {
        if self.has(F::HugeLimit) && self.chance(30) {
            return self.pick(&[
                usize::MAX, usize::MAX - 1, 1 << 63, (1 << 63) + 1, (1 << 63) - 1, 1 << 40, u32::MAX as usize, 1 << 32,
                (1 << 32) + 1, 1 << 62, usize::MAX / 8, usize::MAX / 32,
            ]);
        }
        if self.has(F::TightLimit) && self.chance(20) { return self.below(3); }
        self.count()
    }

    pub fn ty(&mut self) -> T {
        let depth = if self.has(F::Deep) { 5 } else { 3 };
        let mut budget = 24;
        let t = self.nested(depth, &mut budget);
        if self.has(F::IllegalType) && self.chance(50) { self.damage(t) } else { t }
    }

    fn leaf(&mut self) -> T {
        let mut kinds = vec![];
        for (i, f) in [F::Bool, F::Uint, F::WideUint, F::ByteVector, F::ByteList, F::BitVector, F::BitList].into_iter().enumerate() {
            if self.has(f) { kinds.push(i); }
        }
        if kinds.is_empty() { kinds.push(1); }
        match self.pick(&kinds) {
            0 => T::Bool,
            1 => T::Uint(self.pick(&[1, 2, 4, 8])),
            2 => T::Uint(self.pick(&[16, 32])),
            3 => T::ByteVector(if self.chance(50) { self.pick(&[1, 4, 20, 32, 48, 96, 256]) } else { self.count() }),
            4 => T::ByteList(self.limit()),
            5 => T::BitVector(self.count()),
            _ => T::BitList(self.limit()),
        }
    }

    fn nested(&mut self, depth: usize, budget: &mut usize) -> T {
        *budget = budget.saturating_sub(1);
        let mut kinds = vec![];
        for (i, f) in [F::Vector, F::List, F::Container, F::Progressive, F::Union, F::Compatible].into_iter().enumerate() {
            // Checking one takes time exponential in how deeply they nest, and `decode` checks at every value.
            if self.has(f) && !(f == F::Compatible && self.unions == 2) { kinds.push(i); }
        }
        if self.has(F::Records) && self.chance(20) { return self.records(); }
        if depth == 0 || *budget == 0 || kinds.is_empty() || self.chance(25) { return self.leaf(); }
        match self.pick(&kinds) {
            0 => {
                let t = self.nested(depth - 1, budget);
                let n = if model::is_variable(&t) || model::size(&t) > 64 { 1 + self.below(5) } else { self.count() };
                T::Vector(Box::new(t), n)
            }
            1 => T::List(Box::new(self.nested(depth - 1, budget)), self.limit()),
            2 => T::Container(self.members(depth, budget)),
            3 => self.progressive(depth, budget),
            4 => {
                let mut options = Vec::new();
                let gaps = self.chance(30);
                for id in 0..1 + self.below(4) as u8 {
                    let t = self.nested(depth - 1, budget);
                    options.push((if gaps { id * 31 + 3 } else { id }, t));
                }
                if options[0].0 == 0 && options.len() > 1 && self.chance(50) { options[0].1 = T::None; }
                T::Union(options)
            }
            _ => {
                self.unions += 1;
                let base = self.nested(depth - 1, budget);
                self.unions -= 1;
                let mut options: Vec<(u8, T)> = Vec::new();
                for i in 0..1 + self.below(4) as u8 {
                    let t = self.sibling(&base);
                    options.push((if self.chance(20) { 127 - i } else { 1 + 5 * i }, t));
                }
                T::Compatible(options)
            }
        }
    }

    /// A list of the two item shapes that the packed path has its own code for: fixed records, which it hashes as rows
    /// when they have a power of two of fields, and an offset before two fixed fields, as in an attestation.
    fn records(&mut self) -> T {
        let fixed = |tape: &mut Self| match tape.below(7) {
            0 => T::Bool,
            1 => T::BitVector(tape.pick(&[1, 7, 8, 9, 300])),
            2 => T::ByteVector(tape.pick(&[1, 20, 32, 48, 96])),
            3 => T::Vector(Box::new(T::Uint(2)), 1 + tape.below(20)),
            _ => T::Uint(tape.pick(&[1, 2, 4, 8, 16, 32])),
        };
        let n = self.pick(&[1, 2, 2, 3, 4, 4, 5, 8]);
        let record = T::Container((0..n).map(|_| fixed(self)).collect());
        let item = if self.chance(25) { self.pick(&[T::ByteVector(32), T::Uint(8), T::Uint(32), T::Bool]) } else if self.chance(60) { record } else {
            let tail = if self.chance(50) { T::BitList(self.pick(&[1, 9, 2048])) } else { T::ByteList(self.pick(&[0, 1, 64])) };
            let last = if self.chance(80) { T::ByteVector(self.pick(&[1, 32, 96])) } else { fixed(self) };
            T::Container(vec![tail, record, last])
        };
        if self.chance(15) { T::Vector(Box::new(item), 8 + self.below(9)) } else { T::List(Box::new(item), self.pick(&[8, 9, 16, 17, 33, 1 << 40])) }
    }

    fn members(&mut self, depth: usize, budget: &mut usize) -> Vec<T> {
        let n = if self.chance(10) { 8 } else { 1 + self.below(5) };
        (0..n).map(|_| self.nested(depth - 1, budget)).collect()
    }

    fn progressive(&mut self, depth: usize, budget: &mut usize) -> T {
        let limit = if self.chance(70) { usize::MAX } else { self.limit() };
        match self.below(4) {
            0 => T::Progressive(Box::new(T::ByteList(limit)), vec![]),
            1 => T::Progressive(Box::new(T::BitList(limit)), vec![]),
            2 => T::Progressive(Box::new(T::List(Box::new(self.nested(depth - 1, budget)), limit)), vec![]),
            _ => {
                let fields = self.members(depth, budget);
                let mask = self.mask(fields.len());
                T::Progressive(Box::new(T::Container(fields)), mask)
            }
        }
    }

    fn mask(&mut self, fields: usize) -> Vec<bool> {
        let gap = if self.has(F::Long) && self.chance(20) { 256usize.saturating_sub(fields) / fields } else { 3 };
        let mut mask = Vec::new();
        for _ in 0..fields {
            mask.extend(vec![false; self.below(gap + 1)]);
            mask.push(true);
        }
        mask
    }

    /// Another type that Merkleizes compatibly with `t`, most of the time.
    fn sibling(&mut self, t: &T) -> T {
        if self.chance(3) { return self.leaf(); }
        match t {
            // The same type but for its length or limit, which makes the union illegal.
            T::Vector(t, n) if self.chance(6) => T::Vector(t.clone(), n + 1),
            T::ByteVector(n) if self.chance(6) => T::ByteVector(n + 1),
            T::BitVector(n) if self.chance(6) => T::BitVector(n + 1),
            T::List(t, n) if self.chance(6) => T::List(t.clone(), n ^ 1),
            T::ByteList(n) if self.chance(6) => T::ByteList(n ^ 1),
            T::BitList(n) if self.chance(6) => T::BitList(n ^ 1),
            T::ByteVector(n) if self.chance(30) => T::Vector(Box::new(T::Uint(1)), *n),
            T::ByteList(n) if self.chance(30) => T::List(Box::new(T::Uint(1)), *n),
            T::Vector(t, n) => T::Vector(Box::new(self.sibling(t)), *n),
            T::List(t, n) => T::List(Box::new(self.sibling(t)), *n),
            T::Container(ts) => T::Container(ts.iter().map(|t| self.sibling(t)).collect()),
            T::Progressive(inner, mask) => match &**inner {
                T::Container(ts) => {
                    // Keep some of the slots, and add one past the end.
                    let (mut fields, mut slots, mut rest) = (Vec::new(), Vec::new(), ts.iter());
                    for on in mask {
                        let field = if *on { rest.next() } else { None };
                        let keep = field.is_some() && self.chance(70);
                        if keep { fields.push(self.sibling(field.unwrap())); }
                        slots.push(keep);
                    }
                    while slots.last() == Some(&false) { slots.pop(); }
                    if fields.is_empty() || (self.chance(30) && mask.len() < 256) {
                        slots.resize(mask.len(), false);
                        slots.push(true);
                        fields.push(self.leaf());
                    }
                    T::Progressive(Box::new(T::Container(fields)), slots)
                }
                inner => T::Progressive(Box::new(self.sibling(inner)), vec![]),
            },
            t => t.clone(),
        }
    }

    /// One change that may make the type illegal, somewhere in it.
    pub fn damage(&mut self, t: T) -> T {
        let down = self.chance(60);
        match t {
            T::Vector(t, n) if down => T::Vector(Box::new(self.damage(*t)), n),
            T::List(t, n) if down => T::List(Box::new(self.damage(*t)), n),
            T::Progressive(t, mask) if down => T::Progressive(Box::new(self.damage(*t)), mask),
            T::Container(mut ts) if down && !ts.is_empty() => {
                let i = self.below(ts.len());
                ts[i] = self.damage(ts[i].clone());
                T::Container(ts)
            }
            T::Union(mut ts) if down => {
                let i = self.below(ts.len());
                ts[i].1 = self.damage(ts[i].1.clone());
                T::Union(ts)
            }
            T::Compatible(mut ts) if down => {
                let i = self.below(ts.len());
                ts[i].1 = self.damage(ts[i].1.clone());
                T::Compatible(ts)
            }
            T::Vector(t, _) => T::Vector(t, self.pick(&[0, 1 << 29, 1 << 30, 1 << 32])),
            T::ByteVector(_) => T::ByteVector(self.pick(&[0, u32::MAX as usize + 1, usize::MAX])),
            T::BitVector(_) => T::BitVector(self.pick(&[0, 1 << 36, usize::MAX])),
            T::Progressive(t, mut mask) => {
                match self.below(4) {
                    0 => mask.push(false),
                    1 => mask.push(true),
                    2 => mask.insert(0, true),
                    _ => mask.clear(),
                }
                T::Progressive(t, mask)
            }
            T::Union(mut ts) => {
                let i = self.below(ts.len());
                match self.below(4) {
                    0 => ts[i].1 = T::None,
                    1 => ts[i].0 = self.pick(&[0, 1, 127, 128, 255]),
                    2 => ts.truncate(1),
                    _ => ts.clear(),
                }
                T::Union(ts)
            }
            T::Compatible(mut ts) => {
                let i = self.below(ts.len());
                match self.below(4) {
                    0 => ts[i].1 = T::None,
                    1 => ts[i].0 = self.pick(&[0, 1, 127, 128, 255]),
                    2 => ts[i].1 = self.leaf(),
                    _ => ts.clear(),
                }
                T::Compatible(ts)
            }
            T::Container(_) => T::Container(vec![]),
            t => if self.chance(50) { T::None } else { T::Progressive(Box::new(t), vec![]) },
        }
    }

    fn blob(&mut self, n: usize) -> Vec<u8> {
        if self.has(F::Zeros) && self.chance(50) { return vec![0; n]; }
        if self.has(F::Repeat) && self.chance(50) { return vec![self.byte(); n]; }
        (0..n).map(|_| self.byte()).collect()
    }

    fn len(&mut self, limit: usize, room: usize) -> usize {
        let n = match self.below(6) { 0 => 0, 1 => limit, 2 => 8 + self.below(10), 3 if self.has(F::Long) => 32 * (16 + self.below(30)), _ => self.count() };
        n.min(limit).min(room)
    }

    /// A value of a legal type. `room` bounds how many items, bytes or bits it may still hold.
    pub fn value(&mut self, t: &T, room: &mut usize) -> V {
        *room = room.saturating_sub(1);
        match t {
            T::Bool => V::Bool(self.chance(50)),
            T::Uint(n) => V::Uint(if self.chance(10) { vec![0xff; *n] } else { self.blob(*n) }),
            T::ByteVector(n) => V::Bytes(self.blob(*n)),
            T::ByteList(n) => { let k = self.len(*n, 2 * *room); V::Bytes(self.blob(k)) }
            T::BitVector(n) => { let b = self.blob(n.div_ceil(8)); V::Bits((0..*n).map(|i| b[i / 8] >> (i % 8) & 1 == 1).collect()) }
            T::BitList(n) => {
                let k = self.len(*n, 8 * *room);
                let b = self.blob(k.div_ceil(8));
                V::Bits((0..k).map(|i| b[i / 8] >> (i % 8) & 1 == 1).collect())
            }
            T::Vector(t, n) => V::Seq(self.items(t, *n, false, room)),
            T::List(t, n) => { let k = self.len(*n, *room); V::Seq(self.items(t, k, true, room)) }
            T::Container(ts) => V::Seq(ts.iter().map(|t| self.value(t, room)).collect()),
            T::Progressive(t, _) => self.value(t, room),
            T::Union(ts) => { let i = self.below(ts.len()); V::Union(ts[i].0, Box::new(self.value(&ts[i].1, room))) }
            T::Compatible(ts) => { let i = self.below(ts.len()); V::Compatible(ts[i].0, Box::new(self.value(&ts[i].1, room))) }
            T::None => V::None,
        }
    }

    /// `n` items, or fewer when `list` and the room is used up.
    fn items(&mut self, t: &T, n: usize, list: bool, room: &mut usize) -> Vec<V> {
        let mut out: Vec<V> = Vec::with_capacity(n);
        // All alike, for the shortcut that hashes one subtree for many equal chunks; or alike in runs.
        let alike = self.has(F::Repeat) && self.chance(25);
        for _ in 0..n {
            if list && *room == 0 { break; }
            if alike && !out.is_empty() {
                *room = room.saturating_sub(weight(&out[0]));
                out.push(out[0].clone());
                continue;
            }
            let again = self.has(F::Repeat) && !out.is_empty() && self.chance(75);
            let v = if !again {
                self.value(t, room)
            } else if let (T::Container(ts), V::Seq(last)) = (t, out.last().unwrap()) {
                // A record like the one above it but for a field: what the packed row cache looks for.
                let mut fields = last.clone();
                let i = self.below(2 * ts.len());
                if i < ts.len() { fields[i] = self.value(&ts[i], room); }
                V::Seq(fields)
            } else {
                let last = out.last().unwrap().clone();
                *room = room.saturating_sub(weight(&last));
                last
            };
            out.push(v);
        }
        out
    }

    /// A few edits of valid wire bytes, aimed at offsets, lengths, booleans, padding and selectors.
    /// Moves offsets of one sequence in a valid encoding, often beside a bad item of it: which of two faults a decoder
    /// reports depends on its order.
    pub fn move_offsets(&mut self, t: &T, bytes: &mut Vec<u8>) {
        let mut tables = Vec::new();
        offsets(t, bytes, 0, &mut tables);
        if tables.is_empty() { return; }
        // The longer of two, since a table of one offset has no order.
        let (a, b) = (self.pick(&tables), self.pick(&tables));
        let (table, start, end) = if a.0.len() > b.0.len() { a } else { b };
        let word = |bytes: &[u8], at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        if self.chance(60) && start < end {
            let i = start + self.below(end - start);
            bytes[i] = self.pick(&[0, 1, 2, 0xff]);
        }
        for _ in 0..1 + self.below(3) {
            let (at, other) = (self.pick(&table), self.pick(&table));
            let (old, new) = (word(bytes, at), word(bytes, other));
            let to = match self.below(5) {
                0 => old.wrapping_add(self.pick(&[1, 4, u32::MAX, u32::MAX - 3])),
                1 => new,
                2 => new.wrapping_sub(1),
                3 => { bytes[other..other + 4].copy_from_slice(&old.to_le_bytes()); new }
                _ => bytes.len() as u32 + self.pick(&[0, 1]),
            };
            bytes[at..at + 4].copy_from_slice(&to.to_le_bytes());
        }
    }

    pub fn mutate(&mut self, bytes: &mut Vec<u8>) {
        for _ in 0..1 + self.below(3) {
            let n = bytes.len();
            if n == 0 { bytes.push(self.byte()); continue; }
            let i = if self.chance(50) { self.below(n.min(64)) } else { self.below(n) };
            match self.below(9) {
                0 => bytes[i] ^= 1 << self.below(8),
                1 => bytes[i] = self.byte(),
                2 => bytes[i] = bytes[i].wrapping_add(self.pick(&[1, 4, 255, 252])),
                3 => bytes.truncate(i),
                4 => { bytes.pop(); }
                5 => { let b = self.pick(&[0, 1, 0xff]); bytes.push(b) }
                6 => { bytes.remove(i); }
                7 => { let b = self.byte(); bytes.insert(i, b) }
                _ => {
                    let at = i & !3;
                    if at + 4 <= n {
                        let word = self.pick(&[0, 1, 3, 4, n as u32, n as u32 + 1, n as u32 - 1, u32::MAX, 1 << 31]);
                        bytes[at..at + 4].copy_from_slice(&word.to_le_bytes());
                    }
                }
            }
        }
    }
}
