import AppKit
import CoreAudio
import IOKit.ps
import IOKit.pwr_mgt

extension Senses {
    /// Read from macOS. None of this needs a permission, is stored or leaves the Mac.
    static func read() -> Senses {
        let any = CGEventType(rawValue: ~0)!   // any key or pointer use: only how long ago, never what
        var s = Senses(now: Date(), away: CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: any), battery: nil, plugged: true)
        guard let info = IOPSCopyPowerSourcesInfo()?.takeRetainedValue(), let list = IOPSCopyPowerSourcesList(info)?.takeRetainedValue() as? [CFTypeRef] else { return s }
        for source in list {
            guard let d = IOPSGetPowerSourceDescription(info, source)?.takeUnretainedValue() as? [String: Any], d[kIOPSTypeKey] as? String == kIOPSInternalBatteryType,
                  let now = d[kIOPSCurrentCapacityKey] as? Int, let full = d[kIOPSMaxCapacityKey] as? Int, full > 0 else { continue }
            s.battery = now * 100 / full; s.plugged = d[kIOPSPowerSourceStateKey] as? String == kIOPSACPowerValue
        }
        return s
    }
}

/// Looks on another thread, because macOS takes about a tenth of a second to say who is making sound, and she would stumble.
final class Lookout {
    private let queue = DispatchQueue(label: "lookout", qos: .utility)
    private var latest = Sight(), busy = false
    /// What was seen last time, while the next look is under way.
    func glance() -> Sight {
        if !busy {
            busy = true; let front = NSWorkspace.shared.frontmostApplication?.bundleIdentifier
            queue.async { let s = Sight.read(front: front); DispatchQueue.main.async { [self] in latest = s; busy = false } }
        }
        return latest
    }
}
extension Sight {
    /// Read from macOS: names of apps only. None of this needs a permission, is stored or leaves the Mac. Only `Lookout` calls it.
    static func read(front: String?) -> Sight {
        var s = Sight(front: front.map(kind) ?? .other, away: CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: CGEventType(rawValue: ~0)!))
        for id in list(AudioObjectID(kAudioObjectSystemObject), kAudioHardwarePropertyProcessObjectList) {
            let sound = number(id, kAudioProcessPropertyIsRunningOutput) > 0, mic = number(id, kAudioProcessPropertyIsRunningInput) > 0
            guard sound || mic, let name = name(id) else { continue }
            if sound { s.sounding.insert(kind(name)) }
            if mic { s.microphone.insert(kind(name)) }
        }
        var held: Unmanaged<CFDictionary>?
        if IOPMCopyAssertionsByProcess(&held) == kIOReturnSuccess, let all = held?.takeRetainedValue() as? [NSNumber: [[String: Any]]] {
            for (pid, wants) in all where wants.contains(where: { [kIOPMAssertPreventUserIdleDisplaySleep, kIOPMAssertionTypeNoDisplaySleep].contains($0[kIOPMAssertionTypeKey] as? String ?? "") }) {
                if let id = owner(pid.int32Value) { s.awake.insert(kind(id)) }
            }
        }
        return s
    }
    private static var kinds: [String: AppKind] = [:]
    private static func kind(_ id: String) -> AppKind {
        if let k = kinds[id] { return k }
        let category = NSWorkspace.shared.urlForApplication(withBundleIdentifier: id).flatMap { Bundle(url: $0)?.object(forInfoDictionaryKey: "LSApplicationCategoryType") as? String }
        let k = AppKind.of(id, category: category); kinds[id] = k; return k
    }
    /// The app a process belongs to. Browsers often do this in a helper that is not an app itself.
    private static func owner(_ pid: pid_t) -> String? {
        if let id = NSRunningApplication(processIdentifier: pid)?.bundleIdentifier { return id }
        var path = [CChar](repeating: 0, count: 4096)
        guard proc_pidpath(pid, &path, 4096) > 0 else { return nil }
        let parts = String(cString: path).components(separatedBy: "/")
        guard let i = parts.firstIndex(where: { $0.hasSuffix(".app") }) ?? parts.lastIndex(where: { $0.hasSuffix(".xpc") }) else { return nil }
        return Bundle(path: parts[...i].joined(separator: "/"))?.bundleIdentifier
    }
    private static func at(_ s: AudioObjectPropertySelector) -> AudioObjectPropertyAddress { .init(mSelector: s, mScope: kAudioObjectPropertyScopeGlobal, mElement: kAudioObjectPropertyElementMain) }
    private static func list(_ id: AudioObjectID, _ s: AudioObjectPropertySelector) -> [AudioObjectID] {
        var a = at(s), size: UInt32 = 0
        guard AudioObjectGetPropertyDataSize(id, &a, 0, nil, &size) == noErr, size > 0 else { return [] }
        var ids = [AudioObjectID](repeating: 0, count: Int(size) / MemoryLayout<AudioObjectID>.size)
        guard AudioObjectGetPropertyData(id, &a, 0, nil, &size, &ids) == noErr else { return [] }
        return Array(ids.prefix(Int(size) / MemoryLayout<AudioObjectID>.size))
    }
    private static func number(_ id: AudioObjectID, _ s: AudioObjectPropertySelector) -> UInt32 {
        var a = at(s), v: UInt32 = 0, size = UInt32(MemoryLayout<UInt32>.size)
        return AudioObjectGetPropertyData(id, &a, 0, nil, &size, &v) == noErr ? v : 0
    }
    private static func name(_ id: AudioObjectID) -> String? {
        var a = at(kAudioProcessPropertyBundleID), v: Unmanaged<CFString>?, size = UInt32(MemoryLayout<Unmanaged<CFString>?>.size)
        guard AudioObjectGetPropertyData(id, &a, 0, nil, &size, &v) == noErr, let s = v?.takeRetainedValue() as String?, !s.isEmpty else { return nil }
        return s
    }
}
