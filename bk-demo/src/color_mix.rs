use skia_safe::Color4f;

/// `Color.mix(with:by:)`: the colour `share` of the way from one to the other, in Oklab, so the steps look even.
pub fn mix(from: Color4f, to: Color4f, share: f32) -> Color4f {
    let (from_lab, to_lab) = (oklab(from), oklab(to));
    let [l, a, b] = [0, 1, 2].map(|part| from_lab[part] + (to_lab[part] - from_lab[part]) * share);
    let x = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let y = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let z = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let encoded = |value: f32| match value {
        ..=0.003_130_8 => value * 12.92,
        _ => 1.055 * value.powf(1.0 / 2.4) - 0.055,
    };
    Color4f::new(
        encoded(4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_93 * z),
        encoded(-1.268_438 * x + 2.609_757_4 * y - 0.341_319_4 * z),
        encoded(-0.004_196_086 * x - 0.703_418_6 * y + 1.707_614_7 * z),
        from.a + (to.a - from.a) * share,
    )
}

fn oklab(color: Color4f) -> [f32; 3] {
    let [r, g, b] = [color.r, color.g, color.b].map(|value| match value {
        ..=0.040_45 => value / 12.92,
        _ => ((value + 0.055) / 1.055).powf(2.4),
    });
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixes_as_swiftui() {
        let color = |r, g, b| Color4f::new(r, g, b, 1.0);
        let mixed = mix(color(0.1, 0.05, 0.07), color(0.84, 0.07, 0.14), 0.5);
        for (ours, theirs) in [
            (mixed.r, 0.443_974_64),
            (mixed.g, 0.104_605_8),
            (mixed.b, 0.122_454_49),
        ] {
            assert!((ours - theirs).abs() < 0.0005, "{ours} is not {theirs}");
        }
    }
}
