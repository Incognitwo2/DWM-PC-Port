//! Register-and-memory model the bank $00 home routines run on.
//!
//! Each ported routine takes `&mut Home`, reads its inputs from the same
//! registers the ROM routine reads and leaves its results in the same
//! registers and RAM bytes. Writes below `$8000` are ROM bank-select style
//! writes: they are recorded in `log` instead of changing memory, and calls
//! into code that is not ported natively are recorded the same way, so the
//! oracle can compare the ordered side effects with the ROM run.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A write to a ROM-mapped address (bank select, MBC registers).
    RomWrite(u16, u8),
    /// A call to code outside the ported set: target and A, B, C, D, E, H, L.
    Call(u16, [u8; 7]),
}

#[derive(Clone)]
pub struct Home {
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub zero: bool,
    pub carry: bool,
    pub mem: Vec<u8>,
    pub log: Vec<Event>,
    /// Return address of the routine being run (what a `pop af` of the caller's frame sees).
    pub ret_addr: u16,
    /// Set when a routine discarded its caller's frame: the caller must return too.
    pub unwind: bool,
}

impl Default for Home {
    fn default() -> Self {
        Self::new()
    }
}

impl Home {
    pub fn new() -> Self {
        Home {
            a: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            zero: false,
            carry: false,
            mem: vec![0; 0x10000],
            log: Vec::new(),
            ret_addr: 0xFFFF,
            unwind: false,
        }
    }

    pub fn hl(&self) -> u16 {
        u16::from(self.h) << 8 | u16::from(self.l)
    }
    pub fn bc(&self) -> u16 {
        u16::from(self.b) << 8 | u16::from(self.c)
    }
    pub fn de(&self) -> u16 {
        u16::from(self.d) << 8 | u16::from(self.e)
    }
    pub fn set_hl(&mut self, v: u16) {
        self.h = (v >> 8) as u8;
        self.l = v as u8;
    }
    pub fn set_bc(&mut self, v: u16) {
        self.b = (v >> 8) as u8;
        self.c = v as u8;
    }
    pub fn set_de(&mut self, v: u16) {
        self.d = (v >> 8) as u8;
        self.e = v as u8;
    }

    pub fn rd(&self, addr: u16) -> u8 {
        self.mem[usize::from(addr)]
    }
    pub fn rd16(&self, addr: u16) -> u16 {
        u16::from(self.rd(addr)) | u16::from(self.rd(addr.wrapping_add(1))) << 8
    }
    pub fn wr(&mut self, addr: u16, v: u8) {
        if addr < 0x8000 {
            self.log.push(Event::RomWrite(addr, v));
        } else {
            self.mem[usize::from(addr)] = v;
        }
    }
    pub fn wr16(&mut self, addr: u16, v: u16) {
        self.wr(addr, v as u8);
        self.wr(addr.wrapping_add(1), (v >> 8) as u8);
    }

    /// Records a call to a routine that is not part of the native set.
    pub fn call_out(&mut self, target: u16) {
        let regs = [self.a, self.b, self.c, self.d, self.e, self.h, self.l];
        self.log.push(Event::Call(target, regs));
    }

    // ---- ALU helpers: update A and the zero / carry flags like the SM83 ----

