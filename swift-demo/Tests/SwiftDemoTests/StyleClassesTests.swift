import Testing

@testable import SwiftDemo

@Test func volumeSymbolHasFourLevels() {
    #expect(VolumeLevel.symbol(for: 0) == "speaker.slash.fill")
    #expect(VolumeLevel.symbol(for: 1) == "speaker.wave.1.fill")
    #expect(VolumeLevel.symbol(for: 50) == "speaker.wave.2.fill")
    #expect(VolumeLevel.symbol(for: 100) == "speaker.wave.3.fill")
}
