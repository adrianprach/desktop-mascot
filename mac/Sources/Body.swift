import SceneKit
import simd

/// The jointed model all five characters share: skeleton, head, legs, skirt and arms, plus Original's uniform measured from art/original-smooth.webp.
/// Hair is in Hair.swift and the other four outfits in Outfit.swift.
final class Body: Being {
    private(set) var style: Style
    /// Her colours, worked out from the style.
    struct Tint { var hair, hairDark, light, cloth, top, cuff, legs, sock, shoe, sole, skirt, skirtDark, edging, extra: V3 }
    let tint: Tint
    let root = SCNNode()
    /// Headphones, shown while there is music.
    let phones = SCNNode()
    let hips = SCNNode(), waist = SCNNode(), chest = SCNNode(), neck = SCNNode(), head = SCNNode()
    /// While hair is being built: how the locks wave (width, how often), and the spring they all follow if not their own.
    var texture: (Float, Float) = (0, 0), swings: Int?
    let lining = SCNNode()   // the dark inside of the skirt
    var collar: [SCNNode] = [], toe: [SCNNode] = [], helpers: [Helpers] = []   // see Skin.swift
    var upperArm: [SCNNode] = [], foreArm: [SCNNode] = [], hand: [SCNNode] = []   // 0 is screen left when she faces you
    var thigh: [SCNNode] = [], shin: [SCNNode] = [], foot: [SCNNode] = []
    var rest: [ObjectIdentifier: V3] = [:]
    private(set) var hipsAt: [V3] = []   // where the legs hang from at rest
    let hairMaterial = Body.glossy(), hairLine = Body.outline(Body.hairSway)
    let skirtMaterial: SCNMaterial, skirtLine: SCNMaterial
    let plain = Body.toon(""), line = Body.outline(""), fine = Body.outline("", width: 0.0013), faceMaterial = Body.toon("", soft: true)
    let topMaterial: SCNMaterial, topLine: SCNMaterial, inner: SCNMaterial   // the last is the lining of an open coat
    let fall = SCNNode()   // the long part of a cape
    var streak = false   // set while drawing a pale streak in the hair
    var man: Bool { style.gender == .male }
    /// Long tops hang over the skirt, so they move with it.
    var onLining = false   // set while drawing something that goes with a coat's lining
    var fabric: SCNMaterial { onLining ? inner : style.top.longTop ? topMaterial : loose == nil ? plain : ribbon }
    var fabricLine: SCNMaterial { style.top.longTop ? topLine : loose == nil ? line : ribbonLine }
    /// Each hand's own skin and outline, which bend its fingers.
    private(set) var grip: [[SCNMaterial]] = []
    let ribbon = Body.toon(Body.tieSway), ribbonLine = Body.outline(Body.tieSway)
    /// Set while building a tie, ribbon or scarf: how freely each point hangs, from 0 at the knot to 1 at the end.
    var loose: ((V3) -> Float)?
    static func hanging(_ knot: Float, _ end: Float) -> (V3) -> Float { { p in let t = max(0, min(1.1, (knot - p.y) / (knot - end))); return t * t } }
    var coat: [Mesh] = []   // everything a pen stroke on the hair can lie on
    var expression = Expression()
    var parts: [(node: SCNNode, material: SCNMaterial, mesh: Mesh, thick: Bool)] = []
    var thick = false   // set while attaching a hood: it moves as one piece, or its inside and outside would come apart
    var faces: [Expression: CGImage] = [:]

    static let navy = rgb(51, 52, 57), navyDark = rgb(40, 40, 45)
    static let skirt = rgb(55, 57, 63), skirtDark = rgb(34, 34, 39)
    static let skin = rgb(236, 220, 208), red = rgb(134, 38, 50), ink = rgb(24, 18, 22)

    // MARK: Materials

    static func toon(_ sway: String, soft: Bool = false, gentle: Bool = false) -> SCNMaterial {
        let edge = gentle ? "smoothstep(-0.75, 0.25," : "smoothstep(-0.32, 0.22,", shade = gentle ? "0.76, 0.74, 0.77" : "0.66, 0.64, 0.70"
        let m = SCNMaterial()
        m.lightingModel = .constant
        m.isDoubleSided = true
        m.diffuse.contents = NSColor.white
        m.shaderModifiers = [.fragment: """
        float3 n = normalize(_surface.normal);
        float lit = \(edge) dot(n, normalize(float3(\(soft ? "-0.1, 0.12, 0.9" : "-0.35, 0.5, 0.62")))) + \(soft ? "0.12" : "0.0"));
        _output.color.rgb *= mix(float3(\(shade)), float3(1.0), lit);
        """]
        if !sway.isEmpty { m.shaderModifiers![.geometry] = sway }
        return m
    }
    static func outline(_ sway: String, width: Float = 0.0021) -> SCNMaterial {
        let m = SCNMaterial()
        m.lightingModel = .constant
        m.cullMode = .front
        m.diffuse.contents = NSColor.white
        m.shaderModifiers = [.geometry: sway + "\n_geometry.position.xyz += _geometry.normal * \(width) * _geometry.texcoords[0].x;",
                             .fragment: """
                             // A deep shade of whatever it surrounds: brown round skin, wine round red hair.
                             float3 c = _output.color.rgb;
                             float pale = dot(c, float3(0.3, 0.6, 0.1));
                             c *= mix(float3(1.0), float3(1.0, 0.62, 0.52), smoothstep(0.35, 0.80, pale));
                             _output.color.rgb = float3(0.006, 0.004, 0.004) + c * 0.15 / (1.0 + 1.6 * pale);
                             """]
        return m
    }
    /// Hair: dark at the crown, with a band of light round the head that stays put as she turns and fades toward the edges.
    static func glossy() -> SCNMaterial {
        let m = toon(hairSway.replacingOccurrences(of: "#pragma body", with: "#pragma varyings\nfloat3 spot;\n#pragma body\nout.spot = _geometry.position.xyz;"), gentle: true)
        m.shaderModifiers![.fragment] = "#pragma varyings\nfloat3 spot;\n#pragma body\n" + m.shaderModifiers![.fragment]! + """
        float3 p = in.spot;
        float turn = atan2(p.x, p.z + 0.008), facing = smoothstep(0.35, 0.95, n.z);
        // Uneven ends, as if each strand caught the light a little differently.
        float comb = 0.5 * sin(turn * 19.0) + 0.3 * sin(turn * 43.0 + 1.3) + 0.2 * sin(turn * 97.0 + 0.4);
        float high = 0.187 + 0.005 * comb, low = 0.160 - 0.010 * comb;
        float band = smoothstep(low - 0.007, low + 0.007, p.y) * (1.0 - smoothstep(high - 0.004, high + 0.004, p.y));
        float lower = smoothstep(0.012, 0.030, p.y + 0.010 * comb) * (1.0 - smoothstep(0.040, 0.058, p.y + 0.008 * comb));
        float crown = smoothstep(0.180, 0.245, p.y);
        _output.color.rgb *= mix(float3(1.0), float3(0.60, 0.57, 0.62), crown);
        float shine = (band + lower * 0.35) * facing * (0.80 + 0.20 * comb);
        // Never past a soft white, so pale hair does not turn yellow.
        float3 base = _output.color.rgb;
        _output.color.rgb = mix(base, min(base * 1.85 + 0.035, mix(base, float3(1.0), 0.50)), shine);
        """
        return m
    }
    // Hair hangs from the crown and swings more toward its tips. Each group of locks has its own spring (see Swing.swift). Heights are relative to the neck.
    static let hairSway = """
    #pragma arguments
    float4x4 swayA;
    float4x4 swayB;
    #pragma body
    float hang = clamp((0.13 - _geometry.position.y) / 0.3, 0.0, 1.2);
    int group = int(_geometry.texcoords[0].y + 0.5);
    float3 moved = (group < 4 ? swayA[group] : swayB[group - 4]).xyz * hang * hang;
    moved.y += 1.4 * dot(moved.xz, moved.xz);   // tips travel in an arc
    _geometry.position.xyz += moved;
    """
    // Each side of the skirt follows its leg. When she kneels (lap = 1) it spreads out and settles over her knees.
    static let skirtSway = """
    #pragma arguments
    float3 legs;
    float lap;
    #pragma body
    float drop = clamp(-_geometry.position.y / 0.18, 0.0, 1.0);
    float across = smoothstep(-0.07, 0.07, _geometry.position.x);
    float push = mix(legs.x, legs.y, across);
    // The front swings out with a raised leg and the back with a trailing one. Neither is dragged inward.
    float side = smoothstep(-0.03, 0.03, _geometry.position.z), slack = 0.25 * lap;
    float ahead = push * (push > 0.0 ? mix(slack, 1.0, side) : mix(1.0, slack, side));
    _geometry.position.z += ahead * mix(drop, smoothstep(0.0, 0.55, drop), lap);
    _geometry.position.x += legs.z * drop + _geometry.position.x * lap * 0.54 * drop;
    if (_geometry.position.z < 0.0) { _geometry.position.z *= 1.0 + lap * 1.02 * smoothstep(0.0, 0.5, drop); }
    _geometry.position.y -= lap * 0.036 * drop * drop;
    """

    /// Then the skirt goes round whatever is under it: no point may lie inside either thigh, and cloth hangs straight down from the widest part.
    static let skirtCover = skirtSway.replacingOccurrences(of: "float lap;", with: "float lap;\nfloat3 legA;\nfloat3 legB;") + """

    float2 flat = _geometry.position.xz;
    float wide = length(flat);
    if (wide > 0.002) {
        float2 way = flat / wide;
        float reach = 0.0;
        for (int leg = 0; leg < 2; leg++) {
            float3 along = leg == 0 ? legA : legB, top = float3(leg == 0 ? -0.0396 : 0.0396, -0.125, -0.0032);
            for (int k = 0; k < 6; k++) {
                float3 c = top + along * (-0.028 + 0.026 * float(k));
                float above = max(0.0, _geometry.position.y - c.y), r = 0.041;
                if (above < r) { reach = max(reach, dot(c.xz, way) + sqrt(r * r - above * above)); }
            }
        }
        _geometry.position.xz += way * max(0.0, reach - dot(flat, way));
    }
    """

