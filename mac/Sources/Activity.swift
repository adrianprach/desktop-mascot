import Foundation

/// What an app is for, told from its name in the system. Nothing in this file sees what is inside an app.
enum AppKind: Hashable {
    case music, video, browser, work, slides, call, other
    private static let known: [(AppKind, [String])] = [
        (.slides, ["com.apple.iWork.Keynote", "com.apple.Keynote", "com.microsoft.Powerpoint"]),
        (.call, ["us.zoom", "com.microsoft.teams", "com.microsoft.teams2", "com.apple.FaceTime", "com.apple.avconferenced", "com.cisco.webexmeetingsapp", "Cisco-Systems.Spark", "com.hnc.Discord", "com.tinyspeck.slackmacgap",
                 "net.whatsapp.WhatsApp", "com.skype.skype", "ru.keepcoder.Telegram", "org.whispersystems.signal-desktop"]),
        // These would count as music or video by their category, but people make things with them.
        (.work, ["com.apple.logic10", "com.apple.garageband10", "com.ableton.live", "com.image-line.flstudio", "com.apple.FinalCut", "com.apple.iMovieApp", "com.blackmagic-design", "com.adobe"]),
        (.work, ["com.microsoft.Word", "com.microsoft.Excel", "com.microsoft.onenote.mac", "com.apple.iWork", "com.apple.Pages", "com.apple.Numbers", "com.apple.Preview", "com.apple.Notes", "net.sourceforge.skim-app.skim",
                 "com.apple.dt.Xcode", "com.microsoft.VSCode", "com.jetbrains", "com.sublimetext", "dev.zed.Zed", "com.apple.Terminal", "com.googlecode.iterm2", "com.mitchellh.ghostty", "md.obsidian", "notion.id", "net.ankiweb.dtop"]),
        (.browser, ["com.apple.Safari", "com.apple.WebKit", "com.google.Chrome", "org.chromium.Chromium", "org.mozilla", "com.microsoft.edgemac", "company.thebrowser", "com.brave.Browser", "com.operasoftware", "com.vivaldi.Vivaldi",
                    "com.duckduckgo.macos.browser", "app.zen-browser.zen", "com.kagi.kagimacOS"]),
        (.music, ["com.apple.Music", "com.spotify.client", "com.tidal.desktop", "com.amazon.music", "com.deezer.deezer-desktop"]),
        (.video, ["com.apple.TV", "com.apple.QuickTimePlayerX", "org.videolan.vlc", "com.colliderli.iina", "io.mpv", "com.netflix.Netflix", "tv.plex", "com.firecore.infuse", "com.amazon.aiv.AIVApp"]),
    ]
    private static let categories: [(AppKind, [String])] = [
        (.music, ["music"]), (.video, ["video", "entertainment"]), (.work, ["developer-tools", "education", "productivity", "business", "finance", "graphics-design"]),
    ]
    /// Helpers count as the app they belong to: "com.google.Chrome.helper" is Chrome.
    static func of(_ id: String, category: String? = nil) -> AppKind {
        let id = id.lowercased()
        for (kind, names) in known where names.contains(where: { let n = $0.lowercased(); return id == n || id.hasPrefix(n + ".") }) { return kind }
        guard let c = category?.split(separator: ".").last.map(String.init) else { return .other }
        return categories.first { $0.1.contains(c) }?.0 ?? .other
    }
}

/// One look at the Mac: which kind of app is in front, and which kinds are making sound, using a microphone or keeping the screen awake.
struct Sight { var front = AppKind.other, sounding: Set<AppKind> = [], microphone: Set<AppKind> = [], awake: Set<AppKind> = [], away: TimeInterval = 0 }

/// What you seem to be doing, the most important first.
enum Activity: CaseIterable {
    case presenting, watching, working, music
    func shows(in s: Sight) -> Bool {
        switch self {
        case .presenting: (s.front == .slides && s.awake.contains(.slides)) || !s.microphone.isDisjoint(with: [.call, .browser])
        case .watching: ![.work, .slides].contains(s.front) && [.video, .browser].contains { s.sounding.contains($0) && s.awake.contains($0) }
        case .working: [.work, .slides].contains(s.front) && s.away < 300
        case .music: s.sounding.contains(.music)
        }
    }
    /// Seconds it has to go on before she believes it, and seconds without it before she lets it go.
    var wait: TimeInterval { switch self { case .presenting: 5; case .working: 180; default: 20 } }
    var linger: TimeInterval { self == .working ? 60 : 20 }
}

