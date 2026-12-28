// Medium Rust module exercising structs, enums, impls, loops, match, Option, Result,
// bitwise ops, numeric casts, and iterator chains.

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Mode {
    Fast = 0,
    Safe = 1,
    Exact = 2,
}

#[derive(Copy, Clone)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub fn new(x: f64, y: f64) -> Vec2 {
        Vec2 { x, y }
    }

    pub fn dot(self, other: Vec2) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn norm_sq(self) -> f64 {
        self.dot(self)
    }

    pub fn scale(self, factor: f64) -> Vec2 {
        Vec2 {
            x: self.x * factor,
            y: self.y * factor,
        }
    }
}

pub struct Accumulator {
    pub sum: i64,
    pub count: u64,
    pub max_val: i64,
}

impl Accumulator {
    pub fn new() -> Accumulator {
        Accumulator {
            sum: 0,
            count: 0,
            max_val: i64::MIN,
        }
    }

    pub fn push(&mut self, v: i64) {
        self.sum += v;
        self.count += 1;
        if v > self.max_val {
            self.max_val = v;
        }
    }

    pub fn average(&self) -> Option<i64> {
        if self.count == 0 {
            None
        } else {
            Some(self.sum / (self.count as i64))
        }
    }
}

pub fn hash_step(state: u64, byte: u8) -> u64 {
    let mut h = state ^ (byte as u64);
    h = h.wrapping_mul(0x100000001b3);
    h ^ (h >> 17)
}

pub fn fnv1a(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data {
        h = hash_step(h, *b);
    }
    h
}

pub fn fibonacci(n: u32) -> u64 {
    if n <= 1 {
        return n as u64;
    }
    let mut a: u64 = 0;
    let mut b: u64 = 1;
    let mut i: u32 = 2;
    while i <= n {
        let next = a.wrapping_add(b);
        a = b;
        b = next;
        i += 1;
    }
    b
}

pub fn sum_even_squares(limit: i64) -> i64 {
    (0..limit)
        .filter(|x| x % 2 == 0)
        .map(|x| x * x)
        .sum()
}

pub fn mode_weight(m: Mode, base: i64) -> i64 {
    match m {
        Mode::Fast => base,
        Mode::Safe => base * 2 + 1,
        Mode::Exact => base * 4 + 3,
    }
}

pub fn classify_byte(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => 1,
        b'a'..=b'z' | b'A'..=b'Z' => 2,
        b' ' | b'\t' | b'\n' => 3,
        _ => 0,
    }
}

pub fn checked_div_add(a: i64, b: i64, c: i64) -> Result<i64, i64> {
    if b == 0 {
        Err(-1)
    } else {
        Ok(a / b + c)
    }
}

pub fn run_pipeline(items: &[i64], m: Mode) -> i64 {
    let mut acc = Accumulator::new();
    for x in items {
        let w = mode_weight(m, *x);
        acc.push(w);
    }
    acc.average().unwrap_or(0)
}