    /// Cloth on a chair, as a shape of its own: flat along her thighs, over her knees at the front, down to the seat at the sides and back.
    /// `turn` is the direction round her (0 in front) and `t` runs from the waist (0) to the skirt's hem (1). Measured from her hips.
    static let lapShape = """
    float3 lapCloth(float turn, float t, float extra) {
        float s = sin(turn), c = cos(turn);
        float px = sign(s) * pow(abs(s), 0.62), pz = sign(c) * pow(abs(c), 0.62);
        float across = mix(0.072, 0.104, smoothstep(0.0, 0.6, t)), behind = mix(0.066, 0.090, smoothstep(0.0, 0.7, t));
        float ahead = t < 0.22 ? mix(0.070, 0.086, t / 0.22) : t < 0.80 ? mix(0.086, 0.284, (t - 0.22) / 0.58) : mix(0.284, 0.298, (t - 0.80) / 0.20);
        float top = t < 0.22 ? mix(0.048, 0.024, t / 0.22) : t < 0.80 ? mix(0.024, 0.015, (t - 0.22) / 0.58) : mix(0.015, -0.058, (t - 0.80) / 0.20);
        float low = t < 0.30 ? mix(0.048, 0.004, t / 0.30) : mix(0.004, -0.061, smoothstep(0.30, 0.95, t));
        float y = mix(low, top, smoothstep(0.50, 0.90, pz));
        return float3(px * (across + extra), y + extra * 0.7, pz * ((pz > 0.0 ? ahead : behind) + extra));
    }

    """
    /// `lift` is how far above the hips the cloth's own joint sits, `extra` how thick it lies there.
    private static func seated(_ lift: Float, _ extra: String) -> String {
        """

        if (chair > 0.0) {
            float ry = before.y + \(lift), t = clamp((0.048 - ry) / 0.215, 0.0, 1.0), out = length(before.xz), held = chair * smoothstep(0.0, 0.16, t);
            float turn = atan2(before.x, before.z), extra = \(extra);
            float3 p = lapCloth(turn, t, extra), n = cross(lapCloth(turn + 0.03, t, extra) - p, lapCloth(turn, min(t + 0.02, 1.02), extra) - p);
            n = normalize(n + float3(0.0, 0.00000001, 0.0));
            if (dot(n, float3(p.x, p.y + 0.03, p.z - 0.07)) < 0.0) { n = -n; }
            if (out < 0.02) { p = float3(0.0, -0.050, 0.07); n = float3(0.0, -1.0, 0.0); }
            p.y -= \(lift);
            _geometry.position.xyz = mix(_geometry.position.xyz, p, held);
            _geometry.normal = normalize(mix(_geometry.normal, n + 0.5 * _geometry.normal, held * 0.8));
        }
        """
    }
    private static func sitting(_ s: String, _ lift: Float, _ extra: String) -> String {
        lapShape + s.replacingOccurrences(of: "float lap;", with: "float lap;\nfloat chair;").replacingOccurrences(of: "#pragma body", with: "#pragma body\nfloat3 before = _geometry.position.xyz;") + seated(lift, extra)
    }
    static let skirtAll = sitting(skirtCover, 0, "_geometry.texcoords[0].y * 0.09")
    /// Makes room for a leg swung out under a long top, as `skirtCover` does for the skirt. Cloth keeps a little of its layering, so pockets stay on the coat and the lining inside it.
    static let legRoom = """

    float2 flatTop = _geometry.position.xz;
    float wideTop = length(flatTop);
    if (wideTop > 0.002 && lap < 1.0) {
        float2 way = flatTop / wideTop;
        float here = dot(flatTop, way), push = 0.0;
        for (int leg = 0; leg < 2; leg++) {
            float3 along = leg == 0 ? legA : legB, top = float3(leg == 0 ? -0.0396 : 0.0396, -0.155, -0.0032);
            float swung = smoothstep(0.06, 0.24, length(along.xz));
            for (int k = 0; k < 6; k++) {
                float3 c = top + along * (-0.028 + 0.026 * float(k));
                float above = max(0.0, _geometry.position.y - c.y), r = 0.064;
                if (above < r) { push = max(push, 0.85 * swung * (dot(c.xz, way) + sqrt(r * r - above * above) - here)); }
            }
        }
        _geometry.position.xz += way * push * (1.0 - lap);
    }
    """
    static let topAll = sitting(topSway, topLift, "0.006 + clamp((out - 0.045 - 0.02 * t) * 0.35, 0.0, 0.012)")
        .replacingOccurrences(of: "float chair;", with: "float chair;\nfloat4x4 into;\nfloat4x4 outof;")
        .replacingOccurrences(of: "#pragma body\n", with: "#pragma body\n_geometry.position.xyz = (into * float4(_geometry.position.xyz, 1.0)).xyz; _geometry.normal = (into * float4(_geometry.normal, 0.0)).xyz;\n")
        + "\n_geometry.position.xyz = (outof * float4(_geometry.position.xyz, 1.0)).xyz; _geometry.normal = (outof * float4(_geometry.normal, 0.0)).xyz;"
    /// Over trousers there is no skirt to make room for, so a top stays close when she sits or kneels.
    static let topSnug = topAll.replacingOccurrences(of: "lap * 0.54 * drop", with: "lap * 0.10 * drop").replacingOccurrences(of: "lap * 1.02 *", with: "lap * 0.20 *")
        .replacingOccurrences(of: "mix(0.072, 0.104,", with: "mix(0.070, 0.082,").replacingOccurrences(of: "mix(0.066, 0.090,", with: "mix(0.066, 0.076,")
    /// Long tops are laid over the skirt from a point this far above her hips, and turn with them.
    static let topLift: Float = 0.030
    /// Tells a long top where her hips are, since its smooth surface is drawn from the root.
    func layTop() {
        guard style.top.longTop else { return }
        var m = hips.simdTransform; m.columns.3 += m.columns.1 * Body.topLift
        let out = NSValue(scnMatrix4: SCNMatrix4(m)), into = NSValue(scnMatrix4: SCNMatrix4(m.inverse))
        for t in [topMaterial, topLine, inner] { t.setValue(into, forKey: "into"); t.setValue(out, forKey: "outof") }
    }

    /// The same movement for cloth hung from the chest, whose heights are measured from 0.02 above the hips.
    static let topSway = skirtSway.replacingOccurrences(of: "clamp(-_geometry.position.y / 0.18, 0.0, 1.0)", with: "clamp(-(_geometry.position.y + 0.02) / 0.15, 0.0, 1.0)").replacingOccurrences(of: "_geometry.position.z += ahead *", with: "_geometry.position.z += 1.12 * ahead *").replacingOccurrences(of: "smoothstep(0.0, 0.55, drop)", with: "smoothstep(0.0, 0.72, drop)")
        .replacingOccurrences(of: "float lap;", with: "float lap;\nfloat3 tie;\nfloat3 legA;\nfloat3 legB;") + legRoom + "\n_geometry.position.xyz += tie * _geometry.texcoords[0].y * (1.0 - lap);"
    /// Ribbons and scarves on short tops.
    static let tieSway = """
    #pragma arguments
    float3 tie;
    #pragma body
    _geometry.position.xyz += tie * _geometry.texcoords[0].y;
    """

    /// Bends the fingers inside one drawing. Every point knows its finger (1 to 4, or 5 for the thumb) and turns at the knuckles above it.
    /// `knuckles` are the three joints of each finger, then the thumb's two, measured from the wrist.
    static func grasp(_ knuckles: [V3]) -> String {
        func at(_ v: V3) -> String { "float3(\(v.x), \(v.y), \(v.z))" }
        var s = """
        #pragma arguments
        float4x4 fingers;
        float4 thumbBase;
        float4 thumbTip;
        #pragma body
        int digit = int(_geometry.texcoords[0].y + 0.5);
        float3 fp = _geometry.position.xyz, fn = _geometry.normal;
        if (digit > 0) {
            float3 k0 = \(at(knuckles[12])), k1 = \(at(knuckles[13])), k2 = k1;

        """
        for f in 0..<4 { s += "    if (digit == \(f + 1)) { k0 = \(at(knuckles[f * 3])); k1 = \(at(knuckles[f * 3 + 1])); k2 = \(at(knuckles[f * 3 + 2])); }\n" }
        return s + """
            float y = fp.y;
            float3 near = float3(smoothstep(0.004, -0.004, y - k0.y), smoothstep(0.0035, -0.0035, y - k1.y), smoothstep(0.003, -0.003, y - k2.y));
            if (digit < 5) {
                float4 f = fingers[digit - 1];
                float3 turn = f.xyz * near;
                float c = cos(turn.z), s = sin(turn.z);
                float3 d = fp - k2; fp = k2 + float3(d.x * c - d.y * s, d.x * s + d.y * c, d.z); fn = float3(fn.x * c - fn.y * s, fn.x * s + fn.y * c, fn.z);
                c = cos(turn.y); s = sin(turn.y);
                d = fp - k1; fp = k1 + float3(d.x * c - d.y * s, d.x * s + d.y * c, d.z); fn = float3(fn.x * c - fn.y * s, fn.x * s + fn.y * c, fn.z);
                c = cos(turn.x); s = sin(turn.x);
                d = fp - k0; d = float3(d.x * c - d.y * s, d.x * s + d.y * c, d.z); fn = float3(fn.x * c - fn.y * s, fn.x * s + fn.y * c, fn.z);
                c = cos(f.w * near.x); s = sin(f.w * near.x);
                fp = k0 + float3(d.x, d.y * c - d.z * s, d.y * s + d.z * c); fn = float3(fn.x, fn.y * c - fn.z * s, fn.y * s + fn.z * c);
            } else {
                float4 q = normalize(mix(float4(0.0, 0.0, 0.0, 1.0), thumbTip, near.y));
                float3 d = fp - k1; fp = k1 + d + 2.0 * cross(q.xyz, cross(q.xyz, d) + q.w * d); fn = fn + 2.0 * cross(q.xyz, cross(q.xyz, fn) + q.w * fn);
                q = normalize(mix(float4(0.0, 0.0, 0.0, 1.0), thumbBase, near.x));
                d = fp - k0; fp = k0 + d + 2.0 * cross(q.xyz, cross(q.xyz, d) + q.w * d); fn = fn + 2.0 * cross(q.xyz, cross(q.xyz, fn) + q.w * fn);
            }
            _geometry.position.xyz = fp; _geometry.normal = normalize(fn);
        }
        """
    }
    private var held: [SIMD4<Float>] = []
    /// Six for each hand: four fingers (turn at each knuckle, then sideways), and the thumb's two joints.
    func setFingers(_ v: [SIMD4<Float>]) {
        guard v != held else { return }
        held = v
        for (i, both) in grip.enumerated() {
            let f = NSValue(scnMatrix4: SCNMatrix4(simd_float4x4(v[i * 6], v[i * 6 + 1], v[i * 6 + 2], v[i * 6 + 3])))
            for m in both {
                m.setValue(f, forKey: "fingers")
                m.setValue(NSValue(scnVector4: SCNVector4(v[i * 6 + 4])), forKey: "thumbBase"); m.setValue(NSValue(scnVector4: SCNVector4(v[i * 6 + 5])), forKey: "thumbTip")
            }
        }
    }

