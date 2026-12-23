import SwiftUI

struct TextFlowPage: View {
    @State private var lamps = Lamps()
    @State private var setter = Typesetter()
    @State private var isPaused = false
    @State private var grabbed: Int?
    @State private var isOverLamp = false
    /// Asks for one more frame while the clock is stopped.
    @State private var nudges = 0
    @Environment(\.colorScheme) private var scheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private var isStill: Bool { isPaused || reduceMotion }

    var body: some View {
        IdeaPage(
            page: .textFlow,
            elements: "Core Text, Canvas, TimelineView, DragGesture, accessibilityRepresentation",
            steps: [
                "Setting text has a slow part and a fast part. The slow part turns letters into glyphs and measures them. It happens once, when the page opens.",
                "What remains is a list of positions and a list of places where a line may end. Fitting a line is a search in that list, plain arithmetic.",
                "Each line is a horizontal band. A lamp that touches the band blocks the widest slice of its circle inside it, plus some air.",
                "Blocked parts are cut out of the column. Every piece that is left and wide enough gets text, so a sentence goes on across the lamp.",
                "The spare room of a line goes between its words, up to a limit. Long words may break with a hyphen, which keeps narrow gaps even.",
                "This runs again for every frame. The lamps know nothing about text, and the text only sees circles and rectangles.",
            ],
            sources: [
                IdeaSource(
                    title: "Pretext, The Editorial Engine",
                    detail: "Cheng Lou's demo page that sets text around drifting orbs in a browser.",
                    url: "https://github.com/chenglou/pretext/blob/main/pages/demos/editorial-engine.ts"),
                IdeaSource(
                    title: "Hacker News on the demo",
                    detail: "Readers want to stop the motion with one click and to read to the end.",
                    url: "https://news.ycombinator.com/item?id=47551254"),
                IdeaSource(
                    title: "Pretext Demos",
                    detail: "Experiments by somnai-dreams with the same library.",
                    url: "https://github.com/somnai-dreams/pretext-demos"),
                IdeaSource(
                    title: "NSTextContainer.exclusionPaths",
                    detail: "The way TextKit wraps text around shapes.",
                    url: "https://developer.apple.com/documentation/appkit/nstextcontainer/exclusionpaths"),
            ], isFullBleed: false
        ) {
            stage
        } controls: {
            Button(isStill ? "Drift" : "Hold Still", systemImage: isStill ? "play.fill" : "pause.fill") {
                isPaused.toggle()
            }
            .disabled(reduceMotion)
            Button("Move Lamps", systemImage: "shuffle") {
                lamps.scatter()
                nudges += 1
            }
            // The numbers would change under VoiceOver's cursor all the time.
            TimelineView(.periodic(from: .now, by: 0.5)) { _ in
                Text("\(setter.lineCount) lines in \(setter.milliseconds, format: .number.precision(.fractionLength(2))) ms")
                    .monospacedDigit()
                    .foregroundStyle(.secondary)
                    .fixedSize()
            }
            .accessibilityHidden(true)
        }
    }

