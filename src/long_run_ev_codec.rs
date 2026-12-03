//! Small lossless decoder for independently packed display series.
//! Each field uses delta zigzag varints, with token0 followed by a positive
//! run length for repeated values. The caller selects only the needed points.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Truncated,
    Overflow,
    InvalidRun,
    BadGeometry,
    Trailing,
}
fn varint(bytes: &[u8], at: &mut usize) -> Result<u64, Error> {
    let mut out = 0u64;
    for shift in (0..=63).step_by(7) {
        let value = *bytes.get(*at).ok_or(Error::Truncated)?;
        *at += 1;
        if shift == 63 && value > 1 {
            return Err(Error::Overflow);
        }
        out |= u64::from(value & 127) << shift;
        if value < 128 {
            return Ok(out);
        }
    }
    Err(Error::Overflow)
}
pub fn decode_selected(
    bytes: &[u8],
    points: usize,
    fields: usize,
    selected: &[u16],
    output: &mut [[i32; 8]],
) -> Result<(), Error> {
    if fields == 0
        || fields > 8
        || points == 0
        || output.len() != selected.len()
        || selected.iter().any(|&p| usize::from(p) >= points)
        || selected.windows(2).any(|w| w[0] >= w[1])
    {
        return Err(Error::BadGeometry);
    }
    let mut at = 0;
    for field in [0, 1, 2, 3, 4, 5, 6, 7].into_iter().take(fields) {
        let mut point = 0usize;
        let mut selected_index = 0;
        let mut value = 0i64;
        while point < points {
            let token = varint(bytes, &mut at)?;
            let count = if token == 0 {
                let run = varint(bytes, &mut at)?;
                if run == 0 || run > (points - point) as u64 {
                    return Err(Error::InvalidRun);
                }
                run as usize
            } else {
                let zig = token - 1;
                if zig > u32::MAX as u64 * 2 + 1 {
                    return Err(Error::Overflow);
                }
                let delta = (zig >> 1) as i64 ^ -((zig & 1) as i64);
                value = value.checked_add(delta).ok_or(Error::Overflow)?;
                if i32::try_from(value).is_err() {
                    return Err(Error::Overflow);
                }
                1
            };
            let end = point + count;
            while let Some(&chosen) = selected.get(selected_index) {
                if usize::from(chosen) >= end {
                    break;
                }
                output[selected_index][field] = value as i32;
                selected_index += 1;
            }
            point = end;
        }
    }
    if at != bytes.len() {
        return Err(Error::Trailing);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn positive_negative_and_runs_select_without_allocating_full_series() {
        // Two independent fields [1,1,1,-1,0],[-2,0,0,0,3].
        let bytes = [3, 0, 2, 4, 3, 4, 5, 0, 2, 7];
        let mut out = [[99; 8]; 3];
        decode_selected(&bytes, 5, 2, &[0, 2, 4], &mut out).unwrap();
        assert_eq!([out[0][0], out[1][0], out[2][0]], [1, 1, 0]);
        assert_eq!([out[0][1], out[1][1], out[2][1]], [-2, 0, 3]);
    }
    #[test]
    fn malformed_input_and_geometry_fail_explicitly() {
        let mut out = [[0; 8]; 1];
        assert_eq!(
            decode_selected(&[0, 0], 1, 1, &[0], &mut out),
            Err(Error::InvalidRun)
        );
        assert_eq!(
            decode_selected(&[0, 2], 1, 1, &[0], &mut out),
            Err(Error::InvalidRun)
        );
        assert_eq!(
            decode_selected(&[128], 1, 1, &[0], &mut out),
            Err(Error::Truncated)
        );
        assert_eq!(
            decode_selected(&[3, 0], 1, 1, &[0], &mut out),
            Err(Error::Trailing)
        );
        assert_eq!(
            decode_selected(&[3], 1, 1, &[1], &mut out),
            Err(Error::BadGeometry)
        );
        assert_eq!(
            decode_selected(&[3], 1, 9, &[0], &mut out),
            Err(Error::BadGeometry)
        );
        assert_eq!(
            decode_selected(&[255; 10], 1, 1, &[0], &mut out),
            Err(Error::Overflow)
        );
    }
}
