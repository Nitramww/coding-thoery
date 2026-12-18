use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

pub struct Channel {
    rng: StdRng,
    pe: f64,
}

impl Channel {
    pub fn new(pe: f64, seed: Option<u64>) -> Self {
        let seed = seed.unwrap_or_else(rand::random);
        println!("Channel seed: {seed}");

        let mut channel = Self {
            rng: StdRng::seed_from_u64(seed),
            pe: 0.0,
        };
        channel.set_pe(pe);
        channel
    }

    pub fn set_pe(&mut self, pe: f64) {
        assert!((0.0..=1.0).contains(&pe), "pe must be in [0, 1], got {pe}");
        self.pe = pe;
    }

    // Returns the received bits and the error positions (starting at 1).
    pub fn send(&mut self, bits: &[u8]) -> (Vec<u8>, Vec<usize>) {
        let mut received = Vec::with_capacity(bits.len());
        let mut errors = Vec::new();

        for (i, &bit) in bits.iter().enumerate() {
            assert!(bit == 1 || bit == 0, "bit must be 0 or 1, got {bit}");
            if self.rng.gen_range(0.0..1.0) < self.pe {
                received.push(bit ^ 1);
                errors.push(i + 1);
            } else {
                received.push(bit);
            }
        }

        (received, errors)
    }
}
