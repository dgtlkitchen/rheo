//! Payload compression: none or zstd frames through `ruzstd` (RQ-21).
//!
//! Decoding is bounded: the reader says how many bytes it expects, and a frame that decodes to
//! more is rejected before it can grow without limit.

use std::io::Read;

use ruzstd::decoding::{FrameDecoder, StreamingDecoder};
use ruzstd::encoding::{CompressionLevel, compress_to_vec};

use crate::error::{DataProblem, SimError};

/// The smallest zstd window the reader allows, 1 MiB, whatever the announced size. A frame that
/// asks for a larger window than this or the announced size is refused before it allocates.
const WINDOW_FLOOR: u64 = 1 << 20;

/// How the payload is stored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Compression {
    /// Stored as is.
    #[default]
    None,
    /// Exactly one zstd frame.
    Zstd,
}

impl Compression {
    /// The one-byte code in the container's front fields.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Zstd => 1,
        }
    }

    /// The compression with this code.
    ///
    /// # Errors
    /// `Data { "compression", Unknown }` for an unknown code.
    pub const fn from_code(code: u8) -> Result<Self, SimError> {
        match code {
            0 => Ok(Self::None),
            1 => Ok(Self::Zstd),
            _ => Err(SimError::data("compression", DataProblem::Unknown)),
        }
    }

    /// The name `ovcd-dump` prints.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Zstd => "zstd",
        }
    }
}

/// `bytes` stored with `compression`. zstd uses `ruzstd`'s fastest level, one frame. Its output
/// may change with a `ruzstd` version, so golden hashes are taken on uncompressed files.
#[must_use]
pub fn compress(bytes: &[u8], compression: Compression) -> Vec<u8> {
    match compression {
        Compression::None => bytes.to_vec(),
        Compression::Zstd => compress_to_vec(bytes, CompressionLevel::Fastest),
    }
}

/// The stored `bytes` decoded. `limit` bounds the decoded size: with `exact`, the result must be
/// exactly `limit` bytes long; without, at most `limit`.
///
/// # Errors
/// `Data { "payload", Decompress }` for a broken frame, `WrongSize` for a wrong length.
pub fn decompress(
    bytes: &[u8],
    compression: Compression,
    limit: usize,
    exact: bool,
) -> Result<Vec<u8>, SimError> {
    let out = match compression {
        Compression::None => {
            if bytes.len() > limit {
                return Err(SimError::data("payload", DataProblem::WrongSize));
            }
            bytes.to_vec()
        }
        Compression::Zstd => {
            let mut source = bytes;
            let bound = u64::try_from(limit)
                .ok()
                .and_then(|l| l.checked_add(1))
                .ok_or(SimError::data("payload", DataProblem::WrongSize))?;
            // The frame's window is reserved before any output: keep it near the size the
            // header announced (at least WINDOW_FLOOR, which every frame ruzstd writes fits).
            let mut frame = FrameDecoder::new();
            frame.set_max_window_size(bound.max(WINDOW_FLOOR));
            let decoder = StreamingDecoder::new_with_decoder(&mut source, frame)
                .map_err(|_| SimError::data("payload", DataProblem::Decompress))?;
            let mut out = Vec::new();
            decoder
                .take(bound)
                .read_to_end(&mut out)
                .map_err(|_| SimError::data("payload", DataProblem::Decompress))?;
            if out.len() > limit {
                return Err(SimError::data("payload", DataProblem::WrongSize));
            }
            if !source.is_empty() {
                // Rheo writes one frame; bytes after it are a second frame or garbage.
                return Err(SimError::data("payload", DataProblem::WrongSize));
            }
            out
        }
    };
    if exact && out.len() != limit {
        return Err(SimError::data("payload", DataProblem::WrongSize));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{Compression, compress, decompress};

    #[test]
    fn zstd_round_trips() {
        let data: Vec<u8> = (0..10_000_u32)
            .flat_map(|i| (i % 7).to_le_bytes())
            .collect();
        let packed = compress(&data, Compression::Zstd);
        assert!(packed.len() < data.len());
        assert_eq!(
            decompress(&packed, Compression::Zstd, data.len(), true),
            Ok(data)
        );
    }

    #[test]
    fn a_large_frame_fits_the_window_limit() {
        // 8 MiB of varied data: the encoder's window must fit what the reader allows.
        let data: Vec<u8> = (0..(8_u32 << 20))
            .map(|i| u8::try_from(i.wrapping_mul(2_654_435_761) >> 24).unwrap_or(0))
            .collect();
        let packed = compress(&data, Compression::Zstd);
        assert_eq!(
            decompress(&packed, Compression::Zstd, data.len(), true),
            Ok(data)
        );
    }

    #[test]
    fn a_frame_larger_than_the_limit_is_rejected() {
        let data = vec![0_u8; 100_000];
        let packed = compress(&data, Compression::Zstd);
        assert!(decompress(&packed, Compression::Zstd, 1_000, false).is_err());
        assert!(decompress(&packed, Compression::Zstd, 99_999, true).is_err());
    }

    #[test]
    fn garbage_is_an_error_not_a_panic() {
        for junk in [
            &b""[..],
            b"\x28\xb5\x2f\xfd",
            b"not zstd at all",
            &[0xff; 64],
        ] {
            assert!(decompress(junk, Compression::Zstd, 1_000, false).is_err());
        }
    }
}
