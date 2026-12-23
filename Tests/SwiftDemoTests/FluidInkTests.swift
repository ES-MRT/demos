import Metal
import Testing

@testable import SwiftDemo

@Test func fluidShadersCompile() throws {
    let device = try #require(MTLCreateSystemDefaultDevice())
    try FluidInkScene().setUp(GPU(device: device))
}

@Test func idleBrushesStayOnTheStage() {
    for step in 0..<2000 {
        for index in 0..<4 {
            let point = FluidInkScene.idlePoint(index, time: Float(step) / 10, aspect: 1.6)
            #expect((0...1.6).contains(point.x) && (0...1).contains(point.y))
        }
    }
}
