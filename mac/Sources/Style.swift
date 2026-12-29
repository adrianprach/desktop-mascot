import Foundation

/// A choice in the customise window.
protocol Choice: CaseIterable, Hashable, Codable, RawRepresentable where RawValue == String, AllCases == [Self] { var label: String { get } }
extension Choice { var label: String { rawValue.prefix(1).uppercased() + rawValue.dropFirst() } }
/// A choice shown as a coloured dot.
protocol Swatch: Choice { var dot: V3 { get } }

enum HairColour: String, Swatch {
    case ash, red, lilac, rose, sand, black, brown, honey, pink, blue, mint, silver, apricot, gold, white
    /// Middle, shade and light.
    var tones: (V3, V3, V3) {
        switch self {
        case .ash: (rgb(96, 92, 85), rgb(66, 62, 59), rgb(142, 138, 131))
        case .red: (rgb(130, 70, 77), rgb(90, 46, 55), rgb(188, 128, 128))
        case .lilac: (rgb(140, 122, 146), rgb(98, 84, 106), rgb(184, 166, 196))
        case .rose: (rgb(160, 134, 136), rgb(116, 94, 98), rgb(206, 184, 182))
        case .sand: (rgb(196, 184, 156), rgb(142, 130, 108), rgb(228, 220, 198))
        case .black: (rgb(58, 56, 64), rgb(38, 36, 44), rgb(112, 110, 126))
        case .brown: (rgb(112, 84, 68), rgb(76, 55, 46), rgb(166, 134, 112))
        case .honey: (rgb(200, 162, 104), rgb(146, 110, 70), rgb(236, 208, 156))
        case .pink: (rgb(206, 142, 158), rgb(152, 96, 114), rgb(240, 194, 204))
        case .blue: (rgb(92, 116, 152), rgb(62, 78, 110), rgb(150, 176, 208))
        case .mint: (rgb(122, 166, 156), rgb(82, 118, 114), rgb(178, 214, 204))
        case .apricot: (rgb(204, 128, 92), rgb(148, 82, 62), rgb(240, 180, 142))
        case .gold: (rgb(222, 188, 104), rgb(172, 130, 70), rgb(250, 228, 160))
        case .white: (rgb(206, 214, 226), rgb(146, 158, 182), rgb(242, 245, 250))
        case .silver: (rgb(190, 190, 198), rgb(136, 136, 150), rgb(228, 228, 234))
        }
    }
    var dot: V3 { tones.0 }
}
enum EyeShape: String, Choice {
    case calm, sleepy, bright, sharp, gentle, sly, narrow, dots
    /// How far the lids hang, how much higher the outer corner sits, how much taller the eye is, the size of the iris, and how tired she looks underneath.
    var form: (droop: CGFloat, tilt: CGFloat, tall: CGFloat, iris: CGFloat, tired: CGFloat) {
        switch self {
        case .calm: (0, 0, 0, 1, 1)
        case .sleepy: (0.26, 0, 0, 1, 1)
        case .bright: (0, 0.0010, 0.0062, 1.18, 0.15)
        case .sharp: (0.14, 0.0090, 0.0006, 0.90, 0.45)
        case .sly: (0.36, 0.0040, 0.0010, 1.02, 0.15)
        case .narrow: (0.34, 0.0075, 0, 0.84, 0.60)
        case .dots: (0, 0, 0, 1, 0)
        case .gentle: (0.06, -0.0062, 0.0022, 1.08, 0.30)
        }
    }
}
enum EyeColour: String, Swatch {
    case slate, stone, plum, dusk, moss, blue, green, amber, violet, red
    /// From the bottom of the iris up, then its rim.
    var tones: ([SIMD3<Double>], SIMD3<Double>) {
        func shades(_ c: SIMD3<Double>) -> ([SIMD3<Double>], SIMD3<Double>) { ([c, c * 0.76, c * 0.52], c * 0.24 + 18) }
        switch self {
        case .slate: return ([[112, 120, 137], [88, 95, 111], [64, 67, 80]], [44, 42, 52])
        case .stone: return ([[134, 130, 120], [104, 100, 93], [72, 68, 66]], [48, 42, 44])
        case .plum: return ([[126, 116, 130], [97, 88, 100], [66, 60, 72]], [46, 40, 50])
        case .dusk: return ([[134, 128, 128], [104, 98, 100], [72, 66, 70]], [48, 42, 46])
        case .moss: return ([[128, 132, 118], [98, 102, 91], [66, 68, 64]], [44, 44, 42])
        case .blue: return shades([92, 144, 196])
        case .green: return shades([98, 160, 122])
        case .amber: return shades([200, 146, 78])
        case .violet: return shades([148, 118, 192])
        case .red: return shades([190, 86, 88])
        }
    }
    var dot: V3 { V3(SIMD3<Float>(tones.0[0])) / 255 }
}
enum Brows: String, Choice {
    case level, soft, raised, stern, furrowed
    var lift: CGFloat { switch self { case .level: 0; case .soft: 0.0012; case .raised: 0.0025; case .stern, .furrowed: -0.0016 } }
}
enum Mouth: String, Choice { case flat, small, smile, cat, smirk, grin, frown }
enum ClothColour: String, Swatch {
    case original, charcoal, black, navy, blue, sky, green, olive, mustard, camel, brown, wine, red, pink, lilac, grey, cream, white
    var label: String { self == .original ? "As designed" : rawValue.capitalized }
    var tone: V3? {
        switch self {
        case .original: nil
        case .charcoal: rgb(55, 57, 63)
        case .navy: rgb(50, 60, 88)
        case .grey: rgb(124, 124, 130)
        case .cream: rgb(204, 194, 176)
        case .brown: rgb(112, 86, 70)
        case .wine: rgb(112, 52, 62)
        case .green: rgb(66, 92, 78)
        case .lilac: rgb(150, 136, 166)
        case .black: rgb(42, 40, 46)
        case .blue: rgb(82, 112, 150)
        case .sky: rgb(142, 182, 196)
        case .olive: rgb(98, 104, 74)
        case .mustard: rgb(212, 166, 62)
        case .camel: rgb(170, 128, 88)
        case .red: rgb(150, 52, 54)
        case .pink: rgb(206, 162, 170)
        case .white: rgb(224, 220, 212)
        }
    }
    var dot: V3 { tone ?? rgb(55, 57, 63) }
}
enum Legwear: String, Choice { case tights, loose, short
    var label: String { switch self { case .tights: "Tights"; case .loose: "Loose Socks"; case .short: "Short Socks" } }
}
enum LegColour: String, Swatch {
    case umber, charcoal, black, navy, wine, grey, cream, white
    var dot: V3 {
        switch self {
        case .umber: rgb(70, 61, 58)
        case .charcoal: rgb(60, 62, 65)
        case .black: rgb(46, 44, 48)
        case .navy: rgb(50, 58, 82)
        case .wine: rgb(104, 54, 62)
        case .grey: rgb(150, 144, 137)
        case .cream: rgb(190, 184, 176)
        case .white: rgb(222, 218, 212)
        }
    }
}
enum Shoes: String, Choice { case loafers, canvas, boots, laced, strapped, oxfords
    var label: String { switch self { case .canvas: "Canvas Shoes"; case .laced: "Laced Boots"; case .strapped: "Strapped Boots"; default: rawValue.capitalized } }
}
enum ShoeColour: String, Swatch {
    case espresso, brown, tan, plum, black, navy, red, white
    var dot: V3 {
        switch self {
        case .espresso: rgb(62, 55, 51)
        case .brown: rgb(72, 59, 54)
        case .tan: rgb(86, 70, 61)
        case .plum: rgb(98, 88, 87)
        case .black: rgb(42, 40, 44)
        case .navy: rgb(54, 64, 92)
        case .red: rgb(134, 54, 60)
        case .white: rgb(206, 202, 196)
        }
    }
}
enum Height: String, Choice { case short, medium, tall
    var scale: Float { switch self { case .short: 0.95; case .medium: 1; case .tall: 1.05 } }
}

