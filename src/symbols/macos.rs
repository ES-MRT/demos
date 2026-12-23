use objc2_app_kit::{
    NSFontWeight, NSFontWeightBlack, NSFontWeightBold, NSFontWeightHeavy, NSFontWeightLight,
    NSFontWeightMedium, NSFontWeightRegular, NSFontWeightSemibold, NSFontWeightThin,
    NSFontWeightUltraLight, NSGraphicsContext, NSImage, NSImageSymbolConfiguration,
    NSImageSymbolScale,
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGImageAlphaInfo, kCGColorSpaceSRGB,
};
use objc2_foundation::{NSPoint, NSRect, NSString};

use bk::prelude::{ImageScale, SymbolWeight};

use super::Mask;

fn font_weight(weight: SymbolWeight) -> NSFontWeight {
    // SAFETY: AppKit's weight constants are immutable statics.
    unsafe {
        match weight {
            SymbolWeight::UltraLight => NSFontWeightUltraLight,
            SymbolWeight::Thin => NSFontWeightThin,
            SymbolWeight::Light => NSFontWeightLight,
            SymbolWeight::Regular => NSFontWeightRegular,
            SymbolWeight::Medium => NSFontWeightMedium,
            SymbolWeight::Semibold => NSFontWeightSemibold,
            SymbolWeight::Bold => NSFontWeightBold,
            SymbolWeight::Heavy => NSFontWeightHeavy,
            SymbolWeight::Black => NSFontWeightBlack,
        }
    }
}

fn symbol_scale(scale: ImageScale) -> NSImageSymbolScale {
    match scale {
        ImageScale::Small => NSImageSymbolScale::Small,
        ImageScale::Medium => NSImageSymbolScale::Medium,
        ImageScale::Large => NSImageSymbolScale::Large,
    }
}

/// The coverage of the SF symbol `name` on whole device pixels at `backing`, its frame centred.
pub(super) fn rasterize(
    name: &str,
    points: f32,
    weight: SymbolWeight,
    scale: ImageScale,
    backing: f32,
) -> Option<Mask> {
    let size = NSImageSymbolConfiguration::configurationWithPointSize_weight_scale(
        points.into(),
        font_weight(weight),
        symbol_scale(scale),
    );
    let monochrome = NSImageSymbolConfiguration::configurationPreferringMonochrome();
    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(name),
        None,
    )?
    .imageWithSymbolConfiguration(&size.configurationByApplyingConfiguration(&monochrome))?;
    let frame = image.size();
    let backing = f64::from(backing);
    let pixels = |points: f64| (points * backing).ceil().max(1.0) as usize;
    let (width, height) = (pixels(frame.width), pixels(frame.height));
    let mut rgba = vec![0u8; width * height * 4];
    // SAFETY: the name is CoreGraphics' own constant.
    let srgb = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    // AppKit draws nothing into an alpha-only context, so the symbol goes into RGBA and only its alpha is kept.
    // SAFETY: `rgba` holds `width` × `height` premultiplied RGBA pixels and outlives the context.
    let context = unsafe {
        CGBitmapContextCreate(
            rgba.as_mut_ptr().cast(),
            width,
            height,
            8,
            width * 4,
            Some(&srgb),
            CGImageAlphaInfo::PremultipliedLast.0,
        )
    }?;
    CGContext::scale_ctm(Some(&context), backing, backing);
    let previous = NSGraphicsContext::currentContext();
    NSGraphicsContext::setCurrentContext(Some(
        &NSGraphicsContext::graphicsContextWithCGContext_flipped(&context, false),
    ));
    let origin = NSPoint::new(
        (width as f64 / backing - frame.width) / 2.0,
        (height as f64 / backing - frame.height) / 2.0,
    );
    image.drawInRect(NSRect::new(origin, frame));
    NSGraphicsContext::setCurrentContext(previous.as_deref());
    drop(context);
    let cap = image.alignmentRect();
    Some(Mask {
        width,
        height,
        drop: (cap.origin.y + cap.size.height / 2.0 - frame.height / 2.0) as f32,
        alpha: rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|pixel| pixel[3])
            .collect(),
    })
}
