import SwiftUI

/// The first window: choose who comes, then what they can do.
struct WelcomeView: View {
    @ObservedObject var preferences: Preferences
    /// Bring this one to the desktop.
    let bring: (Look) -> Void, done: () -> Void
    @State private var who: Look
    @State private var arrived: Bool
    @FocusState private var ready: Bool   // the main button has the keyboard first
    @Environment(\.accessibilityReduceMotion) private var still

    init(preferences: Preferences, who: Look, arrived: Bool = false, bring: @escaping (Look) -> Void, done: @escaping () -> Void) {
        self.preferences = preferences; self.bring = bring; self.done = done
        _who = State(initialValue: who); _arrived = State(initialValue: arrived)
    }
    private let unit: CGFloat = 312
    private var cast: [Look] { Look.allCases.filter { $0.gender == who.gender } }
    /// Fewer characters stand a little further apart.
    private var slot: CGFloat { cast.count > 5 ? 118 : 170 }
    private var left: CGFloat { (920 - slot * CGFloat(cast.count)) / 2 }
    private var words: Gender { who.gender }

    var body: some View {
        ZStack(alignment: .topLeading) {
            VStack(spacing: 0) { who.room.wall.frame(height: 462); who.room.floor }
            if arrived { here } else { choosing }
        }
        .frame(width: 920, height: 660)
        .foregroundStyle(Color.ink).tint(.wine).environment(\.colorScheme, .light)
        .defaultFocus($ready, true)
        .animation(still ? nil : .easeOut(duration: 0.25), value: who)
    }

    // MARK: Who

    private func middle(_ i: Int) -> CGFloat { left + slot * (CGFloat(i) + 0.5) }
    private var choosing: some View {
        let at = cast.firstIndex(of: who)!
        let near = cast[max(0, at - 1)...min(cast.count - 1, at + 1)].map(\.style.crown).max()!   // clear of taller neighbours
        return ZStack(alignment: .topLeading) {
            Text("Who should keep you company?").font(.display(46)).accessibilityAddTraits(.isHeader).frame(width: 920).offset(y: 24)
            Picker("Type", selection: Binding(get: { who.gender }, set: { g in if g != who.gender { who = Look.allCases.first { $0.gender == g }! } })) {
                ForEach(Gender.allCases, id: \.self) { Text($0.label).tag($0) }
            }
            .pickerStyle(.segmented).labelsHidden().controlSize(.large).frame(width: 330).frame(width: 920).offset(y: 88).zIndex(4)
            ForEach(Array(cast.enumerated()), id: \.element) { i, look in
                let on = look == who
                Figure(image: Portrait.of(look, waving: on), unit: unit, feet: CGPoint(x: middle(i), y: on ? 504 : 488)).zIndex(on ? 1 : 0).transaction { $0.animation = nil }
            }
            Bubble(line: who.lines.hello[0], foot: CGPoint(x: min(797, max(123, middle(at))), y: 504 - unit * near - 30)).zIndex(2).transaction { $0.animation = nil }
            HStack(spacing: 0) {
                ForEach(cast, id: \.self) { look in
                    Button { who = look } label: {
                        Text(look.label).font(.system(size: 15, weight: look == who ? .bold : .medium)).foregroundStyle(.white)
                            .padding(.bottom, 4).overlay(alignment: .bottom) { if look == who { Rectangle().fill(.white).frame(height: 2) } }
                            .frame(width: slot, height: 390, alignment: .bottom).contentShape(Rectangle())
                    }
                    .buttonStyle(.plain).accessibilityLabel("\(look.label), \(look.temper)").accessibilityAddTraits(look == who ? .isSelected : [])
                }
            }
            .offset(x: left, y: 150).zIndex(3)
            HStack {
                Text("You can switch characters or change outfits whenever you like.").font(.system(size: 14)).foregroundStyle(.white)
                Spacer()
                Button("Bring \(words.Them) Over") { bring(who); arrived = true }.buttonStyle(PaperButton()).keyboardShortcut(.defaultAction).focused($ready)
            }
            .padding(.horizontal, 48).frame(width: 920).offset(y: 584).zIndex(3)
        }
    }

    // MARK: What she can do

    private func tip(_ title: String, _ words: String) -> some View {
        VStack(alignment: .leading, spacing: 3) { Text(title).font(.system(size: 17, weight: .bold)); Text(words).font(.system(size: 15)) }.accessibilityElement(children: .combine)
    }
    private var here: some View {
        ZStack(alignment: .topLeading) {
            Figure(image: Portrait.of(who, waving: true), unit: 461, feet: CGPoint(x: 236, y: 565))
            VStack(alignment: .leading, spacing: 18) {
                Text("\(words.They)’s on your desktop").font(.display(46)).accessibilityAddTraits(.isHeader).padding(.bottom, 4)
                tip("Stroke \(words.their) head", "Move the pointer over \(words.their) \(words == .companion ? "moss" : "hair"). Click to poke \(words.them) instead.")
                tip("Pick \(words.them) up", "Drag \(words.them) anywhere on the screen and let go.")
                tip("Right-click \(words.them) for the rest", "\(words == .companion ? "Colours, moves" : "Outfits, dances"), timers and settings. It’s in the menu bar too.")
            }
            .frame(width: 472, alignment: .leading).offset(x: 400, y: 58)
            VStack(spacing: 12) {
                Toggle(isOn: $preferences.notices) {
                    VStack(alignment: .leading, spacing: 2) {
                        Text("Let \(words.them) notice your day").font(.system(size: 15, weight: .semibold))
                        Text("\(words.They) uses the time, your battery and how long you’ve been away. Nothing is stored or leaves your Mac.").font(.system(size: 13)).foregroundStyle(Color.ink.opacity(0.75)).fixedSize(horizontal: false, vertical: true)
                    }.frame(maxWidth: .infinity, alignment: .leading)
                }
                Divider()
                Toggle(isOn: Binding(get: { preferences.login }, set: { preferences.openAtLogin($0) })) {
                    VStack(alignment: .leading, spacing: 2) {
                        Text("Open when you log in").font(.system(size: 15, weight: .semibold))
                        if let note = preferences.loginNote { Text(note).font(.system(size: 13)).foregroundStyle(Color.ink.opacity(0.75)).lineLimit(2) }
                    }.frame(maxWidth: .infinity, alignment: .leading)
                }
            }
            .toggleStyle(.switch).padding(.horizontal, 20).padding(.vertical, 16)
            .background(RoundedRectangle(cornerRadius: 14).fill(Color.paper)).frame(width: 472).offset(x: 400, y: 368)
            HStack {
                Button { arrived = false } label: { Text("Choose Someone Else").font(.system(size: 15, weight: .semibold)).underline().foregroundStyle(.white).frame(height: 44).contentShape(Rectangle()) }.buttonStyle(.plain)
                Spacer()
                Button("Done", action: done).buttonStyle(PaperButton()).keyboardShortcut(.defaultAction)
            }
            .frame(width: 472).offset(x: 400, y: 584)
        }
    }
}

private struct PaperButton: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label.font(.system(size: 16, weight: .semibold)).foregroundStyle(Color.ink).padding(.horizontal, 26).frame(height: 44)
            .background(RoundedRectangle(cornerRadius: 10).fill(Color.paper.opacity(configuration.isPressed ? 0.8 : 1)))
    }
}