/// Makes up her mind slowly, so changing apps for a moment does not send her running about.
struct Attention {
    private var began: [Activity: Date] = [:], seen: [Activity: Date] = [:], last: Date?
    private(set) var now: Set<Activity> = []
    var first: Activity? { Activity.allCases.first(where: now.contains) }
    /// Nil forgets everything, as does a gap when the Mac was asleep.
    mutating func see(_ sight: Sight?, at time: Date) {
        guard let sight else { self = Attention(); return }
        if let last, !(0...60).contains(time.timeIntervalSince(last)) { self = Attention() }
        last = time
        for a in Activity.allCases {
            if a.shows(in: sight) { seen[a] = time; if began[a] == nil { began[a] = time } }
            else if let s = seen[a], time.timeIntervalSince(s) >= a.linger { began[a] = nil; seen[a] = nil; now.remove(a) }
            if let b = began[a], time.timeIntervalSince(b) >= a.wait { now.insert(a) }
        }
    }
}

extension Mascot {
    /// What to keep doing for as long as you are at it. Nil when nothing asks for it.
    var task: Habit? {
        if doing == .presenting { return nil }
        if focusing { return studying }
        if doing == .watching { return .popcorn }
        return doing == .working && resting <= 0 ? studying : nil
    }
    /// Nothing said unless you asked for it.
    var hushed: Bool { doing == .presenting }

    /// Look at what you are doing, and join in or stop.
    func attend() {
        attention.see(sight?(), at: now())
        listening = attention.now.contains(.music) && attention.now.isDisjoint(with: [.presenting, .watching])
        let next = attention.first
        guard next != doing, mode != .held, mode != .fall, !posing else { return }
        let hid = hushed; doing = next; studied = 0; resting = 0
        let busy = [.routine, .sulk].contains(mode) && next != .presenting
        guard !busy else { return }
        guard let next else { if mode == .habit && (habit == .popcorn || habit == .listen || (habit.desk && !focusing)) || (hid && mode == .sit) { perform(.idle) }; return }
        if next == .presenting { perform(.idle); return }   // and then off to a corner
        guard !focusing else { return }
        if remarked[next].map({ now().timeIntervalSince($0) > 3600 }) ?? true { remarked[next] = now(); say(stage.style.nature.remarks(on: next)) }
        switch next {
        case .watching: perform(Habit.popcorn)
        case .working: perform(Habit.study)
        default: perform(Habit.listen)
        }
    }
    /// She studies for ten minutes at a time while you work, and then does as she likes for three.
    func pace(_ dt: Float) {
        guard doing == .working, !focusing else { return }
        if resting > 0 { resting -= dt } else if mode == .habit && habit.desk { studied += dt; if studied > 600 { studied = 0; resting = 180; perform(.idle) } }
    }
}

extension Look {
    /// What each of them says on joining you, at most once an hour. While you present she says nothing.
    func remarks(on a: Activity) -> [String] {
        let (music, watching, working): (String, String, String) = switch self {
        case .original: ("...I like this one.", "...Is it a long one?", "...I'll work here too.")
        case .blazer: ("Good taste. Turn it up.", "Movie? Scoot over.", "Work, huh. I'll keep you company.")
        case .buns: ("Mm. Cosy song.", "I brought popcorn. It's mine.", "I'll sit with you. Quietly.")
        case .bob: ("Ooh! I love this one!", "Movie time! Movie time!", "Working? Me too! Me too!")
        case .ponytail: ("Acceptable. Good rhythm.", "One film. Then back to it.", "Good. I'll study as well.")
        case .pip: ("Theme music for my plan!", "Taking notes on the villain.", "I'm working too. On what? Secret.")
        case .mira: ("Hm. You do have taste.", "I already guessed the ending.", "Working? I'll finish first.")
        case .rei: ("Good bass line.", "I know who did it. I'll wait.", "I'll read. You work.")
        case .sora: ("A fine choice.", "Shall I dim the lights?", "I'll keep you company. Quietly.")
        case .zephyr: ("My battle hymn!", "I root for the villain.", "We toil together. In darkness.")
        case .kaelen: ("Now that's a record.", "Seen it. Go on, though.", "Paperwork. I know the feeling.")
        case .damian: ("Leave this one on.", "I cleared two hours. Go on.", "Good. We'll get this done.")
        case .bram: ("My belly knows this one.", "A story! I brought honey.", "You work. I'll read by you.")
        }
        return switch a { case .music: [music]; case .watching: [watching]; case .working: [working]; case .presenting: [] }
    }
}
