import Metal
import Testing

@testable import SwiftDemo

@Test func particleShadersCompile() throws {
    let device = try #require(MTLCreateSystemDefaultDevice())
    try ParticleLifeScene().setUp(GPU(device: device))
}

@Test func attractionsAreARingAndStayInRange() {
    var rules = Attractions { _, ahead in ahead == 1 ? 0.5 : 0 }
    #expect(rules[of: 0, to: 1] == 0.5 && rules[of: 5, to: 0] == 0.5 && rules[of: 1, to: 0] == 0)
    rules[of: 2, to: 3] = 4
    #expect(rules[of: 2, to: 3] == 1)
    #expect(Attractions.random().values.allSatisfy { (-1...1).contains($0) })
}