    // MARK: Assembly

    /// Everything below the neck is drawn slimmer than it is modelled. Original has the photo's small head; the others have the sheet's bigger ones.
    /// All five share Original's build, measured from the photo. Only hair, face and clothes differ.
    let slim = V3(0.86, 1, 0.85)
    /// Tops and skirts are cut slim: narrower shoulders, straight down to a neat waist, then easing out to the hem.
    /// Men are straighter: broad at the shoulders and only a little in at the waist.
    func trim(_ y: Float) -> Float { man ? 1.12 - 0.23 * smooth(0.69, 0.56, y) - 0.03 * smooth(0.55, 0.43, y) : 0.89 - 0.13 * smooth(0.69, 0.60, y) + 0.05 * smooth(0.55, 0.43, y) }
    /// A soft curve out from the waist to her hips, gone again by the hem.
    func hipLine(_ y: Float) -> Float { man ? 1 : 1 + 0.13 * smooth(0.590, 0.520, y) * smooth(0.350, 0.475, y) }
    /// Jackets, cardigans and vests are drawn long on the sheet. She wears them hip length and closer in, so the skirt shows and nothing hangs like a sack.
    /// Coats and the dress keep their length.
    var hem: Float { style.top.length ?? (style.top == .suit ? 0.76 : style.top.coat ? 0.62 : man ? 0.46 : 0.40) }
    private func fitted(_ p: V3) -> V3 {
        guard style.top.longTop else {
            // Short tops end at a high waist, where the skirt begins.
            let w = 1 - 0.045 * smooth(0.67, 0.57, p.y)
            return V3(p.x * w, p.y < 0.66 ? 0.66 - (0.66 - p.y) * 0.80 : p.y, p.z * w)
        }
        let w = man ? 1 - 0.05 * smooth(0.68, 0.60, p.y) - (style.top.coat ? 0 : 0.05 * smooth(0.53, 0.42, p.y)) : 1 - 0.12 * smooth(0.68, 0.615, p.y) + 0.02 * smooth(0.60, 0.46, p.y) - (style.top.coat ? 0 : 0.085 * smooth(0.53, 0.42, p.y))   // short hems hang straight instead of kicking out
        return V3(p.x * w, p.y < 0.545 ? 0.545 - (0.545 - p.y) * hem : p.y, p.z * w)
    }
    /// Slim sleeves, set in to meet the shoulders. The whole arm goes through this, joints included, so it still bends cleanly.
    var sleeve: Float { man ? 0.89 : 0.82 }
    private func isArm(_ n: SCNNode) -> Bool { upperArm.contains { $0 === n } || foreArm.contains { $0 === n } || hand.contains { $0 === n } }
    private func slimArm(_ p: V3) -> V3 {
        let s: Float = p.x < 0 ? -1 : 1
        return V3(s * (0.084 * (man ? 1.13 : 0.90) + (abs(p.x) - 0.084) * sleeve), p.y, -0.002 + (p.z + 0.002) * sleeve)
    }
    /// Hands keep their own size inside the slim sleeves.
    private func handSize(_ i: Int, _ p: V3) -> V3 {
        let at = rest[ObjectIdentifier(hand[i])]!
        return at + (p - at) * V3(0.94 / slim.x / sleeve, 0.96, 0.94 / slim.z / sleeve)
    }
    /// Soft folds: cloth hangs in shallow waves that deepen toward its hem.
    func drape(_ p: V3, from: Float, to: Float, _ depth: Float = 0.07) -> Float {
        let a = atan2(p.x, p.z), v = smooth(from, to, p.y)
        return 1 + depth * v * (0.65 * sin(a * 11 + p.y * 16) + 0.35 * sin(a * 23 - p.y * 31)) + 0.05 * smooth(0.665, 0.715, p.y)
    }
    /// The other four have fuller hair on top, so a slightly smaller head brings them to the same height.
    var headSize: Float { (style.hair == .original ? 0.642 : 0.625) - (man ? 0.037 : 0) }
    /// Size of the whole figure, set with `headSize` so the body is not too long for the head.
    static let grown: Float = 0.984
    var size: Float { Body.grown * style.height.scale }
    /// The middle of her head when she stands, in body heights.
    var brow: CGFloat { 0.83 * CGFloat(style.height.scale) }
    var crown: CGFloat { (0.95 + style.headwear.tall) * CGFloat(style.height.scale) }
    var hang: CGFloat { CGFloat(Chair.top * size) }
    var headroom: CGFloat { 0.70 * CGFloat(style.height.scale) }
    /// Where the edge is as she hangs from it, looks over it and leans on it. `clasp` brings her hands there.
    func holdsAt(_ pull: Float) -> CGFloat { CGFloat(mix(mix(1.005, 0.82, min(1, pull)), 0.475, max(0, pull - 1)) * size) }
    var arm: (shoulder: Float, out: Float, long: Float, most: Float) { (0.728 * size, 0.14 * size, 0.305 * size, 2.2) }
    private var skirtTop = false
    let stretch: Float = 1.17   // of the chest above y 0.545
    func joint(_ node: SCNNode, _ where_: V3, _ parent: SCNNode) {
        let at = (isArm(node) ? slimArm(where_) : where_) * slim
        let from = rest[ObjectIdentifier(parent)] ?? .zero
        node.simdPosition = at - from
        rest[ObjectIdentifier(node)] = at
        parent.addChildNode(node)
    }
    func attach(_ shape: Mesh, to node: SCNNode, _ material: SCNMaterial, _ edge: SCNMaterial?) {
        var mesh = loose.map(shape.swinging) ?? shape
        if isArm(node) { mesh.points = mesh.points.map(slimArm) }
        if node !== head { mesh.points = mesh.points.map { $0 * slim } }
        if man, let i = thigh.firstIndex(where: { $0 === node }) ?? shin.firstIndex(where: { $0 === node }) {
            // Leaner legs, taken in round their own middle.
            let x = (i == 0 ? -1 : 1) * 0.046 * slim.x; mesh.points = mesh.points.map { V3(x + ($0.x - x) * 0.86, $0.y, $0.z * 0.87) }
        }
        if node === chest || node === hips || node === lining { mesh.points = mesh.points.map { V3($0.x * trim($0.y), $0.y, $0.z * trim($0.y)) } }
        if node === chest && !skirtTop { mesh.points = mesh.points.map(fitted) }
        if let i = hand.firstIndex(where: { $0 === node }) { mesh.points = mesh.points.map { handSize(i, $0) } }
        if node === chest && !skirtTop { for i in mesh.points.indices where mesh.points[i].y > 0.545 { mesh.points[i].y = 0.545 + (mesh.points[i].y - 0.545) * stretch } }
        if node === chest || node === hips || node === lining { for i in mesh.points.indices { let h = hipLine(mesh.points[i].y); mesh.points[i].x *= h; mesh.points[i].z *= 1 + (h - 1) * 0.35 } }
        for m in [material, edge].compactMap({ $0 }) {
            if let i = parts.firstIndex(where: { $0.node === node && $0.material === m && $0.thick == thick }) { parts[i].mesh.add(mesh) } else {
                var joined = Mesh(); joined.add(mesh)
                parts.append((node, m, joined, thick))
            }
        }
    }
    /// One drawing per joint and material keeps her cheap to leave running.
    func assemble() {
        for p in parts {
            let g = p.mesh.geometry(origin: rest[ObjectIdentifier(p.node)] ?? .zero, outline: p.material.cullMode == .front)
            g.materials = [p.material]
            p.node.addChildNode(SCNNode(geometry: g))
        }
        parts = []
    }

    convenience init(_ look: Look) { self.init(look.style) }
    init(_ style: Style) {
        self.style = style
        let (hair, dark, light) = style.hairColour.tones, own = style.topColour.tone == nil, cloth = style.topColour.tone ?? style.top.cloth, vest = style.top == .vest
        let skirt = style.skirtColour.dot, shoe = style.shoeColour.dot, bare = style.legs != .tights
        tint = Tint(hair: hair, hairDark: dark, light: light, cloth: cloth, top: vest ? rgb(208, 203, 194) : cloth, cuff: own || vest || style.top == .blazer ? style.top.cuff : cloth * 0.82,
                    legs: bare ? Body.skin : style.legColour.dot, sock: style.legColour.dot, shoe: shoe, sole: style.shoes == .canvas ? rgb(216, 210, 202) : shoe * 0.76,
                    skirt: skirt, skirtDark: skirt * (Body.skirtDark / Body.skirt), edging: simd_min(skirt * (rgb(88, 91, 101) / Body.skirt), V3(repeating: 0.92)), extra: style.extraColour.dot)
        blouse = style.top.rows
        let over = style.bottom == .skirt || style.top.coat ? Body.topAll : Body.topSnug
        topMaterial = Body.toon(over); topLine = Body.outline(over); inner = Body.toon(over)
        skirtMaterial = Body.toon(Body.skirtAll); skirtLine = Body.outline(Body.skirtAll)
        rest[ObjectIdentifier(root)] = .zero
        joint(hips, V3(0, 0.5, 0), root)
        joint(waist, V3(0, 0.52, 0), hips); joint(lining, V3(0, 0.5, 0), hips)
        joint(chest, V3(0, 0.615, 0), waist)
        joint(neck, V3(0, 0.742, -0.006), chest)
        joint(head, V3(0, 0.755, 0), neck)
        buildLegs(); style.bottom == .skirt ? buildSkirt() : buildTrousers(); style.top == .sailor ? buildTorso() : dress(); buildArms(); buildHead(); buildHair(); buildAccessories(); buildCape(); buildPhones()
        root.simdScale = V3(repeating: size)
        head.simdScale = V3(0.905, 1, 0.97) * headSize
        waist.simdPosition.y += 0.010; head.simdPosition.y += 0.006 + 0.013   // room for her neck to show
        for i in 0..<2 {
            collar[i].simdPosition.y += 0.025
            hipsAt.append(thigh[i].simdPosition)
            foot[i].simdScale = V3(0.86, 1, 0.95)
            foot[i].simdPosition.x -= (i == 0 ? -1 : 1) * 0.003
        }
        addHelpers(); bind([plain, line, fine, ribbon, ribbonLine, topMaterial, topLine, inner]); layTop()
        assemble()
        setHair([V3](repeating: .zero, count: Swing.hair.count)); setTie(.zero); setSkirt(.zero); setFingers(Stance.open)
        faceMaterial.diffuse.contents = Face.draw(expression, style)
    }