    private var stage: some View {
        TimelineView(.animation(minimumInterval: 1 / 60, paused: isStill && grabbed == nil)) { timeline in
            Canvas { [nudges] context, size in
                _ = nudges
                let layout = setter.frame(for: size)
                lamps.step(to: timeline.date, in: layout.body, avoiding: layout.quote, still: isStill, held: grabbed)
                setter.setText(around: lamps.circles)
                draw(in: context, size: size, layout: layout)
            }
        }
        .background { paper.ignoresSafeArea() }
        .contentShape(.rect)
        .gesture(
            DragGesture(minimumDistance: 0)
                .onChanged { value in
                    if grabbed == nil { grabbed = lamps.index(at: value.startLocation) }
                    if let grabbed { lamps.drag(grabbed, to: value.location) }
                }
                .onEnded { value in
                    if let grabbed { lamps.release(grabbed, velocity: value.velocity) }
                    grabbed = nil
                }
        )
        .onContinuousHover { phase in
            if case .active(let point) = phase { isOverLamp = lamps.index(at: point) != nil } else { isOverLamp = false }
        }
        .pointerStyle(grabbed != nil ? .grabActive : isOverLamp ? .grabIdle : .default)
        .focusable()
        .focusEffectDisabled()
        .onMoveCommand { direction in
            switch direction {
            case .left: lamps.nudge(x: -24, y: 0)
            case .right: lamps.nudge(x: 24, y: 0)
            case .up: lamps.nudge(x: 0, y: -24)
            case .down: lamps.nudge(x: 0, y: 24)
            @unknown default: break
            }
            nudges += 1
        }
        .accessibilityRepresentation {
            ScrollView {
                VStack(alignment: .leading) {
                    Text(Story.headline).accessibilityAddTraits(.isHeader)
                    ForEach(Story.paragraphs, id: \.self) { Text($0) }
                    Text(Story.quote)
                }
            }
        }
    }

    // MARK: Drawing

    private var isDark: Bool { scheme == .dark }
    private var paper: Color { isDark ? Color(red: 0.045, green: 0.05, blue: 0.095) : Color(red: 0.965, green: 0.94, blue: 0.89) }
    private var ink: Color { isDark ? Color(red: 0.92, green: 0.89, blue: 0.83) : Color(red: 0.13, green: 0.1, blue: 0.1) }
    private var accent: Color { isDark ? Color(red: 1, green: 0.72, blue: 0.38) : Color(red: 0.78, green: 0.25, blue: 0.1) }

    private func draw(in context: GraphicsContext, size: CGSize, layout: PageFrame) {
        var rules = Path()
        for x in layout.gutters { rules.addRect(CGRect(x: x, y: layout.body.minY + 4, width: 0.5, height: layout.body.height - 8)) }
        rules.addRect(CGRect(x: layout.body.minX, y: layout.body.minY - 13, width: layout.body.width, height: 1))
        // Column rules stop at the quote, which stands across them.
        var ruled = context
        ruled.clip(to: Path(layout.quote.insetBy(dx: 0, dy: -8)), options: .inverse)
        ruled.fill(rules, with: .color(ink.opacity(0.35)))
        for lamp in lamps.shown {
            let center = CGPoint(x: lamp.x, y: lamp.y)
            func circle(_ radius: CGFloat) -> Path {
                Path(ellipseIn: CGRect(x: lamp.x - radius, y: lamp.y - radius, width: radius * 2, height: radius * 2))
            }
            let glow = lamp.r * 2.3
            context.fill(
                circle(glow),
                with: .radialGradient(
                    Gradient(colors: [lamp.color.opacity(isDark ? 0.5 : 0.42), lamp.color.opacity(isDark ? 0.14 : 0.1), .clear]),
                    center: center, startRadius: lamp.r * 0.6, endRadius: glow))
            // Hot in the middle and coloured at the rim, like a street lamp in mist.
            context.fill(
                circle(lamp.r),
                with: .radialGradient(
                    Gradient(stops: [
                        .init(color: lamp.color.mix(with: .white, by: isDark ? 0.92 : 0.8), location: 0),
                        .init(color: lamp.color.mix(with: .white, by: isDark ? 0.6 : 0.45), location: 0.4),
                        .init(color: lamp.color, location: 0.92),
                        .init(color: lamp.color.mix(with: .white, by: 0.2), location: 1),
                    ]),
                    center: CGPoint(x: lamp.x - lamp.r * 0.12, y: lamp.y - lamp.r * 0.16), startRadius: 0,
                    endRadius: lamp.r * 1.12))
        }

        for y in [layout.quote.minY, layout.quote.maxY] {
            context.fill(
                Path(CGRect(x: layout.quote.minX + 16, y: y - 1, width: layout.quote.width - 32, height: 2)), with: .color(accent))
        }

        let inkColor = NSColor(ink).cgColor
        let accentColor = NSColor(accent).cgColor
        context.withCGContext { cg in
            // Core Text counts up from the bottom.
            cg.translateBy(x: 0, y: size.height)
            cg.scaleBy(x: 1, y: -1)
            cg.textMatrix = .identity
            cg.setFillColor(inkColor)
            setter.headline.draw(in: cg, height: size.height)
            setter.body.draw(in: cg, height: size.height)
            cg.setFillColor(accentColor)
            setter.dropCap.draw(in: cg, height: size.height)
            setter.quote.draw(in: cg, height: size.height)
        }
    }
}

