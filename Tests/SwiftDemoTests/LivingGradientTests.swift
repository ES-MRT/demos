import SwiftUI
import Testing

@testable import SwiftDemo

/// Twice the signed area of each corner of each patch; a fold makes one negative.
private func isFolded(_ points: [SIMD2<Float>]) -> Bool {
    let columns = LivingMesh.columns
    return (0..<points.count - columns).contains { index in
        guard index % columns < columns - 1 else { return false }
        let ring = [points[index], points[index + 1], points[index + columns + 1], points[index + columns]]
        return ring.indices.contains { corner in
            let here = ring[corner]
            let next = ring[(corner + 1) % 4] - here
            let last = ring[(corner + 3) % 4] - here
            return next.x * last.y - next.y * last.x <= 0
        }
    }
}

@Test(arguments: [LivingMesh.Lean.away, .towards])
func meshNeverFolds(lean: LivingMesh.Lean) {
    let mesh = LivingMesh()
    mesh.lean = lean
    for step in 0..<600 {
        // The pointer jumps, the worst case for springs.
        if step % 20 == 0 { mesh.pointer = UnitPoint(x: Double(step * 7 % 101) / 100, y: Double(step * 13 % 97) / 96) }
        mesh.advance(by: 1 / 60)
        #expect(!isFolded(mesh.positions))
    }
}

@Test func hueGoesTheShortWayAndKeepsItsChroma() {
    let mix = OklabColor(lightness: 0.5, chroma: 0.2, hue: 350).mixed(with: .init(lightness: 0.7, chroma: 0.2, hue: 30), 0.5)
    #expect(abs(mix.hue.truncatingRemainder(dividingBy: 360) - 10) < 0.01)
    #expect(abs(mix.chroma - 0.2) < 0.001)
}

@Test func oklabMatchesKnownColors() {
    let white = OklabColor(lightness: 1, chroma: 0, hue: 0).linear
    let red = OklabColor(lightness: 0.62796, chroma: 0.25768, hue: 29.234).linear
    #expect(abs(white.x - 1) < 0.001 && abs(white.y - 1) < 0.001 && abs(white.z - 1) < 0.001)
    #expect(abs(red.x - 1) < 0.002 && abs(red.y) < 0.002 && abs(red.z) < 0.002)
    #expect(MeshPalette.all.allSatisfy { $0.layout.count == LivingMesh.homes.count })
}
