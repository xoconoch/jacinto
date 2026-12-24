//! Decompression helpers for data embedded in the binaries.

use std::io::Read;

use flate2::read::DeflateDecoder;

/// Decompress a raw DEFLATE stream embedded in the binary.
pub fn decompress_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    DeflateDecoder::new(bytes)
        .read_to_end(&mut out)
        .expect("failed to decompress embedded Jacinto data");
    out
}

/// Decompress a UTF-8 text asset embedded in the binary.
pub fn decompress_str(bytes: &[u8]) -> String {
    String::from_utf8(decompress_bytes(bytes)).expect("embedded Jacinto text is not UTF-8")
}

/// Decompress a UTF-8 text asset that is cached for the lifetime of the process.
pub fn decompress_static_str(bytes: &[u8]) -> &'static str {
    Box::leak(decompress_str(bytes).into_boxed_str())
}