    func setHair(_ v: [V3]) {
        func four(_ i: Int) -> NSValue { NSValue(scnMatrix4: SCNMatrix4(simd_float4x4(SIMD4(v[i], 0), SIMD4(v[i + 1], 0), SIMD4(v[i + 2], 0), SIMD4(v[i + 3], 0)))) }
        let a = four(0), b = four(4)
        for m in [hairMaterial, hairLine] { m.setValue(a, forKey: "swayA"); m.setValue(b, forKey: "swayB") }
    }
    func setTie(_ way: V3) {
        // Her smooth surface is drawn from the root, not the chest. Long tops are laid from the hips (see `layTop`).
        let back = waist.simdOrientation * chest.simdOrientation, v = style.top.longTop ? back.act(way * V3(0.6, 0.6, 0.4)) : (hips.simdOrientation * back).act(way)   // a tie under a jacket is held in
        for m in style.top.longTop ? [topMaterial, topLine, inner] : [ribbon, ribbonLine] { m.setValue(NSValue(scnVector3: SCNVector3(v)), forKey: "tie") }
    }
    /// `chair` runs from standing or kneeling (0) to sitting on a chair (1).
    func setSkirt(_ v: V3, lap: Float = 0, chair: Float = 0) {
        lining.simdScale = V3(1, 1 - 0.62 * chair, 1)
        // A lining is folded flat on a chair and would show through; a cape gathers up.
        inner.colorBufferWriteMask = chair > 0.35 ? [] : .all; inner.writesToDepthBuffer = chair <= 0.35
        fall.simdScale = V3(1 - 0.12 * chair, 1 - 0.50 * chair - 0.30 * lap * (1 - chair), 1 - 0.42 * chair)
        for m in [skirtMaterial, skirtLine, topMaterial, topLine, inner] { m.setValue(NSValue(scnVector3: SCNVector3(v)), forKey: "legs"); m.setValue(NSNumber(value: lap), forKey: "lap"); m.setValue(NSNumber(value: chair), forKey: "chair") }
        for (i, key) in ["legA", "legB"].enumerated() {
            let d = NSValue(scnVector3: SCNVector3(thigh[i].simdOrientation.act(V3(0, -1, 0))))
            for m in [skirtMaterial, skirtLine, topMaterial, topLine, inner] { m.setValue(d, forKey: key) }
        }
    }
    /// A new face, height or nature on the same build.
    func restyle(_ s: Style) {
        guard s.build == style.build else { return }
        style = s; faces = [:]; root.simdScale = V3(repeating: size)
        faceMaterial.diffuse.contents = Face.draw(expression, s)
    }
    func show(_ e: Expression) {
        guard e != expression else { return }
        expression = e
        if faces.count > 24 { faces = [:] }
        let picture = faces[e] ?? Face.draw(e, style)
        faces[e] = picture
        faceMaterial.diffuse.contents = picture
    }

    func buildLegs() {
        for s in [Float(-1), 1] {
            let a = SCNNode(), b = SCNNode(), c = SCNNode()
            let x = s * 0.046
            thigh.append(a); shin.append(b); foot.append(c)
            joint(a, V3(x, 0.375, -0.004), hips); joint(b, V3(x, 0.235, -0.002), a); joint(c, V3(x, 0.085, -0.01), b)
            let t = SCNNode(); toe.append(t); joint(t, V3(x, 0.014, 0.044), c)
            let bare = style.legs != .tights || style.bottom == .trousers
            let form: (V3) -> Float = { p in
                (bare ? 1.0 - 0.07 * smooth(0.010, 0.027, abs(p.x - x)) : 1.10 - 0.22 * smooth(0.006, 0.027, abs(p.x - x))) * (1 - 0.16 * smooth(0.338, 0.344, p.y)) * (1 - (bare ? 0.02 : 0.10) * smooth(0.012, 0.0, abs(p.y - 0.222)))
            }
            if style.bottom != .trousers {
            attach(shaded(stack([(0.203, 0.012, 0.012, 0.012), (0.213, 0.0215, 0.024, 0.024), (0.235, 0.0258, 0.029, 0.030), (0.29, 0.0275, 0.033, 0.033), (0.40, 0.035, 0.042, 0.042)], x: x, z: -0.002, color: tint.legs, segments: 36), form), to: a, plain, line)
            attach(shaded(stack([(0.065, 0.0165, 0.020, 0.020), (0.10, 0.0170, 0.021, 0.021), (0.16, 0.0225, 0.025, 0.032), (0.200, 0.0258, 0.028, 0.032), (0.235, 0.0246, 0.028, 0.029), (0.252, 0.017, 0.020, 0.020), (0.262, 0.008, 0.009, 0.009)], x: x, z: -0.005, color: tint.legs, segments: 36), form), to: b, plain, line)
            for (dx, y0, y1) in [(-0.012, 0.246, 0.226), (0.013, 0.243, 0.228)] as [(Float, Float, Float)] {
                func knee(_ y: Float, _ d: Float) -> V3 { V3(x + dx * d, y, -0.002 + 0.0295 * sqrt(max(0, 1 - (dx * d / 0.026) * (dx * d / 0.026))) + 0.0012) }
                crease([knee(y0, 1.15), knee(mix(y0, y1, 0.4), 1.0), knee(mix(y0, y1, 0.7), 0.92), knee(y1, 0.80)], 0.0011, bare ? tint.legs * V3(0.84, 0.70, 0.68) : tint.legs * 0.62, to: a) { _ in V3(0, 0, 1) }
            }
            if bare { dressLeg(s, x, a, b) }
            }
            // Loafer, lofted from heel to toe. Squarer than an oval in section, and turned out a little.
            func corner(_ a: Float) -> Float { powf(powf(abs(cos(a)), 2.8) + powf(abs(sin(a)), 2.8), -1 / 2.8) }
            func turned(_ p: V3) -> V3 { let a = s * Float(0.06); return V3(x + p.x * cos(a) + p.z * sin(a), p.y, p.z * cos(a) - p.x * sin(a)) }
            /// Rows of (z, half-width, bottom, top).
            func shoe(_ rows: [(Float, Float, Float, Float)], _ color: V3) -> Mesh {
                var rings: [Ring] = []
                for i in 0...30 {
                    let t = Float(i) / 30
                    let w = max(0.0005, curve(rows.map { $0.1 }, t)), lo = curve(rows.map { $0.2 }, t), hi = curve(rows.map { $0.3 }, t)
                    let mid = (lo + hi) / 2
                    rings.append(Ring(c: V3(0, mid, curve(rows.map { $0.0 }, t)), side: V3(1, 0, 0), out: V3(0, 1, 0), w: w, front: max(0.0005, hi - mid), back: max(0.0005, mid - lo), color: color))
                }
                var m = skinRings(rings, segments: 36) { _, a in corner(a) }
                m.points = m.points.map(turned)
                return m
            }
            let upper: [(Float, Float, Float, Float)] = [(-0.042, 0.006, 0.010, 0.058), (-0.036, 0.0215, 0.008, 0.070), (-0.010, 0.0265, 0.008, 0.071), (0.016, 0.0300, 0.008, 0.062), (0.044, 0.0325, 0.008, 0.047), (0.066, 0.0300, 0.008, 0.035), (0.081, 0.0200, 0.008, 0.026), (0.087, 0.006, 0.010, 0.018)]
            attach(shoe(upper, tint.shoe), to: c, plain, line)
            attach(shoe([(-0.045, 0.010, 0.000, 0.012), (-0.038, 0.0235, 0.000, 0.012), (-0.008, 0.0290, 0.000, 0.012), (0.044, 0.0345, 0.000, 0.012), (0.068, 0.0318, 0.000, 0.012), (0.085, 0.0210, 0.000, 0.012), (0.091, 0.008, 0.000, 0.011)], tint.sole), to: c, plain, line)
            /// A point on the shoe's skin: `u` runs from one side (-1) over the top to the other (1).
            func over(_ u: Float, _ z: Float, _ lift: Float) -> V3 {
                var k = 0
                while k < upper.count - 2 && z > upper[k + 1].0 { k += 1 }
                let f = (z - upper[k].0) / (upper[k + 1].0 - upper[k].0)
                let w = mix(upper[k].1, upper[k + 1].1, f), hi = mix(upper[k].3, upper[k + 1].3, f), mid = (0.008 + hi) / 2
                let a = Float.pi / 2 - u * .pi / 2, g = corner(a)
                return turned(V3(cos(a) * (w * g + lift), mid + sin(a) * ((hi - mid) * g + lift), z))
            }
            let up: (V3) -> V3 = { p in V3((p.x - x) * 0.8, 0.03, 0.016) }
            if style.shoes == .canvas {
                // Canvas shoes: a pale toe cap and laces.
                attach(shoe([(0.040, 0.0335, 0.006, 0.030), (0.052, 0.0338, 0.006, 0.0375), (0.066, 0.0312, 0.006, 0.0362), (0.081, 0.0212, 0.006, 0.0272), (0.088, 0.007, 0.010, 0.019)], tint.sole), to: c, plain, fine)
                for z in [Float(0.004), 0.014, 0.024, 0.034] {
                    crease([-0.34, -0.12, 0.12, 0.34].map { over($0, z + $0 * 0.012, 0.0022) }, 0.0022, tint.sole, to: c) { p in V3((p.x - x) * 0.8, 0.03, 0.016) }
                }
                for e in [Float(-1), 1] { crease([over(0, 0.000, 0.004), over(e * 0.30, 0.008, 0.007), over(e * 0.52, 0.002, 0.004), over(e * 0.62, -0.008, 0.003)], 0.0020, tint.sole, to: c) { p in V3((p.x - x) * 0.8, 0.03, 0.016) } }
                attach(stack([(0.060, 0.0190, 0.022, 0.022), (0.067, 0.0225, 0.026, 0.025), (0.073, 0.0200, 0.023, 0.022)], x: x, z: -0.008, color: tint.shoe * 0.84), to: c, plain, fine)
                continue
            }
            if style.shoes == .oxfords {
                // A toe cap, and laces up the front.
                attach(strand([-0.92, -0.5, 0, 0.5, 0.92].map { over($0, 0.056 - 0.004 * abs($0), 0.0008) }, [(0.0014, 0.0011), (0.0014, 0.0011)], color: Body.ink, steps: 30, out: up), to: c, plain, nil)
                for z in [Float(0.004), 0.013, 0.022, 0.031] { crease([-0.26, -0.09, 0.09, 0.26].map { over($0, z, 0.0022) }, 0.0019, tint.shoe * 1.7, to: c, out: up) }
                for e in [Float(-1), 1] { crease([over(e * 0.34, -0.006, 0.0010), over(e * 0.36, 0.014, 0.0010), over(e * 0.26, 0.038, 0.0010), over(0, 0.042, 0.0010)], 0.0012, Body.ink, to: c, out: up) }
            } else {
            attach(strand([-0.98, -0.62, -0.3, 0, 0.3, 0.62, 0.98].map { over($0, 0.022, 0.0010) }, [(0.0075, 0.0024), (0.0075, 0.0024)], color: tint.shoe * 0.68, steps: 30, out: up), to: c, plain, fine)
            let seam: [V3] = [over(-0.66, 0.034, 0.0008), over(-0.60, 0.050, 0.0008), over(-0.42, 0.064, 0.0008), over(0, 0.069, 0.0008), over(0.42, 0.064, 0.0008), over(0.60, 0.050, 0.0008), over(0.66, 0.034, 0.0008)]
            attach(strand(seam, [(0.0014, 0.0011), (0.0014, 0.0011)], color: Body.ink, steps: 30, out: up), to: c, plain, nil)
            }
            if style.bottom != .trousers { bootShaft(s, x, b, 0.82) }
            if style.shoes == .boots && style.bottom != .trousers {
                // A soft shaft up to the calf, with a stitched top edge.
                attach(shaded(stack([(0.052, 0.0215, 0.026, 0.026), (0.075, 0.0262, 0.0305, 0.0305), (0.105, 0.0272, 0.0315, 0.0325), (0.140, 0.0290, 0.0330, 0.0370), (0.146, 0.0300, 0.0340, 0.0382), (0.149, 0.0255, 0.0290, 0.0335)], x: x, z: -0.006, color: tint.shoe, steps: 6, segments: 40)) { p in 1.06 - 0.20 * smooth(0.008, 0.028, abs(p.x - x)) }, to: b, plain, line)
                crease([(0.104, -0.014), (0.098, -0.002), (0.103, 0.012)].map { V3(x + $0.1, $0.0, -0.006 + 0.0318 * sqrt(1 - ($0.1 / 0.0272) * ($0.1 / 0.0272)) + 0.0012) }, 0.0012, tint.shoe * 0.60, to: b) { _ in V3(0, 0, 1) }
                crease([(0.088, 0.013), (0.083, 0.002), (0.087, -0.011)].map { V3(x + $0.1, $0.0, -0.006 + 0.0308 * sqrt(1 - ($0.1 / 0.0265) * ($0.1 / 0.0265)) + 0.0012) }, 0.0011, tint.shoe * 0.60, to: b) { _ in V3(0, 0, 1) }
            }
            // Light catching the toe, the strap and the outer side.
            let shine = tint.shoe * 2.1
            for (u0, z0, u1, z1, w) in [(-0.44, 0.0725, -0.10, 0.0775, 0.0018), (0.10, 0.0775, 0.24, 0.0765, 0.0013), (-0.34, 0.050, -0.16, 0.056, 0.0014), (s * 0.80, -0.022, s * 0.80, 0.006, 0.0016)] as [(Float, Float, Float, Float, Float)] {
                crease((0..<4).map { k in let f = Float(k) / 3; return over(mix(u0, u1, f), mix(z0, z1, f), 0.0010) }, w, shine, to: c, out: { p in V3((p.x - x) * 1.2, 0.02, 0.02) })
            }
            if style.shoes != .oxfords { crease([over(-0.36, 0.022, 0.0034), over(-0.26, 0.022, 0.0036), over(-0.16, 0.022, 0.0036), over(-0.08, 0.022, 0.0034)], 0.0014, tint.shoe * 1.6, to: c, out: up) }
            // Collar around the ankle.
            attach(stack([(0.064, 0.0190, 0.022, 0.022), (0.069, 0.0208, 0.024, 0.024), (0.073, 0.0190, 0.022, 0.022)], x: x, z: -0.008, color: tint.shoe * 0.84), to: c, plain, fine)
        }
    }

