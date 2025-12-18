use std::time::{SystemTime, UNIX_EPOCH};

pub struct RState {
    s: u32,
}

impl RState {
    pub fn new() -> RState {
        return RState {
            s: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("Backward time travel")
                .as_millis() as u32,
        };
    }
}

const FRAND: [fn(&mut RState); 3] = [linear, shift, comp];

pub fn rand(state: &mut RState) -> u32 {
    FRAND[state.s as usize % FRAND.len()](state);
    state.s
}

fn linear(s: &mut RState) {
    s.s = (s.s.wrapping_mul(9301).wrapping_add(49297)) % 233280;
}

fn shift(s: &mut RState) {
    let mut a = s.s ^ (s.s << 13);
    a = a ^ (a >> 7);
    a = a ^ (a << 17);
    s.s = a;
}

fn comp(s: &mut RState) {
    let mut a = s.s;
    a = ((a << 13) ^ a) - (a >> 21);
    let mut n = (a
        .wrapping_mul(a.wrapping_mul(a.wrapping_mul(15731)).wrapping_add(789221))
        .wrapping_add(771171059))
        & 0x7FFFFFFF;
    n = n.wrapping_add(a);
    s.s = ((n << 13) ^ n) - (n >> 21);
}