    pub fn add(&mut self, v: u8) {
        let r = u16::from(self.a) + u16::from(v);
        self.a = r as u8;
        self.zero = self.a == 0;
        self.carry = r > 0xFF;
    }
    pub fn adc(&mut self, v: u8) {
        let r = u16::from(self.a) + u16::from(v) + u16::from(self.carry);
        self.a = r as u8;
        self.zero = self.a == 0;
        self.carry = r > 0xFF;
    }
    pub fn sub(&mut self, v: u8) {
        self.carry = self.a < v;
        self.a = self.a.wrapping_sub(v);
        self.zero = self.a == 0;
    }
    pub fn sbc(&mut self, v: u8) {
        let c = u8::from(self.carry);
        let r = i16::from(self.a) - i16::from(v) - i16::from(c);
        self.a = r as u8;
        self.zero = self.a == 0;
        self.carry = r < 0;
    }
    pub fn cp(&mut self, v: u8) {
        self.zero = self.a == v;
        self.carry = self.a < v;
    }
    pub fn and(&mut self, v: u8) {
        self.a &= v;
        self.zero = self.a == 0;
        self.carry = false;
    }
    pub fn or(&mut self, v: u8) {
        self.a |= v;
        self.zero = self.a == 0;
        self.carry = false;
    }
    pub fn xor(&mut self, v: u8) {
        self.a ^= v;
        self.zero = self.a == 0;
        self.carry = false;
    }
    /// `add hl,rr`: only the carry flag changes besides the half-carry.
    pub fn add_hl(&mut self, v: u16) {
        let (r, c) = self.hl().overflowing_add(v);
        self.set_hl(r);
        self.carry = c;
    }
    /// `inc r` / `dec r` on a byte: sets zero, keeps carry.
    pub fn inc8(&mut self, v: u8) -> u8 {
        let r = v.wrapping_add(1);
        self.zero = r == 0;
        r
    }
    pub fn dec8(&mut self, v: u8) -> u8 {
        let r = v.wrapping_sub(1);
        self.zero = r == 0;
        r
    }
    /// `or a`: zero from A, carry cleared.
    pub fn test_a(&mut self) {
        self.zero = self.a == 0;
        self.carry = false;
    }
    /// Shifts and rotates through the carry flag, setting zero like the CB ops.
    pub fn sla(&mut self, v: u8) -> u8 {
        self.carry = v & 0x80 != 0;
        let r = v << 1;
        self.zero = r == 0;
        r
    }
    pub fn srl(&mut self, v: u8) -> u8 {
        self.carry = v & 1 != 0;
        let r = v >> 1;
        self.zero = r == 0;
        r
    }
    pub fn rl(&mut self, v: u8) -> u8 {
        let r = v << 1 | u8::from(self.carry);
        self.carry = v & 0x80 != 0;
        self.zero = r == 0;
        r
    }
    pub fn rr(&mut self, v: u8) -> u8 {
        let r = v >> 1 | u8::from(self.carry) << 7;
        self.carry = v & 1 != 0;
        self.zero = r == 0;
        r
    }
    /// `rrca`: rotate A right; zero is cleared, carry takes the old bit 0.
    pub fn rrca(&mut self) {
        self.carry = self.a & 1 != 0;
        self.a = self.a.rotate_right(1);
        self.zero = false;
    }
    pub fn rlca(&mut self) {
        self.carry = self.a & 0x80 != 0;
        self.a = self.a.rotate_left(1);
        self.zero = false;
    }
    /// `swap r`: exchange the nibbles; zero from the result, carry cleared.
    pub fn swap(&mut self, v: u8) -> u8 {
        let r = v.rotate_left(4);
        self.zero = r == 0;
        self.carry = false;
        r
    }
    /// `bit n,r`: zero is set when the bit is clear.
    pub fn bit(&mut self, v: u8, n: u8) {
        self.zero = v & (1 << n) == 0;
    }
    /// `rra`: rotate A right through carry; zero is cleared.
    pub fn rra(&mut self) {
        let c = self.carry;
        self.carry = self.a & 1 != 0;
        self.a = self.a >> 1 | u8::from(c) << 7;
        self.zero = false;
    }
    /// `rrc r`: rotate right with carry = old bit 0; zero from the result.
    pub fn rrc(&mut self, v: u8) -> u8 {
        let r = v.rotate_right(1);
        self.carry = v & 1 != 0;
        self.zero = r == 0;
        r
    }
    /// `rlc r`: rotate left with carry = old bit 7; zero from the result.
    pub fn rlc(&mut self, v: u8) -> u8 {
        let r = v.rotate_left(1);
        self.carry = v & 0x80 != 0;
        self.zero = r == 0;
        r
    }
    /// `sra r`: arithmetic shift right (bit 7 kept), carry = old bit 0.
    pub fn sra(&mut self, v: u8) -> u8 {
        let r = v >> 1 | (v & 0x80);
        self.carry = v & 1 != 0;
        self.zero = r == 0;
        r
    }
    /// `rla`: rotate A left through carry; zero is cleared.
    pub fn rla_a(&mut self) {
        let c = self.carry;
        self.carry = self.a & 0x80 != 0;
        self.a = self.a << 1 | u8::from(c);
        self.zero = false;
    }
}
