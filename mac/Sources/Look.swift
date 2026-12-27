import Foundation

/// The five characters from art/character-sheet.webp. They share one skeleton, so every move works for all of them.
enum Look: String, CaseIterable {
    case original, blazer, buns, bob, ponytail

    var label: String {
        switch self {
        case .original: "Original"
        case .blazer: "Blazer"
        case .buns: "Space Buns"
        case .bob: "Choppy Bob"
        case .ponytail: "Side Ponytail"
        }
    }

    // MARK: Colours

    struct Tint {
        var hair = rgb(96, 92, 85), hairDark = rgb(66, 62, 59), light = rgb(142, 138, 131)
        var top = rgb(51, 52, 57), cuff = rgb(40, 40, 45), legs = rgb(70, 61, 58), sock: V3? = nil
        var shoe = rgb(62, 55, 51), sole = rgb(48, 38, 36)
    }
    var tint: Tint {
        switch self {
        case .original: Tint()
        case .blazer: Tint(hair: rgb(130, 70, 77), hairDark: rgb(90, 46, 55), light: rgb(188, 128, 128), top: rgb(52, 54, 61), cuff: rgb(98, 95, 94), legs: rgb(64, 60, 55), shoe: rgb(72, 60, 55), sole: rgb(56, 45, 42))
        case .buns: Tint(hair: rgb(140, 122, 146), hairDark: rgb(98, 84, 106), light: rgb(184, 166, 196), top: rgb(142, 132, 123), cuff: rgb(130, 120, 112), legs: Body.skin, sock: rgb(150, 144, 137), shoe: rgb(98, 88, 87), sole: rgb(216, 210, 202))
        case .bob: Tint(hair: rgb(160, 134, 136), hairDark: rgb(116, 94, 98), light: rgb(206, 184, 182), top: rgb(55, 57, 63), cuff: rgb(46, 47, 53), legs: Body.skin, sock: rgb(60, 62, 65), shoe: rgb(86, 70, 61), sole: rgb(64, 48, 42))
        case .ponytail: Tint(hair: rgb(196, 184, 156), hairDark: rgb(142, 130, 108), light: rgb(228, 220, 198), top: rgb(208, 203, 194), cuff: rgb(196, 190, 181), legs: Body.skin, sock: rgb(190, 184, 176), shoe: rgb(72, 58, 53), sole: rgb(54, 42, 39))
        }
    }

    // MARK: Face

    enum Mouth { case flat, small, smirk, grin, frown }
    struct FaceStyle {
        var iris: [SIMD3<Double>] = [[112, 120, 137], [88, 95, 111], [64, 67, 80]]   // from the bottom up
        var rim: SIMD3<Double> = [44, 42, 52]
        var droop: CGFloat = 0      // how far the lids hang at rest
        var brow: CGFloat = 0       // lifts the inner ends
        var mouth = Mouth.flat
        var plaster = false
    }
    var faceStyle: FaceStyle {
        switch self {
        case .original: FaceStyle()
        case .blazer: FaceStyle(iris: [[134, 130, 120], [104, 100, 93], [72, 68, 66]], rim: [48, 42, 44], droop: 0.26, brow: 0.0022, mouth: .smirk)
        case .buns: FaceStyle(iris: [[126, 116, 130], [97, 88, 100], [66, 60, 72]], rim: [46, 40, 50], droop: 0.06, brow: 0.0012, mouth: .small)
        case .bob: FaceStyle(iris: [[134, 128, 128], [104, 98, 100], [72, 66, 70]], rim: [48, 42, 46], droop: 0.28, brow: 0.0028, mouth: .grin, plaster: true)
        case .ponytail: FaceStyle(iris: [[128, 132, 118], [98, 102, 91], [66, 68, 64]], rim: [44, 44, 42], droop: 0.24, brow: -0.0016, mouth: .frown)
        }
    }

    // MARK: Lines

