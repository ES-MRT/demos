import Metal
import Testing

@testable import SwiftDemo

@Test func globeShadersCompile() throws {
    guard let device = MTLCreateSystemDefaultDevice() else { return }
    try DitheredGlobeScene().setUp(GPU(device: device))
}

@Test func blueNoiseHoldsEveryRankAndSpreadsThem() {
    let side = 32
    let ranks = BlueNoise.ranks(side: side)
    #expect(ranks.sorted() == Array(0..<side * side))
    // An eighth of the cells: no two of them touch side by side.
    let on = ranks.map { $0 < side * side / 8 }
    let touching = on.indices.filter { cell in
        on[cell] && (on[cell / side * side + (cell + 1) % side] || on[(cell + side) % (side * side)])
    }
    #expect(touching.isEmpty)
}

@Test func globeSpinsTheSameAtAnyFrameRate() {
    var slow = GlobeSpin(angleSpeed: 4, tiltSpeed: 0.3)
    var fast = slow
    for _ in 0..<30 { slow.advance(by: 1 / 30, idle: 0.1) }
    for _ in 0..<120 { fast.advance(by: 1 / 120, idle: 0.1) }
    #expect(abs(slow.angle - fast.angle) < 0.001 && abs(slow.tilt - fast.tilt) < 0.001)
    slow.turn(by: 0, 9)
    #expect(slow.tilt == GlobeSpin.tilts.upperBound)
}
