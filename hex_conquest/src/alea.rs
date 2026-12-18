//! Petit generateur aleatoire deterministe (xorshift64*), sans dependance.

pub struct Alea(u64);

impl Alea {
    pub fn new(seed: u64) -> Self {
        Alea(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    pub fn depuis_horloge() -> (Self, u64) {
        let s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1)
            | 1;
        (Alea::new(s), s)
    }

    pub fn u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn f32(&mut self) -> f32 {
        (self.u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Entier dans [min, max] inclus.
    #[allow(dead_code)]
    pub fn entre(&mut self, min: u32, max: u32) -> u32 {
        min + (self.u64() % (max - min + 1) as u64) as u32
    }

    pub fn melanger<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = (self.u64() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }
}
