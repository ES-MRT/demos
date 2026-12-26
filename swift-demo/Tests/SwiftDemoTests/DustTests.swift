import CoreGraphics
import Metal
import Testing

@testable import SwiftDemo

@Test func restoredMessagesReturnToTheirPlaces() {
    let chat = ChatLog()
    let all = chat.messages
    chat.remove(4)
    chat.remove(1)
    #expect(chat.deleted.map(\.id) == [4, 1])
    chat.restore(chat.deleted.suffix(1))
    #expect(chat.messages.map(\.id) == [0, 1, 2, 3, 5, 6])
    chat.restore(chat.deleted)
    #expect(chat.messages == all && chat.deleted.isEmpty)
}

@Test func dustRunsForwardsAndBack() throws {
    let device = try #require(MTLCreateSystemDefaultDevice())
    let scene = DustScene()
    try scene.setUp(GPU(device: device))
    let context = try #require(
        CGContext(
            data: nil, width: 8, height: 8, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue))
    let image = try #require(context.makeImage())
    #expect(scene.add(image, id: 1, frame: .zero, wind: 1, isReturning: false))
    var cloud = try #require(scene.clouds.first)
    cloud.advance(DustCloud.duration / 2)
    #expect(!cloud.isDone)
    cloud.turn(back: true)
    cloud.advance(DustCloud.duration)
    #expect(cloud.isDone && cloud.time == 0)
    #expect(!scene.turn(2, back: true))
}
