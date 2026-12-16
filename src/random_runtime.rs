// Non-cryptographic, process-local pseudorandom numbers.
// Seeded subtractive generator follows the XPscript/.NET seeded Random model.
// No claim of identical output for every .NET version or unseeded sequence.
struct BasicRandom {
    pool: [i64; 56],
    left: usize,
    right: usize,
}
impl BasicRandom {
    const MODULUS: i64 = i32::MAX as i64;
    fn seeded(seed: i32) -> Self {
        let m = Self::MODULUS;
        let mut pool = [0; 56];
        let magnitude = i64::from(seed).abs().min(m);
        let mut previous = (161803398 - magnitude).rem_euclid(m);
        pool[55] = previous;
        let mut next = 1;
        for i in 1..55 {
            let at = (21 * i) % 55;
            pool[at] = next;
            next = (previous - next).rem_euclid(m);
            previous = pool[at];
        }
        for _ in 0..4 {
            for i in 1..56 {
                pool[i] = (pool[i] - pool[1 + (i + 30) % 55]).rem_euclid(m);
            }
        }
        Self { pool, left: 0, right: 21 }
    }
    fn sample(&mut self) -> f64 {
        self.left = self.left % 55 + 1;
        self.right = self.right % 55 + 1;
        let n = (self.pool[self.left] - self.pool[self.right]).rem_euclid(Self::MODULUS);
        self.pool[self.left] = n;
        n as f64 * (1.0 / Self::MODULUS as f64)
    }
}
fn automatic_seed() -> i32 {
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
    h.write_u32(std::process::id());
    h.finish() as i32
}
std::thread_local! {
    static BASIC_RANDOM: RefCell<BasicRandom> = RefCell::new(BasicRandom::seeded(automatic_seed()));
}
fn randomize(args: Vec<V>) {
    let seed = match args.first() {
        Some(v) => i32::try_from(integer(v)).unwrap_or_else(|_|script_error(6,"Randomize seed outside Integer range")),
        None => automatic_seed(),
    };
    BASIC_RANDOM.with(|r| *r.borrow_mut() = BasicRandom::seeded(seed));
}
fn rnd(args: &[V]) -> V {
    // XPscript accepts a numeric argument but advances the generator regardless.
    if let Some(v) = args.first() {
        let _ = number(v);
    }
    V::Double(BASIC_RANDOM.with(|r| r.borrow_mut().sample()))
}