    func buildSkirt() {
        let segments = 224, pleats: Float = 14
        var m = Mesh()
        let rows: [(Float, Float, Float)] = (style.top.longTop ? [(0.575, 0.082, 0.072), (0.545, 0.087, 0.077)] : [(0.600, 0.0785, 0.0735), (0.578, 0.0835, 0.0775), (0.556, 0.087, 0.080), (0.535, 0.0905, 0.082)]) + [ (0.50, 0.099, 0.088), (0.45, 0.110, 0.098), (0.40, 0.119, 0.106), (0.36, 0.123, 0.110), (0.333, 0.126, 0.113)]
        let fine = style.top.longTop ? 6 : 10, count = (rows.count - 1) * fine + 1
        let edging = style.wornHem ? rgb(96, 58, 64) : tint.edging
        for i in 0..<count {
            let k0 = min(i / fine, rows.count - 2), part = Float(i - k0 * fine) / Float(fine), above = rows[k0], below = rows[k0 + 1]
            let r = (mix(above.0, below.0, part), mix(above.1, below.1, part), mix(above.2, below.2, part))
            let t = Float(i) / Float(count - 1)
            for k in 0..<segments {
                let a = Float(k) / Float(segments) * 2 * .pi
                let f = (a / (2 * .pi) * pleats).truncatingRemainder(dividingBy: 1)
                let fold = 1 + (smooth(0, 0.14, f) - f - 0.2) * 0.075 * (style.top.longTop ? t : smooth(0.585, 0.34, r.0))
                // A worn hem is frayed and stained.
                let worn: Float = style.wornHem && i == count - 1 ? 0.0045 * sin(a * 23) * sin(a * 9 + 1) : 0
                let tuck: Float = style.top.coat ? 0.74 : style.top.longTop ? 1 - 0.18 * smooth(0.345, 0.45, r.0) : 1   // slimmer where a long top covers it
                m.points.append(V3(cos(a) * r.1 * fold * tuck, r.0 + (0.014 * cos(a) * cos(a) - 0.005) * t + worn, sin(a) * r.2 * fold * tuck))
                // Each pleat catches the light along its middle, and a stripe runs round above the hem.
                var cloth = (tint.skirtDark + (tint.skirt - tint.skirtDark) * smooth(0.05, 0.22, f)) * (1 + 0.16 * smooth(0.2, 0.5, f) * smooth(0.95, 0.6, f) * smooth(0.1, 0.7, t))
                cloth = style.bottomPattern.on(cloth, a * 0.11, r.0)
                if r.0 < 0.3485 && r.0 > 0.3415 { cloth = edging * (0.70 + 0.30 * smooth(0.05, 0.22, f)) }
                // A plain waistband shows where a short top ends and the skirt begins.
                if !style.top.longTop && r.0 > 0.5575 { cloth = r.0 < 0.5605 ? Body.ink : tint.skirt * 1.32 }
                let stain: Float = style.wornHem ? 0.45 * smooth(0.55, 1, t) * smooth(-0.1, 0.8, sin(a * 3 + 0.6)) : 0
                m.colors.append(cloth + (rgb(104, 72, 62) - cloth) * stain)
                m.uvs.append(SIMD2(0, fold - 1))   // so the pleats still show in her lap
            }
        }
        // Closed underneath.
        let n = Int32(segments)
        m.points.append(V3(0, 0.36, 0)); m.colors.append(Body.ink); m.uvs.append(.zero)
        let middle = Int32(m.points.count - 1)
        for i in 0..<Int32(count - 1) { for k in 0..<n {
            let a = i * n + k, b = i * n + (k + 1) % n
            m.tris += [a, b, a + n, b, b + n, a + n]
        } }
        let low = Int32(count - 1) * n, under = Int32(m.points.count)
        for k in 0..<segments { m.points.append(m.points[Int(low) + k] * V3(0.985, 1, 0.985) + V3(0, 0.002, 0)); m.colors.append(Body.ink); m.uvs.append(SIMD2(0, m.uvs[Int(low) + k].y - 0.02)) }
        for k in 0..<n { m.tris += [under + k, under + (k + 1) % n, middle] }
        m.faceOut()
        var below = m
        if !style.top.longTop { let first = Int32((0..<count).filter { m.points[$0 * segments].y > 0.548 }.count) * n; below.tris = stride(from: 0, to: m.tris.count, by: 3).flatMap { i in m.tris[i..<i + 3].allSatisfy { $0 >= first } ? Array(m.tris[i..<i + 3]) : [] } }
        attach(below, to: hips, skirtMaterial, skirtLine)
        if !style.top.longTop {
            // Above her hips the skirt bends with her chest: the same cloth again, down to where the two meet.
            var high = Mesh(); let keep = Int32((0..<count).filter { m.points[$0 * segments].y > 0.515 }.count)
            high.points = m.points.prefix(Int(keep) * segments).map { $0 - V3(0, 0.010, 0) };   // her chest sits that much higher than it is modelled
            high.colors = Array(m.colors.prefix(high.points.count)); high.uvs = Array(m.uvs.prefix(high.points.count))
            high.tris = stride(from: 0, to: m.tris.count, by: 3).flatMap { i in m.tris[i..<i + 3].allSatisfy { $0 < keep * n } ? Array(m.tris[i..<i + 3]) : [] }
            skirtTop = true; attach(high, to: chest, plain, line); skirtTop = false
        }
        attach(stack([(0.365, 0.03, 0.03, 0.03), (0.39, 0.060, 0.050, 0.050), (0.44, 0.064, 0.054, 0.054), (0.5, 0.055, 0.048, 0.048)], color: Body.ink), to: lining, plain, nil)
    }