/// The three types of character, and the words for them. Women and men share one skeleton, so every move works for either. Companions are creatures with bodies of their own.
enum Gender: String, Choice { case female, male, companion
    var they: String { self == .female ? "she" : "he" }
    var them: String { self == .female ? "her" : "him" }
    var their: String { self == .female ? "her" : "his" }
    var They: String { they.capitalized }
    var Them: String { them.capitalized }
    var Their: String { their.capitalized }
}

/// Everything that makes one mascot look and act the way she does. Any part goes with any other.
struct Style: Hashable, Codable {
    var hair: Hair, fringe = Fringe.original, tied = Tied.original, tufts = false, hairColour: HairColour
    var eyes: EyeShape, eyeColour: EyeColour, brows: Brows, mouth: Mouth, plaster = false
    var top: Top, topColour = ClothColour.original, topPattern = Pattern.plain
    var bottom = Bottom.skirt, skirtColour = ClothColour.charcoal, bottomPattern = Pattern.plain, wornHem = false
    var legs: Legwear, legColour: LegColour, bandage = false
    var shoes: Shoes, shoeColour: ShoeColour
    var headwear = Headwear.none, glasses = false, shades = false, gloves = false, scarf = false, apron = false, extraColour = ClothColour.wine
    var gender = Gender.female, height = Height.medium
    /// Whose words, stance and walk she has.
    var nature: Look

