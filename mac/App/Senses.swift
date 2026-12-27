import AppKit
import IOKit.ps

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
