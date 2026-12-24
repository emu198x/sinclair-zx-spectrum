use emu198x_common_sinclair_zx_spectrum::memory::{Bank16K, MemoryBus};
use emu198x_common_sinclair_zx_spectrum::snapshot::Paged128kMemory;
use std::path::Path;

/// The Scorpion's 64 KB of ROM and 256 KB of RAM, in 16 KB pages, and the two
/// paging latches.
///
/// | Addresses       | Contents                                             |
/// |-----------------|------------------------------------------------------|
/// | `$0000`-`$3FFF` | a ROM page, or RAM page 0 when `$1FFD` bit 0 is set  |
/// | `$4000`-`$7FFF` | RAM page 5                                           |
/// | `$8000`-`$BFFF` | RAM page 2                                           |
/// | `$C000`-`$FFFF` | RAM page 0-15: `$7FFD` bits 0-2, plus 8 for `$1FFD` bit 4 |
///
/// The ROM pages are, in order, 128 BASIC, 48 BASIC, the service monitor and
/// TR-DOS (Scorpion ZS 256 Turbo user guide, "Memory allocation").
///
/// Each latch is a six-bit register: D48 for `$7FFD` and D49 for `$1FFD`
/// (Scorpion yellow-board circuit). A hardware reset clears both.
///
/// Banks live behind `Vec<Bank16K>` so that `serde`'s deserializer
/// processes one 16 KB chunk at a time into heap memory rather than
/// materialising the whole 320 KB inline-array on the caller's stack.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct MemoryScorpion {
    rom: Vec<Bank16K>,
    ram: Vec<Bank16K>,
    paging_7ffd: u8,
    paging_1ffd: u8,
    locked: bool,
}

impl MemoryScorpion {
    /// ROM bank holding TR-DOS, which only the Beta Disk overlay reaches.
    pub const TRDOS_ROM_BANK: u8 = 3;

    /// ROM bank holding the service monitor.
    const MONITOR_ROM_BANK: u8 = 2;

    pub fn new() -> Self {
        Self {
            rom: vec![Bank16K::zeroed(); 4],
            ram: vec![Bank16K::zeroed(); 16],
            paging_7ffd: 0,
            paging_1ffd: 0,
            locked: false,
        }
    }

    pub fn load_roms(&mut self, rom0: &[u8], rom1: &[u8], rom2: &[u8], rom3: &[u8]) {
        for (i, data) in [rom0, rom1, rom2, rom3].iter().enumerate() {
            let len = data.len().min(16384);
            self.rom[i][..len].copy_from_slice(&data[..len]);
        }
    }

