use std::collections::BTreeSet;
use std::fmt;

use crate::world::{CellDelta, Coord, MaterialId};

use super::MAX_CELL_DELTAS;

const MAGIC: [u8; 4] = *b"DGD1";
const VERSION: u8 = 1;
pub const MAX_COMPRESSED_DELTA_BYTES: usize = 8 * 1024;

/// Compact, deterministic encoding for a world event's exact cell pre/postconditions.
///
/// Coordinates are delta-coded in event order and zig-zag varint encoded. Material
/// pre/postconditions are packed into six bits. This deliberately preserves both
/// material values so replica conflict detection remains fail-closed after decode.
pub fn compress(changes: &[CellDelta]) -> Result<Vec<u8>, DeltaCompressionError> {
    if changes.is_empty() {
        return Err(DeltaCompressionError::Empty);
    }
    if changes.len() > MAX_CELL_DELTAS {
        return Err(DeltaCompressionError::TooManyCells {
            count: changes.len(),
            limit: MAX_CELL_DELTAS,
        });
    }

    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(7 + changes.len() * 3);
    out.extend_from_slice(&MAGIC);
    out.push(VERSION);
    out.extend_from_slice(&(changes.len() as u16).to_le_bytes());

    let mut previous = Coord::new(0, 0);
    for change in changes {
        if !seen.insert(change.coord) {
            return Err(DeltaCompressionError::DuplicateCoordinate(change.coord));
        }
        let dx = i64::from(change.coord.x) - i64::from(previous.x);
        let dy = i64::from(change.coord.y) - i64::from(previous.y);
        put_varint(&mut out, zigzag(dx));
        put_varint(&mut out, zigzag(dy));
        let before = material_index(change.before);
        let after = material_index(change.after);
        out.push((before << 3) | after);
        previous = change.coord;
    }
    if out.len() > MAX_COMPRESSED_DELTA_BYTES {
        return Err(DeltaCompressionError::TooLarge {
            size: out.len(),
            limit: MAX_COMPRESSED_DELTA_BYTES,
        });
    }
    Ok(out)
}

pub fn decompress(bytes: &[u8]) -> Result<Vec<CellDelta>, DeltaCompressionError> {
    if bytes.len() > MAX_COMPRESSED_DELTA_BYTES {
        return Err(DeltaCompressionError::TooLarge {
            size: bytes.len(),
            limit: MAX_COMPRESSED_DELTA_BYTES,
        });
    }
    if bytes.len() < 7 {
        return Err(DeltaCompressionError::Truncated);
    }
    if bytes[..4] != MAGIC {
        return Err(DeltaCompressionError::BadMagic);
    }
    if bytes[4] != VERSION {
        return Err(DeltaCompressionError::UnsupportedVersion(bytes[4]));
    }
    let count = usize::from(u16::from_le_bytes([bytes[5], bytes[6]]));
    if count == 0 {
        return Err(DeltaCompressionError::Empty);
    }
    if count > MAX_CELL_DELTAS {
        return Err(DeltaCompressionError::TooManyCells {
            count,
            limit: MAX_CELL_DELTAS,
        });
    }

    let mut reader = Reader::new(&bytes[7..]);
    let mut previous = Coord::new(0, 0);
    let mut seen = BTreeSet::new();
    let mut changes = Vec::with_capacity(count);
    for _ in 0..count {
        let dx = unzigzag(reader.varint()?)?;
        let dy = unzigzag(reader.varint()?)?;
        let x = i64::from(previous.x)
            .checked_add(dx)
            .ok_or(DeltaCompressionError::CoordinateOverflow)?;
        let y = i64::from(previous.y)
            .checked_add(dy)
            .ok_or(DeltaCompressionError::CoordinateOverflow)?;
        let coord = Coord::new(
            i32::try_from(x).map_err(|_| DeltaCompressionError::CoordinateOverflow)?,
            i32::try_from(y).map_err(|_| DeltaCompressionError::CoordinateOverflow)?,
        );
        if !seen.insert(coord) {
            return Err(DeltaCompressionError::DuplicateCoordinate(coord));
        }
        let materials = reader.byte()?;
        if materials & 0b1100_0000 != 0 {
            return Err(DeltaCompressionError::InvalidMaterialPair(materials));
        }
        let before = decode_material((materials >> 3) & 0b111)?;
        let after = decode_material(materials & 0b111)?;
        changes.push(CellDelta {
            coord,
            before,
            after,
        });
        previous = coord;
    }
    if !reader.is_empty() {
        return Err(DeltaCompressionError::TrailingBytes);
    }
    Ok(changes)
}