    /// The parts that need her built again. A new face, height or nature does not.
    var build: Style {
        // A companion has only its fur, moss and scarf.
        if gender == .companion { var s = nature.style; s.topColour = topColour; s.skirtColour = skirtColour; s.scarf = scarf; if scarf { s.extraColour = extraColour }; return s }
        var s = self; s.eyes = .calm; s.eyeColour = .slate; s.brows = .level; s.mouth = .flat; s.height = .medium; s.nature = .original; s.plaster = plaster && legs != .tights; return s
    }
    /// Three colours that tell it apart in a list.
    var dots: [V3] { gender == .companion ? [topColour.tone ?? rgb(150, 104, 72), skirtColour.tone ?? rgb(124, 146, 78), scarf ? extraColour.dot : rgb(192, 82, 66)] : [hairColour.dot, topColour.tone ?? top.cloth, eyeColour.dot] }

    /// Anything at all, but still a woman, a man or a companion as before.
    static func surprise(_ gender: Gender = .female) -> Style {
        func any<T: Choice>(_: T.Type) -> T { T.allCases.randomElement()! }
        if gender == .companion {
            var s = Look.allCases.filter { $0.gender == .companion }.randomElement()!.style
            s.topColour = any(ClothColour.self); s.skirtColour = any(ClothColour.self); s.scarf = Bool.random(); s.extraColour = any(ClothColour.self); s.height = any(Height.self); return s
        }
        func who() -> Look { Look.allCases.filter { $0.gender == gender }.randomElement()! }
        return Style(hair: any(Hair.self), fringe: Bool.random() ? any(Fringe.self) : .original, tied: Bool.random() ? any(Tied.self) : .original, tufts: Bool.random(), hairColour: any(HairColour.self), eyes: any(EyeShape.self), eyeColour: any(EyeColour.self), brows: any(Brows.self), mouth: any(Mouth.self), plaster: .random(in: 0..<5) == 0,
                     top: any(Top.self), topColour: any(ClothColour.self), topPattern: Int.random(in: 0..<3) == 0 ? any(Pattern.self) : .plain, bottom: gender == .male ? [.trousers, .trousers, .shorts].randomElement()! : any(Bottom.self), skirtColour: any(ClothColour.self), bottomPattern: Int.random(in: 0..<4) == 0 ? any(Pattern.self) : .plain, wornHem: .random(in: 0..<5) == 0, legs: any(Legwear.self), legColour: any(LegColour.self), bandage: .random(in: 0..<5) == 0,
                     shoes: any(Shoes.self), shoeColour: any(ShoeColour.self), headwear: Bool.random() ? any(Headwear.self) : .none, glasses: .random(in: 0..<4) == 0, shades: .random(in: 0..<4) == 0, gloves: .random(in: 0..<5) == 0, scarf: .random(in: 0..<5) == 0, apron: .random(in: 0..<8) == 0, extraColour: any(ClothColour.self), gender: gender, height: any(Height.self), nature: who())
    }
}