    pub fn load_rom(&mut self, index: usize, path: &Path) -> std::io::Result<()> {
        let data = std::fs::read(path)?;
        if data.len() != 16384 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("ROM should be 16384 bytes, got {}", data.len()),
            ));
        }
        self.rom[index].copy_from_slice(&data);
        Ok(())
    }

    /// Writes the `$7FFD` latch, unless an earlier write locked it.
    ///
    /// Bits 0-2 select the RAM page at `$C000`, bit 3 the screen page and
    /// bit 4 the BASIC ROM. Bit 5 blocks further writes to this port until a
    /// hardware reset (Scorpion ZS 256 Turbo user guide, "Port 7FFDh"). The
    /// latched bit 5 feeds back through D52 to hold D48's own clock high, so
    /// it locks nothing else (Scorpion yellow-board circuit, D48 and D52).
    pub fn write_7ffd(&mut self, val: u8) {
        if self.locked {
            return;
        }
        self.paging_7ffd = val;
        self.locked = val & 0x20 != 0;
    }

    /// Clears both paging latches and the lock, as a hardware reset does. RAM
    /// keeps its contents (Scorpion yellow-board circuit, /RES on D48 and
    /// D49; Scorpion ZS 256 Turbo user guide, "Port 1FFDh").
    pub(crate) fn reset_paging(&mut self) {
        self.paging_7ffd = 0;
        self.paging_1ffd = 0;
        self.locked = false;
    }

    /// Reads the ROM page seen at `$0000` while the TR-DOS flip-flop is set
    /// and RAM isn't mapped there.
    ///
    /// The flip-flop drives the ROM's upper page line high through D57.2. The
    /// lower one still comes from D32.2: `$7FFD` bit 4, forced low by `$1FFD`
    /// bit 1. So this is TR-DOS with the 48 BASIC ROM selected, and the
    /// service monitor otherwise (Scorpion yellow-board circuit).
    pub fn read_trdos_rom(&self, addr: u16) -> u8 {
        let bank = if self.basic_48_latched() && !self.monitor_rom_selected() {
            Self::TRDOS_ROM_BANK
        } else {
            Self::MONITOR_ROM_BANK
        };
        self.rom[usize::from(bank)][usize::from(addr & 0x3FFF)]
    }

    /// Writes the `$1FFD` latch.
    ///
    /// Bit 0 puts RAM page 0 at `$0000`, bit 1 selects the service monitor
    /// ROM and bit 4 adds 8 to the RAM page at `$C000`. Bits 3 and 5 drive the
    /// RS-232 and Centronics lines, which aren't modelled (Scorpion ZS 256
    /// Turbo user guide, "Port 1FFDh").
    ///
    /// `$7FFD` bit 5 doesn't lock this port: the decoder clocks D49 directly
    /// (Scorpion yellow-board circuit, D49 and D53). That circuit also draws
    /// bits 4 and 5 the other way round, strobe on 4 and RAM on 5. The code
    /// follows the guide, which works through an example using bit 4.
    pub fn write_1ffd(&mut self, val: u8) {
        self.paging_1ffd = val;
    }

    /// RAM page at `$C000`: `$7FFD` bits 0-2, plus 8 when `$1FFD` bit 4 is
    /// set (Scorpion ZS 256 Turbo user guide, "Memory allocation").
    pub fn current_bank(&self) -> usize {
        let low = self.paging_7ffd & 0x07;
        let high = (self.paging_1ffd & 0x10) >> 1;
        usize::from(high | low)
    }

    /// ROM page at `$0000` while TR-DOS is switched out and RAM isn't mapped
    /// there. `$1FFD` bit 1 selects the monitor whatever `$7FFD` bit 4 holds,
    /// because D32.2 then forces the lower page line low (Scorpion
    /// yellow-board circuit). Otherwise bit 4 picks 128 or 48 BASIC.
    pub fn current_rom(&self) -> usize {
        if self.monitor_rom_selected() {
            usize::from(Self::MONITOR_ROM_BANK)
        } else {
            usize::from(self.basic_48_latched())
        }
    }

    /// Whether `$1FFD` bit 0 has replaced the ROM with RAM page 0, for both
    /// reads and writes (Scorpion ZS 256 Turbo user guide, "Port 1FFDh").
    pub fn ram_at_zero(&self) -> bool {
        self.paging_1ffd & 0x01 != 0
    }

    /// RAM page the display is drawn from: 5, or 7 when `$7FFD` bit 3 is set
    /// (Scorpion ZS 256 Turbo user guide, "Port 7FFDh").
    pub fn screen_bank(&self) -> u8 {
        if self.paging_7ffd & 0x08 != 0 { 7 } else { 5 }
    }

    /// Whether an opcode fetch at `$3D00`-`$3DFF` would switch TR-DOS in.
    ///
    /// D64 needs `$7FFD` bit 4 set and the ROM enabled, so `$1FFD` bit 0 must
    /// be clear. It takes bit 4 before D32.2 gates it, so the fetch also
    /// counts while `$1FFD` bit 1 selects the monitor (Scorpion yellow-board
    /// circuit, D64 and D66).
    pub(crate) fn trdos_entry_enabled(&self) -> bool {
        self.basic_48_latched() && !self.ram_at_zero()
    }

    fn basic_48_latched(&self) -> bool {
        self.paging_7ffd & 0x10 != 0
    }

    fn monitor_rom_selected(&self) -> bool {
        self.paging_1ffd & 0x02 != 0
    }

    /// Reads one byte from a specific ROM bank, ignoring the current
    /// paging. Used by the runtime's screen-text decoder to reach
    /// the standard glyph table at `$3D00` of ROM 1 (48 BASIC) when
    /// the 128 Editor / Service ROM is currently mapped at
    /// `$0000-$3FFF`. Returns `0` for out-of-range bank indices.
    #[must_use]
    pub fn read_rom_byte(&self, bank: usize, addr: u16) -> u8 {
        self.rom
            .get(bank)
            .and_then(|rom| rom.get(addr as usize))
            .copied()
            .unwrap_or(0)
    }
}

impl Default for MemoryScorpion {
    fn default() -> Self {
        Self::new()
    }
}

impl Paged128kMemory for MemoryScorpion {
    fn write_7ffd(&mut self, val: u8) {
        MemoryScorpion::write_7ffd(self, val)
    }
}

