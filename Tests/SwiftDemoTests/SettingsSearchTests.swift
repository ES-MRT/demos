import Testing

@testable import SwiftDemo

struct SettingsSearchTests {
    @Test func searchCoversTitlesSubtitlesAndBothTabs() {
        #expect(SettingsRow.matching(" toast ").map(\.title) == ["Show a Toast"])
        #expect(SettingsRow.matching("finding").map(\.title) == ["Search"])
        #expect(Set(SettingsRow.matching("s").map(\.tab)) == [.layout, .search])
        #expect(SettingsRow.matching("zzz").isEmpty)
        #expect(Set(SettingsRow.all).count == SettingsRow.all.count)
    }

    @Test func licenseSearchFilters() {
        #expect(License.matching("").count == 19)
        #expect(License.matching("AGPL") == [.agpl3, .agpl3Only])
    }
}
