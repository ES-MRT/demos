import Metal
import Testing

@testable import SwiftDemo

@Test func foilShaderCompiles() throws {
    let device = try #require(MTLCreateSystemDefaultDevice())
    let gpu = GPU(device: device)
    _ = try gpu.render(gpu.library(FoilCardScene.shader), fragment: "foilCard")
}
