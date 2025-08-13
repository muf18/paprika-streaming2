/// Fixed-point decimal using i64 with 1e-8 scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fp(pub i64);
const SCALE: i128 = 100_000_000;

impl Fp {
    pub fn zero() -> Self { Fp(0) }
    pub fn is_zero(&self) -> bool { self.0 == 0 }
    pub fn from_str(s: &str) -> Option<Self> {
        if s.is_empty() { return None; }
        let neg = s.starts_with('-');
        let s = if neg { &s[1..] } else { s };
        let mut parts = s.split('.');
        let int = parts.next()?.parse::<i128>().ok()?;
        let frac = parts.next().unwrap_or("0");
        if frac.len() > 8 { return None; }
        let frac_scaled = format!("{:0<8}", frac).parse::<i128>().ok()?;
        let mut v = int.saturating_mul(SCALE).saturating_add(frac_scaled);
        if neg { v = -v; }
        if v < i64::MIN as i128 || v > i64::MAX as i128 { return None; }
        Some(Fp(v as i64))
    }
    pub fn to_string(self) -> String {
        let v = self.0 as i128;
        let neg = v < 0;
        let v = v.abs();
        let int = v / SCALE;
        let frac = v % SCALE;
        let s = format!("{}.{:08}", int, frac);
        if neg { format!("-{s}") } else { s }
    }
    pub fn mul(self, other: Self) -> Self {
        // (a*b)/SCALE
        let a = self.0 as i128;
        let b = other.0 as i128;
        Fp(((a * b) / SCALE) as i64)
    }
    pub fn add(self, other: Self) -> Self { Fp(self.0.saturating_add(other.0)) }
    pub fn sub(self, other: Self) -> Self { Fp(self.0.saturating_sub(other.0)) }
}

impl From<i64> for Fp { fn from(v: i64) -> Self { Fp(v * (SCALE as i64)) } }