extension Look {
    /// The starting characters as they come.
    var style: Style {
        switch self {
        // The look the user settled on in the customise window. `Style.sailor` is how she was drawn.
        case .original: Style(hair: Hair(rawValue: rawValue)!, tufts: true, hairColour: .ash, eyes: .calm, eyeColour: .slate, brows: .level, mouth: .flat, top: .pinafore, topColour: .white, legs: .tights, legColour: .umber, shoes: .canvas, shoeColour: .espresso, height: .short, nature: self)
        case .blazer: Style(hair: Hair(rawValue: rawValue)!, hairColour: .red, eyes: .sleepy, eyeColour: .stone, brows: .raised, mouth: .smirk, top: .blazer, legs: .tights, legColour: .umber, shoes: .loafers, shoeColour: .brown, nature: self)
        case .buns: Style(hair: Hair(rawValue: rawValue)!, hairColour: .lilac, eyes: .calm, eyeColour: .plum, brows: .soft, mouth: .small, top: .cardigan, legs: .loose, legColour: .grey, bandage: true, shoes: .canvas, shoeColour: .plum, height: .short, nature: self)
        case .bob: Style(hair: Hair(rawValue: rawValue)!, hairColour: .rose, eyes: .sleepy, eyeColour: .dusk, brows: .raised, mouth: .grin, plaster: true, top: .scarf, wornHem: true, legs: .short, legColour: .charcoal, shoes: .loafers, shoeColour: .tan, height: .short, nature: self)
        case .ponytail: Style(hair: Hair(rawValue: rawValue)!, hairColour: .sand, eyes: .sleepy, eyeColour: .moss, brows: .stern, mouth: .frown, top: .vest, legs: .loose, legColour: .cream, shoes: .loafers, shoeColour: .brown, nature: self)
        case .pip: Style(hair: .curls, fringe: .side, hairColour: .apricot, eyes: .sly, eyeColour: .green, brows: .raised, mouth: .smirk, top: .bomber, topColour: .green, skirtColour: .navy, bottomPattern: .plaid, legs: .short, legColour: .cream, shoes: .canvas, shoeColour: .red, headwear: .clip, extraColour: .red, height: .short, nature: self)
        // The user's own request: blonde and smug. The look is the one they settled on in the customise window.
        case .mira: Style(hair: .mullet, fringe: .side, hairColour: .gold, eyes: .sharp, eyeColour: .violet, brows: .level, mouth: .smirk, top: .vest, topColour: .sky, legs: .tights, legColour: .charcoal, shoes: .boots, shoeColour: .plum, height: .short, nature: self)
        // Five men after the user's own sheets, on the same skeleton.
        case .rei: Style(hair: .tousled, fringe: .wispy, hairColour: .black, eyes: .sharp, eyeColour: .stone, brows: .level, mouth: .flat, top: .slipped, bottom: .trousers, skirtColour: .black, legs: .short, legColour: .charcoal, shoes: .laced, shoeColour: .tan, gender: .male, nature: self)
        case .sora: Style(hair: .shoulderTail, fringe: .curtain, hairColour: .white, eyes: .gentle, eyeColour: .green, brows: .level, mouth: .smile, top: .officer, bottom: .trousers, skirtColour: .grey, legs: .short, legColour: .charcoal, shoes: .loafers, shoeColour: .espresso, glasses: true, gender: .male, nature: self)
        case .zephyr: Style(hair: .spiky, fringe: .side, hairColour: .silver, eyes: .sharp, eyeColour: .red, brows: .stern, mouth: .smirk, top: .caped, bottom: .trousers, skirtColour: .black, legs: .short, legColour: .charcoal, shoes: .strapped, shoeColour: .black, gloves: true, gender: .male, nature: self)
        case .kaelen: Style(hair: .swept, fringe: .back, hairColour: .black, eyes: .sly, eyeColour: .amber, brows: .raised, mouth: .smirk, top: .longcoat, bottom: .trousers, skirtColour: .black, legs: .short, legColour: .charcoal, shoes: .strapped, shoeColour: .black, glasses: true, shades: true, gloves: true, gender: .male, nature: self)
        case .damian: Style(hair: .slicked, fringe: .back, hairColour: .black, eyes: .narrow, eyeColour: .stone, brows: .furrowed, mouth: .flat, top: .suit, topPattern: .pinstripes, bottom: .trousers, skirtColour: .charcoal, bottomPattern: .pinstripes, legs: .short, legColour: .charcoal, shoes: .oxfords, shoeColour: .black, extraColour: .red, gender: .male, height: .tall, nature: self)
        // Of a companion's style only the fur (`topColour`), moss (`skirtColour`), scarf, height and nature count.
        case .bram: Style(hair: .crop, hairColour: .brown, eyes: .dots, eyeColour: .stone, brows: .soft, mouth: .cat, top: .tee, skirtColour: .original, legs: .short, legColour: .umber, shoes: .boots, shoeColour: .brown, extraColour: .mustard, gender: .companion, nature: self)
        }
    }
}