const fn material_index(material: MaterialId) -> u8 {
    match material {
        MaterialId::Concrete => 0,
        MaterialId::Brick => 1,
        MaterialId::InkWall => 2,
        MaterialId::Crate => 3,
        MaterialId::NeonGrid => 4,
        MaterialId::StudyMat => 5,
        MaterialId::ArchiveSteel => 6,
        MaterialId::CipherGlass => 7,
    }
}

fn decode_material(index: u8) -> Result<MaterialId, DeltaCompressionError> {
    match index {
        0 => Ok(MaterialId::Concrete),
        1 => Ok(MaterialId::Brick),
        2 => Ok(MaterialId::InkWall),
        3 => Ok(MaterialId::Crate),
        4 => Ok(MaterialId::NeonGrid),
        5 => Ok(MaterialId::StudyMat),
        6 => Ok(MaterialId::ArchiveSteel),
        7 => Ok(MaterialId::CipherGlass),
        _ => Err(DeltaCompressionError::InvalidMaterialPair(index)),
    }
}

fn zigzag(value: i64) -> u64 {
    if value >= 0 {
        (value as u64) << 1
    } else {
        ((value.unsigned_abs()) << 1) - 1
    }
}

fn unzigzag(value: u64) -> Result<i64, DeltaCompressionError> {
    let magnitude = value >> 1;
    if value & 1 == 0 {
        i64::try_from(magnitude).map_err(|_| DeltaCompressionError::CoordinateOverflow)
    } else {
        let magnitude = magnitude
            .checked_add(1)
            .ok_or(DeltaCompressionError::CoordinateOverflow)?;
        let magnitude =
            i64::try_from(magnitude).map_err(|_| DeltaCompressionError::CoordinateOverflow)?;
        Ok(-magnitude)
    }
}

fn put_varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push((value as u8 & 0x7f) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn byte(&mut self) -> Result<u8, DeltaCompressionError> {
        let byte = *self
            .bytes
            .get(self.offset)
            .ok_or(DeltaCompressionError::Truncated)?;
        self.offset += 1;
        Ok(byte)
    }

    fn varint(&mut self) -> Result<u64, DeltaCompressionError> {
        let mut value = 0_u64;
        for shift in (0..=63).step_by(7) {
            let byte = self.byte()?;
            let low = u64::from(byte & 0x7f);
            if shift == 63 && low > 1 {
                return Err(DeltaCompressionError::VarintOverflow);
            }
            value |= low << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(DeltaCompressionError::VarintOverflow)
    }

    fn is_empty(&self) -> bool {
        self.offset == self.bytes.len()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeltaCompressionError {
    BadMagic,
    UnsupportedVersion(u8),
    Empty,
    TooManyCells { count: usize, limit: usize },
    TooLarge { size: usize, limit: usize },
    Truncated,
    TrailingBytes,
    VarintOverflow,
    CoordinateOverflow,
    InvalidMaterialPair(u8),
    DuplicateCoordinate(Coord),
}

impl fmt::Display for DeltaCompressionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadMagic => write!(f, "invalid compressed world-delta magic"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported compressed world-delta version {version}")
            }
            Self::Empty => write!(f, "compressed world delta cannot be empty"),
            Self::TooManyCells { count, limit } => {
                write!(f, "world delta has {count} cells; limit is {limit}")
            }
            Self::TooLarge { size, limit } => {
                write!(
                    f,
                    "compressed world delta is {size} bytes; limit is {limit}"
                )
            }
            Self::Truncated => write!(f, "compressed world delta is truncated"),
            Self::TrailingBytes => write!(f, "compressed world delta has trailing bytes"),
            Self::VarintOverflow => write!(f, "compressed world-delta varint overflow"),
            Self::CoordinateOverflow => write!(f, "compressed world-delta coordinate overflow"),
            Self::InvalidMaterialPair(value) => {
                write!(
                    f,
                    "compressed world delta has invalid material byte {value:#04x}"
                )
            }
            Self::DuplicateCoordinate(coord) => write!(
                f,
                "compressed world delta repeats coordinate {},{}",
                coord.x, coord.y
            ),
        }
    }
}

impl std::error::Error for DeltaCompressionError {}
