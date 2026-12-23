import Foundation
import Testing

@testable import SwiftDemo

@Test func debugInfoIsATitleAndBlocks() {
    let text = DebugInfo.format(title: "App 1", blocks: [("One", [("a", "b"), ("c", "d")]), ("Two", [("e", "f")])])
    #expect(text == "App 1\n\nOne:\n- a: b\n- c: d\n\nTwo:\n- e: f\n")
}

@Test func debugInfoNamesNeitherUserNorHost() {
    let text = DebugInfo.text
    #expect(!text.contains(NSUserName()))
    #expect(!text.contains(ProcessInfo.processInfo.hostName))
}
