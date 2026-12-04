//! DHE Generic framing and clock timing for an RBI-1.
//
//! Band codes follow the DHE version 3.1+ Generic table (dheco.com/rbi1lit.pdf).
//! Bit fields, PL codes and timing follow AllStarLink app_rpt rpt_serial.c
//! (a89c70f68f69da60db38473cc8d571b05fc9c081). The adapter owns pin I/O and delay.

use super::{Delay, INVALID_ARGUMENT, IO_ERROR, Write};
use std::ffi::c_void;

const DATA: u8 = 1;
const CLOCK: u8 = 2;
const TONES: [u32; 38] = [
    670, 719, 744, 770, 797, 825, 854, 885, 915, 948, 974, 1000, 1035, 1072, 1109, 1148, 1188,
    1230, 1273, 1318, 1365, 1413, 1462, 1514, 1567, 1622, 1679, 1738, 1799, 1862, 1928, 2035, 2107,
    2181, 2257, 2336, 2418, 2503,
];

/// Pack the RBI-1 radio settings into its fixed five-byte Generic command.
pub(super) fn frame(
    frequency_hz: u32,
    offset: i32,
    power: u32,
    ctcss_tenths_hz: u32,
    tone_flags: u32,
) -> Option<[u8; 5]> {
    if frequency_hz % 5000 != 0 || tone_flags > 3 {
        return None;
    }
    let band = match frequency_hz / 10_000_000 {
        13 => 14,
        14 => 2,
        22 => 3,
        42 => 10,
        43 => 0,
        44 => 4,
        124 => 9,
        125 => 1,
        126 => 8,
        127 => 5,
        128 => 6,
        129 => 7,
        _ => return None,
    };
    let power = match power {
        0 => 0,
        1 => 0x20,
        2 => 0x10,
        _ => return None,
    };
    let offset = match offset {
        -1 => 0,
        0 => 0x20,
        1 => 0x10,
        _ => return None,
    };
    let tone = if ctcss_tenths_hz == 0 && tone_flags == 0 {
        0
    } else {
        TONES.iter().position(|&tone| tone == ctcss_tenths_hz)? as u8
    };
    let mhz = (frequency_hz / 1_000_000 % 10) as u8;
    let khz = frequency_hz / 1000 % 1000;
    let half_step = if khz % 10 == 5 { 0x40 } else { 0 };
    Some([
        0,
        0xc0 | band | power,
        0x80 | half_step | offset | mhz,
        (((khz / 100) as u8) << 4) | (khz / 10 % 10) as u8,
        tone | ((tone_flags as u8) << 6),
    ])
}

/// Shift each byte LSB first, using the existing adapter-owned byte callbacks.
pub(super) extern "C" fn program(
    output: u8,
    frequency_hz: u32,
    offset: i32,
    power: u32,
    ctcss_tenths_hz: u32,
    tone_flags: u32,
    context: *mut c_void,
    write: Write,
    delay: Delay,
) -> i32 {
    let (Some(write), Some(delay), Some(frame)) = (
        write,
        delay,
        frame(frequency_hz, offset, power, ctcss_tenths_hz, tone_flags),
    ) else {
        return INVALID_ARGUMENT;
    };
    let baseline = output & !(DATA | CLOCK);
    for byte in frame {
        for bit in 0..8 {
            let data = baseline | ((byte >> bit) & DATA);
            for (value, settling_us) in [(data, 15), (data | CLOCK, 30), (data, 10)] {
                if write(context, value) != 0 {
                    return IO_ERROR;
                }
                delay(context, settling_us);
            }
        }
    }
    if write(context, baseline) != 0 {
        return IO_ERROR;
    }
    delay(context, 50);
    0
}