// MARK: - Shaping, once

/// Text turned into glyphs and measured. Fitting a line afterwards needs no Core Text.
/// shortcut: one font without fallback and left to right only, use CTLine per line for other scripts.
struct ShapedText {
    struct Break {
        /// The line shows the glyphs before `end`; the next one starts at `next`.
        let end: Int
        let next: Int
        let hyphen: Bool
        let paragraph: Int
    }

    struct Line {
        let glyphs: Range<Int>
        let hyphen: Bool
        let width: CGFloat
        let endsParagraph: Bool
    }

    struct Cursor {
        var glyph = 0
        fileprivate var firstBreak = 0
        var startsParagraph = false
    }

    let font: CTFont
    private(set) var glyphs: [CGGlyph] = []
    /// Where each glyph starts, on one endless line; one more than there are glyphs.
    private(set) var x: [CGFloat] = [0]
    private(set) var isSpace: [Bool] = []
    private(set) var breaks: [Break] = []
    private var lastBreaks: [Int] = []
    let hyphen: CGGlyph
    let hyphenWidth: CGFloat

    init(_ paragraphs: [String], font: CTFont) {
        self.font = font
        var glyph = CGGlyph(0)
        CTFontGetGlyphsForCharacters(font, Array("-".utf16), &glyph, 1)
        hyphen = glyph
        hyphenWidth = CTFontGetAdvancesForGlyphs(font, .horizontal, &glyph, nil, 1)

        for (number, paragraph) in paragraphs.enumerated() {
            let string = paragraph as NSString
            let line = CTLineCreateWithAttributedString(
                NSAttributedString(string: paragraph, attributes: [.font: font as NSFont]))
            let first = glyphs.count
            let start = x[first]
            // The glyph of every UTF-16 unit; a unit inside a ligature has none.
            var glyphAt = [Int?](repeating: nil, count: string.length + 1)
            for run in CTLineGetGlyphRuns(line) as? [CTRun] ?? [] {
                let count = CTRunGetGlyphCount(run)
                var ids = [CGGlyph](repeating: 0, count: count)
                var places = [CGPoint](repeating: .zero, count: count)
                var units = [CFIndex](repeating: 0, count: count)
                CTRunGetGlyphs(run, CFRange(), &ids)
                CTRunGetPositions(run, CFRange(), &places)
                CTRunGetStringIndices(run, CFRange(), &units)
                for index in 0..<count {
                    if glyphs.count > first { x.append(start + places[index].x) }
                    glyphAt[units[index]] = glyphs.count
                    glyphs.append(ids[index])
                    isSpace.append(string.character(at: units[index]) == 32)
                }
            }
            x.append(start + CTLineGetTypographicBounds(line, nil, nil, nil))
            glyphAt[string.length] = glyphs.count
            addBreaks(of: string, glyphAt: glyphAt, paragraph: number)
            breaks.append(Break(end: glyphs.count, next: glyphs.count, hyphen: false, paragraph: number))
            lastBreaks.append(breaks.count - 1)
        }
    }

