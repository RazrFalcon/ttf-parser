use ttf_parser::gpos::{PositioningSubtable, SingleAdjustment};
use ttf_parser::opentype_layout::LookupSubtable;
use crate::{convert, Unit::*};

// Builds a SinglePosFormat1 subtable with a single `xPlacement` device table.
//
// Layout:
//   0: posFormat
//   2: coverageOffset
//   4: valueFormat
//   6: xPlacementDevice offset
//   8: coverage (format 1, one glyph)
//  14: device table
fn single_pos_with_device(start_size: u16, end_size: u16, format: u16) -> Vec<u8> {
    convert(&[
        UInt16(1),      // posFormat
        UInt16(8),      // coverageOffset
        UInt16(0x0010), // valueFormat: xPlacementDevice
        UInt16(14),     // xPlacementDevice offset
        UInt16(1),      // coverageFormat
        UInt16(1),      // glyphCount
        UInt16(42),     // glyph id
        UInt16(start_size),
        UInt16(end_size),
        UInt16(format),
    ])
}

fn x_placement_device_is_absent(start_size: u16, end_size: u16, format: u16) {
    let data = single_pos_with_device(start_size, end_size, format);
    let subtable = PositioningSubtable::parse(&data, 1).unwrap();
    match subtable {
        PositioningSubtable::Single(SingleAdjustment::Format1 { value, .. }) => {
            assert!(value.x_placement_device.is_none());
        }
        _ => panic!("expected SinglePosFormat1"),
    }
}

#[test]
fn device_end_size_before_start_size() {
    // `endSize` must not be smaller than `startSize`. Parsing used to subtract the two
    // without checking, which panicked with overflow checks enabled.
    x_placement_device_is_absent(10, 5, 1);
}

#[test]
fn device_full_size_range() {
    // `startSize = 0`, `endSize = u16::MAX` used to overflow `1 + (endSize - startSize)`.
    // The table is still rejected because it declares no delta values, but it must not panic.
    x_placement_device_is_absent(0, u16::MAX, 3);
}
