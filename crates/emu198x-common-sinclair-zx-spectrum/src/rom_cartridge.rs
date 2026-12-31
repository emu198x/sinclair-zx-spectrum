//! ZX ROM cartridges, the 16 KB games that plug into a ZX Interface 2.
//!
//! While a cartridge is plugged in, the Interface 2 holds the expansion
//! port's ROM select line so that the Spectrum's own ROM stays off, and the
//! cartridge answers every read of `$0000`-`$3FFF` instead (*Sinclair ZX
//! Interface 1, Interface 2 and Microdrive Service Manual*, §1.3). Nothing in
//! the Interface 2 pages the cartridge in or out, so there is no other state.
//!
//! The same line switches off the Interface 1's ROM as well (same manual,
//! §1.1.3), so a cartridge wins over an Interface 1.

/// The length of a cartridge image: the whole of the Spectrum's ROM space.
pub const ROM_CARTRIDGE_LEN: usize = 16 * 1024;

/// Why a ROM cartridge could not be plugged in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RomCartridgeError {
    /// The image is not 16 KB.
    #[error("a ROM cartridge is {ROM_CARTRIDGE_LEN} bytes, not {0}")]
    WrongLength(usize),
    /// Another interface that puts its own memory over the ROM is plugged in.
    #[error("a ROM cartridge cannot share the ROM space with a {0}; take it out first")]
    RomSpaceTaken(&'static str),
}

/// A ZX Interface 2's cartridge socket, empty by default.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RomCartridge {
    image: Option<Box<[u8]>>,
}

impl RomCartridge {
    /// Puts a cartridge in the socket, replacing any already there.
    ///
    /// # Errors
    ///
    /// Returns an error, and keeps the cartridge already there, if the image
    /// is not 16 KB.
    pub fn insert(&mut self, image: &[u8]) -> Result<(), RomCartridgeError> {
        if image.len() != ROM_CARTRIDGE_LEN {
            return Err(RomCartridgeError::WrongLength(image.len()));
        }
        self.image = Some(image.into());
        Ok(())
    }

    /// Empties the socket. Returns whether it held a cartridge.
    pub fn eject(&mut self) -> bool {
        self.image.take().is_some()
    }

    /// Whether the socket holds a cartridge.
    #[must_use]
    pub const fn is_inserted(&self) -> bool {
        self.image.is_some()
    }

    /// The cartridge's 16 KB image, or `None` with the socket empty.
    #[must_use]
    pub fn image(&self) -> Option<&[u8]> {
        self.image.as_deref()
    }

    /// What the cartridge puts on the data bus for a read of `addr`: `None`
    /// above `$3FFF`, or with the socket empty.
    #[inline]
    #[must_use]
    pub fn read_memory(&self, addr: u16) -> Option<u8> {
        self.image.as_ref()?.get(usize::from(addr)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cartridge_answers_only_in_the_rom_space() {
        let mut socket = RomCartridge::default();
        assert_eq!(socket.read_memory(0), None);
        let mut image = [0x11; ROM_CARTRIDGE_LEN];
        image[0x3FFF] = 0x22;
        socket.insert(&image).expect("16 KB");
        assert_eq!(socket.read_memory(0), Some(0x11));
        assert_eq!(socket.read_memory(0x3FFF), Some(0x22));
        assert_eq!(socket.read_memory(0x4000), None);
        assert!(socket.eject());
        assert_eq!(socket.read_memory(0), None);
        assert!(!socket.eject());
    }

    #[test]
    fn a_wrong_length_leaves_the_cartridge_alone() {
        let mut socket = RomCartridge::default();
        socket.insert(&[0x11; ROM_CARTRIDGE_LEN]).expect("16 KB");
        let before = socket.clone();
        for length in [0, 8 * 1024, ROM_CARTRIDGE_LEN - 1, ROM_CARTRIDGE_LEN + 1] {
            assert_eq!(
                socket.insert(&vec![0x22; length]),
                Err(RomCartridgeError::WrongLength(length))
            );
            assert_eq!(socket, before);
        }
    }
}