    /// Half-width and depth of the blouse at a height.
    let blouse: [(Float, Float, Float, Float)]
    static let sailorShape: [(Float, Float, Float, Float)] = [(0.538, 0.082, 0.078, 0.078), (0.548, 0.088, 0.085, 0.085), (0.59, 0.085, 0.083, 0.081), (0.63, 0.088, 0.081, 0.078), (0.67, 0.092, 0.074, 0.072), (0.70, 0.086, 0.063, 0.065), (0.722, 0.062, 0.050, 0.054), (0.735, 0.032, 0.035, 0.039)]
    func surface(_ x: Float, _ y: Float, front: Bool, lift: Float) -> V3 {
        var i = 0
        while i < blouse.count - 2 && y > blouse[i + 1].0 { i += 1 }
        let a = blouse[i], b = blouse[i + 1], t = min(1, max(0, (y - a.0) / (b.0 - a.0)))
        let w = mix(a.1, b.1, t), d = front ? mix(a.2, b.2, t) : mix(a.3, b.3, t)
        let x = max(-w * 0.985, min(w * 0.985, x))
        let u = abs(x) / w
        let z = d * sqrt(1 - u * u) + lift
        return V3(x + (x > 0 ? 1 : -1) * lift * u, y, front ? z : -z)
    }
    /// Cloth lying on the blouse, given by its four corners.
    func panel(_ c: [SIMD2<Float>], front: Bool, lift: Float, color: V3) -> Mesh {
        var m = Mesh(); let n = 12
        for j in 0...n { for i in 0...n {
            let u = Float(i) / Float(n), v = Float(j) / Float(n)
            // In steps: older Swift compilers give up on it as one expression.
            let top: SIMD2<Float> = c[0] * (1 - u) + c[1] * u
            let bottom: SIMD2<Float> = c[3] * (1 - u) + c[2] * u
            let p: SIMD2<Float> = top * (1 - v) + bottom * v
            m.points.append(surface(p.x, p.y, front: front, lift: lift)); m.colors.append(color); m.uvs.append(.zero)
        } }
        let w = Int32(n + 1)
        for j in 0..<Int32(n) { for i in 0..<Int32(n) { let a = j * w + i; m.tris += [a, a + 1, a + w, a + 1, a + w + 1, a + w] } }
        // Face away from the body.
        let q = cross(m.points[1] - m.points[0], m.points[Int(w)] - m.points[0])
        if (q.z > 0) != front { for i in stride(from: 0, to: m.tris.count, by: 3) { m.tris.swapAt(i + 1, i + 2) } }
        return m
    }

    /// A crease: a flat pen stroke lying on the cloth, fine at both ends.
    func crease(_ points: [V3], _ width: Float, _ color: V3, to node: SCNNode, material: SCNMaterial? = nil, out: @escaping (V3) -> V3) {
        attach(strand(points, [(0.0003, 0.0003), (width * 1.45, 0.0007), (width, 0.0007), (0.0003, 0.0003)], color: color, steps: 16, segments: 8, out: out), to: node, material ?? plain, nil)
    }
    /// Recolour a part point by point, for soft shading that stays put when she turns.
    func shaded(_ mesh: Mesh, _ amount: (V3) -> Float) -> Mesh {
        var m = mesh
        for i in m.points.indices { m.colors[i] *= amount(m.points[i]) }
        return m
    }

    /// A point on the cloth in thousandths of her height (x from the middle, y from the floor).
    func on(_ x: Float, _ y: Float, _ lift: Float, front: Bool = true) -> V3 {
        let h = y / 1025 - 0.010
        return surface(x / 892, h > 0.545 ? 0.545 + (h - 0.545) / stretch : h, front: front, lift: lift)
    }
    /// Cloth between two curves.
    func sheet(_ a: [(Float, Float)], _ b: [(Float, Float)], _ lift: Float, rows: Int32 = 56, columns: Int32 = 24, front: Bool = true, _ color: (Float, Float) -> V3) {
        var m = Mesh()
        let a = a.map { V3($0.0, $0.1, 0) }, b = b.map { V3($0.0, $0.1, 0) }
        for j in 0...rows {
            let v = Float(j) / Float(rows), p = curve(a, v), q = curve(b, v)
            for i in 0...columns {
                let c = p + (q - p) * (Float(i) / Float(columns))
                m.points.append(on(c.x, c.y, lift, front: front)); m.colors.append(color(c.x, c.y)); m.uvs.append(.zero)
            }
        }
        let w = columns + 1
        // Which way round depends on how the two curves run.
        let along = a[a.count - 1] - a[0], over = (b[0] - a[0]) + (b[b.count - 1] - a[a.count - 1])
        let flip = (over.x * along.y - over.y * along.x > 0) == front
        for j in 0..<rows { for i in 0..<columns {
            let k = j * w + i
            m.tris += flip ? [k, k + 1, k + w, k + 1, k + w + 1, k + w] : [k, k + w, k + 1, k + 1, k + w, k + w + 1]
        } }
        attach(m, to: chest, fabric, nil)
    }
    func pen(_ points: [(Float, Float)], _ width: Float, _ lift: Float, _ color: V3, front: Bool = true) {
        let path = points.map { V3($0.0, $0.1, 0) }
        crease((0...10).map { let c = curve(path, Float($0) / 10); return on(c.x, c.y, lift, front: front) }, width, color, to: chest, material: fabric) { V3($0.x, 0, $0.z) }
    }

    /// The flap of a sailor collar at the back.
    func squareCollar(fill: V3, stripe: V3) {
        func B(_ a: Float, _ b: Float, _ c: Float, _ d: Float, _ lift: Float, _ color: V3) {
            attach(panel([SIMD2(a, b), SIMD2(c, b), SIMD2(c, d), SIMD2(a, d)], front: false, lift: lift, color: color), to: chest, plain, nil)
        }
        B(-0.085, 0.737, 0.085, 0.626, 0.0035, Body.ink)
        B(-0.082, 0.737, 0.082, 0.629, 0.0050, fill)
        for (inset, w) in [(Float(0.006), Float(0.004)), (0.014, 0.004)] {
            B(-0.082 + inset, 0.634 + inset, 0.082 - inset, 0.634 + inset - w, 0.0065, stripe)
            B(-0.082 + inset, 0.725, -0.082 + inset + w, 0.634 + inset - w, 0.0065, stripe)
            B(0.082 - inset - w, 0.725, 0.082 - inset, 0.634 + inset - w, 0.0065, stripe)
        }
    }
    func buildTorso() {
        attach(shaded(stack(blouse, color: tint.cloth, steps: 8, segments: 48)) { p in
            // Darker toward the sides and under the collar, a little lighter near the hem.
            (1.06 - 0.16 * smooth(0.045, 0.092, abs(p.x)) - 0.10 * smooth(0.60, 0.68, p.y) + 0.05 * smooth(0.60, 0.55, p.y)) * drape(p, from: 0.64, to: 0.56)
        }, to: chest, plain, line)
        let fold = tint.cloth * 0.68
        for (front, x0, y0, x1, y1, x2, y2, w) in [
            (true, -0.084, 0.672, -0.070, 0.650, -0.050, 0.638, 0.0018), (true, 0.084, 0.674, 0.068, 0.654, 0.052, 0.644, 0.0018),
            (true, -0.087, 0.650, -0.078, 0.622, -0.070, 0.600, 0.0016), (true, 0.086, 0.648, 0.079, 0.618, 0.066, 0.594, 0.0017),
            (true, 0.006, 0.612, 0.015, 0.586, 0.030, 0.566, 0.0016), (true, -0.014, 0.590, -0.020, 0.574, -0.030, 0.562, 0.0012),
            (true, -0.074, 0.553, -0.062, 0.566, -0.044, 0.573, 0.0013), (true, 0.046, 0.553, 0.057, 0.572, 0.072, 0.584, 0.0014),
            (false, -0.084, 0.660, -0.066, 0.630, -0.044, 0.612, 0.0018), (false, 0.084, 0.662, 0.068, 0.634, 0.050, 0.618, 0.0018),
            (false, 0.026, 0.553, 0.040, 0.574, 0.060, 0.586, 0.0014), (false, -0.070, 0.553, -0.054, 0.568, -0.032, 0.576, 0.0013)] as [(Bool, Float, Float, Float, Float, Float, Float, Float)] {
            crease([surface(x0, y0, front: front, lift: 0.0006), surface((x0 + x1) / 2, (y0 + y1) / 2, front: front, lift: 0.0009), surface(x1, y1, front: front, lift: 0.0009), surface(x2, y2, front: front, lift: 0.0006)], w, fold, to: chest) { V3($0.x, 0, $0.z) }
        }
        let knit = rgb(55, 57, 62)
        attach(stack([(0.70, 0.038, 0.040, 0.042), (0.720, 0.028, 0.032, 0.035), (0.734, 0.0250, 0.029, 0.032), (0.738, 0.022, 0.025, 0.028)], color: knit), to: chest, plain, line)
        var neck = stack([(0.722, 0.0235, 0.0255, 0.027), (0.81, 0.0225, 0.0245, 0.027)], color: Body.skin * V3(0.86, 0.80, 0.80))
        // Behind, the parting shows hair, not neck.
        for i in neck.points.indices where style.hair == .original && !style.gathered && neck.points[i].z < -0.004 { neck.colors[i] = tint.hairDark }
        attach(neck, to: chest, plain, line)
        // Sailor collar and the knit behind it, traced from the photo.
        func hem(_ x: Float) -> Float { 766 - 0.0104 * x * x }
        sheet([(-27, 797), (-34, 777), (-27, 757), (-16, 742)], [(27, 797), (34, 777), (27, 757), (16, 742)], 0.0014) { x, y in tint.cloth * 0.94 + (knit - tint.cloth * 0.94) * smooth(-0.6, 0.6, y - hem(x)) }
        pen([(-28, 758), (-14, 764), (0, 766), (14, 764), (28, 758)], 0.0008, 0.0020, Body.ink)
        let red = Body.red * 1.10
        for s in [Float(-1), 1] {
            pen([(s * 26, 775), (s * 18, 773.5), (s * 10, 771)], 0.0004, 0.0020, Body.ink)
            func side(_ q: [(Float, Float)]) -> [(Float, Float)] { q.map { (s * $0.0, $0.1) } }
            sheet(side([(21.5, 799), (29.0, 790), (29.0, 777), (22.0, 759), (11.0, 739), (-0.5, 714)]), side([(80, 788), (74, 769), (63.5, 750.5), (48, 735), (25, 721.8), (1, 711.5)]), 0.0035) { _, _ in Body.ink }
            sheet(side([(23.5, 797), (31.0, 789), (31.0, 777), (24.0, 760), (13.0, 740), (2.0, 717)]), side([(78, 787), (72, 770), (62, 752), (47, 737), (24, 724), (3.5, 714.5)]), 0.0050) { x, y in
                // Her head and hair shade the part by the neck.
                red * (1 - 0.30 * smooth(-1, 1, y - 766 - max(0, abs(x) - 25) * 0.42))
            }
            let band: [(Float, Float)] = [(67, 776), (56, 762), (43, 751), (25, 739.5), (8.5, 729)]
            sheet(side(band.map { ($0.0 - 0.9, $0.1 + 1.5) }), side(band.map { ($0.0 + 0.9, $0.1 - 1.5) }), 0.0062, columns: 4) { _, _ in Body.navyDark * 1.15 }
            pen(side([(30, 789), (33, 792), (34.5, 796)]), 0.0005, 0.0062, Body.ink)
        }
        squareCollar(fill: Body.red, stripe: Body.navyDark)
        // Ribbon.
        let brown = rgb(84, 68, 63), z: Float = 0.084
        loose = Body.hanging(0.655, 0.600); defer { loose = nil }
        for s in [Float(-1), 1] {
            attach(strand([V3(0, 0.662, z), V3(s * 0.034, 0.671, z - 0.002), V3(s * 0.063, 0.664, z - 0.018), V3(s * 0.052, 0.646, z - 0.009), V3(s * 0.025, 0.652, z + 0.001), V3(0, 0.661, z)], [(0.0030, 0.0016), (0.0036, 0.0016), (0.0030, 0.0016)], color: brown, steps: 30) { _ in V3(0, 0.2, 1) }, to: chest, fabric, fabricLine)
            attach(strand([V3(0, 0.660, z), V3(s * 0.012, 0.634, z + 0.005), V3(s * 0.023, 0.600, z + 0.005)], [(0.0030, 0.0016), (0.0030, 0.0016)], color: brown) { _ in V3(0, 0, 1) }, to: chest, fabric, fabricLine)
        }
        attach(ball(V3(0, 0.661, z + 0.003), V3(0.0075, 0.0075, 0.006), color: brown), to: chest, fabric, fabricLine)
    }