extension Style {
    /// Noa as in `art/original-smooth.webp`. The comparison tools use it, and it fills in what older presets leave out, so do not change it.
    static let sailor = Style(hair: .original, tufts: true, hairColour: .ash, eyes: .calm, eyeColour: .slate, brows: .level, mouth: .flat, top: .sailor, legs: .tights, legColour: .umber, shoes: .loafers, shoeColour: .espresso, nature: .original)
    /// Reads what is there and fills in the rest, so presets saved before a part existed still open.
    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        func read<T: Decodable>(_ k: CodingKeys, _ or: T) -> T { (try? c.decodeIfPresent(T.self, forKey: k)) ?? or }
        self = Style.sailor
        hair = try c.decode(Hair.self, forKey: .hair); fringe = read(.fringe, fringe); tied = read(.tied, tied); tufts = read(.tufts, hair == .original); hairColour = read(.hairColour, hairColour)
        eyes = read(.eyes, eyes); eyeColour = read(.eyeColour, eyeColour); brows = read(.brows, brows); mouth = read(.mouth, mouth); plaster = read(.plaster, plaster)
        top = read(.top, top); topColour = read(.topColour, topColour); topPattern = read(.topPattern, topPattern)
        bottom = read(.bottom, bottom); skirtColour = read(.skirtColour, skirtColour); bottomPattern = read(.bottomPattern, bottomPattern); wornHem = read(.wornHem, wornHem)
        legs = read(.legs, legs); legColour = read(.legColour, legColour); bandage = read(.bandage, bandage); shoes = read(.shoes, shoes); shoeColour = read(.shoeColour, shoeColour)
        headwear = read(.headwear, headwear); glasses = read(.glasses, glasses); shades = read(.shades, shades); gloves = read(.gloves, gloves); scarf = read(.scarf, scarf); apron = read(.apron, apron); extraColour = read(.extraColour, extraColour)
        gender = read(.gender, gender); height = read(.height, height); nature = read(.nature, nature)
        if (gender == .companion) != (nature.gender == .companion) { if gender == .companion { nature = .bram } else { nature = .original } }   // a creature keeps to its own ways, and a person to a person's
    }
}

/// A look with a name. The starting ones are always there; the rest are the user's own.
struct Preset: Codable, Hashable { var name: String, style: Style }