    private mutating func addBreaks(of string: NSString, glyphAt: [Int?], paragraph: Int) {
        let locale = Locale(identifier: "en_US") as CFLocale
        var word = 0
        for unit in 0...string.length where unit == string.length || string.character(at: unit) == 32 {
            var hyphens: [Break] = []
            var place = unit - 2
            while place > word {
                place = CFStringGetHyphenationLocationBeforeIndex(
                    string, place, CFRange(location: word, length: unit - word), 0, locale, nil)
                guard place >= word + 3 else { break }
                if let glyph = glyphAt[place] {
                    hyphens.append(Break(end: glyph, next: glyph, hyphen: true, paragraph: paragraph))
                }
            }
            breaks += hyphens.reversed()
            if unit < string.length, let glyph = glyphAt[unit] {
                breaks.append(Break(end: glyph, next: glyph + 1, hyphen: false, paragraph: paragraph))
            }
            word = unit + 1
        }
    }

    /// The longest line that fits, or nil when not even a part of a word does. The text starts again after its end.
    func nextLine(_ cursor: inout Cursor, width: CGFloat) -> Line? {
        let start = x[cursor.glyph]
        func fits(_ item: Break) -> Bool { x[item.end] - start + (item.hyphen ? hyphenWidth : 0) <= width }
        let last = lastBreaks[breaks[cursor.firstBreak].paragraph]
        var low = cursor.firstBreak
        var high = last + 1
        while low < high {
            let middle = (low + high) / 2
            if x[breaks[middle].end] - start <= width { low = middle + 1 } else { high = middle }
        }
        var choice = low - 1
        while choice >= cursor.firstBreak, !fits(breaks[choice]) { choice -= 1 }
        guard choice >= cursor.firstBreak else { return nil }
        // A whole word is better than a hyphen if the line stays nearly full.
        if breaks[choice].hyphen, let whole = (cursor.firstBreak...choice).last(where: { !breaks[$0].hyphen }),
            x[breaks[whole].end] - start > width * 0.86 {
            choice = whole
        }
        let item = breaks[choice]
        let line = Line(
            glyphs: cursor.glyph..<item.end, hyphen: item.hyphen,
            width: x[item.end] - start + (item.hyphen ? hyphenWidth : 0), endsParagraph: choice == last)
        let isOver = choice + 1 == breaks.count
        cursor = Cursor(glyph: isOver ? 0 : item.next, firstBreak: isOver ? 0 : choice + 1, startsParagraph: choice == last)
        return line
    }
}

// MARK: - Layout, every frame

struct RoundObstacle {
    let x, y, r: CGFloat

    /// What the circle blocks of a line between two heights.
    func blocks(from top: CGFloat, to bottom: CGFloat, air: CGFloat) -> ClosedRange<CGFloat>? {
        let away = max(top - y, y - bottom, 0)
        guard away < r else { return nil }
        let half = (r * r - away * away).squareRoot() + air
        return x - half...x + half
    }
}

/// Cuts the blocked parts out of a line and keeps the pieces that are worth setting text in.
func freeIntervals(in line: ClosedRange<CGFloat>, blocked: [ClosedRange<CGFloat>], narrowest: CGFloat) -> [ClosedRange<CGFloat>] {
    var free: [ClosedRange<CGFloat>] = []
    var left = line.lowerBound
    for block in blocked.sorted(by: { $0.lowerBound < $1.lowerBound }) {
        let right = min(block.lowerBound, line.upperBound)
        if right - left >= narrowest { free.append(left...right) }
        left = max(left, block.upperBound)
    }
    if line.upperBound - left >= narrowest { free.append(left...line.upperBound) }
    return free
}

/// Glyphs at their places, ready to be drawn in one call. Places count down from the top.
struct SetText {
    var font: CTFont?
    var glyphs: [CGGlyph] = []
    var places: [CGPoint] = []
    var lines = 0

    func draw(in context: CGContext, height: CGFloat) {
        guard let font, !glyphs.isEmpty else { return }
        CTFontDrawGlyphs(font, glyphs, places.map { CGPoint(x: $0.x, y: height - $0.y) }, glyphs.count, context)
    }