    func buildArms() {
        for s in [Float(-1), 1] {
            let a = SCNNode(), b = SCNNode(), c = SCNNode()
            let shoulder = V3(s * 0.084, 0.690, -0.002), elbow = V3(s * 0.124, 0.570, 0.002), wrist = V3(s * 0.139, 0.470, 0.010)
            upperArm.append(a); foreArm.append(b); hand.append(c)
            let girdle = SCNNode(); collar.append(girdle)
            joint(girdle, V3(s * 0.022, 0.700, -0.002), chest)
            joint(a, shoulder, girdle); joint(b, elbow, a); joint(c, wrist, b)
            let out: (V3) -> V3 = { _ in V3(0, 0, 1) }
            let around = style.top.shortSleeves ? 28 : style.topPattern.round(28, 140)
            let upper = [shoulder + V3(-s * 0.012, 0.018, 0), shoulder + V3(s * 0.010, -0.02, 0), elbow, elbow + V3(s * 0.004, -0.022, 0)]
            let puff = style.top.puff, short = style.top.shortSleeves, sleeveColour = short ? Body.skin : tint.top
            func dyed(_ m: Mesh, _ middle: [V3]) -> Mesh {
                if style.top == .slipped { var m = m; for i in m.points.indices where m.points[i].y > 0.640 { m.colors[i] = Body.jacket }; return m }   // the coat has slid down to here
                guard style.topPattern != .plain, m.colors[0] != Body.skin, style.top != .vest, style.top != .pinafore else { return m }
                if style.topPattern == .pinstripes { return lined(m, around, 14) }
                var m = m; for i in m.points.indices { let p = m.points[i], c = curve(middle, 0.5); m.colors[i] = style.topPattern.on(m.colors[i], atan2(p.x - c.x, p.z) * 0.032, p.y * 1.02) }; return m
            }
            let upperSize: [(Float, Float)] = short ? [(0.012, 0.018), (0.027, 0.030), (0.0218, 0.0236), (0.012, 0.014)] : [(0.012, 0.018), (0.031, 0.035), (0.0275 * puff, 0.031 * puff), (0.012, 0.014)]
            let lower = [elbow + V3(-s * 0.004, 0.026, 0), elbow, V3(s * 0.134, 0.520, 0.005), wrist + V3(0, 0.018, 0), wrist + V3(0, 0.010, 0)]
            let lowerSize: [(Float, Float)] = short ? [(0.006, 0.008), (0.0212, 0.0230), (0.0205, 0.0218), (0.0160, 0.0150), (0.0140, 0.0120)] : [(0.014, 0.016), (0.0275 * puff, 0.031 * puff), (0.0280 * puff, 0.0308 * puff), (0.0250 * (1 + (puff - 1) * 0.6), 0.0275 * (1 + (puff - 1) * 0.6)), (0.018, 0.020)]
            /// Soft diagonal folds, deeper round the elbow.
            let bend: (V3) -> Float = { p in 1 + 0.075 * smooth(0.09, 0.0, abs(p.y - 0.575)) * sin(p.y * 150 + (p.x - elbow.x) * s * 40 + p.z * 45) + 0.05 * smooth(0.66, 0.70, p.y) }
            if short {
                // A bare arm is one piece from the shoulder into the hand, so no seam shows at the elbow or wrist.
                var arm = strand([upper[0], upper[1], (shoulder + elbow) / 2, elbow, V3(s * 0.134, 0.520, 0.005), wrist + V3(0, 0.014, 0), wrist + V3(0, -0.006, 0)], [(0.012, 0.018), (0.026, 0.029), (0.0238, 0.0262), (0.0212, 0.0230), (0.0200, 0.0212), (0.0160, 0.0152), (0.0130, 0.0118)], color: Body.skin, steps: 72, segments: 28, out: out)
                arm.ink = arm.points.map { smooth(0.474, 0.494, $0.y) }
                attach(shaded(arm) { _ in 0.98 }, to: a, plain, line)
            } else {
            attach(shaded(dyed(strand(upper, upperSize, color: sleeveColour, steps: 40, segments: around, out: out), upper), short ? { _ in 0.98 } : bend), to: a, plain, line)
            attach(shaded(dyed(strand(lower, lowerSize, color: sleeveColour, steps: 32, segments: around, out: out), lower)) { p in short ? 0.98 : (1 - 0.14 * smooth(0.508, 0.485, p.y)) * bend(p) }, to: b, plain, line)
            }
            /// Creases on a sleeve, from (distance along, angle around) pairs. Angle 0 points outward and a quarter turn is the front.
            func sleeve(_ path: [V3], _ size: [(Float, Float)], _ from: (Float, Float), _ to: (Float, Float), _ width: Float, _ node: SCNNode) {
                let points = (0..<5).map { i -> V3 in
                    let f = Float(i) / 4, t = mix(from.0, to.0, f), q = mix(from.1, to.1, f)
                    return curve(path, t) + V3(s * cos(q) * (curve(size.map { $0.0 }, t) + 0.0007), 0, sin(q) * (curve(size.map { $0.1 }, t) + 0.0007))
                }
                let middle = curve(path, (from.0 + to.0) / 2)
                crease(points, width, tint.top * 0.68, to: node) { V3($0.x - middle.x, 0, $0.z - middle.z) }
            }
            if short {
                // A loose sleeve to above the elbow.
                let half = [upper[0], curve(upper, 0.20), curve(upper, 0.38), curve(upper, 0.56), curve(upper, 0.565)]
                attach(shaded(dyed(strand(half, [(0.012, 0.018), (0.0320, 0.0360), (0.0345, 0.0390), (0.0365, 0.0415), (0.0240, 0.0270)], color: tint.top, steps: 40, segments: 36, out: out), half), bend), to: a, plain, line)
                let near = curve(upper, 0.52)
                attach(strand((0...20).map { let q = Float($0) / 20 * 2 * .pi; return near + V3(cos(q) * 0.0368, 0, sin(q) * 0.0418) }, [(0.0008, 0.0008), (0.0008, 0.0008)], color: tint.top * 0.62, steps: 40, segments: 6) { $0 - near }, to: a, plain, nil)
            } else {
            // Pulled from the armpit, bunched at the elbow, gathered into the cuff.
            for f in [(0.34, 2.7, 0.46, 1.5, 0.0017), (0.42, 2.9, 0.58, 1.9, 0.0014), (0.36, 3.6, 0.48, 4.7, 0.0016), (0.66, 0.5, 0.60, 1.7, 0.0014), (0.64, 5.8, 0.58, 4.8, 0.0013)] as [(Float, Float, Float, Float, Float)] {
                sleeve(upper, upperSize, (f.0, f.1), (f.2, f.3), f.4, a)
            }
            for f in [(0.30, 2.6, 0.38, 1.3, 0.0016), (0.40, 0.3, 0.34, 1.2, 0.0013), (0.75, 0.9, 0.60, 0.7, 0.0015), (0.75, 1.7, 0.62, 1.9, 0.0016), (0.75, 2.5, 0.64, 2.4, 0.0013), (0.75, 0.1, 0.63, -0.1, 0.0014), (0.75, 4.2, 0.62, 4.0, 0.0015), (0.75, 5.1, 0.63, 5.3, 0.0014), (0.32, 3.8, 0.38, 4.9, 0.0014)] as [(Float, Float, Float, Float, Float)] {
                sleeve(lower, lowerSize, (f.0, f.1), (f.2, f.3), f.4, b)
            }
            let cuff = man ? stack([(0.452, 0.020, 0.022, 0.022), (0.454, 0.0246, 0.0275, 0.0275), (0.485, 0.0250, 0.0280, 0.0280), (0.488, 0.019, 0.021, 0.021)], x: wrist.x, z: wrist.z, color: tint.cuff, segments: around) : stack([(0.454, 0.017, 0.019, 0.019), (0.456, 0.0212, 0.024, 0.024), (0.485, 0.0222, 0.025, 0.025), (0.488, 0.017, 0.019, 0.019)], x: wrist.x, z: wrist.z, color: tint.cuff, segments: around)
            if !short { attach(style.top == .suit ? dyed(cuff, [wrist, wrist]) : cuff, to: b, plain, line) }
            }
            if style.top == .track {
                for (path, size, node, r) in [(upper, upperSize, a, (Float(0.24), Float(0.66))), (lower, lowerSize, b, (0.25, 0.72))] {
                    for d in [Float(-0.16), 0.16] {
                        let line = (0...6).map { k -> V3 in let t = mix(r.0, r.1, Float(k) / 6); return curve(path, t) + V3(s * cos(d) * (curve(size.map { $0.0 }, t) + 0.0006), 0, sin(d) * (curve(size.map { $0.1 }, t) + 0.0006)) }
                        attach(strand(line, [(0.0026, 0.0009), (0.0026, 0.0009)], color: rgb(218, 214, 206), steps: 20, segments: 8) { _ in V3(s, 0, 0) }, to: node, plain, nil)
                    }
                }
            }
            finishSleeve(s, wrist, a, b, at: { curve(upper, $0) }); finishCoat(s, wrist, a, b) { curve(upper, $0) }
            for y in style.top == .sailor ? [Float(0.466), 0.476] : style.top == .scarf ? [Float(0.465), 0.476] : [] {
                attach(stack([(y - 0.0036, 0.0222, 0.0250, 0.0250), (y, 0.0236, 0.0264, 0.0264), (y + 0.0036, 0.0222, 0.0250, 0.0250)], x: wrist.x, z: wrist.z, color: style.top == .scarf ? rgb(136, 54, 62) : Body.red), to: b, plain, nil)
            }
            // Relaxed hand, traced from the photo. `h` is (toward the back of the hand, height, toward the thumb), in thousandths.
            func h(_ back: Float, _ y: Float, _ thumb: Float) -> V3 { V3(wrist.x + s * back / 1000, y / 1000, wrist.z + thumb / 1000) }
            let flat: (V3) -> V3 = { _ in V3(1, 0, 0) }
            let digits: [(Float, Float, Float, Float, Float)] = [(12.5, 7.5, 5.0, 367, 1.0), (4.5, 7.0, 3.0, 361, 1.0), (-4.0, 5.5, 0.5, 366, 0.96), (-11.5, 4.0, -2.0, 378, 0.86)]
            func bone(_ p: V3) -> V3 { handSize(grip.count, slimArm(p) * slim) - rest[ObjectIdentifier(c)]! }
            let knuckles = digits.flatMap { d in [h(d.1, 409, d.0), h(d.1 + 0.4, mix(409, d.3, 0.42), d.0), h(mix(d.1, d.2, 0.6), mix(409, d.3, 0.72), d.0)].map(bone) } + [bone(h(-3, 442, 11)), bone(h(-11.5, 417, 18))]
            let bends = Body.grasp(knuckles), skin = Body.toon(bends), edge = Body.outline(bends, width: 0.0013)
            grip.append([skin, edge])
            attach(strand([h(1, 468, 0), h(2, 446, 1), h(3.5, 426, 1), h(6, 408, 0.5), h(6, 401, 0.5)], [(0.0130, 0.0110), (0.0155, 0.0122), (0.0180, 0.0118), (0.0175, 0.0072), (0.0130, 0.0040)], color: palm, steps: 24, segments: 28, out: flat), to: c, skin, edge)
            for (n, (z, base, tip, end, size)) in digits.enumerated() {
                attach(strand([h(base, 414, z), h(base + 0.8, mix(414, end, 0.45), z * 1.03), h(mix(base, tip, 0.6), mix(414, end, 0.8), z * 0.98), h(tip, end, z * 0.92)],
                              [(0.0046 * size, 0.0052 * size), (0.0045 * size, 0.0043 * size), (0.0036 * size, 0.0034 * size), (0.0012, 0.0012)], color: palm, steps: 30, segments: 16, out: flat).swinging { _ in Float(n + 1) }, to: c, skin, edge)
            }
            attach(strand([h(-1, 448, 9), h(-7, 432, 15), h(-11.5, 417, 18), h(-14.5, 404, 18), h(-15.5, 397, 17.5)], [(0.0080, 0.0070), (0.0072, 0.0066), (0.0056, 0.0054), (0.0046, 0.0044), (0.0014, 0.0014)], color: palm, steps: 22, segments: 18, out: flat).swinging { _ in 5 }, to: c, skin, edge)
        }
    }