/// Saved looks, kept in the app's settings.
final class Closet {
    private let store: UserDefaults
    private(set) var saved: [Preset] = []
    static let starters = Look.allCases.map { Preset(name: $0.label, style: $0.style) } + outfits
    /// Outfits after the clothing sheet, each on one of the characters.
    private static let outfits: [Preset] = {
        func make(_ name: String, _ look: Look, _ change: (inout Style) -> Void) -> Preset { var s = look.style; s.wornHem = false; s.bandage = false; change(&s); return Preset(name: name, style: s) }
        return [
            make("Lazy Sunday", .bob) { $0.top = .hoodie; $0.topColour = .sky; $0.bottom = .trousers; $0.skirtColour = .grey; $0.shoes = .canvas },
            make("Winter Walk", .original) { $0.top = .duffle; $0.topColour = .original; $0.scarf = true; $0.headwear = .beanie; $0.extraColour = .wine; $0.shoes = .boots },
            make("Rainy Trench", .blazer) { $0.top = .trench; $0.topColour = .original; $0.bottom = .trousers; $0.skirtColour = .charcoal; $0.headwear = .beret; $0.extraColour = .wine },
            make("Gym Class", .ponytail) { $0.top = .track; $0.topColour = .original; $0.bottom = .trousers; $0.skirtColour = .navy; $0.shoes = .canvas },
            make("Corner Café", .buns) { $0.top = .shirt; $0.topColour = .original; $0.apron = true; $0.extraColour = .green; $0.skirtColour = .brown },
            make("Seaside", .bob) { $0.top = .tee; $0.topColour = .white; $0.topPattern = .stripes; $0.bottom = .shorts; $0.skirtColour = .navy; $0.headwear = .cap; $0.extraColour = .red; $0.legs = .short; $0.shoes = .canvas },
            make("Library Day", .ponytail) { $0.top = .sweater; $0.topColour = .original; $0.skirtColour = .wine; $0.bottomPattern = .plaid; $0.glasses = true },
            make("Little Witch", .original) { $0.top = .pinafore; $0.topColour = .original; $0.skirtColour = .black; $0.headwear = .witch; $0.extraColour = .black; $0.shoes = .boots },
            make("Pyjamas", .buns) { $0.top = .jersey; $0.topColour = .pink; $0.topPattern = .dots; $0.bottom = .trousers; $0.skirtColour = .pink; $0.bottomPattern = .dots },
        ]
    }()
    var all: [Preset] { Closet.starters + saved }
    init(_ store: UserDefaults) {
        self.store = store
        // Read one at a time, so one that no longer fits does not lose the others.
        saved = (store.array(forKey: "presets") as? [Data] ?? []).compactMap { try? JSONDecoder().decode(Preset.self, from: $0) }
    }
    /// What she wore last.
    var worn: Style {
        get {
            if let d = store.data(forKey: "style"), var s = try? JSONDecoder().decode(Style.self, from: d) {
                // Mira had Pip's ways before she had her own. Asked once, so choosing Pip's for her later still sticks.
                if !store.bool(forKey: "miraHerself") {
                    store.set(true, forKey: "miraHerself")
                    var own = s; own.nature = .mira
                    if s.nature == .pip && own == Look.mira.style { s = own; store.set(try? JSONEncoder().encode(s), forKey: "style") }
                }
                return s
            }
            return (Look(rawValue: store.string(forKey: "look") ?? "") ?? .original).style
        }
        set { store.set(try? JSONEncoder().encode(newValue), forKey: "style") }
    }
    /// Saves under a name, replacing the user's own preset of that name. The starting ones keep theirs.
    @discardableResult func save(_ name: String, _ style: Style) -> Bool {
        let name = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !name.isEmpty, !Closet.starters.contains(where: { same($0.name, name) }) else { return false }
        if let i = saved.firstIndex(where: { same($0.name, name) }) { saved[i] = Preset(name: name, style: style) } else { saved.append(Preset(name: name, style: style)) }
        keep(); return true
    }
    func remove(_ name: String) { saved.removeAll { same($0.name, name) }; keep() }
    private func same(_ a: String, _ b: String) -> Bool { a.caseInsensitiveCompare(b) == .orderedSame }
    private func keep() { store.set(saved.compactMap { try? JSONEncoder().encode($0) }, forKey: "presets") }
}
