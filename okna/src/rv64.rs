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
fn load<const N: usize>(mem: &[u8], addr: u64) -> Result<[u8; N], i32> {
    let i = addr as usize;
    mem.get(i..i.wrapping_add(N)).and_then(|s| s.try_into().ok()).ok_or(BOUNDS)
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Add, Sub, Sll, Srl, Sra, And, Or, Xor, Slt, Sltu, AddW, SubW, SllW, SrlW, SraW, Mul, MulW,
    Beq, Bne, Blt, Bge, Bltu, Bgeu, Lb, Lh, Lw, Ld, Lbu, Lhu, Lwu, Sb, Sh, Sw, Sd,
    Upper, Auipc, Jal, Jalr, Fence, Alu, Bad,
}
/// Rozłożona instrukcja. Kluczem jest sam jej kod, więc program może się nadpisać w pamięci.
#[derive(Clone, Copy)]
struct Op {
    raw: u32,
    kind: Kind,
    rd: u8,
    a: u8,
    b: u8,
    imm: u64,
}
/// Zapis do x0 ląduje w `SINK`, a stała instrukcji udaje rejestr `IMM`.
const SINK: u8 = 32;
const IMM: u8 = 33;

fn decode(raw: u32) -> Op {
    use Kind::*;
    let i = raw as u64;
    let (op, f, top) = (i & 127, i >> 12 & 7, i >> 25);
    let rd = (i >> 7 & 31) as u8;
    let mut out = Op {
        raw,
        kind: Bad,
        rd: if rd == 0 { SINK } else { rd },
        a: (i >> 15 & 31) as u8,
        b: (i >> 20 & 31) as u8,
        imm: sx(i >> 20, 12),
    };
    out.kind = match op {
        0x37 | 0x17 => {
            out.imm = sx(i & !4095, 32);
            if op == 0x37 { Upper } else { Auipc }
        }
        0x6f => {
            out.imm = sx((i >> 31 << 20) | (i & 0xff000) | (i >> 9 & 0x800) | (i >> 20 & 0x7fe), 21);
            Jal
        }
        0x67 if f == 0 => Jalr,
        0x63 => {
            out.imm = sx((i >> 31 << 12) | (i << 4 & 0x800) | (i >> 20 & 0x7e0) | (i >> 7 & 30), 13);
            [Beq, Bne, Bad, Bad, Blt, Bge, Bltu, Bgeu][f as usize]
        }
        3 => [Lb, Lh, Lw, Ld, Lbu, Lhu, Lwu, Bad][f as usize],
        0x23 if f < 4 => {
            out.imm = sx((i >> 25 << 5) | rd as u64, 12);
            [Sb, Sh, Sw, Sd][f as usize]
        }
        0x13 | 0x33 => {
            let plain = if op == 0x13 { !matches!(f, 1 | 5) || top & !1 == 0 } else { top == 0 };
            let kind = match f {
                _ if op == 0x33 && top == 1 && f == 0 => Mul,
                0 if op == 0x33 && top == 32 => Sub,
                5 if top & !(op == 0x13) as u64 == 32 => Sra,
                _ if !plain => Alu,
                _ => [Add, Sll, Slt, Sltu, Xor, Srl, Or, And][f as usize],
            };
            if op == 0x13 {
                out.b = IMM
            }
            kind
        }
        0x1b | 0x3b => {
            let kind = match (f, top) {
                (0, _) if op == 0x1b => AddW,
                (0, 0) => AddW,
                (0, 32) => SubW,
                (0, 1) => MulW,
                (1, 0) => SllW,
                (5, 0) => SrlW,
                (5, 32) => SraW,
                _ => Alu,
            };
            if op == 0x1b {
                out.b = IMM
            }
            kind
        }
        0x0f if f < 2 => Fence,
        _ => Bad,
    };
    out
}