impl MemoryBus for MemoryScorpion {
    #[inline]
    fn read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF if self.ram_at_zero() => self.ram[0][addr as usize],
            0x0000..=0x3FFF => self.rom[self.current_rom()][addr as usize],
            0x4000..=0x7FFF => self.ram[5][(addr - 0x4000) as usize],
            0x8000..=0xBFFF => self.ram[2][(addr - 0x8000) as usize],
            0xC000..=0xFFFF => self.ram[self.current_bank()][(addr - 0xC000) as usize],
        }
    }

    #[inline]
    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x3FFF if self.ram_at_zero() => self.ram[0][addr as usize] = val,
            0x0000..=0x3FFF => {} // ROM
            0x4000..=0x7FFF => self.ram[5][(addr - 0x4000) as usize] = val,
            0x8000..=0xBFFF => self.ram[2][(addr - 0x8000) as usize] = val,
            0xC000..=0xFFFF => {
                let bank = self.current_bank();
                self.ram[bank][(addr - 0xC000) as usize] = val;
            }
        }
    }

    #[inline]
    fn is_contended(&self, _addr: u16) -> bool {
        false // Scorpion has no contention
    }

    #[inline]
    fn read_screen(&self, addr: u16) -> u8 {
        let bank = self.screen_bank() as usize;
        self.ram[bank][(addr & 0x3FFF) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Memory whose ROM pages hold `$A0` + page and RAM pages hold the page.
    fn numbered_pages() -> MemoryScorpion {
        let mut mem = MemoryScorpion::new();
        let roms: [Vec<u8>; 4] = std::array::from_fn(|i| vec![0xA0 + i as u8; 16384]);
        mem.load_roms(&roms[0], &roms[1], &roms[2], &roms[3]);
        for (page, ram) in mem.ram.iter_mut().enumerate() {
            ram.fill(page as u8);
        }
        mem
    }

    #[test]
    fn all_sixteen_ram_pages_reach_c000() {
        let mut mem = numbered_pages();
        for page in 0..16u8 {
            mem.write_7ffd(page & 0x07);
            mem.write_1ffd((page & 0x08) << 1);
            assert_eq!(mem.current_bank(), usize::from(page));
            assert_eq!(mem.read(0xC000), page);
            assert_eq!(mem.read(0x4000), 5);
            assert_eq!(mem.read(0x8000), 2);
        }
    }

    /// The guide's own example: page 6 becomes page 14.
    #[test]
    fn the_extension_bit_turns_page_6_into_page_14() {
        let mut mem = numbered_pages();
        mem.write_7ffd(0b110);
        assert_eq!(mem.read(0xFFFF), 6);
        mem.write_1ffd(0x10);
        assert_eq!(mem.read(0xFFFF), 14);
    }

    #[test]
    fn unrelated_1ffd_bits_do_not_page_memory() {
        let mut mem = numbered_pages();
        for bit in [2, 3, 5, 6, 7] {
            mem.write_1ffd(1 << bit);
            assert_eq!(mem.current_bank(), 0, "bit {bit}");
            assert_eq!(mem.read(0x0000), 0xA0, "bit {bit}");
        }
    }

    #[test]
    fn rom_page_follows_both_latches() {
        // ($7FFD, $1FFD, page with TR-DOS out, page with TR-DOS in)
        const PAGES: [(u8, u8, u8, u8); 4] = [
            (0x00, 0x00, 0, 2),
            (0x10, 0x00, 1, 3),
            (0x00, 0x02, 2, 2),
            (0x10, 0x02, 2, 2),
        ];
        let mut mem = numbered_pages();
        for (p7ffd, p1ffd, normal, trdos) in PAGES {
            mem.write_7ffd(p7ffd);
            mem.write_1ffd(p1ffd);
            assert_eq!(mem.current_rom(), usize::from(normal));
            assert_eq!(mem.read(0x3FFF), 0xA0 + normal);
            assert_eq!(mem.read_trdos_rom(0x3FFF), 0xA0 + trdos);
        }
    }

    #[test]
    fn ram_page_0_replaces_the_rom_for_reads_and_writes() {
        let mut mem = numbered_pages();
        mem.write(0x0000, 0x55);
        assert_eq!(mem.read(0x0000), 0xA0, "ROM ignores writes");

        // Bit 0 wins over the monitor ROM that bit 1 selects.
        mem.write_1ffd(0x03);
        assert!(mem.ram_at_zero());
        assert_eq!(mem.read(0x0000), 0x00);
        mem.write(0x0000, 0x55);
        assert_eq!(mem.read(0x0000), 0x55);
        assert_eq!(mem.read(0xC000), 0x55, "the same RAM page 0");
    }

    #[test]
    fn screen_page_is_5_or_7() {
        let mut mem = numbered_pages();
        assert_eq!(mem.read_screen(0x4000), 5);
        mem.write_7ffd(0x08);
        assert_eq!(mem.read_screen(0x4000), 7);
        // The extension bit moves the page at $C000, not the screen.
        mem.write_1ffd(0x10);
        assert_eq!(mem.read_screen(0x4000), 7);
    }

    #[test]
    fn bit_5_locks_7ffd_but_not_1ffd() {
        let mut mem = numbered_pages();
        // The locking write itself still takes effect.
        mem.write_7ffd(0x3B);
        assert_eq!(mem.current_bank(), 3);
        assert_eq!(mem.current_rom(), 1);
        assert_eq!(mem.screen_bank(), 7);

        mem.write_7ffd(0x00);
        assert_eq!(mem.current_bank(), 3);
        assert_eq!(mem.current_rom(), 1);
        assert_eq!(mem.screen_bank(), 7);

        mem.write_1ffd(0x12);
        assert_eq!(mem.current_bank(), 11);
        assert_eq!(mem.current_rom(), 2);
        mem.write_1ffd(0x01);
        assert!(mem.ram_at_zero());
        assert_eq!(mem.current_bank(), 3);
    }
}
