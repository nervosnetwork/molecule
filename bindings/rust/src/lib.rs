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

pub fn hex_string(input: &[u8]) -> String {
    cfg_if::cfg_if! {
        if #[cfg(feature = "std")] {
            faster_hex::hex_string(input)
        } else {
            use core::fmt::Write;
            let mut buf = String::with_capacity(input.len() * 2);
            for b in input {
                let _ = write!(buf, "{:02x}", b);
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
            for b in input {
                write!(f, "{:02x}", b)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod hex_tests {
    use alloc::{format, vec::Vec};
    use core::fmt;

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

    #[test]
    fn fmt_hex_matches_hex_string_across_lengths_and_flags() {
        for len in [0usize, 1, 7, 32, 65, 160] {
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
}
