//! Exact port of the prototype's `mulberry32` (JS `Math.imul` and `>>>`
//! become u32 wrapping ops).

pub struct Mulberry32(u32);

impl Mulberry32 {
    pub fn new(seed: u32) -> Self {
        Self(seed)
    }

    /// Next value in `[0, 1)`.
    pub fn next_f64(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// First ten outputs of `mulberry32(12345)`, taken from the prototype's
    /// function run under node.
    #[test]
    fn matches_js_sequence() {
        let js = [
            0.9797282677609473,
            0.3067522644996643,
            0.484205421525985,
            0.817934412509203,
            0.5094283693470061,
            0.34747186047025025,
            0.07375754183158278,
            0.7663964673411101,
            0.9968264393974096,
            0.8250224851071835,
        ];
        let mut r = Mulberry32::new(12345);
        for (i, want) in js.iter().enumerate() {
            assert_eq!(r.next_f64(), *want, "output {i}");
        }
    }
}
