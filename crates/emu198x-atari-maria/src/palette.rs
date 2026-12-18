//! MARIA colour palettes.
//!
//! A colour register is `C3 C2 C1 C0 L3 L2 L1 L0`: a hue in the high nybble
//! and a luminance in the low one, for 256 colours (7800 Software Guide,
//! Atari, "Palettes"). Each table is indexed by the register value.
//!
//! The tables come from a model of the video output, and the test at the end
//! of this file recomputes every entry from it:
//!
//! - **Luminance** is MARIA's four-bit resistor ladder (GCC1702B MARIA Chip
//!   Acceptance Specification, General Computer Company, 1984, §3.6). On the
//!   schematics L3 to L0 drive 10 kΩ, 20 kΩ, 39 kΩ and 82 kΩ into the video
//!   node (Schematic Diagram 7800, Atari, 1984, drawing C025231-001; the PAL
//!   board, drawing C070854, is the same), so the level is the sum of the
//!   conductances switched on, over all four. The 16 levels are close to
//!   evenly spaced but not exactly.
//! - **Hue 0 is grey**; hues 1 to 15 are the subcarrier delayed by equal steps
//!   (GCC specification, p. 32). The step is set by a trimmer on each console;
//!   the model uses 360°/14, which brings hue 15 one turn after hue 1.
//! - **Not in the sources:** where hue 1 sits (160° on the YUV colour plane,
//!   a gold) and the colour's strength (0.23). The values are where
//!   established 7800 palettes put them. The PAL tables are a further
//!   estimate: no source shows how MARIA's subcarrier meets PAL's alternating
//!   burst, and the model assumes PAL's hues are NTSC's one step later. See
//!   the README's Uncertainties.
//!
//! The YUV colour is decoded to RGB with the BT.601 matrix and clipped, and
//! the result is used as display RGB without gamma correction.
//!
//! ARGB32 format: `0xAARRGGBB` (alpha always `0xFF`).

