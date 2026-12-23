// Draws Resources/AppIcon.icns. Run from the project folder: swift tools/make-icon.swift
import AppKit

func draw(_ s: CGFloat) {
    func box(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat, _ r: CGFloat) -> NSBezierPath {
        NSBezierPath(roundedRect: NSRect(x: x * s, y: y * s, width: w * s, height: h * s), xRadius: r * s, yRadius: r * s)
    }
    NSGradient(starting: .init(srgbRed: 1, green: 0.62, blue: 0.25, alpha: 1), ending: .init(srgbRed: 0.93, green: 0.28, blue: 0.2, alpha: 1))!
        .draw(in: box(0.1, 0.1, 0.8, 0.8, 0.18), angle: -90)
    NSColor.white.setFill()
    box(0.2, 0.26, 0.6, 0.48, 0.07).fill()
    NSColor(srgbRed: 0.95, green: 0.4, blue: 0.22, alpha: 0.25).setFill()
    box(0.225, 0.285, 0.17, 0.43, 0.05).fill()
    NSColor(srgbRed: 0.93, green: 0.33, blue: 0.2, alpha: 1).setFill()
    for y in [0.63, 0.56, 0.49] { box(0.25, y, 0.12, 0.03, 0.015).fill() }
    box(0.44, 0.52, 0.3, 0.15, 0.04).fill()
    box(0.51, 0.35, 0.16, 0.08, 0.04).fill()
}

let set = URL(fileURLWithPath: "build/AppIcon.iconset")
try FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let pixels = points * scale
        let bitmap = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels, bitsPerSample: 8, samplesPerPixel: 4,
            hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
        draw(CGFloat(pixels))
        let name = "icon_\(points)x\(points)\(scale == 2 ? "@2x" : "").png"
        try bitmap.representation(using: .png, properties: [:])!.write(to: set.appending(path: name))
    }
}
