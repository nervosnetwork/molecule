#![no_std]

extern crate alloc;

use alloc::string::String;
use core::mem::size_of;

cfg_if::cfg_if! {
    if #[cfg(feature = "std")] {
        extern crate std;

        pub use bytes;
        pub mod io {
            pub use std::io::{Error, Result, Write};
        }
    } else {
        #[cfg(feature = "bytes_vec")]
        pub mod bytes;
        #[cfg(not(feature = "bytes_vec"))]
        pub use bytes;
        pub mod io;
    }
}

pub mod error;
pub mod integer;
pub mod lazy_reader;
pub mod prelude;
mod primitive;

// Little Endian
pub type Number = u32;
// Size of Number
pub const NUMBER_SIZE: usize = size_of::<Number>();

#[inline]
pub fn unpack_number(slice: &[u8]) -> Number {
    // the size of slice should be checked before call this function
    let mut b = [0u8; 4];
    b.copy_from_slice(&slice[..4]);
    Number::from_le_bytes(b)
}

#[inline]
pub fn pack_number(num: Number) -> [u8; 4] {
    num.to_le_bytes()
}

#[cfg(not(feature = "std"))]
const HEX_CHARS: &[u8; 16] = b"0123456789abcdef";

pub fn hex_string(input: &[u8]) -> String {
    cfg_if::cfg_if! {
        if #[cfg(feature = "std")] {
            faster_hex::hex_string(input)
        } else {
            let mut buf = String::with_capacity(input.len() * 2);
            for &b in input {
                buf.push(HEX_CHARS[(b >> 4) as usize] as char);
                buf.push(HEX_CHARS[(b & 0x0f) as usize] as char);
            }
            buf
        }
    }
}

/// Formats `input` as lowercase hexadecimal without allocating an intermediate `String`.
#[inline]
pub fn fmt_hex(input: &[u8], f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    cfg_if::cfg_if! {
        if #[cfg(feature = "std")] {
            write!(f, "{}", faster_hex::Hex::new(input))
        } else {
            let mut buf = [0u8; 256];
            for chunk in input.chunks(buf.len() / 2) {
                for (i, &b) in chunk.iter().enumerate() {
                    buf[i * 2] = HEX_CHARS[(b >> 4) as usize];
                    buf[i * 2 + 1] = HEX_CHARS[(b & 0x0f) as usize];
                }
                let text = core::str::from_utf8(&buf[..chunk.len() * 2])
                    .expect("ASCII hex digits are valid UTF-8");
                f.write_str(text)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod hex_tests {
    use alloc::{format, string::String, vec::Vec};
    use core::fmt::{self, Write as _};

    use super::{fmt_hex, hex_string};

    struct HexFmt<'a>(&'a [u8]);

    impl fmt::LowerHex for HexFmt<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            if f.alternate() {
                f.write_str("0x")?;
            }
            fmt_hex(self.0, f)
        }
    }

    impl fmt::Display for HexFmt<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("Hex(0x")?;
            fmt_hex(self.0, f)?;
            f.write_str(")")
        }
    }

    struct CountingWriter {
        out: String,
        writes: usize,
    }

    impl fmt::Write for CountingWriter {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            if !s.is_empty() {
                self.writes += 1;
                self.out.push_str(s);
            }
            Ok(())
        }
    }

    #[test]
    fn fmt_hex_matches_hex_string_across_lengths_and_flags() {
        assert_eq!(hex_string(&[0x00, 0x0f, 0x10, 0xab, 0xff]), "000f10abff");
        for len in [0usize, 1, 7, 32, 65, 128, 129, 160, 300] {
            let bytes: Vec<u8> = (0..len).map(|i| (i as u8).wrapping_mul(37)).collect();
            let expected = hex_string(&bytes);
            let formatted = HexFmt(&bytes);

            assert_eq!(format!("{:x}", formatted), expected);
            assert_eq!(format!("{:#x}", formatted), format!("0x{}", expected));
            assert_eq!(format!("{:>400x}", formatted), expected);
            assert_eq!(format!("{}", formatted), format!("Hex(0x{})", expected));
            assert_eq!(format!("{:#}", formatted), format!("Hex(0x{})", expected));
        }
    }

    #[test]
    fn fmt_hex_chunks_writes_for_long_inputs() {
        let bytes: Vec<u8> = (0..160).map(|i| (i as u8).wrapping_mul(17)).collect();
        let mut writer = CountingWriter {
            out: String::new(),
            writes: 0,
        };
        write!(writer, "{}", HexFmt(&bytes)).unwrap();
        assert_eq!(writer.out, format!("Hex(0x{})", hex_string(&bytes)));
        assert!(
            writer.writes <= 4,
            "expected chunked writes (<= 4), got {}",
            writer.writes
        );
    }
}
