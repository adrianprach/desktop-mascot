import SceneKit
import simd

/// Small things she does when nobody asks anything of her. Those with a desk or a stretch in them happen on the chair.
enum Habit: String, CaseIterable {
    case sigh, tilt, twirl, fiddle, phone, lean, examine, turn, stare, can, shiver, nails
    case reach, prop, pen, steeple, trace, rest
    case paper, study, clock
    case listen, popcorn
    /// Only for companions.
    case scratch, sniff, water, acorn
    /// The ones that come unasked, for whoever they suit. Listening and popcorn go with your music and films.
    static let little = allCases.filter { $0 != .listen && $0 != .popcorn }
    private static let wild: [Habit] = [.scratch, .sniff, .water, .acorn]
    /// Twirling hair and checking nails are only offered to the women. A companion has paws, so it does its own.
    func suits(_ who: Gender) -> Bool {
        if who == .companion { return Habit.wild.contains(self) || [.sigh, .tilt, .stare, .shiver, .study, .clock, .listen, .popcorn].contains(self) }
        return !Habit.wild.contains(self) && (who == .female || (self != .twirl && self != .nails))
    }
    func label(_ who: Gender) -> String {
        switch self {
        case .sigh: "Sigh"
        case .tilt: "Tilt \(who.Their) Head"
        case .twirl: "Twirl \(who.Their) Hair"
        case .fiddle: who == .male ? "Straighten His Collar" : "Fiddle with Her Bow"
        case .phone: "Look at \(who.Their) Phone"
        case .lean: "Lean In"
        case .examine: "Examine a Marble"
        case .turn: "Turn a Marble Over"
        case .stare: "Zone Out"
        case .can: "Have a Warm Drink"
        case .shiver: who == .companion ? "Shake Himself" : "Shiver"
        case .nails: "Check \(who.Their) Nails"
        case .reach: "Stretch on the Chair"
        case .prop: "Rest \(who.Their) Chin"
        case .pen: "Tap a Pen"
        case .steeple: "Press \(who.Their) Fingertips"
        case .trace: "Trace the Desk"
        case .rest: "Slump on the Desk"
        case .paper: "Read the Newspaper"
        case .study: who == .companion ? "Read a Book" : "Study"
        case .clock: "Show the Clock"
        case .listen: who == .companion ? "Drum on His Belly" : "Listen to Music"
        case .popcorn: who == .companion ? "Eat Honey" : "Eat Popcorn"
        case .scratch: "Scratch an Ear"
        case .sniff: "Sniff the Air"
        case .water: "Water His Moss"
        case .acorn: "Find an Acorn"
        }
    }
    var seated: Bool { [.reach, .prop, .pen, .steeple, .trace, .rest, .paper, .study, .popcorn].contains(self) }
    var desk: Bool { seated && self != .reach && self != .paper && self != .popcorn }
    var length: Float {
        switch self {
        case .sigh: 4.2
        case .tilt, .lean: 4.5
        case .reach: 4
        case .paper: 18
        case .study: 24
        case .listen: 12
        case .popcorn: 16
        case .phone, .rest, .prop: 11
        case .stare, .can, .pen: 9
        default: 7
        }
    }