    func buildHead() {
        // Height and half-width, then depth in front and behind: Original's from the photo, the others' from the sheet.
        // Cheeks stay full to just under the eyes, then curve in quickly to a small, soft chin.
        // Men have a broader chin and a squarer jaw.
        // The chin apart from the rest, so that older Swift compilers can manage it.
        let chin: [(Float, Float, SIMD2<Float>, SIMD2<Float>)] = man ? [
            (0.7730, 0.0190, [0.064, -0.028], [0.068, -0.020]), (0.7760, 0.0345, [0.070, -0.010], [0.074, -0.008]), (0.7840, 0.0490, [0.0765, 0.020], [0.081, 0.006]),
            (0.7940, 0.0610, [0.0825, 0.050], [0.087, 0.022]), (0.8070, 0.0700, [0.087, 0.070], [0.0895, 0.038])] : [
            (0.7750, 0.0060, [0.064, -0.028], [0.068, -0.020]), (0.7775, 0.0205, [0.070, -0.010], [0.074, -0.008]), (0.7840, 0.0372, [0.0765, 0.020], [0.081, 0.006]),
            (0.7940, 0.0525, [0.0825, 0.050], [0.087, 0.022]), (0.8070, 0.0655, [0.087, 0.070], [0.0895, 0.038])]
        let rest: [(Float, Float, SIMD2<Float>, SIMD2<Float>)] = [
            (0.8220, 0.0745, [0.0895, 0.080], [0.0895, 0.055]),
            (0.8400, 0.0790, [0.091, 0.088], [0.090, 0.070]), (0.8600, 0.0800, [0.092, 0.095], [0.091, 0.086]), (0.9000, 0.0800, [0.090, 0.098], [0.092, 0.094]),
            (0.9400, 0.0700, [0.076, 0.085], [0.078, 0.083]), (0.9700, 0.0450, [0.048, 0.055], [0.048, 0.055]), (0.9820, 0.0060, [0.008, 0.010], [0.008, 0.010])]
        let rows = chin + rest
        var m = stack(rows.map { r in let d = style.hair == .original ? r.2 : r.3; return (r.0, r.1, d.x, d.y) }, color: V3(1, 1, 1), steps: 8, segments: 96)
        for i in m.points.indices {
            var p = m.points[i]
            if p.z > 0 {
                // A flatter front carries the drawing better, with a small nose.
                if style.hair != .original {
                    // A pointed nose: a long slope down to the tip, then sharply back in.
                    let d = p.y - 0.823, slope = d > 0 ? exp(-d / 0.013) : exp(-(d / 0.0065) * (d / 0.0065))
                    p.z += 0.015 * slope * exp(-(p.x / 0.0085) * (p.x / 0.0085))
                    m.points[i] = p; m.uvs[i] = SIMD2((p.x + 0.1) / 0.2, 1 - (p.y - 0.75) / 0.2)
                    if p.z <= 0.01 { m.uvs[i] = SIMD2(0.02, 0.98) }
                    continue
                }
                let u = p.x / 0.03, v = (p.y - 0.818) / 0.012
                p.z += 0.010 * exp(-(p.x / 0.009) * (p.x / 0.009) - v * v) - 0.001 * exp(-u * u)
                m.points[i] = p
            }
            // The back of the head reads plain skin from the picture's lower corner.
            m.uvs[i] = p.z > 0.01 ? SIMD2((p.x + 0.1) / 0.2, 1 - (p.y - 0.75) / 0.2) : SIMD2(0.02, 0.98)
        }
        // From the chin the jaw climbs toward the ears.
        m.points = m.points.map { V3($0.x, $0.y + 0.024 * smooth(0.830, 0.778, $0.y) * smooth(0.066, -0.010, $0.z), $0.z) }
        attach(m, to: head, faceMaterial, line)
        if style.hair != .original {
            for s in [Float(-1), 1] {
                // Leaning back, with a fold inside.
                let c = V3(s * 0.086, 0.843, -0.026)
                attach(strand([c + V3(-s * 0.003, -0.028, 0.006), c + V3(-s * 0.001, -0.019, 0.005), c + V3(0, 0.004, -0.001), c + V3(0, 0.020, -0.005), c + V3(-s * 0.002, 0.028, -0.006)], [(0.002, 0.002), (0.0070, 0.006), (0.0125, 0.008), (0.0115, 0.007), (0.002, 0.002)], color: Body.skin, steps: 28, segments: 24) { _ in V3(s, 0, 0) }, to: head, plain, line)
                crease([c + V3(s * 0.0088, -0.012, 0.001), c + V3(s * 0.0092, 0.000, -0.005), c + V3(s * 0.0088, 0.012, -0.007), c + V3(s * 0.0080, 0.018, -0.001), c + V3(s * 0.0078, 0.013, 0.005)], 0.0011, Body.skin * V3(0.70, 0.54, 0.52), to: head) { _ in V3(s, 0, 0) }
            }
            return
        }
        for s in [Float(-1), 1] { attach(ball(V3(s * 0.081, 0.838, -0.012), V3(0.008, 0.021, 0.015), color: Body.skin), to: head, plain, line) }
    }
}
