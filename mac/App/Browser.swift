import AppKit

/// Asks the browser in front which page it shows, only to tell whether it is social media. The address is forgotten straight away.
/// macOS asks the user before the first question to each browser. Firefox and Zen cannot be asked.
final class SiteReader {
    private static let chrome = ["com.google.Chrome", "com.brave.Browser", "com.microsoft.edgemac", "com.vivaldi.Vivaldi", "company.thebrowser.Browser", "com.operasoftware.Opera", "org.chromium.Chromium"]
    private let queue = DispatchQueue(label: "sites", qos: .utility)
    private var latest = false, busy = false, refused: Set<String> = []

    /// What was seen last time, while the next look is under way.
    func glance() -> Feed {
        let front = NSWorkspace.shared.frontmostApplication?.bundleIdentifier ?? ""
        if Feed.apps.contains(front) { latest = true }
        else if front != "com.apple.Safari" && !SiteReader.chrome.contains(front) || refused.contains(front) { latest = false }
        else if !busy {
            busy = true
            queue.async {
                let allowed = SiteReader.allowed(front), social = allowed && SiteReader.social(front)
                DispatchQueue.main.async { [self] in latest = social; busy = false; if !allowed { refused.insert(front) } }
            }
        }
        return Feed(on: latest, away: CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: CGEventType(rawValue: ~0)!))
    }
    /// Try again with browsers that were refused, after the setting is turned on again.
    func reset() { refused = [] }

    /// Shows macOS's question the first time and waits for the answer.
    private static func allowed(_ app: String) -> Bool {
        let target = NSAppleEventDescriptor(bundleIdentifier: app)
        return AEDeterminePermissionToAutomateTarget(target.aeDesc, AEEventClass(kAECoreSuite), AEEventID(kAEGetData), true) == noErr
    }
    private static func social(_ app: String) -> Bool {
        let window = object("cwin", form: "indx", NSAppleEventDescriptor(int32: 1), in: .null())
        let safari = app == "com.apple.Safari"
        if !safari && get(property("mode", of: window), from: app) == "incognito" { return false }   // private windows are left alone
        return get(property(safari ? "pURL" : "URL ", of: property(safari ? "cTab" : "acTa", of: window)), from: app).map(Feed.isSocial) ?? false
    }
    private static func code(_ s: String) -> OSType { s.utf8.reduce(0) { $0 << 8 | OSType($1) } }
    private static func object(_ kind: String, form: String, _ key: NSAppleEventDescriptor, in parent: NSAppleEventDescriptor) -> NSAppleEventDescriptor {
        let r = NSAppleEventDescriptor.record()
        r.setDescriptor(.init(typeCode: code(kind)), forKeyword: code("want")); r.setDescriptor(.init(enumCode: code(form)), forKeyword: code("form"))
        r.setDescriptor(key, forKeyword: code("seld")); r.setDescriptor(parent, forKeyword: code("from"))
        return r.coerce(toDescriptorType: code("obj "))!
    }
    private static func property(_ name: String, of parent: NSAppleEventDescriptor) -> NSAppleEventDescriptor { object("prop", form: "prop", .init(typeCode: code(name)), in: parent) }
    private static func get(_ what: NSAppleEventDescriptor, from app: String) -> String? {
        let e = NSAppleEventDescriptor(eventClass: AEEventClass(kAECoreSuite), eventID: AEEventID(kAEGetData), targetDescriptor: .init(bundleIdentifier: app), returnID: AEReturnID(kAutoGenerateReturnID), transactionID: AETransactionID(kAnyTransactionID))
        e.setParam(what, forKeyword: keyDirectObject)
        return try? e.sendEvent(options: [.waitForReply, .neverInteract], timeout: 2).paramDescriptor(forKeyword: keyDirectObject)?.stringValue
    }
}
