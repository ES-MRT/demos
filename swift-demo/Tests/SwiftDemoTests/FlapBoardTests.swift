import Foundation
import Metal
import Testing

@testable import SwiftDemo

@Test func flapsPassEveryStepOfTheDrum() {
    var flap = Flap(shown: Drum.place(of: "Y"))
    flap.turn(to: Drum.place(of: "0"), after: 0.1)
    #expect(flap.step(0.2) == 0)
    var seen: [Character] = []
    while flap.remaining > 0 {
        if flap.step(1 / 60) > 0 { seen.append(Drum.flaps[flap.shown]) }
    }
    #expect(seen == ["Z", "0"] && !flap.isTurning)

    // Backwards means nearly once around, and so does a target it has just left.
    flap.turn(to: Drum.place(of: "Z"), after: 0)
    #expect(flap.remaining == Drum.count - 1)
    _ = flap.step(0.01)
    flap.turn(to: Drum.place(of: "0"), after: 0)
    #expect(flap.remaining == Drum.count)
}

@Test func messagesFillAnyGrid() {
    #expect(Drum.place(of: "é") == Drum.place(of: "E") && Drum.place(of: "漢") == 0 && Drum.place(of: "🟥") > 0)
    let messages = FlapMessage.program + [.words(""), .words("incomprehensibilities at the end")]
    for size in [CGSize(width: 1, height: 1), CGSize(width: 360, height: 300), CGSize(width: 770, height: 560), CGSize(width: 2500, height: 700)] {
        let grid = FlapGrid(size: size)
        #expect(grid.columns * grid.rows <= 230)
        for message in messages {
            let lines = message.lines(columns: grid.columns, rows: grid.rows)
            #expect(lines.count == grid.rows && lines.allSatisfy { $0.count == grid.columns })
        }
    }
}

@Test func flapShaderCompiles() throws {
    guard let device = MTLCreateSystemDefaultDevice() else { return }
    try FlapScene().setUp(GPU(device: device))
}
