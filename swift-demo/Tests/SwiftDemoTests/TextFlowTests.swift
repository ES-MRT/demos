import AppKit
import Testing

@testable import SwiftDemo

@Test func linesKeepBothSidesOfAnObstacle() {
    #expect(freeIntervals(in: 0...300, blocked: [100...180], narrowest: 40) == [0...100, 180...300])
    #expect(freeIntervals(in: 0...300, blocked: [150...280, 20...160], narrowest: 40).isEmpty)
    #expect(freeIntervals(in: 0...300, blocked: [-50...30, 290...400], narrowest: 40) == [30...290])

    let circle = RoundObstacle(x: 100, y: 100, r: 50)
    #expect(circle.blocks(from: 90, to: 110, air: 0) == 50...150)
    #expect(circle.blocks(from: 130, to: 150, air: 10) == 50...150)
    #expect(circle.blocks(from: 151, to: 170, air: 0) == nil)
}

@Test func linesFitAndLoseNoGlyph() {
    let text = ShapedText(Story.paragraphs, font: Typesetter.serif(15, .regular))
    var cursor = ShapedText.Cursor()
    var expected = 0
    var width: CGFloat = 60
    repeat {
        let start = cursor.glyph
        #expect(start == expected || (start == expected + 1 && text.isSpace[expected]))
        guard let line = text.nextLine(&cursor, width: width) else { Issue.record("nothing fits"); return }
        #expect(line.width <= width && !line.glyphs.isEmpty)
        expected = line.glyphs.upperBound
        width = width > 400 ? 60 : width + 37
    } while cursor.glyph != 0
    #expect(expected == text.glyphs.count)
    #expect(text.x.count == text.glyphs.count + 1)
    #expect(zip(text.x, text.x.dropFirst()).allSatisfy { $0 <= $1 })
    #expect(!text.glyphs.contains(0))
}

@Test func narrowGapsLeaveTheTextAlone() {
    let text = ShapedText(["extraordinary"], font: Typesetter.serif(15, .regular))
    var cursor = ShapedText.Cursor()
    #expect(text.nextLine(&cursor, width: 8) == nil)
    #expect(cursor.glyph == 0)
}
