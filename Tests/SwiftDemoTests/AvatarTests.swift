import Testing

@testable import SwiftDemo

@Test func initialsUseFirstAndLastWord() {
    #expect(AvatarView.initials(of: "ada maria berg") == "AB")
    #expect(AvatarView.initials(of: " Ada ") == "A")
    #expect(AvatarView.initials(of: "  ").isEmpty)
}

@Test func colorStaysTheSameBetweenLaunches() {
    // 5381 * 33 ^ 65 = 177636, and 177636 % 12 = 0
    #expect(AvatarView.colorIndex(for: "A") == 0)
}
