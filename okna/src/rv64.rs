//! RV64IM, LP64. PC i pozostały budżet następują po x0..x31.
//! Zatrzymanie na bramce oddaje sterowanie Ruby (bez callbacków przez FFI).
type State = [u64; 34];
const BAD: i32 = 1;
const BOUNDS: i32 = 2;
const LIMIT: i32 = 3;

fn sx(v: u64, bits: u32) -> u64 {
    (((v << (64 - bits)) as i64) >> (64 - bits)) as u64
}

fn muldiv(f: u64, a: u64, b: u64, word: bool) -> Result<u64, i32> {
    let (x, y) = (a as i64, b as i64);
    Ok(match f {
        0 => a.wrapping_mul(b),
        1 if !word => ((x as i128 * y as i128) >> 64) as u64,
        2 if !word => ((x as i128 * b as i128) >> 64) as u64,
        3 if !word => ((a as u128 * b as u128) >> 64) as u64,
        4 | 5 if b == 0 => u64::MAX,
        6 | 7 if b == 0 => a,
        4 => x.wrapping_div(y) as u64,
        5 => a / b,
        6 => x.wrapping_rem(y) as u64,
        7 => a % b,
        _ => return Err(BAD),
    })
}

fn alu(op: u64, f: u64, top: u64, a: u64, b: u64) -> Result<u64, i32> {
    let word = op & 8 != 0;
    let reg = op & 32 != 0;
    let shift = b & if word { 31 } else { 63 };
    let signed = word && !(reg && top == 1 && (f == 5 || f == 7));
    let narrow = |v| {
        if signed {
            sx(v, 32)
        } else if word {
            v & 0xffffffff
        } else {
            v
        }
    };
    let (a, b) = (narrow(a), narrow(b));
    let result = if reg && top == 1 {
        muldiv(f, a, b, word)?
    } else {
        let mode = if reg || word { top } else { top & !1 };
        if reg && mode != 0 && mode != 32 {
            return Err(BAD);
        }
        match f {
            0 if reg && mode == 32 => a.wrapping_sub(b),
            0 => a.wrapping_add(b),
            1 if mode == 0 => a << shift,
            5 if mode == 32 => ((a as i64) >> shift) as u64,
            5 if mode == 0 && word => (a as u32 >> shift) as u64,
            5 if mode == 0 => a >> shift,
            _ if word || (reg && mode != 0) => return Err(BAD),
            2 => ((a as i64) < (b as i64)) as u64,
            3 => (a < b) as u64,
            4 => a ^ b,
            6 => a | b,
            7 => a & b,
            _ => return Err(BAD),
        }
    };
    Ok(if word { sx(result, 32) } else { result })
}

fn range(mem: &mut [u8], addr: u64, n: usize) -> Result<&mut [u8], i32> {
    let i = usize::try_from(addr).map_err(|_| BOUNDS)?;
    mem.get_mut(i..).and_then(|s| s.get_mut(..n)).ok_or(BOUNDS)
}

fn execute(r: &mut State, mem: &mut [u8]) -> Result<(), i32> {
    loop {
        let pc = r[32];
        if pc & 3 != 0 {
            return Err(BOUNDS);
        }
        if (4..=520).contains(&pc) {
            return Ok(());
        }
        if r[33] == 0 {
            return Err(LIMIT);
        }
        r[33] -= 1;
        let i = u32::from_le_bytes(range(mem, pc, 4)?.try_into().map_err(|_| BOUNDS)?) as u64;
        let op = i & 127;
        let f = i >> 12 & 7;
        let rd = (i >> 7 & 31) as usize;
        let a = r[(i >> 15 & 31) as usize];
        let b = r[(i >> 20 & 31) as usize];
        let imm = sx(i >> 20, 12);
        let upper = sx(i & !4095, 32);
        let mut next = pc + 4;
        let v = match op {
            0x37 => upper,
            0x17 => pc.wrapping_add(upper),
            0x6f => {
                let d = (i >> 31 << 20) | (i & 0xff000) | (i >> 9 & 0x800) | (i >> 20 & 0x7fe);
                next = pc.wrapping_add(sx(d, 21));
                pc + 4
            }
            0x67 if f == 0 => {
                next = a.wrapping_add(imm) & !1;
                pc + 4
            }
            0x63 => {
                let take = match f {
                    0 => a == b,
                    1 => a != b,
                    4 => (a as i64) < (b as i64),
                    5 => (a as i64) >= (b as i64),
                    6 => a < b,
                    7 => a >= b,
                    _ => return Err(BAD),
                };
                let d = (i >> 31 << 12) | (i << 4 & 0x800) | (i >> 20 & 0x7e0) | (i >> 7 & 30);
                r[32] = if take {
                    pc.wrapping_add(sx(d, 13))
                } else {
                    next
                };
                continue;
            }
            3 if f < 7 => {
                let n = 1 << (f & 3);
                let mut bytes = [0; 8];
                bytes[..n].copy_from_slice(range(mem, a.wrapping_add(imm), n)?);
                let val = u64::from_le_bytes(bytes);
                if f < 3 { sx(val, n as u32 * 8) } else { val }
            }
            0x23 if f < 4 => {
                let d = sx((i >> 25 << 5) | rd as u64, 12);
                let n = 1 << f;
                range(mem, a.wrapping_add(d), n)?.copy_from_slice(&b.to_le_bytes()[..n]);
                r[32] = next;
                continue;
            }
            0x13 | 0x1b => alu(op, f, i >> 25, a, imm)?,
            0x33 | 0x3b => alu(op, f, i >> 25, a, b)?,
            0x0f if f == 0 || f == 1 => {
                r[32] = next;
                continue;
            }
            _ => return Err(BAD),
        };
        if rd != 0 {
            r[rd] = v;
        }
        r[32] = next;
    }
}

/// # Safety
/// Fiddle przekazuje dwa rozłączne, wyłączne bufory: 34 wyrównane u64
/// i len bajtów. Żaden adres gościa nie jest wskaźnikiem hosta.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rv64_run(state: *mut State, ram: *mut u8, len: usize) -> i32 {
    std::panic::catch_unwind(|| {
        let (r, mem) = unsafe { (&mut *state, std::slice::from_raw_parts_mut(ram, len)) };
        execute(r, mem).err().unwrap_or(0)
    })
    .unwrap_or(BAD)
}