/// NTSC palette, indexed by colour register value.
#[rustfmt::skip]
#[allow(clippy::unreadable_literal)]
pub const NTSC_PALETTE: [u32; 256] = [
    // Hue 0
    0xFF000000, 0xFF111111, 0xFF232323, 0xFF333333,
    0xFF444444, 0xFF545454, 0xFF676767, 0xFF777777,
    0xFF888888, 0xFF989898, 0xFFABABAB, 0xFFBBBBBB,
    0xFFCCCCCC, 0xFFDCDCDC, 0xFFEEEEEE, 0xFFFFFFFF,
    // Hue 1
    0xFF170A00, 0xFF271B00, 0xFF3A2D00, 0xFF4A3D00,
    0xFF5B4E00, 0xFF6B5F00, 0xFF7E7100, 0xFF8E8107,
    0xFF9F9218, 0xFFAFA228, 0xFFC1B53B, 0xFFD2C54B,
    0xFFE2D65C, 0xFFF3E66C, 0xFFFFF97E, 0xFFFFFF8F,
    // Hue 2
    0xFF300000, 0xFF400800, 0xFF531B00, 0xFF632B00,
    0xFF743C00, 0xFF844C01, 0xFF975E13, 0xFFA76F24,
    0xFFB88035, 0xFFC89045, 0xFFDAA257, 0xFFEBB368,
    0xFFFBC378, 0xFFFFD489, 0xFFFFE69B, 0xFFFFF7AC,
    // Hue 3
    0xFF3F0000, 0xFF500000, 0xFF620A00, 0xFF731A0D,
    0xFF832B1E, 0xFF943C2E, 0xFFA64E41, 0xFFB75E51,
    0xFFC76F62, 0xFFD87F72, 0xFFEA9285, 0xFFFAA295,
    0xFFFFB3A6, 0xFFFFC3B6, 0xFFFFD6C8, 0xFFFFE6D9,
    // Hue 4
    0xFF42000F, 0xFF53001F, 0xFF650032, 0xFF760F42,
    0xFF861F53, 0xFF973063, 0xFFA94276, 0xFFBA5386,
    0xFFCA6397, 0xFFDB74A7, 0xFFED86B9, 0xFFFD96CA,
    0xFFFFA7DA, 0xFFFFB8EB, 0xFFFFCAFD, 0xFFFFDAFF,
    // Hue 5
    0xFF380041, 0xFF490051, 0xFF5B0063, 0xFF6C0A74,
    0xFF7C1B85, 0xFF8D2B95, 0xFF9F3EA7, 0xFFAF4EB8,
    0xFFC05FC8, 0xFFD06FD9, 0xFFE381EB, 0xFFF392FC,
    0xFFFFA2FF, 0xFFFFB3FF, 0xFFFFC5FF, 0xFFFFD6FF,
    // Hue 6
    0xFF230066, 0xFF330076, 0xFF460089, 0xFF560E99,
    0xFF671EAA, 0xFF772FBA, 0xFF8A41CC, 0xFF9A52DD,
    0xFFAB62ED, 0xFFBB73FE, 0xFFCD85FF, 0xFFDE96FF,
    0xFFEEA6FF, 0xFFFFB7FF, 0xFFFFC9FF, 0xFFFFD9FF,
    // Hue 7
    0xFF070077, 0xFF170087, 0xFF290899, 0xFF3A19AA,
    0xFF4B29BA, 0xFF5B3ACB, 0xFF6D4CDD, 0xFF7E5DEE,
    0xFF8E6DFE, 0xFF9F7EFF, 0xFFB190FF, 0xFFC2A1FF,
    0xFFD2B1FF, 0xFFE3C2FF, 0xFFF5D4FF, 0xFFFFE5FF,
    // Hue 8
    0xFF000070, 0xFF000681, 0xFF0C1993, 0xFF1D29A3,
    0xFF2D3AB4, 0xFF3E4AC4, 0xFF505DD7, 0xFF606DE7,
    0xFF717EF8, 0xFF818EFF, 0xFF94A0FF, 0xFFA4B1FF,
    0xFFB5C2FF, 0xFFC5D2FF, 0xFFD8E4FF, 0xFFE8F5FF,
    // Hue 9
    0xFF000853, 0xFF001964, 0xFF002B76, 0xFF043C87,
    0xFF144C97, 0xFF255DA8, 0xFF376FBA, 0xFF477FCA,
    0xFF5890DB, 0xFF68A1EC, 0xFF7BB3FE, 0xFF8BC3FF,
    0xFF9CD4FF, 0xFFACE4FF, 0xFFBFF7FF, 0xFFCFFFFF,
    // Hue A
    0xFF001926, 0xFF002937, 0xFF003C49, 0xFF004C59,
    0xFF055D6A, 0xFF156D7A, 0xFF27808D, 0xFF38909D,
    0xFF48A1AE, 0xFF59B1BE, 0xFF6BC3D1, 0xFF7CD4E1,
    0xFF8CE5F2, 0xFF9DF5FF, 0xFFAFFFFF, 0xFFC0FFFF,
    // Hue B
    0xFF002500, 0xFF003502, 0xFF004714, 0xFF005825,
    0xFF026935, 0xFF127946, 0xFF248B58, 0xFF359C68,
    0xFF45AC79, 0xFF56BD89, 0xFF68CF9C, 0xFF79E0AC,
    0xFF89F0BD, 0xFF9AFFCD, 0xFFACFFE0, 0xFFBDFFF0,
    // Hue C
    0xFF002900, 0xFF003A00, 0xFF004C00, 0xFF005D00,
    0xFF0C6D03, 0xFF1C7E14, 0xFF2F9026, 0xFF3FA037,
    0xFF50B147, 0xFF60C158, 0xFF72D46A, 0xFF83E47A,
    0xFF93F58B, 0xFFA4FF9C, 0xFFB6FFAE, 0xFFC7FFBE,
    // Hue D
    0xFF002600, 0xFF003600, 0xFF004800, 0xFF115900,
    0xFF216900, 0xFF327A00, 0xFF448C01, 0xFF549D12,
    0xFF65AD22, 0xFF75BE33, 0xFF88D045, 0xFF98E155,
    0xFFA9F166, 0xFFB9FF76, 0xFFCCFF89, 0xFFDCFF99,
    // Hue E
    0xFF001A00, 0xFF0A2B00, 0xFF1C3D00, 0xFF2D4E00,
    0xFF3D5E00, 0xFF4E6F00, 0xFF608100, 0xFF719201,
    0xFF81A211, 0xFF92B322, 0xFFA4C534, 0xFFB4D645,
    0xFFC5E655, 0xFFD6F766, 0xFFE8FF78, 0xFFF8FF88,
    // Hue F
    0xFF170A00, 0xFF271B00, 0xFF3A2D00, 0xFF4A3D00,
    0xFF5B4E00, 0xFF6B5F00, 0xFF7E7100, 0xFF8E8107,
    0xFF9F9218, 0xFFAFA228, 0xFFC1B53B, 0xFFD2C54B,
    0xFFE2D65C, 0xFFF3E66C, 0xFFFFF97E, 0xFFFFFF8F,
];

