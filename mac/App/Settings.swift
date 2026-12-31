import SwiftUI

/// Who she is now, for the settings window. The app keeps it up to date.
final class Present: ObservableObject {
    @Published var style: Style
    @Published var presets: [Preset]
    init(_ style: Style, _ presets: [Preset]) { self.style = style; self.presets = presets }
    var name: String { presets.first { $0.style == style }?.name ?? "Your Look" }
}

struct SettingsView: View {
    @ObservedObject var preferences: Preferences
    @ObservedObject var her: Present
    var height: CGFloat = 900   // less on a small screen, where the list scrolls
    let wear: (Style) -> Void, customise: () -> Void, welcome: () -> Void
    @State private var picture: NSImage?
    private var words: Gender { her.style.gender }

    var body: some View {
        HStack(spacing: 0) {
            preview
            VStack(alignment: .leading, spacing: 0) {
                Form {
                    Section(words.Them) {
                        LabeledContent("Character") {
                            HStack {
                                Picker("Character", selection: Binding(get: { her.style }, set: { wear($0) })) {
                                    if !her.presets.contains(where: { $0.style == her.style }) { Text(her.name).tag(her.style); Divider() }
                                    ForEach(her.presets, id: \.name) { Text($0.name).tag($0.style) }
                                }.labelsHidden().fixedSize()
                                Button("Customise…", action: customise)
                            }
                        }
                        Picker("Size", selection: $preferences.height) { ForEach(Preferences.sizes, id: \.height) { Text($0.name).tag($0.height) } }.pickerStyle(.segmented).tint(.wine)
                        Toggle("Speech bubbles", isOn: $preferences.chatty).tint(.wine)
                        Toggle(isOn: $preferences.climbs) {
                            Text("Climb on windows")
                            Text("\(words.They) sits on the top edge of your windows. Uses only where they are, not what’s in them.")
                        }.tint(.wine)
                    }
                    Section("Your Day") {
                        Toggle(isOn: $preferences.notices) {
                            Text("Notice my day")
                            Text("\(words.They) greets you, mentions a low battery and tells you when it’s late. Uses only the time, your battery and how long you’ve been away. Nothing is stored or leaves your Mac.")
                        }.tint(.wine)
                        Toggle(isOn: $preferences.activities) {
                            Text("Join in with what I’m doing")
                            Text("\(words.They) listens to music, watches films and works beside you, and stays out of the way in calls and presentations. Go to close or minimise a window with its button and \(words.they) runs over to press it too. Uses only which app is in front, which apps are playing sound, using the microphone or keeping the screen on, how long you’ve been away, where your pointer is, where you click and where your windows are. \(words.They) can’t see what’s in them. Nothing is stored or leaves your Mac.")
                        }.tint(.wine)
                        Toggle(isOn: $preferences.nudges) {
                            Text("Nudge me off social media")
                            Text("\(words.They) sulks after 20 minutes of scrolling. macOS asks you once for each browser. \(words.They) checks the address of the page in front against a short list, then forgets it. Works in Safari, Chrome, Brave, Edge, Arc, Vivaldi and Opera, but not in Firefox or Zen.")
                        }.tint(.wine)
                    }
                    Section("Timers") {
                        Picker("Focus for", selection: $preferences.focus) { minutes(Preferences.focusChoices, preferences.focus) }
                        Picker("Then take a break for", selection: $preferences.rest) { minutes(Preferences.restChoices, preferences.rest) }
                        Toggle("Play a sound when time is up", isOn: $preferences.chime).tint(.wine)
                    }
                    Section("App") {
                        Toggle(isOn: Binding(get: { preferences.login }, set: { preferences.openAtLogin($0) })) {
                            Text("Open when you log in")
                            if let note = preferences.loginNote { Text(note) }
                        }.tint(.wine)
                        LabeledContent {
                            Button("Choose…", action: chooseDances)
                        } label: {
                            Text("Dances folder")
                            Text(words == .companion ? "\(her.name) has his own dance. These are for the women and men." : preferences.dances == 0 ? "No dances \(words.they) knows were found." : preferences.dances == 1 ? "1 dance \(words.they) knows." : "\(preferences.dances) dances \(words.they) knows.")
                        }
                        Button("Show Welcome Again", action: welcome)
                    }
                }
                .formStyle(.grouped).toggleStyle(.switch)
            }
        }
        .frame(width: 780, height: height).background(Color(nsColor: .windowBackgroundColor))
        .task(id: her.style) {
            if let look = Look.allCases.first(where: { $0.style == her.style }) { picture = Portrait.of(look); return }
            if picture == nil { picture = Portrait.of(her.style.nature) }
            try? await Task.sleep(for: .milliseconds(400))   // wait while colours are being tried on
            if !Task.isCancelled { picture = Portrait.draw(her.style) }
        }
    }
    /// The usual lengths, and hers if it was set to another.
    private func minutes(_ usual: [Int], _ now: Int) -> some View { ForEach(Set(usual + [now]).sorted(), id: \.self) { Text($0 == 1 ? "1 minute" : "\($0) minutes").tag($0) } }

    private var preview: some View {
        let unit = CGFloat(preferences.height) * 1.15, look = her.style.nature, feet = height - 126
        return ZStack(alignment: .topLeading) {
            VStack(spacing: 0) { look.room.wall; look.room.floor.frame(height: 190) }
            if let picture { Figure(image: picture, unit: unit, feet: CGPoint(x: 130, y: feet)) }
            if preferences.chatty { Bubble(line: look.lines.hello[0], foot: CGPoint(x: 130, y: feet - unit * her.style.crown - 14)) }
            VStack(spacing: 2) { Text(her.name).font(.display(28)).lineLimit(1).minimumScaleFactor(0.6); Text(look.temper).font(.system(size: 14)) }
                .foregroundStyle(.white).frame(width: 228).offset(x: 16, y: height - 78)
        }
        .frame(width: 260, height: height).clipped().accessibilityElement(children: .ignore).accessibilityLabel("\(her.name), \(look.temper)")
    }
    private func chooseDances() {
        let p = NSOpenPanel(); p.canChooseDirectories = true; p.canChooseFiles = false; p.directoryURL = Dance.folder
        p.prompt = "Choose"; p.message = "Choose the folder with your MMD motion files."
        if p.runModal() == .OK, let u = p.url { preferences.useDances(in: u) }
    }
}
