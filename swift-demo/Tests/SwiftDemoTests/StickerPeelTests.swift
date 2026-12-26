import Foundation
import Metal
import Testing

@testable import SwiftDemo

@Test func stickerShaderCompiles() throws {
    let device = try #require(MTLCreateSystemDefaultDevice())
    let gpu = GPU(device: device)
    let library = try gpu.library(StickerPeelScene.shader)
    _ = try gpu.render(library, fragment: "lid")
    _ = try gpu.render(library, vertex: "stickerCorner", fragment: "sticker", blending: true)
}

@Test func curlIsContinuousAndFollowsTheHand() throws {
    let curl = Curl(fold: 0.1, radius: 0.08)
    #expect(curl.raisedSource(at: 0.0) == nil)
    let before = try #require(curl.raisedSource(at: 0.0999999)), after = try #require(curl.raisedSource(at: 0.1))
    #expect(abs(before - after) < 0.0001)
    // The part that was grabbed ends up under the hand.
    let fold = Curl.fold(bringing: -0.4, to: 0.2, radius: 0.08)
    let under = try #require(Curl(fold: fold, radius: 0.08).raisedSource(at: 0.2))
    #expect(abs(under + 0.4) < 0.0001)
}

@Test func silhouetteIgnoresEmptyCorners() {
    let middle = Double(Silhouette.side) / 2
    let disc = Silhouette { x, y in hypot(Double(x) + 0.5 - middle, Double(y) + 0.5 - middle) < middle * 0.8 }
    #expect(disc.contains(Point2(0, 0)) && disc.contains(Point2(0.38, 0)))
    #expect(!disc.contains(Point2(0.38, 0.38)) && !disc.contains(Point2(0.7, 0)))
    let range = disc.extent(along: Point2(0.6, 0.8))
    #expect(abs(range.lowerBound + 0.4) < 0.02 && abs(range.upperBound - 0.4) < 0.02)
}
