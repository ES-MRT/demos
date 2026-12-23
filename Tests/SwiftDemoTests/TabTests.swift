import Testing

@testable import SwiftDemo

@Test func tabActionsFollowPinsAndPosition() {
    let first = TabActions(pinned: [false, false, false], index: 0)
    #expect(first.close && !first.closeLeft && first.closeRight && first.closeOthers && first.moveToNewWindow)

    let pinned = TabActions(pinned: [true, false], index: 0)
    #expect(!pinned.close && !pinned.closeLeft && pinned.closeRight && !pinned.moveToNewWindow)

    let afterPin = TabActions(pinned: [true, false], index: 1)
    #expect(afterPin.close && !afterPin.closeLeft && !afterPin.closeRight && !afterPin.closeOthers)

    #expect(!TabActions(pinned: [false], index: 0).moveToNewWindow)
}

@Test func tabIconComesBackAndDuplicateIsNotPinned() {
    let tab = TabModel()
    let symbol = tab.symbol
    tab.showsIcon = false
    #expect(tab.symbol == nil)
    tab.showsIcon = true
    #expect(tab.symbol == symbol)
    tab.isPinned = true
    tab.hasIndicator = true
    let copy = TabModel(copying: tab)
    #expect(copy.symbol == symbol && copy.hasIndicator && !copy.isPinned)
}