/// PAL palette, indexed by colour register value. An estimate: see the
/// module documentation.
#[rustfmt::skip]
#[allow(clippy::unreadable_literal)]
pub const PAL_PALETTE: [u32; 256] = [
    // Hue 0
    0xFF000000, 0xFF111111, 0xFF232323, 0xFF333333,
    0xFF444444, 0xFF545454, 0xFF676767, 0xFF777777,
    0xFF888888, 0xFF989898, 0xFFABABAB, 0xFFBBBBBB,
    0xFFCCCCCC, 0xFFDCDCDC, 0xFFEEEEEE, 0xFFFFFFFF,
    // Hue 1
    0xFF001A00, 0xFF0A2B00, 0xFF1C3D00, 0xFF2D4E00,
    0xFF3D5E00, 0xFF4E6F00, 0xFF608100, 0xFF719201,
    0xFF81A211, 0xFF92B322, 0xFFA4C534, 0xFFB4D645,
    0xFFC5E655, 0xFFD6F766, 0xFFE8FF78, 0xFFF8FF88,
    // Hue 2
    0xFF170A00, 0xFF271B00, 0xFF3A2D00, 0xFF4A3D00,
    0xFF5B4E00, 0xFF6B5F00, 0xFF7E7100, 0xFF8E8107,
    0xFF9F9218, 0xFFAFA228, 0xFFC1B53B, 0xFFD2C54B,
    0xFFE2D65C, 0xFFF3E66C, 0xFFFFF97E, 0xFFFFFF8F,
    // Hue 3
    0xFF300000, 0xFF400800, 0xFF531B00, 0xFF632B00,
    0xFF743C00, 0xFF844C01, 0xFF975E13, 0xFFA76F24,
    0xFFB88035, 0xFFC89045, 0xFFDAA257, 0xFFEBB368,
    0xFFFBC378, 0xFFFFD489, 0xFFFFE69B, 0xFFFFF7AC,
    // Hue 4
    0xFF3F0000, 0xFF500000, 0xFF620A00, 0xFF731A0D,
    0xFF832B1E, 0xFF943C2E, 0xFFA64E41, 0xFFB75E51,
    0xFFC76F62, 0xFFD87F72, 0xFFEA9285, 0xFFFAA295,
    0xFFFFB3A6, 0xFFFFC3B6, 0xFFFFD6C8, 0xFFFFE6D9,
    // Hue 5
    0xFF42000F, 0xFF53001F, 0xFF650032, 0xFF760F42,
    0xFF861F53, 0xFF973063, 0xFFA94276, 0xFFBA5386,
    0xFFCA6397, 0xFFDB74A7, 0xFFED86B9, 0xFFFD96CA,
    0xFFFFA7DA, 0xFFFFB8EB, 0xFFFFCAFD, 0xFFFFDAFF,
    // Hue 6
    0xFF380041, 0xFF490051, 0xFF5B0063, 0xFF6C0A74,
    0xFF7C1B85, 0xFF8D2B95, 0xFF9F3EA7, 0xFFAF4EB8,
    0xFFC05FC8, 0xFFD06FD9, 0xFFE381EB, 0xFFF392FC,
    0xFFFFA2FF, 0xFFFFB3FF, 0xFFFFC5FF, 0xFFFFD6FF,
    // Hue 7
    0xFF230066, 0xFF330076, 0xFF460089, 0xFF560E99,
    0xFF671EAA, 0xFF772FBA, 0xFF8A41CC, 0xFF9A52DD,
    0xFFAB62ED, 0xFFBB73FE, 0xFFCD85FF, 0xFFDE96FF,
    0xFFEEA6FF, 0xFFFFB7FF, 0xFFFFC9FF, 0xFFFFD9FF,
    // Hue 8
    0xFF070077, 0xFF170087, 0xFF290899, 0xFF3A19AA,
    0xFF4B29BA, 0xFF5B3ACB, 0xFF6D4CDD, 0xFF7E5DEE,
    0xFF8E6DFE, 0xFF9F7EFF, 0xFFB190FF, 0xFFC2A1FF,
    0xFFD2B1FF, 0xFFE3C2FF, 0xFFF5D4FF, 0xFFFFE5FF,
    // Hue 9
    0xFF000070, 0xFF000681, 0xFF0C1993, 0xFF1D29A3,
    0xFF2D3AB4, 0xFF3E4AC4, 0xFF505DD7, 0xFF606DE7,
    0xFF717EF8, 0xFF818EFF, 0xFF94A0FF, 0xFFA4B1FF,
    0xFFB5C2FF, 0xFFC5D2FF, 0xFFD8E4FF, 0xFFE8F5FF,
    // Hue A
    0xFF000853, 0xFF001964, 0xFF002B76, 0xFF043C87,
    0xFF144C97, 0xFF255DA8, 0xFF376FBA, 0xFF477FCA,
    0xFF5890DB, 0xFF68A1EC, 0xFF7BB3FE, 0xFF8BC3FF,
    0xFF9CD4FF, 0xFFACE4FF, 0xFFBFF7FF, 0xFFCFFFFF,
    // Hue B
    0xFF001926, 0xFF002937, 0xFF003C49, 0xFF004C59,
    0xFF055D6A, 0xFF156D7A, 0xFF27808D, 0xFF38909D,
    0xFF48A1AE, 0xFF59B1BE, 0xFF6BC3D1, 0xFF7CD4E1,
    0xFF8CE5F2, 0xFF9DF5FF, 0xFFAFFFFF, 0xFFC0FFFF,
    // Hue C
    0xFF002500, 0xFF003502, 0xFF004714, 0xFF005825,
    0xFF026935, 0xFF127946, 0xFF248B58, 0xFF359C68,
    0xFF45AC79, 0xFF56BD89, 0xFF68CF9C, 0xFF79E0AC,
    0xFF89F0BD, 0xFF9AFFCD, 0xFFACFFE0, 0xFFBDFFF0,
    // Hue D
    0xFF002900, 0xFF003A00, 0xFF004C00, 0xFF005D00,
    0xFF0C6D03, 0xFF1C7E14, 0xFF2F9026, 0xFF3FA037,
    0xFF50B147, 0xFF60C158, 0xFF72D46A, 0xFF83E47A,
    0xFF93F58B, 0xFFA4FF9C, 0xFFB6FFAE, 0xFFC7FFBE,
    // Hue E
    0xFF002600, 0xFF003600, 0xFF004800, 0xFF115900,
    0xFF216900, 0xFF327A00, 0xFF448C01, 0xFF549D12,
    0xFF65AD22, 0xFF75BE33, 0xFF88D045, 0xFF98E155,
    0xFFA9F166, 0xFFB9FF76, 0xFFCCFF89, 0xFFDCFF99,
    // Hue F
    0xFF001A00, 0xFF0A2B00, 0xFF1C3D00, 0xFF2D4E00,
    0xFF3D5E00, 0xFF4E6F00, 0xFF608100, 0xFF719201,
    0xFF81A211, 0xFF92B322, 0xFFA4C534, 0xFFB4D645,
    0xFFC5E655, 0xFFD6F766, 0xFFE8FF78, 0xFFF8FF88,
];