    /// One arm: swing, out, elbow, elbow out, then palm, lift, wrist and how closed the hand is.
    typealias Arm = SIMD8<Float>
    /// Solved so that each hand lands on its spot. Solve again rather than guess if arm lengths change.
    static var arms: [String: [Arm]] = [
        "can": [[0.350, 0.402, 2.312, 1.475, 1.523, 0.270, 0.614, 1.400], [0.354, 0.397, 2.315, 1.508, 1.539, 0.320, 0.645, 1.400]],
        "examine": [[1.030, 0.404, 1.620, 0.543, 1.342, 0.015, -0.100, 2.000], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]],
        "fiddle": [[0.248, 0.431, 0.890, -1.569, -1.330, 1.000, -0.755, 2.200], [0.220, 0.469, 0.757, -1.628, -1.227, 1.000, -0.591, 2.200]],
        "nails": [[0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000], [0.354, 0.564, 1.833, -0.341, 0.958, 0.507, -0.487, 1.000]],
        "pen": [[1.141, 0.004, 1.435, -1.070, -1.243, 1.000, -1.000, 1.900], [1.183, 0.216, 0.271, -0.307, -1.524, 0.017, 0.291, 0.600]],
        "paper": [[0.299, 0.528, 1.122, -0.065, 0.405, 0.757, -0.666, 1.100], [0.277, 0.539, 1.169, -0.047, 0.605, 0.524, -0.722, 1.100]],
        "shut": [[0.468, 0.444, 0.976, -1.529, -0.986, 0.458, 0.235, 1.100], [0.462, 0.448, 0.984, -1.565, -1.007, 0.416, 0.235, 1.100]],
        "low": [[0.433, 0.467, 0.575, -0.186, 0.016, 0.747, -0.470, 1.100], [0.423, 0.467, 0.594, -0.200, 0.028, 0.730, -0.447, 1.100]],
        "clock": [[0.398, 0.400, 1.030, -1.710, -1.330, 0.447, 0.387, 1.000], [0.392, 0.384, 1.042, -1.727, -1.330, 0.431, 0.364, 1.000]],
        "study": [[1.293, 0.009, 0.170, -0.712, -1.137, -0.182, 0.197, 1.700], [1.181, 0.320, 0.297, -0.140, -1.326, -0.016, 0.290, 0.600]],
        "phone": [[0.429, 0.543, 1.097, -0.817, 0.132, 0.625, -0.795, 1.000], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]],
        "prop": [[1.395, -0.233, 2.396, 0.818, 0.690, 0.130, 0.263, 1.400], [1.286, 0.008, 0.063, -0.723, -1.700, 0.035, 0.232, 0.600]],
        "reach": [[-0.043, 2.801, 0.004, 0.661, -0.123, 0.028, 0.333, 0.800], [-0.036, 2.900, 0.000, 0.481, -0.113, 0.020, 0.367, 0.800]],
        "rest": [[1.014, 2.077, 0.752, 1.793, 1.019, 0.194, 0.131, 0.600], [1.010, 1.981, 2.304, -0.750, -1.556, -0.073, 0.172, 0.600]],
        "shiver": [[0.640, 0.151, 0.159, -1.663, -1.007, 0.063, 0.075, 1.000], [0.691, 0.117, 0.110, -1.444, -0.998, 0.097, 0.093, 1.000]],
        "sip": [[0.869, 0.297, 2.206, 0.748, 0.840, -0.114, 0.387, 1.400], [0.870, 0.324, 2.201, 0.692, 0.762, -0.171, 0.332, 1.400]],
        "steeple": [[1.218, 0.031, 1.358, -0.525, -0.888, 1.000, -0.897, 0.300], [1.268, -0.036, 0.577, -1.273, -1.256, 0.969, 0.414, 0.300]],
        "trace": [[1.093, 0.137, 0.392, -0.451, -1.623, -0.177, 0.111, 1.400], [1.091, 0.128, 0.355, -0.390, -1.601, -0.094, 0.187, 1.400]],
        "turn": [[0.332, 0.425, 0.676, -1.402, -1.026, 0.919, 0.080, 2.200], [0.339, 0.402, 0.703, -1.340, -0.787, 0.858, -0.359, 2.200]],
        "twirl": [[0.339, 0.580, 2.450, 0.057, 0.552, 0.360, 0.058, 2.600], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]],
        "ear": [[1.061, 0.941, 2.525, -0.375, -0.387, 0.460, 0.613, 0.700], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]],
        "tub": [[0.505, 0.826, 0.745, -1.490, -0.423, 0.387, 0.329, 1.100], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]],
        "dip": [[0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000], [0.915, 1.136, 1.471, -0.712, 0.272, -0.600, -0.621, 1.800]],
        "bite": [[0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000], [0.814, 0.828, 2.076, 0.333, 1.281, 0.409, -0.394, 1.800]],
        "nape": [[1.616, 0.660, 2.511, 0.227, -0.874, 0.078, 0.042, 0.700], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]],
        "bridge": [[1.010, 0.434, 2.268, 0.654, 1.559, 0.106, -0.015, 3.400], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]],
        "wag": [[0.255, 0.471, 2.155, -0.064, -1.069, -0.088, 0.800, 3.600], [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000]],
    ]

    /// The thumb's two joints, folded over a fist.
    static let thumb = [V3(0.8, 0, -0.3), V3(0, 0, 0)]

    /// Her pose and face `time` seconds into it.
    func shape(_ t: inout Pose, _ e: inout Expression, time: Float, clock: Float, peek: Float = 0) {
        func take(_ i: Int, _ name: String, _ other: String? = nil, _ mix: Float = 0) {
            guard var a = Habit.arms[name]?[i] else { return }
            if let other, let b = Habit.arms[other]?[i] { a += (b - a) * mix }
            t.armSwing[i] = a[0]; t.armOut[i] = a[1]; t.elbow[i] = a[2]; t.elbowOut[i] = a[3]; t.palm[i] = a[4]; t.lift[i] = a[5]; t.wrist[i] = a[6]; t.curl[i] = a[7]
        }
        func both(_ name: String) { take(0, name); take(1, name) }
        func during(_ a: Float, _ b: Float, _ soft: Float = 0.5) -> Float { smooth(a, a + soft, time) * (1 - smooth(b, b + soft, time)) }
        if ![.tilt, .lean, .clock].contains(self) { t.headYaw = 0; t.headPitch = 0; t.yaw *= 0.4; e.gaze = .zero }
        switch self {
        case .sigh:
            // A breath in, then everything drops.
            let full = during(0.1, 1.1), out = smooth(1.2, 1.9, time) * (1 - smooth(3.3, 4.1, time))
            t.lean += -0.05 * full + 0.15 * out; t.headPitch = -0.10 * full + 0.28 * out; t.armOut += SIMD2(repeating: 0.05 * full); t.armSwing += SIMD2(repeating: 0.16 * out)
            e.mouth = out > 0.3 && time < 2.7 ? 0.35 : 0; e.lid = out > 0.3 && time < 3 ? 0.8 : 0; e.gaze = SIMD2(0, -0.5)
        case .tilt:
            let on = during(0, 3.9, 0.35)
            t.headRoll = 0.30 * on; t.lean += 0.03 * on; t.roll += 0.02 * on
        case .twirl:
            take(0, "twirl"); t.point[0] = 1
            t.wrist[0] += sin(clock * 4.2) * 0.22; t.lift[0] += cos(clock * 4.2) * 0.20
            t.headRoll = -0.09; t.headPitch = 0.03; t.yaw = 0.12; e.gaze = SIMD2(0.75, 0.5)
        case .fiddle:
            both("fiddle"); let tug = sin(clock * 3.4) * 0.05 * during(0.8, 6)
            t.elbow += SIMD2(tug, -tug); t.wrist += SIMD2(tug, tug) * 1.6; t.point = SIMD2(repeating: 0.4)
            t.headPitch = 0.26; e.gaze = SIMD2(0, -1)
        case .phone:
            take(0, "phone"); let flick = powf(max(0, sin(clock * 1.7)), 6)
            t.lift[0] += flick * 0.05; t.headPitch = 0.20 + flick * 0.01; t.headYaw = -0.16; t.headRoll = -0.04; e.gaze = SIMD2(-0.5, -1)
        case .scratch, .sniff, .water, .acorn: break   // see Bram.swift
        case .lean:
            let on = during(0, 3.8, 0.45)
            t.armSwing = SIMD2(repeating: -0.433); t.armOut = SIMD2(repeating: -0.020); t.elbow = SIMD2(repeating: -0.090); t.elbowOut = SIMD2(repeating: -0.796)
            t.wrist = SIMD2(0.55, 0.75); t.curl = SIMD2(repeating: 1.5)
            t.lean = 0.46 * on; t.headPitch = -0.12 * on; t.headRoll = 0.12 * on; t.yaw += 0.38 * on; t.headYaw -= 0.22 * on; e.wide = 0.25
        case .examine:
            take(0, "examine"); t.point[0] = 0.3; t.wrist[0] += sin(clock * 1.6) * 0.10
            t.lean += 0.08; t.headPitch = 0.02; t.headYaw = -0.20; t.headRoll = -0.08; e.gaze = SIMD2(-0.75, 0.25); e.lid = 0.35
        case .turn:
            both("turn"); let s = sin(clock * 2.6) * 0.07
            t.wrist += SIMD2(s, -s); t.lift += SIMD2(s, s); t.point = SIMD2(repeating: 0.3); t.headPitch = 0.24; e.gaze = SIMD2(0, -1)
        case .stare:
            // Nobody home, and then a little start.
            t.headRoll = 0.02; t.headPitch = 0.02; t.yaw = 0; e.gaze = SIMD2(0, 0.25); e.mouth = time > 2.5 && time < 7.6 ? 0.1 : 0; e.wide = time > 7.6 && time < 8.3 ? 1 : 0
        case .can:
            let sip = during(2.4, 4.4, 0.7)
            take(0, "can", "sip", sip); take(1, "can", "sip", sip)
            t.headPitch = 0.14 - 0.20 * sip; e.gaze = SIMD2(0, -0.75); e.lid = sip > 0.6 ? 1 : 0; e.happy = time > 5.4 && time < 7.4; e.smile = time > 5.2 ? 0.8 : 0
        case .shiver:
            both("shiver"); let shake = during(0.4, 6)
            t.roll = sin(clock * 41) * 0.007 * shake; t.lean = 0.12; t.headPitch = 0.20; t.headRoll = sin(clock * 37) * 0.012 * shake
            t.thigh = .zero; t.knee = SIMD2(repeating: 0.06); t.tilt = 0; e.lid = time.truncatingRemainder(dividingBy: 3) < 1.4 ? 1 : 0; e.gaze = SIMD2(0, -0.5)
        case .nails:
            take(1, "nails"); t.point[1] = 0.6; t.wrist[1] += sin(clock * 1.5) * 0.12
            t.headYaw = 0.30; t.headPitch = 0.10; t.headRoll = 0.05; t.lean -= 0.02; e.gaze = SIMD2(0.75, -0.5)
        case .reach:
            let up = during(0.1, 3, 0.7)
            for i in 0..<2 { let was: Arm = [t.armSwing[i], t.armOut[i], t.elbow[i], t.elbowOut[i], t.palm[i], t.lift[i], t.wrist[i], t.curl[i]]; if up > 0.02 { take(i, "reach") }; let a: Arm = [t.armSwing[i], t.armOut[i], t.elbow[i], t.elbowOut[i], t.palm[i], t.lift[i], t.wrist[i], t.curl[i]], b = was + (a - was) * up; t.armSwing[i] = b[0]; t.armOut[i] = b[1]; t.elbow[i] = b[2]; t.elbowOut[i] = b[3]; t.palm[i] = b[4]; t.lift[i] = b[5]; t.wrist[i] = b[6]; t.curl[i] = b[7] }
            t.lean = -0.08 * up; t.roll = 0; t.twist = 0; t.headRoll = 0.10 * up; t.headPitch = -0.12 * up; e.lid = up > 0.5 ? 1 : 0; e.smile = up > 0.5 ? 0.5 : 0
        case .prop:
            both("prop"); t.lean = 0.27; t.headPitch = -0.02; t.headRoll = -0.17; t.headYaw = 0.10; e.gaze = SIMD2(0.75, 0.25)
        case .pen:
            both("pen"); let tap = powf(max(0, sin(clock * 5)), 4) * 0.10
            t.lift[0] += tap; t.lean = 0.24; t.headPitch = 0.08; t.headRoll = 0.04; e.gaze = clock.truncatingRemainder(dividingBy: 5) < 2.5 ? SIMD2(0.25, -1) : SIMD2(0.5, 0.75)
        case .steeple:
            both("steeple"); let tap = powf(max(0, sin(clock * 3)), 8) * 0.05
            t.elbowOut += SIMD2(repeating: tap); t.lean = 0.25; t.headPitch = 0.08; t.point = SIMD2(repeating: 0.8); e.gaze = SIMD2(0, 0.25)
        case .trace:
            both("trace"); let a = clock * 2.2
            t.armSwing[0] += sin(a) * 0.035; t.elbowOut[0] += cos(a) * 0.07; t.point = SIMD2(repeating: 1)
            t.lean = 0.20; t.headPitch = 0.30; e.gaze = SIMD2(-0.25, -1)
        case .rest:
            both("rest"); t.lean = 1.00 + sin(clock * 1.5) * 0.008; t.headPitch = -0.24; t.headRoll = 0.10; e.gaze = SIMD2(0, 0.25); e.lid = clock.truncatingRemainder(dividingBy: 6) < 2.2 ? 1 : 0
        case .paper:
            // Reading along the lines, now and then folding the paper in to turn a page, and lowering it to look at you.
            let turn = [Float(5), 11.5].reduce(0) { $0 + smooth($1, $1 + 0.7, time) * (1 - smooth($1 + 0.9, $1 + 1.7, time)) }
            for i in 0..<2 { if peek > 0.01 { take(i, "paper", "low", peek) } else { take(i, "paper", "shut", turn) } }
            t.lean = 0.02; t.headPitch = 0.16 * (1 - peek) - 0.02; t.headRoll = 0.03 * sin(clock * 0.6)
            let line = (clock * 0.5).truncatingRemainder(dividingBy: 1); e.gaze = SIMD2(line < 0.33 ? -0.5 : line < 0.66 ? 0 : 0.5, -0.75)
            e.smile = peek > 0.5 ? 0.5 : 0
        case .study:
            both("study"); let across = (clock / 4).truncatingRemainder(dividingBy: 1), pause = clock.truncatingRemainder(dividingBy: 13) > 10.5
            if !pause { t.elbowOut[0] += (across - 0.5) * 0.16 + sin(clock * 15) * 0.012; t.elbow[0] += sin(clock * 19) * 0.012 }
            t.lean = 0.27; t.headPitch = pause ? 0.02 : 0.24; t.headRoll = pause ? -0.08 : 0.05; e.gaze = pause ? SIMD2(0.5, 0.75) : SIMD2(0.25, -1)
        case .clock:
            both("clock"); let tick = powf(max(0, sin(clock * .pi)), 12)
            t.headRoll = 0.10 + tick * 0.03; t.headPitch += 0.04; e.smile = 0.5
        case .listen:
            // One hand to the headphones, eyes shut, rocking from side to side.
            let on = during(0.1, 10.8, 0.6), sway = sin(clock * .pi * 1.5), hold = during(0.3, 4.6, 0.6)
            if hold > 0.02, let a = Habit.arms["ear"]?[0] {
                t.armSwing[0] += (a[0] - t.armSwing[0]) * hold; t.armOut[0] += (a[1] - t.armOut[0]) * hold; t.elbow[0] += (a[2] - t.elbow[0]) * hold; t.elbowOut[0] += (a[3] - t.elbowOut[0]) * hold
                t.palm[0] = a[4] * hold; t.lift[0] = a[5] * hold; t.wrist[0] = a[6] * hold; t.curl[0] = 1 + (a[7] - 1) * hold
            }
            t.roll = sway * 0.030 * on; t.headRoll = sway * 0.09 * on; t.headPitch = (0.05 + 0.03 * abs(sway)) * on; t.tilt = sway * 0.02 * on
            t.knee = SIMD2(max(0, sway), max(0, -sway)) * 0.22 * on; t.thigh = t.knee * -0.5
            e.lid = on > 0.6 && time < 9 ? 1 : 0; e.smile = 0.6
        case .popcorn:
            // The tub in one arm, a handful every few seconds, eyes on the screen.
            let bite = time.truncatingRemainder(dividingBy: 4), up = smooth(0.9, 1.6, bite) * (1 - smooth(2.1, 2.8, bite))
            take(0, "tub"); take(1, "dip", "bite", up)
            t.lean = 0.02; t.headPitch = -0.08 + 0.04 * up; t.headRoll = 0.03 * sin(clock * 0.5); e.gaze = SIMD2(0.25, 0.5)
            e.mouth = bite > 1.6 && bite < 2.1 ? 0.45 : bite > 2.4 && bite < 3.6 && sin(clock * 13) > 0 ? 0.12 : 0; e.wide = time > 12 && time < 13.2 ? 1 : 0
        }
    }
}

