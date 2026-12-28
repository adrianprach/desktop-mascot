import SwiftUI

/// What the customise window shows and changes. Every pick goes straight onto her.
final class Fitting: ObservableObject {
    let closet: Closet
    private let apply: (Style) -> Void
    @Published var style: Style { didSet { if style != oldValue { apply(style) } } }
    @Published var presets: [Preset]
    @Published var name = ""
    init(_ closet: Closet, style: Style, apply: @escaping (Style) -> Void) { self.closet = closet; self.apply = apply; self.style = style; presets = closet.all }
    func isStarter(_ p: Preset) -> Bool { Closet.starters.contains(p) }
    var trimmed: String { name.trimmingCharacters(in: .whitespacesAndNewlines) }
    private func named(_ list: [Preset]) -> Bool { list.contains { $0.name.caseInsensitiveCompare(trimmed) == .orderedSame } }
    var taken: Bool { named(Closet.starters) }
    var replaces: Bool { named(closet.saved) }
    func save() { if closet.save(trimmed, style) { presets = closet.all; name = "" } }
    func remove(_ p: Preset) { closet.remove(p.name); presets = closet.all }
}

struct CustomiseView: View {
    @ObservedObject var fitting: Fitting
    @State private var doomed: Preset?

    private func colour(_ c: V3) -> Color { Color(.sRGB, red: Double(c.x), green: Double(c.y), blue: Double(c.z)) }
    private func choice<T: Choice>(_ title: String, _ key: WritableKeyPath<Style, T>, from list: [T] = T.allCases, label: @escaping (T) -> String = { $0.label }) -> some View {
        Picker(title, selection: Binding(get: { fitting.style[keyPath: key] }, set: { fitting.style[keyPath: key] = $0 })) {
            ForEach(list, id: \.self) { Text(label($0)).tag($0) }
        }
    }
    private func swatches<T: Swatch>(_ title: String, _ key: WritableKeyPath<Style, T>, from list: [T] = T.allCases, dot: @escaping (T) -> V3 = { $0.dot }) -> some View {
        LabeledContent(title) {
            VStack(alignment: .trailing, spacing: 4) {
                ForEach(Array(stride(from: 0, to: list.count, by: 10)), id: \.self) { start in
                    HStack(spacing: 5) { ForEach(list[start..<min(start + 10, list.count)], id: \.self) { dotButton(title, key, $0, dot($0)) } }
                }
            }
        }
    }
    private func dotButton<T: Swatch>(_ title: String, _ key: WritableKeyPath<Style, T>, _ c: T, _ shown: V3) -> some View {
        let on = fitting.style[keyPath: key] == c
        return Button { fitting.style[keyPath: key] = c } label: {
            Circle().fill(colour(shown)).frame(width: 17, height: 17)
                .overlay(Circle().strokeBorder(.primary.opacity(0.25), lineWidth: 0.5))
                .padding(2.5).overlay(Circle().strokeBorder(on ? Color.accentColor : .clear, lineWidth: 2))
        }
        .buttonStyle(.plain).help(c.label).accessibilityLabel("\(title): \(c.label)").accessibilityAddTraits(on ? .isSelected : [])
    }
    private func toggle(_ title: String, _ key: WritableKeyPath<Style, Bool>) -> some View {
        Toggle(title, isOn: Binding(get: { fitting.style[keyPath: key] }, set: { fitting.style[keyPath: key] = $0 }))
    }