#[cfg(test)]
mod tests {
    use super::{NTSC_PALETTE, PAL_PALETTE};

    /// The ladder's conductances for L0 to L3, in 1/kΩ.
    const LADDER: [f64; 4] = [1.0 / 82.0, 1.0 / 39.0, 1.0 / 20.0, 1.0 / 10.0];
    const STEP: f64 = 360.0 / 14.0;
    const SATURATION: f64 = 0.23;

    fn model(hue1_degrees: f64, value: u8) -> u32 {
        let (hue, lum) = (value >> 4, value & 15);
        let total: f64 = LADDER.iter().sum();
        let y = (0..4)
            .filter(|bit| lum >> bit & 1 != 0)
            .map(|bit| LADDER[bit])
            .sum::<f64>()
            / total;
        let (u, v) = if hue == 0 {
            (0.0, 0.0)
        } else {
            let angle = (hue1_degrees - STEP * f64::from(hue - 1)).to_radians();
            (SATURATION * angle.cos(), SATURATION * angle.sin())
        };
        let channel = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u32;
        let r = channel(y + 1.13983 * v);
        let g = channel(y - 0.39465 * u - 0.58060 * v);
        let b = channel(y + 2.03211 * u);
        0xFF00_0000 | r << 16 | g << 8 | b
    }

    #[test]
    fn tables_match_the_model() {
        for value in 0..=255_u8 {
            let i = usize::from(value);
            assert_eq!(NTSC_PALETTE[i], model(160.0, value), "NTSC ${value:02X}");
            assert_eq!(
                PAL_PALETTE[i],
                model(160.0 + STEP, value),
                "PAL ${value:02X}"
            );
        }
    }

    #[test]
    fn every_luminance_bit_changes_the_colour() {
        for palette in [&NTSC_PALETTE, &PAL_PALETTE] {
            for value in (0..=255_u8).step_by(2) {
                let (even, odd) = (usize::from(value), usize::from(value) + 1);
                assert_ne!(
                    palette[even], palette[odd],
                    "${value:02X} and its L0 neighbour"
                );
            }
        }
    }

    #[test]
    fn only_hue_zero_is_grey() {
        let grey = |argb: u32| {
            let [_, r, g, b] = argb.to_be_bytes();
            r == g && g == b
        };
        for palette in [&NTSC_PALETTE, &PAL_PALETTE] {
            assert!(palette[..16].iter().all(|&c| grey(c)));
            for hue in 1..16 {
                assert!(!grey(palette[hue * 16 + 8]), "hue {hue:X} at mid luminance");
            }
        }
    }
}
