import AppKit
import Testing

@testable import SwiftDemo

@Test func everyPageIsInTheSidebarOnceAndInOrder() {
    #expect(DemoPage.groups.flatMap(\.pages) == DemoPage.allCases)
}

@Test(arguments: DemoPage.allCases) func symbolExists(page: DemoPage) {
    #expect(NSImage(systemSymbolName: page.symbol, accessibilityDescription: nil) != nil, "\(page.symbol)")
}

@Test func searchFiltersPagesAndDropsEmptyGroups() {
    #expect(DemoPage.groups(matching: " view ").flatMap(\.pages) == [.navigationView, .splitViews, .viewSwitcher, .tabView, .multiLayout])
    #expect(DemoPage.groups(matching: "zzz").isEmpty)
    #expect(DemoPage.groups(matching: "").count == DemoPage.groups.count)
}

@Test func toastsQueueAndUpdateInPlace() {
    let queue = ToastQueue()
    var first = Toast(title: "one")
    queue.show(first)
    queue.show("two")
    first.title = "one, again"
    queue.show(first)
    #expect(queue.toasts.map(\.title) == ["one, again", "two"])
    queue.dismiss(first.id)
    #expect(queue.current?.title == "two")
    queue.show(Toast(title: "now", isUrgent: true))
    #expect(queue.toasts.map(\.title) == ["now", "two"])
    queue.dismissAll()
    #expect(queue.current == nil)
}
