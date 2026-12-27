//! Git stores complete zlib streams. The pack header gives the output length, so a decoder can write
//! directly into the caller's buffer and check the checksum in one call.

use std::cell::RefCell;

use libdeflater::Decompressor;

/// Unpacks a text. This fails when the text has another size than its place.
pub(crate) fn unpack(packed: &[u8], text: &mut [u8]) -> bool {
    // To make one takes as long as to unpack a small text.
    thread_local!(static STATE: RefCell<Decompressor> = RefCell::new(Decompressor::new()));
    STATE.with_borrow_mut(|state| state.zlib_decompress(packed, text) == Ok(text.len()))
}

#[test]
fn a_text_in_its_pack() {
    // `print(zlib.compress(b"aaaaaaaa"))` in Python.
    let packed = b"x\x9cKL\x84\x00\x00\r\xac\x03\t";
    let mut text = [0; 8];
    for _ in 0..2 {
        assert!(unpack(packed, &mut text));
        assert_eq!(&text, b"aaaaaaaa");
        assert!(!unpack(packed, &mut [0; 7]));
        assert!(!unpack(packed, &mut [0; 9]));
        assert!(!unpack(&packed[..5], &mut text));
        assert!(!unpack(b"", &mut text));
        // More can follow, as in a pack.
        assert!(unpack(&[packed, &b"more"[..]].concat(), &mut text));
        // One bit is wrong.
        let mut wrong = *packed;
        wrong[10] ^= 1;
        assert!(!unpack(&wrong, &mut text));
    }
    // Nothing is a text, too: `zlib.compress(b"")`.
    assert!(unpack(b"x\x9c\x03\x00\x00\x00\x00\x01", &mut []));
}
