import CoreText
import Foundation
import Testing

@testable import SwiftDemo

@Test func mixedLettersMatchTheFont() throws {
    for character in "AGMRS8&" {
        let master = try #require(LetterMaster(character))
        for (weight, width) in [(400.0, 120.0), (150, 45), (700, 90), (900, 140)] as [(CGFloat, CGFloat)] {
            var glyph = CGGlyph(0)
            let font = LetterMaster.font(weight: weight, width: width)
            #expect(CTFontGetGlyphsForCharacters(font, Array(String(character).utf16), &glyph, 1))
            var real = CGSize.zero
            CTFontGetAdvancesForGlyphs(font, .horizontal, &glyph, &real, 1)
            #expect(abs(master.advance(weight: weight, width: width) - real.width / 1000) < 0.02)
        }
    }
    #expect(LetterMaster("👩‍🚀") == nil)
}

@Test func posterRowsAlwaysFillTheWidth() {
    #expect(Poster.rows(of: " come  closer ") == ["COME", "CLOSER"])
    #expect(Poster.rows(of: "").isEmpty)
    let poster = Poster()
    poster.set("Come Closer")
    let size = CGSize(width: 800, height: 560)
    for x in [100.0, 400, 700] {
        poster.step(to: Date(), size: size, pull: CGPoint(x: x, y: 200), mode: .swell, still: true)
        let bounds = poster.letters.filter { $0.row == 1 }.reduce(CGRect.null) { $0.union($1.path.boundingRect) }
        #expect(bounds.minX >= Poster.margin - 1 && bounds.maxX <= size.width - Poster.margin + 1)
        #expect(bounds.width > size.width - Poster.margin * 2 - 60)
    }
}
