import SwiftUI
import Testing

@testable import SwiftDemo

private let stage = CGRect(x: 0, y: 0, width: 900, height: 600)

@Test func waveCoversTheStageAtTheEnd() {
    let corners = [CGPoint(x: 1, y: 1), CGPoint(x: 899, y: 1), CGPoint(x: 1, y: 599), CGPoint(x: 899, y: 599), CGPoint(x: 1, y: 300)]
    for side in WaveSide.allCases {
        let full = WaveShape(side: side, progress: 1, centerY: 0.5).path(in: stage)
        for corner in corners { #expect(full.contains(corner)) }
        let hidden = WaveShape(side: side, progress: Wave.hidden, centerY: 0.5).path(in: stage)
        #expect(!hidden.contains(CGPoint(x: side == .leading ? 12 : 888, y: 300)))
    }
}

@Test func waveTipFollowsThePointer() {
    let rest = Wave(progress: 0, size: stage.size).tip
    for distance in stride(from: 0.0, through: 500, by: 50) {
        let progress = Wave.progress(reaching: distance, width: 900)
        #expect(abs(Wave(progress: progress, size: stage.size).tip - rest - distance) < 1)
    }
    #expect(Wave.progress(reaching: -50, width: 900) < 0)
}

@Test func waveIsContinuous() {
    var last = Wave(progress: -1, size: stage.size)
    for step in 1...2000 {
        let next = Wave(progress: -1 + Double(step) / 1000, size: stage.size)
        #expect(abs(next.tip - last.tip) < 6 && abs(next.ledge - last.ledge) < 6)
        last = next
    }
}
