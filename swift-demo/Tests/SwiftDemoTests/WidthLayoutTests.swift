import CoreGraphics
import Testing

@testable import SwiftDemo

@Test func clampFollowsThenSlowsThenStops() {
    func width(_ available: Double) -> Double { ClampLayout.width(available: available, maximum: 400, threshold: 300) }
    #expect(width(200) == 200)
    #expect(width(300) == 300)
    #expect(width(600) == 400)
    #expect(width(.infinity) == 400)
    let steps = stride(from: 300.0, through: 600, by: 10).map(width)
    let growth = zip(steps.dropFirst(), steps).map { $0 - $1 }
    #expect(growth.allSatisfy { $0 > 0 && $0 < 10 })
    #expect(zip(growth.dropFirst(), growth).allSatisfy { $0 < $1 })
}

@Test func clampWithThresholdOverMaximumJustStops() {
    #expect(ClampLayout.width(available: 350, maximum: 400, threshold: 500) == 350)
    #expect(ClampLayout.width(available: 900, maximum: 400, threshold: 500) == 400)
    #expect(ClampLayout.width(available: 900, maximum: 0, threshold: 0) == 0)
}

@Test func flowBreaksLinesWhereItemsStopFitting() {
    func lines(_ widths: [CGFloat], _ available: CGFloat) -> [Range<Int>] {
        FlowLayout.lines(widths: widths, spacing: 5, available: available)
    }
    #expect(lines([], 100).isEmpty)
    #expect(lines([45, 50], 100) == [0..<2])  // exactly full
    #expect(lines([45, 51], 100) == [0..<1, 1..<2])
    #expect(lines([200, 10, 10], 100) == [0..<1, 1..<3])  // too wide, first
    #expect(lines([10, 200, 10], 100) == [0..<1, 1..<2, 2..<3])
    #expect(lines([10, 10, 10], .infinity) == [0..<3])
}