    mutating func add(_ line: ShapedText.Line, of text: ShapedText, x: CGFloat, baseline: CGFloat, room: CGFloat?, leading: CGFloat) {
        let origin = text.x[line.glyphs.lowerBound]
        var extra: CGFloat = 0
        if let room, !line.endsParagraph {
            let spaces = line.glyphs.reduce(0) { $0 + (text.isSpace[$1] ? 1 : 0) }
            let share = (room - line.width) / CGFloat(max(spaces, 1))
            // Beyond this, holes between the words look worse than a ragged edge.
            if spaces > 0, share < leading * 0.42 { extra = share }
        }
        var added: CGFloat = 0
        for index in line.glyphs {
            glyphs.append(text.glyphs[index])
            places.append(CGPoint(x: x + text.x[index] - origin + added, y: baseline))
            if text.isSpace[index] { added += extra }
        }
        if line.hyphen {
            glyphs.append(text.hyphen)
            places.append(CGPoint(x: x + line.width - text.hyphenWidth + added, y: baseline))
        }
        lines += 1
    }

    /// Fills a column from the top and leaves the cursor where the next column goes on.
    mutating func fill(
        _ region: CGRect, with text: ShapedText, from cursor: inout ShapedText.Cursor, leading: CGFloat,
        circles: [RoundObstacle] = [], boxes: [CGRect] = [], justified: Bool = true, once: Bool = false
    ) {
        font = text.font
        let indent = justified ? leading * 0.8 : 0
        var top = region.minY
        while top + leading <= region.maxY + 0.5 {
            let bottom = top + leading
            let blocked =
                circles.compactMap { $0.blocks(from: top + 3, to: bottom - 3, air: 12) }
                + boxes.filter { $0.minY < bottom - 2 && $0.maxY > top + 2 }.map { $0.minX...$0.maxX }
            for piece in freeIntervals(in: region.minX...region.maxX, blocked: blocked, narrowest: leading * 3.1) {
                let inset = cursor.startsParagraph ? indent : 0
                let room = piece.upperBound - piece.lowerBound - inset
                guard let line = text.nextLine(&cursor, width: room) else { continue }
                add(
                    line, of: text, x: piece.lowerBound + inset, baseline: top + leading * 0.76,
                    room: justified ? room : nil, leading: leading)
                if once, line.endsParagraph { return }
            }
            top = bottom
        }
    }
}

struct PageFrame {
    var body = CGRect.zero
    var columns: [CGRect] = []
    var gutters: [CGFloat] = []
    var quote = CGRect.zero
    var dropCap = CGRect.zero
}

/// Keeps the shaped text of the page and sets it again for every frame.
final class Typesetter {
    private(set) var headline = SetText()
    private(set) var dropCap = SetText()
    private(set) var quote = SetText()
    private(set) var body = SetText()
    private(set) var milliseconds = 0.0
    var lineCount: Int { body.lines }

    private let text = ShapedText(Story.paragraphs, font: Typesetter.serif(15.5, .regular))
    private let leading: CGFloat = 22
    private var size: CGSize?
    private var layout = PageFrame()

    static func serif(_ size: CGFloat, _ weight: NSFont.Weight, italic: Bool = false) -> CTFont {
        let system = NSFont.systemFont(ofSize: size, weight: weight).fontDescriptor
        var descriptor = system.withDesign(.serif) ?? system
        if italic { descriptor = descriptor.withSymbolicTraits(.italic) }
        return NSFont(descriptor: descriptor, size: size) ?? NSFont.systemFont(ofSize: size, weight: weight)
    }

    static func columnCount(for width: CGFloat) -> Int {
        width < 620 ? 1 : width < 980 ? 2 : width < 1500 ? 3 : 4
    }