/// The things she picks up and the little desk. Each is only there while she needs it.
final class Props {
    let node = SCNNode()
    /// Height of the desk, in body heights.
    static let top: Float = 0.366
    private let phone = SCNNode(), can = SCNNode(), marble = SCNNode(), pen = SCNNode(), desk = SCNNode(), book = SCNNode(), paper = SCNNode(), watch = SCNNode(), tub = SCNNode()
    private var here: [Float] = [0, 0, 0, 0, 0, 0, 0, 0, 0]
    var items: [SCNNode] { [phone, can, marble, pen, desk, book, paper, watch, tub] }
    /// What the clock shows: how much of a countdown is left, or the time of day.
    var dial: Float?, now = Date()
    private var drawn = -1
    private let wings = [SCNNode(), SCNNode()], face = SCNNode(geometry: SCNPlane(width: 0.080, height: 0.080))
    var showing: Int { items.filter { !$0.isHidden }.count }
    init() {
        func add(_ m: Mesh, _ n: SCNNode, _ width: Float = 0.0014) {
            for mat in [Body.toon(""), Body.outline("", width: width)] { let g = m.geometry(origin: .zero, outline: mat.cullMode == .front); g.materials = [mat]; n.addChildNode(SCNNode(geometry: g)) }
            n.isHidden = true; node.addChildNode(n)
        }
        var m = Mesh()
        m.box(.zero, V3(0.0215, 0.0440, 0.0036), rgb(92, 98, 118)); m.box(V3(0, 0, 0.0030), V3(0.0193, 0.0405, 0.0012), rgb(176, 208, 224)); m.box(V3(-0.0115, 0.032, -0.0038), V3(0.0055, 0.0065, 0.0012), rgb(58, 62, 78))
        add(m, phone)
        func tin(_ rows: [(Float, Float, V3)]) -> Mesh { skinRings(rows.map { Ring(c: V3(0, $0.0, 0), side: V3(1, 0, 0), out: V3(0, 0, 1), w: $0.1, front: $0.1, back: $0.1, color: $0.2) }, segments: 32) }
        let metal = rgb(196, 196, 202), amber = rgb(204, 122, 58), cream = rgb(240, 222, 190)
        add(tin([(-0.0335, 0.016, metal), (-0.032, 0.0195, metal), (-0.029, 0.0205, metal), (-0.0285, 0.0205, amber), (-0.006, 0.0205, amber), (-0.0055, 0.0205, cream), (0.008, 0.0205, cream), (0.0085, 0.0205, amber), (0.027, 0.0205, amber), (0.0275, 0.0205, metal), (0.031, 0.0185, metal), (0.0325, 0.016, metal)]), can)
        m = ball(.zero, V3(repeating: 0.0105), color: rgb(98, 160, 178)); m.add(ball(V3(-0.003, 0.004, 0.0066), V3(repeating: 0.0036), color: rgb(226, 244, 246))); add(m, marble, 0.0011)
        add(tin([(-0.036, 0.0006, rgb(60, 56, 64)), (-0.030, 0.0026, rgb(206, 200, 196)), (-0.0295, 0.0030, rgb(64, 84, 124)), (0.030, 0.0030, rgb(64, 84, 124)), (0.0305, 0.0030, rgb(206, 200, 196)), (0.037, 0.0024, rgb(206, 200, 196))]), pen, 0.0010)
        m = Mesh(); let wood = rgb(186, 146, 106), dark = rgb(104, 100, 108)
        m.box(V3(0, Props.top - 0.008, 0.196), V3(0.205, 0.008, 0.108), wood); m.box(V3(0, Props.top - 0.030, 0.196), V3(0.185, 0.0145, 0.092), wood * 0.88)
        for s in [Float(-1), 1] {
            for z in [Float(0.108), 0.284] { m.box(V3(s * 0.182, (Props.top - 0.05) / 2, z), V3(0.0070, (Props.top - 0.05) / 2, 0.0070), dark) }
            m.box(V3(s * 0.182, 0.050, 0.196), V3(0.0050, 0.0050, 0.084), dark)
        }
        add(m, desk, 0.0019)
        m = Mesh(); m.box(V3(0.048, Props.top + 0.0025, 0.212), V3(0.062, 0.0025, 0.046), rgb(244, 240, 230)); m.box(V3(0.048, Props.top + 0.0052, 0.212), V3(0.0012, 0.0008, 0.046), rgb(170, 160, 160)); add(m, book, 0.0011)
        // Two leaves joined at the fold. Each runs from the fold (x = 0) to the edge she holds.
        for (i, wing) in wings.enumerated() {
            m = Mesh(); m.box(V3(Props.leaf / 2, 0, 0), V3(Props.leaf / 2, 0.100, 0.0016), rgb(236, 230, 216))
            for mat in [Body.toon(""), Body.outline("", width: 0.0014)] { let g = m.geometry(origin: .zero, outline: mat.cullMode == .front); g.materials = [mat]; wing.addChildNode(SCNNode(geometry: g)) }
            for inside in [false, true] {
                let page = SCNNode(geometry: SCNPlane(width: CGFloat(Props.leaf) - 0.006, height: 0.192)), out: Float = (i == 1) == inside ? -1 : 1
                page.geometry!.materials = [Props.print(Press.page(front: i == 1 && !inside, back: i == 0 && !inside))]
                page.simdPosition = V3(Props.leaf / 2, 0, out * 0.0022); page.simdOrientation = simd_quatf(angle: out > 0 ? 0 : .pi, axis: V3(0, 1, 0)); wing.addChildNode(page)
            }
            paper.addChildNode(wing)
        }
        paper.isHidden = true; node.addChildNode(paper)
        // A round alarm clock with two bells.
        let shell = rgb(182, 62, 70), brass = rgb(214, 178, 104)
        m = skinRings([(-0.016, 0.034), (-0.014, 0.042), (0.012, 0.047), (0.016, 0.046), (0.0165, 0.041)].map { (z: Float, r: Float) in Ring(c: V3(0, 0, z), side: V3(1, 0, 0), out: V3(0, 1, 0), w: r, front: r, back: r, color: shell) }, segments: 40)
        for s in [Float(-1), 1] { m.add(ball(V3(s * 0.027, 0.049, 0), V3(0.017, 0.012, 0.014), color: brass)); m.add(ball(V3(s * 0.027, -0.047, 0), V3(0.006, 0.009, 0.006), color: brass)) }
        m.add(ball(V3(0, 0.058, 0), V3(0.005, 0.009, 0.005), color: brass)); add(m, watch)
        face.simdPosition = V3(0, 0, 0.0175); watch.addChildNode(face)
        // A striped tub of popcorn.
        m = tin([(-0.048, 0.030, cream), (-0.047, 0.033, cream), (0.040, 0.045, cream), (0.044, 0.047, cream), (0.046, 0.045, cream), (0.036, 0.040, cream * 0.8)])
        m.colors = m.points.map { p in p.y > 0.041 || Int(((atan2(p.x, p.z) / (2 * .pi) + 1) * 12).rounded(.down)) % 2 == 0 ? rgb(244, 238, 226) : rgb(196, 62, 70) }
        for i in 0..<22 {
            let a = Float(i) * 2.4, r = 0.0088 * sqrt(Float(i)) * 0.95
            m.add(ball(V3(sin(a) * r, 0.053 - r * r * 6 + 0.004 * sin(Float(i) * 5), cos(a) * r), V3(0.0115, 0.0100, 0.0110) * (0.9 + 0.15 * sin(Float(i) * 3)), color: i % 3 == 0 ? rgb(246, 222, 160) : rgb(252, 240, 208)))
        }
        add(m, tub)
    }
    /// How wide one leaf of the newspaper is, and how far from the fold she holds it.
    static let leaf: Float = 0.148, grip: Float = 0.136
    private static func print(_ image: CGImage) -> SCNMaterial {
        let m = SCNMaterial(); m.lightingModel = .constant; m.diffuse.contents = image; m.diffuse.mipFilter = .linear; m.diffuse.maxAnisotropy = 8; return m
    }
    /// All away at once.
    func clear() { for (i, n) in items.enumerated() { here[i] = 0; n.isHidden = true } }
    private func appear(_ want: [Bool], _ size: Float, _ dt: Float) {
        for (i, n) in items.enumerated() {
            here[i] = max(0, min(1, here[i] + (want[i] ? 3 : -5) * dt)); n.isHidden = here[i] <= 0
            let g = here[i] >= 1 ? 1 : 1 + 2.7 * powf(here[i] - 1, 3) + 1.7 * powf(here[i] - 1, 2); n.simdScale = V3(repeating: max(0.01, g) * size)
        }
    }
    private func setClock() {
        let time = Calendar.current.dateComponents([.hour, .minute], from: now), minute = time.hour! % 12 * 60 + time.minute!
        let want = dial.map { 10000 + Int(($0 * 240).rounded(.up)) } ?? minute
        if want != drawn { drawn = want; face.geometry!.materials = [Props.print(Press.dial(left: dial, minute: minute))] }
    }
    /// Only the clock, for paws of any kind.
    func clock(_ shown: Bool, at p: V3, turn q: simd_quatf, size: Float, dt: Float) {
        appear(items.map { shown && $0 === watch }, size, dt)
        if !watch.isHidden { watch.simdPosition = p; watch.simdOrientation = q * simd_quatf(angle: -0.12, axis: V3(1, 0, 0)); setClock() }
    }
    func place(_ habit: Habit?, body b: Body, time: Float, clock: Float, yaw: Float, dt: Float) {
        let want: [Bool] = [habit == .phone, habit == .can, habit == .turn || habit == .examine, habit == .pen || habit == .study, habit?.desk ?? false, habit == .pen || habit == .study, habit == .paper, habit == .clock, habit == .popcorn]
        appear(want, b.size, dt)
        let q = simd_quatf(angle: yaw, axis: V3(0, 1, 0)); for n in [desk, book] { n.simdOrientation = q; n.simdPosition = .zero }
        /// A spot in her hand, from the wrist: back of the hand, up the arm, toward the thumb.
        func spot(_ i: Int, _ p: V3) -> V3 { b.hand[i].simdConvertPosition(V3(p.x * (i == 0 ? -1 : 1), p.y, p.z), to: nil) }
        if !phone.isHidden {
            phone.simdPosition = spot(0, V3(-0.0205, -0.086, 0.006))
            phone.simdOrientation = b.hand[0].simdWorldOrientation * simd_quatf(angle: .pi / 2, axis: V3(0, 1, 0)) * simd_quatf(angle: .pi, axis: V3(0, 0, 1))
        }
        if !can.isHidden {
            let a = spot(0, V3(-0.010, -0.050, 0)), c = spot(1, V3(-0.010, -0.050, 0)), sip = smooth(2.6, 3.2, time) * (1 - smooth(4.4, 5.0, time))
            can.simdPosition = (a + c) / 2; can.simdOrientation = simd_quatf(angle: q.angle * (q.axis.y < 0 ? -1 : 1), axis: V3(0, 1, 0)) * simd_quatf(angle: -0.75 * sip, axis: V3(1, 0, 0))
        }
        if !marble.isHidden {
            marble.simdPosition = habit == .examine ? spot(0, V3(-0.014, -0.094, 0.014)) : (spot(0, V3(-0.010, -0.090, 0.010)) + spot(1, V3(-0.010, -0.090, 0.010))) / 2
            marble.simdOrientation = simd_quatf(angle: sin(clock * 1.3) * 0.5, axis: V3(0, 0, 1))
        }
        if !paper.isHidden {
            // The fold sits wherever the leaves reach from her two hands, so bringing her hands together closes the paper.
            let held = [spot(0, V3(-0.014, -0.070, 0.012)), spot(1, V3(-0.014, -0.070, 0.012))], size = paper.simdScale.x
            var across = held[1] - held[0]; let gap = max(0.001, simd_length(across)); across /= gap
            let level = simd_normalize(cross(across, V3(0, 1, 0))), up = simd_normalize(simd_quatf(angle: 0.20, axis: across).act(cross(level, across))), ahead = cross(across, up)
            let reach = Props.grip * size, fold = (held[0] + held[1]) / 2 + ahead * sqrt(max(0, reach * reach - gap * gap / 4)) + up * 0.026 * size
            paper.simdPosition = fold; paper.simdOrientation = simd_quatf(angle: 0, axis: V3(0, 1, 0))
            for (i, wing) in wings.enumerated() { let x = simd_normalize(held[i] + up * 0.026 * size - fold), z = simd_normalize(cross(x, up)); wing.simdOrientation = simd_quatf(simd_float3x3(x, cross(z, x), z)) }
        }
        if !watch.isHidden {
            watch.simdPosition = (spot(0, V3(-0.012, -0.050, 0)) + spot(1, V3(-0.012, -0.050, 0))) / 2; watch.simdOrientation = q * simd_quatf(angle: -0.12, axis: V3(1, 0, 0))
            setClock()
        }
        if !tub.isHidden { tub.simdOrientation = q; tub.simdPosition = spot(0, V3(-0.012, -0.055, 0)) + q.act(V3(0.044, 0.006, 0.004)) * b.size }
        if !pen.isHidden && habit == .study {
            // Leaning back over her hand, with its point on the page.
            let lean = q.act(simd_normalize(V3(-0.30, 0.85, -0.42))); pen.simdPosition = spot(0, V3(-0.012, -0.088, 0.014)) + lean * 0.014 * b.size; pen.simdOrientation = simd_quatf(from: V3(0, 1, 0), to: lean)
        } else if !pen.isHidden { pen.simdPosition = spot(0, V3(-0.012, -0.088, 0.014)); pen.simdOrientation = b.hand[0].simdWorldOrientation * simd_quatf(angle: .pi, axis: V3(1, 0, 0)) }
    }
}

extension Mesh {
    /// A box from its middle and half sizes, rounded a little so the outline stays closed at the corners.
    mutating func box(_ c: V3, _ r: V3, _ color: V3, lean: Float = 0) {
        func corner(_ a: Float) -> Float { powf(powf(abs(cos(a)), 7) + powf(abs(sin(a)), 7), -1 / 7) }
        let e = min(r.y * 0.5, 0.004), t = min(0.004, min(r.x, r.z) * 0.4), rows: [(Float, Float)] = [(-r.y, t), (-r.y + e * 0.25, t * 0.3), (-r.y + e, 0), (r.y - e, 0), (r.y - e * 0.25, t * 0.3), (r.y, t)]
        add(skinRings(rows.map { y, less in Ring(c: c + V3(0, y, -lean * y), side: V3(1, 0, 0), out: V3(0, 0, 1), w: max(0.0005, r.x - less), front: max(0.0005, r.z - less), back: max(0.0005, r.z - less), color: color) }, segments: 40) { _, a in corner(a) })
    }
}