    struct Lines {
        var hello: [String], idle: [String], pat: [String], poke: [String], held: [String], landed: [String], woken: [String], sulk: [String]
        var sit: [String], chair: [String], yawned: [String], danced: [String]
    }
    var lines: Lines {
        switch self {
        case .original: Lines(
            hello: ["...Oh. You're here.", "...Hi."], idle: ["...", "It's quiet. I like it.", "Drink some water. I guess.", "Is it bedtime yet?"],
            pat: ["...That's okay, actually.", "...Don't stop."], poke: ["...What.", "I felt that."], held: ["Ah. Up we go.", "...Put me somewhere nice."],
            landed: ["...Ow.", "Still alive."], woken: ["...Five more minutes.", "I was only blinking."], sulk: ["...I'm not looking at you."],
            sit: ["...My legs are tired.", "I'll just sit here."], chair: ["...A chair. Good.", "...Better than the floor."], yawned: ["...Excuse me.", "I'm awake. Mostly."], danced: ["...Nobody saw that.", "That's all you get."])
        case .blazer: Lines(
            hello: ["Heh. Back already?", "Yo. Slept as badly as me?"], idle: ["Still working? Respect.", "Saved your file yet? Heh.", "I run on two hours and spite.", "Stretch. You're folding in half."],
            pat: ["Heh. Fine, I'll allow it.", "Mind the hood."], poke: ["Hey, the blazer's new.", "Bold move."], held: ["Whoa, free ride!", "Higher. Come on."],
            landed: ["Ten out of ten.", "Meant to do that."], woken: ["Resting my eyes. Obviously.", "Huh? Who? What?"], sulk: ["Nope. Talk to the hood."],
            sit: ["Break time. Doctor's orders.", "Floor's comfy. Try it."], chair: ["Best seat in the house.", "Don't mind me. Heh."], yawned: ["Heh. Contagious, right?", "Coffee. Now."], danced: ["Still got it.", "Tip jar's over there."])
        case .buns: Lines(
            hello: ["Oh, it's you. Good.", "I was here first."], idle: ["This cardigan has seen things.", "We could take a break. A long one.", "Snack time?", "My knee's fine. Thanks for asking."],
            pat: ["Watch the buns!", "...Okay, a little more."], poke: ["Hey!", "I'm soft, not a button."], held: ["Wah! My shoes!", "Where are we going?"],
            landed: ["Oof. Good thing it's a big sweater.", "Bouncy."], woken: ["Mm... is it lunch?", "I wasn't drooling."], sulk: ["Hmph. Admire my buns from behind."],
            sit: ["Break. A long one.", "This spot is mine now."], chair: ["This chair knows me.", "Ahh. Cushion."], yawned: ["Mm... nap o'clock.", "That was a big one."], danced: ["Did the buns stay on?", "Okay, snack time."])
        case .bob: Lines(
            hello: ["Hehe. Found you!", "You should see the other guy."], idle: ["I cut my own hair. Can you tell?", "Hehehe.", "Let's go on an adventure!", "Bandages are basically stickers."],
            pat: ["Hehe! Again!", "Careful, I'm a bit crumpled."], poke: ["Poke war? Poke war!", "Hehe, missed the bruise."], held: ["WHEEE!", "Throw me! Throw me!"],
            landed: ["Again! Again!", "Nothing broken! Probably."], woken: ["I'm up! What'd I miss?", "Dreamt I was winning."], sulk: ["Okay, truce! Truce!"],
            sit: ["Pit stop!", "Sitting is hard. Hehe."], chair: ["Feet off the floor! Hehe.", "Spinny chair next time!"], yawned: ["Not tired! Nope!", "Hehe, I saw your tonsils too."], danced: ["Encore! Encore!", "Did you see the spin?!"])
        case .ponytail: Lines(
            hello: ["You're late.", "Hmph. Finally."], idle: ["Sit up straight.", "Focus. I'm watching.", "That tab isn't work.", "...You're doing fine. Don't make it weird."],
            pat: ["H-hey. My hair.", "...Tch. Fine."], poke: ["Excuse me?", "Do that again. I dare you."], held: ["Put me DOWN.", "This is undignified."],
            landed: ["Unbelievable.", "We're not discussing that."], woken: ["I was thinking. Deeply.", "You saw nothing."], sulk: ["We're done here."],
            sit: ["I'm supervising.", "Good posture. Take notes."], chair: ["Back straight. Like this.", "Finally, a proper chair."], yawned: ["I did not yawn.", "Your work is boring me."], danced: ["Tell no one.", "That was exercise."])
        }
    }
}
