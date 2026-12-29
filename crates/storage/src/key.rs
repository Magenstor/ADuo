//! The database key and the recovery code that carries it.

use std::{
    fmt,
    fs::File,
    io::{self, Read as _},
};

const KEY_BYTES: usize = 32;
const CHECKSUM_BYTES: usize = 3;
/// Five bits each: 35 bytes make exactly 56 characters, with no spare bits.
const CODE_CHARS: usize = (KEY_BYTES + CHECKSUM_BYTES) * 8 / 5;

/// Crockford's base 32: no I, L, O or U, which are easy to misread.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// The 256 bits that encrypt the database. Never write them to a log or an error.
#[derive(Clone, PartialEq, Eq)]
pub struct Key([u8; KEY_BYTES]);

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(hidden)")
    }
}

/// What is wrong with a typed recovery code. It never repeats what was typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CodeError {
    #[error("the code has a character that no code uses")]
    UnknownCharacter,
    #[error("the code is too short or too long")]
    Length,
    #[error("the code has a typing mistake")]
    Checksum,
}

impl Key {
    pub(crate) fn random() -> io::Result<Self> {
        let mut bytes = [0; KEY_BYTES];
        // The system's own secure generator, so no library is needed.
        File::open("/dev/urandom")?.read_exact(&mut bytes)?;
        Ok(Self(bytes))
    }

    pub(crate) fn from_bytes(bytes: &[u8]) -> Option<Self> {
        bytes.try_into().ok().map(Self)
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The key in 14 groups of 4 characters. Whoever has this text can read the data.
    pub fn recovery_code(&self) -> String {
        let mut bytes = self.0.to_vec();
        bytes.extend(checksum(&self.0));
        let mut code = String::new();
        for (ix, block) in bytes.chunks(5).enumerate() {
            let bits = block.iter().fold(0, |bits, b| bits << 8 | usize::from(*b));
            for (position, shift) in (0..40).step_by(5).rev().enumerate() {
                if position % 4 == 0 && ix + position > 0 {
                    code.push('-');
                }
                code.push(char::from(ALPHABET[bits >> shift & 31]));
            }
        }
        code
    }

    /// Reads a typed code. Case, spaces and dashes do not matter, O counts as 0 and I and L as 1.
    ///
    /// The checksum catches every single wrong character and every swap of two neighbours. Any
    /// other mistake gets through once in 16 million, and then the database rejects the key.
    pub fn from_recovery_code(typed: &str) -> Result<Self, CodeError> {
        let digits = typed
            .chars()
            // Other programs may turn a dash into one of its many lookalikes.
            .filter(|c| {
                !c.is_whitespace() && !matches!(c, '-' | '\u{2010}'..='\u{2015}' | '\u{2212}')
            })
            .map(digit)
            .collect::<Option<Vec<_>>>()
            .ok_or(CodeError::UnknownCharacter)?;
        if digits.len() != CODE_CHARS {
            return Err(CodeError::Length);
        }
        let mut bytes = Vec::new();
        for block in digits.chunks(8) {
            let bits = block.iter().fold(0, |bits: usize, digit| bits << 5 | digit);
            bytes.extend(&bits.to_be_bytes()[3..]);
        }
        let (key, check) = bytes.split_at(KEY_BYTES);
        if check != checksum(key) {
            return Err(CodeError::Checksum);
        }
        Self::from_bytes(key).ok_or(CodeError::Length)
    }
}

fn digit(typed: char) -> Option<usize> {
    let read = match typed.to_ascii_uppercase() {
        'O' => '0',
        'I' | 'L' => '1',
        other => other,
    };
    ALPHABET.iter().position(|c| char::from(*c) == read)
}

/// CRC-24 from RFC 9580. It catches any mistake that fits in 24 bits in a row.
fn checksum(bytes: &[u8]) -> [u8; CHECKSUM_BYTES] {
    let mut crc: u32 = 0x00B7_04CE;
    for byte in bytes {
        crc ^= u32::from(*byte) << 16;
        for _ in 0..8 {
            crc <<= 1;
            if crc & 0x0100_0000 != 0 {
                crc ^= 0x0186_4CFB;
            }
        }
    }
    let [_, check @ ..] = crc.to_be_bytes();
    check
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_matches_the_published_value() {
        assert_eq!(checksum(b"123456789"), [0x21, 0xCF, 0x02]);
    }
}