    /// Everything that depends only on the size of the page.
    func frame(for size: CGSize) -> PageFrame {
        if size == self.size { return layout }
        self.size = size
        let count = Self.columnCount(for: size.width)
        let margin: CGFloat = count == 1 ? 20 : 40
        let gap: CGFloat = 32
        let page = CGRect(x: margin, y: 18, width: max(80, size.width - margin * 2), height: max(80, size.height - 26))

        headline = SetText()
        var bottom = page.minY
        // The largest size at which no word is cut and the headline takes at most a quarter of the page.
        for points in stride(from: CGFloat(132), through: 22, by: -2) {
            let shaped = ShapedText([Story.headline], font: Self.serif(points, .heavy))
            let words = shaped.breaks.filter { !$0.hyphen }
            let starts = [0] + words.map(\.next)
            let widest = zip(starts, words).map { shaped.x[$1.end] - shaped.x[$0] }.max() ?? 0
            guard widest <= page.width || points == 22 else { continue }
            var cursor = ShapedText.Cursor()
            var attempt = SetText()
            attempt.fill(
                CGRect(x: page.minX - points * 0.04, y: page.minY, width: page.width, height: 2000), with: shaped,
                from: &cursor, leading: points * 0.98, justified: false, once: true)
            let height = CGFloat(attempt.lines) * points * 0.98
            guard height <= page.height * 0.27 || points == 22 else { continue }
            headline = attempt
            bottom = page.minY + height
            break
        }

        var frame = PageFrame()
        frame.body = CGRect(x: page.minX, y: bottom + 24, width: page.width, height: max(0, page.maxY - bottom - 24))
        let width = (page.width - gap * CGFloat(count - 1)) / CGFloat(count)
        frame.columns = (0..<count).map {
            CGRect(x: page.minX + CGFloat($0) * (width + gap), y: frame.body.minY, width: width, height: frame.body.height)
        }
        frame.gutters = frame.columns.dropFirst().map { $0.minX - gap / 2 }

        dropCap = SetText()
        let cap = ShapedText([String(Story.paragraphs[0].prefix(1))], font: Self.serif(leading * 3 / 0.74, .bold))
        var capCursor = ShapedText.Cursor()
        if let line = cap.nextLine(&capCursor, width: .infinity) {
            dropCap.font = cap.font
            dropCap.add(line, of: cap, x: page.minX - 3, baseline: frame.body.minY + leading * 2.76, room: nil, leading: 0)
            frame.dropCap = CGRect(x: page.minX, y: frame.body.minY, width: line.width + 6, height: leading * 3)
        }

        quote = SetText()
        if frame.body.height > (count == 1 ? 380 : 250) {
            // The quote stands across the last gutter, or fills the only column.
            let quoteWidth = count == 1 ? width : min(width * 0.95, 330)
            let center = frame.gutters.last ?? page.midX
            let shaped = ShapedText([Story.quote], font: Self.serif(22, .medium, italic: true))
            var box = CGRect(x: center - quoteWidth / 2, y: 0, width: quoteWidth, height: 400)
            box.origin.y = frame.body.minY + (frame.body.height * 0.4 / leading).rounded() * leading
            var cursor = ShapedText.Cursor()
            quote.fill(
                box.insetBy(dx: 18, dy: 0).offsetBy(dx: 0, dy: 12), with: shaped, from: &cursor, leading: 28,
                justified: false, once: true)
            box.size.height = CGFloat(quote.lines) * 28 + 24
            frame.quote = box
        }
        layout = frame
        return frame
    }

    func setText(around circles: [RoundObstacle]) {
        let start = ContinuousClock.now
        var page = SetText()
        page.glyphs.reserveCapacity(body.glyphs.count + 200)
        page.places.reserveCapacity(body.places.count + 200)
        // The drop cap already shows the first letter.
        var cursor = ShapedText.Cursor(glyph: 1)
        for column in layout.columns {
            page.fill(
                column, with: text, from: &cursor, leading: leading, circles: circles,
                boxes: [layout.quote.insetBy(dx: count == 1 ? 0 : -14, dy: -7), layout.dropCap])
        }
        body = page
        let took = (ContinuousClock.now - start) / .milliseconds(1)
        milliseconds = milliseconds == 0 ? took : milliseconds * 0.95 + took * 0.05
    }

    private var count: Int { layout.columns.count }
}

// MARK: - Lamps

