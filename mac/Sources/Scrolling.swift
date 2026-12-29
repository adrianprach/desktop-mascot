import Foundation

/// Whether the page or app in front is social media, worked out from a short list. The address goes no further than `isSocial`.
struct Feed {
    var on = false, away: TimeInterval = 0
    private static let sites = ["x.com", "twitter.com", "instagram.com", "facebook.com", "tiktok.com", "reddit.com", "threads.com", "threads.net", "bsky.app", "mastodon.social", "tumblr.com", "pinterest.com", "snapchat.com", "9gag.com"]
    /// Talking to people is not scrolling.
    private static let talks = ["/messages", "/direct", "/chat", "/i/chat", "/messenger"]
    /// Only these parts of a site are for scrolling.
    private static let parts = [("youtube.com", "/shorts"), ("linkedin.com", "/feed")]
    static let apps: Set<String> = ["com.atebits.Tweetie2", "maccatalyst.com.atebits.Tweetie2", "com.burbn.instagram", "com.burbn.barcelona", "com.zhiliaoapp.musically", "com.facebook.Facebook", "com.reddit.Reddit", "xyz.blueskyweb.app"]

    static func isSocial(_ address: String) -> Bool {
        guard let u = URLComponents(string: address), ["http", "https"].contains(u.scheme?.lowercased()), let host = u.host?.lowercased() else { return false }
        func at(_ site: String) -> Bool { host == site || host.hasSuffix("." + site) }
        func under(_ path: String) -> Bool { u.path == path || u.path.hasPrefix(path + "/") }
        return (sites.contains(where: at) && !talks.contains(where: under)) || parts.contains { at($0.0) && under($0.1) }
    }
}

/// Adds up the time spent scrolling. Five minutes of anything else and it starts again.
struct Scroll {
    static let limit: TimeInterval = 20 * 60, pause: TimeInterval = 5 * 60
    private(set) var spent: TimeInterval = 0
    private var last: Date?, seen: Date?
    var enough: Bool { spent >= Scroll.limit }
    mutating func see(_ f: Feed, at now: Date) {
        let gap = last.map { now.timeIntervalSince($0) } ?? 0; last = now
        if let seen, !(0...Scroll.pause).contains(now.timeIntervalSince(seen)) { spent = 0; self.seen = nil }
        guard f.on && f.away < 120 else { return }
        if (0...60).contains(gap) { spent += gap }   // not while the Mac was asleep
        seen = now
    }
    /// She has said it. Another twenty minutes before she says it again.
    mutating func again() { spent = 0 }
}

extension Mascot {
    /// Twenty minutes of scrolling and she turns her back until you stop, or for a minute.
    func mind(_ f: Feed) {
        scroll.see(f, at: now())
        if scolding && !f.on {
            scolding = false
            if mode == .sulk { perform(.idle); cheer(); say(stage.style.nature.scold.thanks) }
        }
        guard scroll.enough, f.on, !hushed, !posing, ![.held, .fall, .leap, .hang, .routine].contains(mode) else { return }
        scroll.again(); scolding = true
        perform(.sulk); say(stage.style.nature.scold.enough)
    }
}
extension Look {
    var scold: (enough: [String], thanks: [String]) {
        switch self {
        case .original: (["...Still scrolling? I'm bored."], ["...Oh. Hi again."])
        case .blazer: (["Twenty minutes. Even I'd be embarrassed."], ["There you are. Took a while."])
        case .buns: (["You've been scrolling forever. Hmph."], ["Good. Snack instead?"])
        case .bob: (["Twenty whole minutes! Look at ME!"], ["You came back! Yay!"])
        case .ponytail: (["Twenty minutes of that. Really?"], ["Better. Now drink some water."])
        case .pip: (["The feed has you! Fight it!"], ["Ha! Freed by my plan."])
        case .mira: (["Twenty minutes, and none of it on me."], ["Of course you came back."])
        case .rei: (["Twenty minutes. I counted."], ["Oh. You're back. Good."])
        case .sora: (["Twenty minutes of that. Shall we stop?"], ["There. Much better."])
        case .zephyr: (["The endless scroll has claimed you!"], ["You broke the curse!"])
        case .kaelen: (["Twenty minutes down that alley, kid."], ["Smart. Most don't get out."])
        case .damian: (["Twenty minutes. Is this on the agenda?"], ["Good. I knew you would."])
        case .bram: (["You've watched that glow a long while."], ["There you are. I saved you some honey."])
        }
    }
}
