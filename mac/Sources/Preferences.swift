import Combine
import Foundation

/// The user's choices, kept in the app's settings. The menu, the settings window and the welcome window all change them here, so they never disagree.
final class Preferences: ObservableObject {
    static let sizes: [(name: String, height: Double)] = [("Small", 200), ("Medium", 280), ("Large", 380)]
    static let focusChoices = [15, 25, 45, 60], restChoices = [5, 10, 15]
    /// Opening at login belongs to macOS, not to our settings. Tests put their own here.
    struct Login { var isOn: () -> Bool, set: (Bool) throws -> Void, waiting: () -> Bool }

    private let store: UserDefaults, atLogin: Login
    /// Called after every change.
    var changed: () -> Void = {}
    @Published var height: Double { didSet { keep(height, "height") } }
    @Published var chatty: Bool { didSet { keep(chatty, "chatty") } }
    @Published var notices: Bool { didSet { keep(notices, "notices") } }
    @Published var activities: Bool { didSet { keep(activities, "activities") } }   // off until asked for
    @Published var nudges: Bool { didSet { keep(nudges, "nudges") } }   // off until asked for: macOS asks about each browser
    @Published var climbs: Bool { didSet { keep(climbs, "climbs") } }
    @Published var focus: Int { didSet { keep(focus, "focusMinutes") } }
    @Published var rest: Int { didSet { keep(rest, "restMinutes") } }
    @Published var chime: Bool { didSet { keep(chime, "chime") } }
    @Published private(set) var login = false
    /// What to tell the user when macOS does not simply agree.
    @Published private(set) var loginNote: String?
    @Published private(set) var dances = 0

    init(_ store: UserDefaults, login atLogin: Login) {
        self.store = store; self.atLogin = atLogin
        store.register(defaults: ["height": 280.0, "chatty": true, "notices": true, "activities": false, "nudges": false, "climbs": true, "focusMinutes": 25, "restMinutes": 5, "chime": true])
        height = store.double(forKey: "height"); chatty = store.bool(forKey: "chatty"); notices = store.bool(forKey: "notices"); activities = store.bool(forKey: "activities")
        nudges = store.bool(forKey: "nudges"); climbs = store.bool(forKey: "climbs")
        focus = max(1, store.integer(forKey: "focusMinutes")); rest = max(1, store.integer(forKey: "restMinutes")); chime = store.bool(forKey: "chime")
        refresh()
    }
    private func keep(_ value: Any, _ key: String) { store.set(value, forKey: key); changed() }

    /// Things that can change behind the app's back.
    func refresh() {
        login = atLogin.isOn(); dances = Dance.here.count
        loginNote = atLogin.waiting() ? "Allow openwaifu in System Settings > General > Login Items." : nil
    }
    func openAtLogin(_ on: Bool) {
        do { try atLogin.set(on); refresh() } catch { refresh(); loginNote = "macOS did not allow that. \(error.localizedDescription)" }
    }
    func useDances(in folder: URL) { store.set(folder.path, forKey: "motions"); refresh() }

    /// Someone who already chose a character before this window existed is not new.
    var isNew: Bool { !store.bool(forKey: "welcomed") && store.data(forKey: "style") == nil && store.string(forKey: "look") == nil }
    func welcomed() { store.set(true, forKey: "welcomed") }
}