final class Lamps {
    struct Lamp {
        var x, y: CGFloat
        /// Share of the page's smaller side.
        let share: CGFloat
        var r: CGFloat = 0
        var vx, vy: CGFloat
        let color: Color
    }

    // Positions are shares of the page until the first step knows its size.
    private var all = [
        Lamp(x: 0.4, y: 0.24, share: 0.15, vx: 17, vy: 9, color: Color(red: 1, green: 0.62, blue: 0.2)),
        Lamp(x: 0.86, y: 0.2, share: 0.1, vx: -12, vy: 13, color: Color(red: 0.35, green: 0.55, blue: 1)),
        Lamp(x: 0.2, y: 0.78, share: 0.12, vx: 13, vy: -12, color: Color(red: 1, green: 0.32, blue: 0.45)),
        Lamp(x: 0.8, y: 0.86, share: 0.09, vx: -15, vy: -8, color: Color(red: 0.2, green: 0.78, blue: 0.66)),
    ]
    private var area = CGRect.null
    private var last: Date?

    /// A narrow page has room for two.
    var shown: ArraySlice<Lamp> { all.prefix(area.width < 580 ? 2 : 4) }
    var circles: [RoundObstacle] { shown.map { RoundObstacle(x: $0.x, y: $0.y, r: $0.r) } }

    func index(at point: CGPoint) -> Int? {
        shown.lastIndex { hypot($0.x - point.x, $0.y - point.y) <= $0.r }
    }

    func drag(_ index: Int, to point: CGPoint) {
        all[index].x = point.x
        all[index].y = point.y
        contain(index)
    }

    func release(_ index: Int, velocity: CGSize) {
        all[index].vx = min(max(velocity.width, -900), 900)
        all[index].vy = min(max(velocity.height, -900), 900)
    }

    func nudge(x: CGFloat, y: CGFloat) { drag(0, to: CGPoint(x: all[0].x + x, y: all[0].y + y)) }

    func scatter() {
        guard !area.isNull else { return }
        for index in all.indices {
            all[index].x = .random(in: area.minX...area.maxX)
            all[index].y = .random(in: area.minY...area.maxY)
            contain(index)
        }
        // Without motion nothing else would push apart lamps that landed on each other.
        for _ in 0..<40 { separate(held: nil, by: 0.5) }
        for index in all.indices { contain(index) }
    }

    func step(to date: Date, in area: CGRect, avoiding box: CGRect, still: Bool, held: Int?) {
        let delta = min(date.timeIntervalSince(last ?? date), 1 / 20)
        last = date
        guard area.width > 0, area.height > 0 else { return }
        if area != self.area {
            // Lamps keep their relative places when the window changes.
            let old = self.area.isNull ? CGRect(x: 0, y: 0, width: 1, height: 1) : self.area
            self.area = area
            for index in all.indices {
                all[index].x = area.minX + (all[index].x - old.minX) / old.width * area.width
                all[index].y = area.minY + (all[index].y - old.minY) / old.height * area.height
                all[index].r = min(max(min(area.width, area.height) * all[index].share * 1.15, 26), 120)
                contain(index)
            }
        }
        guard !still else { return }
        for index in shown.indices where index != held {
            // A thrown lamp slows down until it drifts again.
            let speed = max(hypot(all[index].vx, all[index].vy), 1)
            let factor = 1 + (18 - speed) / speed * min(1, 1.6 * delta)
            all[index].vx *= factor
            all[index].vy *= factor
            all[index].x += all[index].vx * delta
            all[index].y += all[index].vy * delta
            // The quote is no place for a lamp: push it out along the shortest way.
            let lamp = all[index]
            let away = CGVector(
                dx: lamp.x - min(max(lamp.x, box.minX), box.maxX), dy: lamp.y - min(max(lamp.y, box.minY), box.maxY))
            let distance = hypot(away.dx, away.dy)
            if !box.isEmpty, distance < lamp.r + 10 {
                let out = distance > 0.1 ? CGVector(dx: away.dx / distance, dy: away.dy / distance) : CGVector(dx: 0, dy: -1)
                all[index].vx += out.dx * 90 * delta
                all[index].vy += out.dy * 90 * delta
                all[index].x += out.dx * 20 * delta
                all[index].y += out.dy * 20 * delta
            }
            contain(index)
        }
        separate(held: held, by: min(1, 3 * delta))
    }