fn execute(state: &mut State, mem: &mut [u8]) -> Result<(), i32> {
    let mut r = [0; 64];
    r[..32].copy_from_slice(&state[..32]);
    let [pc, left] = &mut state[32..] else { return Err(BAD) };
    let end = run(&mut r, pc, left, mem);
    state[..32].copy_from_slice(&r[..32]);
    end
}
fn run(r: &mut [u64; 64], at: &mut u64, budget: &mut u64, mem: &mut [u8]) -> Result<(), i32> {
    use Kind::*;
    let mut seen = [decode(0); 4096];
    let (mut pc, mut left) = (*at, *budget);
    let end = loop {
        if pc & 3 != 0 {
            break Err(BOUNDS);
        }
        if (4..=520).contains(&pc) {
            break Ok(());
        }
        if left == 0 {
            break Err(LIMIT);
        }
        left -= 1;
        let raw = match load(mem, pc) {
            Ok(bytes) => u32::from_le_bytes(bytes),
            Err(e) => break Err(e),
        };
        let slot = &mut seen[pc as usize >> 2 & 4095];
        if slot.raw != raw {
            *slot = decode(raw);
        }
        let op = *slot;
        r[IMM as usize] = op.imm;
        let a = r[op.a as usize & 63];
        let b = r[op.b as usize & 63];
        let near = a.wrapping_add(op.imm);
        macro_rules! check {
            ($e:expr) => {
                match $e {
                    Ok(v) => v,
                    Err(e) => break Err(e),
                }
            };
        }
        macro_rules! jump {
            ($take:expr) => {{
                pc = if $take { pc.wrapping_add(op.imm) } else { pc + 4 };
                continue;
            }};
        }
        macro_rules! store {
            ($v:expr) => {{
                let bytes = $v.to_le_bytes();
                check!(range(mem, near, bytes.len())).copy_from_slice(&bytes);
                pc += 4;
                continue;
            }};
        }
        let v = match op.kind {
            Add => a.wrapping_add(b),
            Sub => a.wrapping_sub(b),
            Sll => a << (b & 63),
            Srl => a >> (b & 63),
            Sra => ((a as i64) >> (b & 63)) as u64,
            And => a & b,
            Or => a | b,
            Xor => a ^ b,
            Slt => ((a as i64) < (b as i64)) as u64,
            Sltu => (a < b) as u64,
            AddW => a.wrapping_add(b) as i32 as u64,
            SubW => a.wrapping_sub(b) as i32 as u64,
            SllW => ((a as u32) << (b & 31)) as i32 as u64,
            SrlW => (a as u32 >> (b & 31)) as i32 as u64,
            SraW => (a as i32 >> (b & 31)) as u64,
            Mul => a.wrapping_mul(b),
            MulW => a.wrapping_mul(b) as i32 as u64,
            Beq => jump!(a == b),
            Bne => jump!(a != b),
            Blt => jump!((a as i64) < (b as i64)),
            Bge => jump!((a as i64) >= (b as i64)),
            Bltu => jump!(a < b),
            Bgeu => jump!(a >= b),
            Lb => check!(load::<1>(mem, near))[0] as i8 as u64,
            Lbu => check!(load::<1>(mem, near))[0] as u64,
            Lh => i16::from_le_bytes(check!(load(mem, near))) as u64,
            Lhu => u16::from_le_bytes(check!(load(mem, near))) as u64,
            Lw => i32::from_le_bytes(check!(load(mem, near))) as u64,
            Lwu => u32::from_le_bytes(check!(load(mem, near))) as u64,
            Ld => u64::from_le_bytes(check!(load(mem, near))),
            Sb => store!(b as u8),
            Sh => store!(b as u16),
            Sw => store!(b as u32),
            Sd => store!(b),
            Upper => op.imm,
            Auipc => pc.wrapping_add(op.imm),
            Jal => {
                r[op.rd as usize & 63] = pc + 4;
                pc = pc.wrapping_add(op.imm);
                continue;
            }
            Jalr => {
                r[op.rd as usize & 63] = pc + 4;
                pc = near & !1;
                continue;
            }
            Fence => {
                pc += 4;
                continue;
            }
            Alu => {
                let i = raw as u64;
                check!(alu(i & 127, i >> 12 & 7, i >> 25, a, b))
            }
            Bad => break Err(BAD),
        };
        r[op.rd as usize & 63] = v;
        pc += 4;
    };
    (*at, *budget) = (pc, left);
    end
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
