import Metal
import Testing

@testable import SwiftDemo

@Test func lightTableShadersCompile() throws {
    guard let device = MTLCreateSystemDefaultDevice() else { return }
    try LightTableScene().setUp(GPU(device: device))
}

@Test func probesFillWholeBlocksAndTheRaysCrossThePicture() {
    for (pixels, backing) in [(SIMD2<Float>(720, 720), 2), (SIMD2(1800, 1300), 2), (SIMD2(5120, 1400), 1)] as [(SIMD2<Float>, Float)] {
        let grid = LightTableScene.probes(for: pixels, backing: backing)
        let block = 1 << (LightTableScene.cascadeCount - 1)
        #expect(grid.size.x % block == 0 && grid.size.y % block == 0)
        #expect(Float(grid.size.x) >= pixels.x * grid.density && Float(grid.size.y) >= pixels.y * grid.density)
        let reach = (1 << (2 * LightTableScene.cascadeCount)) / 3
        #expect(reach * reach > grid.size.x * grid.size.x + grid.size.y * grid.size.y)
    }
}

@Test func undoBringsBackAClearedTable() {
    let scene = LightTableScene()
    let before = scene.stamps
    scene.clear()
    #expect(scene.stamps.isEmpty && !scene.hasWanderers)
    scene.undo()
    #expect(scene.stamps == before && scene.hasWanderers && !scene.canUndo)
}