    private func separate(held: Int?, by share: CGFloat) {
        for a in shown.indices {
            for b in shown.indices where b > a {
                let dx = all[b].x - all[a].x
                let dy = all[b].y - all[a].y
                let distance = max(hypot(dx, dy), 0.1)
                let overlap = all[a].r + all[b].r + 16 - distance
                guard overlap > 0 else { continue }
                for (index, sign) in [(a, -1.0), (b, 1.0)] where index != held {
                    all[index].x += dx / distance * overlap * share * 0.5 * sign
                    all[index].y += dy / distance * overlap * share * 0.5 * sign
                }
            }
        }
    }

    private func contain(_ index: Int) {
        guard !area.isNull else { return }
        // Up to a third of a lamp may leave the text, which looks less like a box of balls.
        let field = area.insetBy(dx: min(all[index].r * 0.7, area.width / 2), dy: min(all[index].r * 0.7, area.height / 2))
        if all[index].x < field.minX { all[index].x = field.minX; all[index].vx = abs(all[index].vx) }
        if all[index].x > field.maxX { all[index].x = field.maxX; all[index].vx = -abs(all[index].vx) }
        if all[index].y < field.minY { all[index].y = field.minY; all[index].vy = abs(all[index].vy) }
        if all[index].y > field.maxY { all[index].y = field.maxY; all[index].vy = -abs(all[index].vy) }
    }
}

// MARK: - Words

enum Story {
    static let headline = "The City Keeps Its Own Moons"
    static let quote = "Nobody decided what colour the night should be. It was added up, one lamp at a time."
    static let paragraphs = [
        "At a quarter past five in winter the lamps on the harbour road come on, not together but in a slow run, as if someone were walking along the quay and touching each one. For a minute they are pink and do no good at all. Then they warm up, the pink turns to amber, and the wet stones below them begin to look like something you could spend.",
        "People who grow up inland are told that night is dark. People who grow up here know that it is orange, with a green edge where the pharmacy stays open and a thin blue seam under every door behind which somebody is not asleep. The dark is still there, of course. It has only moved. It lives between the lamps now, in pieces, and it has learned to be quick.",
        "Light does not really fall on a city. It leaks out of it. It comes through curtains that were bought too short, through the slats of a fish shop at four in the morning, through the glass bricks of a stairwell where the switch has a timer and the timer is always wrong. Add it all together and you can see the town from forty miles out at sea, a low glow with no centre, like bread under a cloth.",
        "The pilots who bring the ships in do not care for the glow. They read the small lights. A red one that blinks twice is a rock. A white one that never blinks is the wall that was built because of the rock. Between them lies a road that nobody can see, eleven metres deep, and every captain who has used it will tell you that it bends to the left, although on the chart it is straight.",
        "Water is the reason that any of this is worth looking at. A dry street takes the light and keeps it. A wet one hands it back, longer than before and with the edges combed out. After rain there are two cities, and the lower one is better. It has no litter and no signs. Its towers tremble when a bus goes by and then put themselves together again, patiently, from the bottom up.",
        "There was a plan once to change every lamp for a better one. The new light was white and even and cost half as much. It showed the colour of cars and the faces of strangers, and it was tried on three streets by the station. For the first time the people there saw how their houses looked at night. By spring they had sent a letter with four hundred names, and the letter asked for the old mistake back.",
        "So the amber stayed, along the water at least. The moon still rises behind the grain silos and does its best, but it has a lot of company. Children point at it and at the lamps with the same finger. From the bridge you can watch them all at once, the ones that drift and the ones that stand, and the dark making room for each of them, and closing again behind it like a sentence that knows where it is going.",
    ]
}