    /// Another type means another body, so it starts from someone of that type. Women and men keep their clothes.
    private var type: some View {
        Picker("Type", selection: Binding(get: { fitting.style.gender }, set: { g in
            guard g != fitting.style.gender else { return }
            if g == .companion || fitting.style.gender == .companion { fitting.style = Look.allCases.first { $0.gender == g }!.style } else { fitting.style.gender = g }
        })) { ForEach(Gender.allCases, id: \.self) { Text($0.label).tag($0) } }
    }
    @ViewBuilder private var creature: some View {
        Section("Fur and Moss") {
            swatches("Fur", \.topColour) { [dots = fitting.style.nature.style.dots] in $0.tone ?? dots[0] }
            swatches("Moss", \.skirtColour) { [dots = fitting.style.nature.style.dots] in $0.tone ?? dots[1] }
        }
        Section("Accessories") {
            toggle("Scarf", \.scarf)
            if fitting.style.scarf { swatches("Scarf colour", \.extraColour, from: ClothColour.allCases.filter { $0 != .original }) }
        }
    }
    @ViewBuilder private var person: some View {
        Section("Hair") { choice("Cut", \.hair); choice("Fringe", \.fringe); choice("Tied", \.tied); toggle("Double cowlick", \.tufts); swatches("Colour", \.hairColour) }
        Section("Face") {
            choice("Eyes", \.eyes); swatches("Eye colour", \.eyeColour)
            choice("Brows", \.brows); choice("Mouth", \.mouth); toggle("Plaster and scrapes", \.plaster)
        }
        Section("Top") {
            choice("Style", \.top)
            if fitting.style.top == .pinafore { Text("The dress takes the skirt’s colour and pattern. Top colour is the shirt under it.").font(.caption).foregroundStyle(.secondary) }
            swatches("Colour", \.topColour) { [own = fitting.style.top.cloth] in $0.tone ?? own }
            choice("Pattern", \.topPattern)
        }
        Section("Skirt and Trousers") {
            choice("Style", \.bottom)
            swatches("Colour", \.skirtColour, from: ClothColour.allCases.filter { $0 != .original })
            choice("Pattern", \.bottomPattern)
            if fitting.style.bottom == .skirt { toggle("Worn hem", \.wornHem) }
        }
        Section("Legs and Shoes") {
            if fitting.style.bottom != .trousers {
                choice("Legs", \.legs); swatches(fitting.style.legs == .tights ? "Tights colour" : "Sock colour", \.legColour)
                if fitting.style.legs != .tights && fitting.style.bottom == .skirt { toggle("Knee bandage", \.bandage) }
            }
            choice("Shoes", \.shoes); swatches("Shoe colour", \.shoeColour)
        }
        Section("Accessories") {
            choice("Headwear", \.headwear); toggle("Glasses", \.glasses)
            if fitting.style.glasses { toggle("Dark lenses", \.shades) }
            toggle("Gloves", \.gloves); toggle("Scarf", \.scarf)
            if fitting.style.top.longTop { toggle("Apron", \.apron) }
            swatches("Accessory colour", \.extraColour, from: ClothColour.allCases.filter { $0 != .original })
        }
        Section("Character") { choice("Personality", \.nature, from: Look.people, label: { $0.temper }) }
    }

    var body: some View {
        HStack(spacing: 0) {
            VStack(alignment: .leading, spacing: 0) {
                Text("Presets").font(.headline).padding([.horizontal, .top], 14).padding(.bottom, 6)
                ScrollView {
                    VStack(spacing: 2) { ForEach(fitting.presets, id: \.name) { row($0) } }.padding(.horizontal, 8)
                }
                Button { fitting.style = .surprise(fitting.style.gender) } label: { Label("Surprise Me", systemImage: "dice").frame(maxWidth: .infinity) }.padding(14)
            }
            .frame(width: 196).background(.quaternary.opacity(0.4))
            Divider()
            VStack(spacing: 0) {
                Form {
                    Section("Body") { type.pickerStyle(.segmented); choice("Height", \.height) }
                    if fitting.style.gender == .companion { creature } else { person }
                }
                .formStyle(.grouped)
                Divider()
                HStack {
                    TextField("Name this look", text: $fitting.name).textFieldStyle(.roundedBorder).onSubmit { fitting.save() }
                    Button(fitting.replaces ? "Replace Preset" : "Save Preset") { fitting.save() }.disabled(fitting.trimmed.isEmpty || fitting.taken)
                }
                .padding(.horizontal, 16).padding(.top, 12)
                Text(fitting.taken ? "That name belongs to a starting preset. Pick another." : " ").font(.caption).foregroundStyle(.secondary).padding(.bottom, 8)
            }
        }
        .frame(width: 640, height: 640).background(Color(nsColor: .windowBackgroundColor))
        .confirmationDialog("Delete “\(doomed?.name ?? "")”?", isPresented: Binding(get: { doomed != nil }, set: { if !$0 { doomed = nil } })) {
            Button("Delete", role: .destructive) { if let d = doomed { fitting.remove(d) }; doomed = nil }
        } message: { Text("This can’t be undone.") }
    }
    private func row(_ p: Preset) -> some View {
        let on = fitting.style == p.style
        return HStack(spacing: 6) {
            Button { fitting.style = p.style } label: {
                HStack(spacing: 6) {
                    HStack(spacing: -4) {
                        ForEach(Array(p.style.dots.enumerated()), id: \.offset) { Circle().fill(colour($1)).frame(width: 13, height: 13).overlay(Circle().strokeBorder(.background, lineWidth: 1)) }
                    }
                    Text(p.name).lineLimit(1); Spacer(minLength: 0)
                }.contentShape(Rectangle())
            }
            .buttonStyle(.plain).accessibilityAddTraits(on ? .isSelected : [])
            if !fitting.isStarter(p) { Button { doomed = p } label: { Image(systemName: "trash").foregroundStyle(.secondary) }.buttonStyle(.plain).help("Delete").accessibilityLabel("Delete \(p.name)") }
        }
        .padding(.horizontal, 8).padding(.vertical, 6)
        .background(RoundedRectangle(cornerRadius: 6).fill(on ? Color.accentColor.opacity(0.22) : .clear))
    }
}
