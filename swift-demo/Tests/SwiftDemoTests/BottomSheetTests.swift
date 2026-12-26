import Testing

@testable import SwiftDemo

struct BottomSheetTests {
    let motion = SheetMotion(available: 560)

    @Test func dragFollowsThePointerWithinLimits() {
        #expect(motion.height(isOpen: false, drag: -100) == 146)
        #expect(motion.height(isOpen: false, drag: 100) == SheetMotion.bar)
        #expect(motion.height(isOpen: true, drag: -100) == 500)
        #expect(SheetMotion(available: 0).progress(SheetMotion.bar) == 0)
    }

    @Test func releaseSettlesOnTheNearerEnd() {
        #expect(!motion.opens(isOpen: false, drag: -50))
        #expect(motion.opens(isOpen: false, drag: -400))
        #expect(motion.opens(isOpen: true, drag: 50))
        #expect(!motion.opens(isOpen: true, drag: 400))
    }
}
