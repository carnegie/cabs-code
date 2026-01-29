//! SEED Utility Functions.

//! # Valid SEED Record Sizes
//!
//! SEED Volumes are organized in 'logical records', fixed size data blocks that must be a
//! power-of-two number of bytes long. This 'logical record size' is sometimes specified by
//! the number of bytes per record, othertimes just by the power-or-two exponent corresponding
//! to this size.
//!
//! The official SEED specification (Manual V2.4) allows for a wide range of logical record
//! sizes, starting with as little as 256 bytes, and not mentioning any strict upper limit.
//! In practice, record sizes found in "real world" SEED volumes appear to be restricted to
//! the range of 512 to 4096 bytes, with 4096 bytes being the recommended standard for all
//! archival files, while shorter record sizes are commonly used for field recordings and
//! real-time streaming data.
//!
//! Although the SEED standard allows records to be as small as 256 bytes, experiments with
//! various SEED readers have shown that at least one widespread software (Antelope, as
//! of version 5.5) rejects SEED volumes with record sizes smaller than 512 bytes. This library,
//! therefore, restricts the range of valid output record sizes to the range of 512 bytes to
//! 64K bytes, with a default value of 4096 bytes. On input, 256 byte records will also be
//! accepted.
//!
//! While a SEED Volume's primary record size must be stricly followed for all header records,
//! for (Mini)SEED data records it only poses an upper limit: individual channels may choose a
//! smaller record size than the Volume's primary record size. However, care must be taken that
//! this does not place any larger records out of proper alignment.

/// Check a given record size (power-of-two's exponent) for valid range.
pub fn is_valid_output_len(len: usize) -> Result<usize, &'static str> {
    if !(9..=16).contains(&len) {
        return Err("SEED record length should be between 512 (2^9) bytes and 64 K (2^16) bytes.");
    }
    Ok(len)
}

/// Ideally, all records within a SEED volume should be of the same length. However, data records
/// may have a stream-dependent record length smaller than the primary volume record length.
pub fn is_valid_output_sublen(len: usize, volume_len: usize) -> Result<usize, &'static str> {
    if len > volume_len {
        return Err("SEED stream record length cannot be larger than volume record size.");
    }
    is_valid_output_len(len)
}
